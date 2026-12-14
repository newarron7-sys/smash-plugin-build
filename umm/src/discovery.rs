//! Read music registrations only. Never open audio, load mod-provided textures,
//! or call game code from the directory worker.
use crate::{
    library::{Group, Library},
    music_keys::{GAMES, SERIES, TITLES},
};
use serde::Deserialize;
use serde_json::Value;
use std::{
    collections::{BTreeMap as Map, BTreeSet as Set},
    fs,
    io::Read,
    path::{Path, PathBuf},
};
use xml::reader::{ParserConfig, XmlEvent};
pub(crate) type Row = Map<String, Value>;
const MAX_FILE: u64 = 8 * 1024 * 1024;
const MAX_ROWS: usize = 16000;
const MAX_LABELS: usize = 48000;

#[derive(Default, Deserialize)]
#[serde(default)]
struct Db {
    bgm_database_entries: Vec<Row>,
    gametitle_database_entries: Vec<Row>,
    series_database_entries: Vec<Row>,
}
#[derive(Default)]
pub struct Scan {
    labels: Map<String, String>,
    titles: Map<u64, (u64, String)>,
    series: Map<u64, (String, i32)>,
    rows: Map<u64, Row>,
}
pub(crate) fn hash(s: &str) -> u64 {
    let mut crc = !0u32;
    for b in s.bytes() {
        crc ^= b as u32;
        for _ in 0..8 {
            crc = (crc >> 1) ^ (0xedb88320 & 0u32.wrapping_sub(crc & 1));
        }
    }
    (s.len() as u64) << 32 | (!crc as u64)
}
fn id(s: &str, prefix: &str) -> Option<u64> {
    let v = if let Some(hex) = s.strip_prefix("0x") {
        u64::from_str_radix(hex, 16).ok()?
    } else if s.starts_with(prefix)
        && s.len() <= 255
        && s.len() > prefix.len()
        && !s.chars().any(|c| c.is_control() || c.is_whitespace())
    {
        hash(s)
    } else {
        return None;
    };
    (v != 0 && v >> 40 == 0).then_some(v)
}
pub(crate) fn field<'a>(row: &'a Row, k: &str) -> &'a str {
    row.get(k).and_then(Value::as_str).unwrap_or("").trim()
}
pub(crate) fn number(row: &Row, k: &str) -> Option<i32> {
    row.get(k)?
        .as_i64()
        .and_then(|n| i32::try_from(n).ok())
        .or_else(|| field(row, k).parse().ok())
}
pub(crate) fn clean(s: &str) -> String {
    let mut units = 0;
    s.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .filter(|c| !c.is_control())
        .take_while(|c| {
            units += c.len_utf16();
            units <= 110
        })
        .collect()
}
fn friendly(s: &str) -> String {
    clean(&s.replace('_', " "))
}
pub(crate) fn paths(root: &Path, dirs: bool) -> Vec<PathBuf> {
    let mut items = Vec::new();
    if let Ok(list) = fs::read_dir(root) {
        for e in list.flatten() {
            if !e.file_name().to_string_lossy().starts_with('.')
                && e.file_type()
                    .is_ok_and(|t| if dirs { t.is_dir() } else { t.is_file() })
            {
                items.push(e.path());
            }
        }
    }
    items.sort();
    items
}
pub(crate) fn read(path: &Path) -> Option<String> {
    let f = fs::File::open(path).ok()?;
    if f.metadata().ok()?.len() > MAX_FILE {
        return None;
    }
    let mut text = String::new();
    f.take(MAX_FILE + 1).read_to_string(&mut text).ok()?;
    if text.len() as u64 > MAX_FILE {
        return None;
    }
    if text.starts_with('\u{feff}') {
        text.remove(0);
    }
    Some(text)
}
// Standard ARCropolis XMSBT labels and flat PRCXML db_root structs.
// Collect privately so a malformed document cannot partially override good data.
pub(crate) fn xml(data: &str, kind: &str) -> Option<(Vec<Row>, Map<String, String>)> {
    if data.contains("<!DOCTYPE") {
        return None;
    }
    let mut labels = Map::new();
    let mut rows = Vec::new();
    let mut row = None;
    let mut list_depth = None;
    let mut key = String::new();
    let mut text = String::new();
    let mut depth = 0usize;
    let mut capture = None;
    let parser = ParserConfig::new()
        .ignore_comments(true)
        .coalesce_characters(true)
        .max_name_length(512)
        .max_attributes(32)
        .max_attribute_length(1024)
        .max_data_length(65536)
        .create_reader(data.as_bytes());
    for e in parser {
        match e.ok()? {
            XmlEvent::StartElement {
                name, attributes, ..
            } => {
                depth += 1;
                if depth > 32 {
                    return None;
                }
                let attr = |k: &str| {
                    attributes
                        .iter()
                        .find(|v| v.name.local_name == k)
                        .map(|a| a.value.as_str())
                        .unwrap_or("")
                };
                if matches!(kind, "label" | "stage_label" | "fighter_label") {
                    if name.local_name == "entry" {
                        key = attr("label").into();
                    }
                    if name.local_name == "text"
                        && (if kind == "fighter_label" {
                            key.starts_with("nam_chr0_00_")
                        } else if kind == "stage_label" {
                            key.to_ascii_lowercase().starts_with("nam_stg1_")
                        } else {
                            key.starts_with("bgm_title_") || key.starts_with("tit_")
                        })
                    {
                        capture = Some(depth);
                        text.clear();
                    }
                } else if name.local_name == "list" && list_depth.is_none() {
                    list_depth = Some(depth);
                } else if name.local_name == "struct" && list_depth.map(|n| n + 1) == Some(depth) {
                    let mut record = Row::new();
                    if kind == "costume" {
                        record.insert("__index".into(), Value::String(attr("index").into()));
                    }
                    row = Some(record);
                } else if row.is_some() && !attr("hash").is_empty() {
                    key = attr("hash").into();
                    capture = Some(depth);
                    text.clear();
                }
            }
            XmlEvent::Characters(v) | XmlEvent::CData(v) | XmlEvent::Whitespace(v)
                if capture.is_some() =>
            {
                if text.len() < 4096 {
                    text.push_str(&v)
                }
            }
            XmlEvent::EndElement { name } => {
                if capture == Some(depth) {
                    capture = None;
                    if let Some(r) = row.as_mut() {
                        r.insert(key.clone(), Value::String(text.trim().into()));
                    } else if !text.trim().is_empty() {
                        labels.insert(key.clone(), clean(&text));
                    }
                }
                if name.local_name == "entry" {
                    key.clear();
                }
                if list_depth == Some(depth) {
                    list_depth = None;
                }
                if name.local_name == "struct" && list_depth.map(|n| n + 1) == Some(depth) {
                    if let Some(r) = row.take() {
                        rows.push(r);
                    }
                }
                if rows.len() > MAX_ROWS || labels.len() > MAX_LABELS {
                    return None;
                }
                depth = depth.checked_sub(1)?;
            }
            _ => (),
        }
    }
    Some((rows, labels))
}
impl Scan {
    fn merge(&mut self, db: Db) {
        for r in db.gametitle_database_entries {
            if self.titles.len() >= MAX_ROWS {
                break;
            }
            if let (Some(k), Some(v)) = (
                id(field(&r, "ui_gametitle_id"), "ui_gametitle_"),
                id(field(&r, "ui_series_id"), "ui_series_"),
            ) {
                self.titles.insert(k, (v, field(&r, "name_id").to_owned()));
            }
        }
        for r in db.series_database_entries {
            if self.series.len() >= MAX_ROWS {
                break;
            }
            if let Some(k) = id(field(&r, "ui_series_id"), "ui_series_") {
                self.series.insert(
                    k,
                    (
                        field(&r, "name_id").into(),
                        number(&r, "disp_order_sound").unwrap_or(32767),
                    ),
                );
            }
        }
        for r in db.bgm_database_entries {
            if self.rows.len() >= MAX_ROWS {
                break;
            }
            if r.get("is_selectable_original") == Some(&Value::Bool(false))
                || matches!(field(&r, "is_selectable_original"), "false" | "0")
                || number(&r, "is_selectable_original") == Some(0)
            {
                continue;
            }
            if let Some(k) = id(field(&r, "ui_bgm_id"), "ui_bgm_") {
                if field(&r, "name_id").is_empty()
                    && field(&r, "ui_gametitle_id").is_empty()
                    && !r.contains_key("is_selectable_original")
                {
                    continue;
                }
                self.rows.insert(k, r);
            }
        }
    }
    fn pack(&mut self, root: &Path) {
        for path in paths(&root.join("database"), false) {
            if !path
                .extension()
                .is_some_and(|s| s.eq_ignore_ascii_case("json"))
            {
                continue;
            }
            if let Some(data) = read(&path) {
                if ![
                    "bgm_database_entries",
                    "gametitle_database_entries",
                    "series_database_entries",
                ]
                .iter()
                .any(|key| data.contains(key))
                {
                    continue;
                }
                if let Ok(db) = serde_json::from_str::<Db>(&data) {
                    self.merge(db);
                }
            }
        }
        for k in ["bgm", "gametitle", "series"] {
            if let Some((rows, _)) = read(&root.join(format!("ui/param/database/ui_{k}_db.prcxml")))
                .and_then(|s| xml(&s, k))
            {
                let mut db = Db::default();
                match k {
                    "bgm" => db.bgm_database_entries = rows,
                    "series" => db.series_database_entries = rows,
                    _ => db.gametitle_database_entries = rows,
                };
                self.merge(db);
            }
        }
        for k in ["bgm", "title"] {
            if let Some((_, labels)) =
                read(&root.join(format!("ui/message/msg_{k}.xmsbt"))).and_then(|s| xml(&s, "label"))
            {
                self.labels.extend(
                    labels
                        .into_iter()
                        .take(MAX_LABELS.saturating_sub(self.labels.len())),
                );
            }
        }
    }
    pub fn from_root(root: &Path, enabled: impl Fn(&Path) -> bool) -> Self {
        let mut scan = Self::default();
        for folder in paths(root, true) {
            if enabled(&folder) {
                scan.pack(&folder);
            }
        }
        scan
    }

    pub fn finish(mut self, registered: impl Fn(u64) -> bool) -> Library {
        let mut lib = Library::stock();
        if self.rows.is_empty() && self.labels.is_empty() {
            return lib;
        }
        for &(g, s, n) in GAMES {
            self.titles.entry(g).or_insert_with(|| (s, n.into()));
        }
        let mut order = Map::new();
        let mut native = Map::new();
        for &(uid, name, rank) in TITLES {
            order.insert(uid, rank);
            native.insert(uid, name);
        }
        let mut custom = Set::new();
        let mut positions = Map::new();
        for (i, (uid, _, title)) in lib.songs.iter_mut().enumerate() {
            positions.insert(*uid, i);
            if let Some(label) = native
                .get(uid)
                .and_then(|name| self.labels.get(&format!("bgm_title_{name}")))
            {
                if !label.is_empty() && label != title {
                    *title = label.clone();
                    custom.insert(i);
                }
            }
        }
        let mut groups: Map<u64, Set<usize>> = Map::new();
        for (uid, row) in self.rows {
            if !registered(uid) {
                continue;
            }
            let mut name = field(&row, "name_id");
            if name.is_empty() {
                name = field(&row, "ui_bgm_id").trim_start_matches("ui_bgm_");
            }
            let label = self
                .labels
                .get(&format!("bgm_title_{name}"))
                .filter(|s| !s.is_empty());
            let mut game = None;
            let mut keys = Set::new();
            for key in [
                "ui_gametitle_id",
                "ui_gametitle_id_1",
                "ui_gametitle_id_2",
                "ui_gametitle_id_3",
                "ui_gametitle_id_4",
            ] {
                let raw = field(&row, key);
                if raw.is_empty() || raw == "ui_gametitle_none" {
                    continue;
                }
                if let Some((sid, g)) = id(raw, "ui_gametitle_").and_then(|id| self.titles.get(&id))
                {
                    if !g.is_empty() && g != "dummy" {
                        game.get_or_insert_with(|| {
                            self.labels
                                .get(&format!("tit_{g}"))
                                .cloned()
                                .unwrap_or_else(|| friendly(g))
                        });
                    }
                    keys.insert(*sid);
                } else if !raw.starts_with("0x") {
                    game.get_or_insert_with(|| friendly(raw.trim_start_matches("ui_gametitle_")));
                }
            }
            if let Some(k) = id(field(&row, "ui_series_id"), "ui_series_") {
                keys.insert(k);
            }
            let index = if let Some(&i) = positions.get(&uid) {
                if let Some(value) = label {
                    lib.songs[i].2 = value.clone();
                }
                i
            } else {
                let title = label.cloned().unwrap_or_else(|| friendly(name));
                if title.is_empty() {
                    continue;
                }
                let i = lib.songs.len();
                lib.songs
                    .push((uid, game.unwrap_or_else(|| "Custom music".into()), title));
                lib.albums[0].tracks.push(i);
                i
            };
            custom.insert(index);
            if let Some(n) = number(&row, "test_disp_order") {
                order.insert(uid, n);
            }
            for sid in keys {
                groups.entry(sid).or_default().insert(index);
            }
        }
        let mut extra = Vec::new();
        for (sid, indices) in groups {
            if let Some(i) = SERIES.iter().position(|s| *s == sid) {
                if i != 0 {
                    let list = &mut lib.albums[i].tracks;
                    let prev: Set<_> = list.iter().copied().collect();
                    list.extend(indices.into_iter().filter(|idx| !prev.contains(idx)));
                }
            } else if let Some((name, rank)) = self.series.get(&sid) {
                if *rank < 0 || name.is_empty() || extra.len() >= 256 {
                    continue;
                }
                let title = self
                    .labels
                    .get(&format!("tit_series_snd_{name}"))
                    .or_else(|| self.labels.get(&format!("tit_series_{name}")))
                    .cloned()
                    .unwrap_or_else(|| friendly(name));
                if !title.is_empty() {
                    extra.push((*rank, title, indices));
                }
            }
        }
        extra.sort_by(|a, b| (a.0, &a.1).cmp(&(b.0, &b.1)));
        for (_, title, tracks) in extra {
            lib.albums.push(Group {
                title,
                icon: &[],
                tracks: tracks.into_iter().collect(),
            });
        }
        if !custom.is_empty() {
            for group in &mut lib.albums {
                group
                    .tracks
                    .sort_by_key(|i| order.get(&lib.songs[*i].0).copied().unwrap_or(i32::MAX));
            }
            let mut tracks: Vec<_> = custom.into_iter().collect();
            tracks.sort_by_cached_key(|i| lib.songs[*i].2.to_lowercase());
            lib.albums.insert(
                1,
                Group {
                    title: "Custom".into(),
                    icon: &[],
                    tracks,
                },
            );
        }
        lib
    }
}
