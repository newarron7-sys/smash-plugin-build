//! Build the public switcher's list from active mod registrations and physical
//! body assets. A portrait or a stale count by itself is never a costume.
use crate::{
    costumes::{self, Catalog, Slot, FIGHTERS, MAX},
    discovery::{field, number, paths, read, xml},
};
use serde_json::Value;
use std::{
    collections::{BTreeMap as Map, BTreeSet as Set},
    path::{Path, PathBuf},
};
fn index(name: &str) -> Option<usize> {
    let slug = name.strip_prefix("ui_chara_").unwrap_or(name);
    FIGHTERS
        .iter()
        .position(|f| f.slug == slug || (slug == "koopa_jr" && f.slug == "koopajr"))
}
fn valid_slug(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 64
        && s.bytes()
            .all(|v| v.is_ascii_lowercase() || v.is_ascii_digit() || v == b'_')
}
fn id(s: &str) -> Option<u8> {
    if s.len() != 2 || !s.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    s.parse().ok()
}
fn num(v: &Value) -> Option<u16> {
    v.as_u64()
        .and_then(|v| u16::try_from(v).ok())
        .or_else(|| v.as_str()?.parse().ok())
}
#[derive(Default)]
struct Records {
    inventory: crate::movesets::Inventory,
    markers: Set<(usize, u8, String, bool)>,
    counts: Map<usize, u16>,
    echoes: Set<(usize, u8)>,
    bodies: Set<(usize, u8)>,
    art: Map<(usize, u8), PathBuf>,
    configs: Vec<PathBuf>,
    ui_roots: Vec<PathBuf>,
}
impl Records {
    fn record(&mut self, i: usize, n: u16) {
        if (1..=255).contains(&n) {
            self.counts.insert(i, n);
        }
    }
    fn db(&mut self, src: &str) {
        if !src.contains("character_database_entries") {
            return;
        }
        let Ok(json) = serde_json::from_str::<Value>(src) else {
            return;
        };
        let Some(rows) = json["character_database_entries"].as_array() else {
            return;
        };
        for row in rows {
            let maps = &row["extra_index_maps"];
            let Some(n) = num(&maps["color_num"]).or_else(|| num(&row["color_num"])) else {
                continue;
            };
            let own = row["ui_chara_id"].as_str().and_then(index);
            let original = row["extra_hash_maps"]["original_ui_chara_hash"]
                .as_str()
                .or_else(|| row["clone_from_ui_chara_id"].as_str())
                .and_then(index);
            let start = num(&maps["color_start_index"]).or_else(|| num(&row["color_start_index"]));
            if let (Some(base), Some(start)) = (original, start) {
                if own != Some(base) {
                    if let Some(slug) = row["ui_chara_id"]
                        .as_str()
                        .and_then(|x| x.strip_prefix("ui_chara_"))
                        .filter(|s| valid_slug(s))
                    {
                        if let (Ok(start), Ok(count)) = (u8::try_from(start), u8::try_from(n)) {
                            let a = self.inventory.assets.entry(slug.to_string()).or_default();
                            let m = crate::movesets::Mapping { base, start, count };
                            if a.declared.replace(m).is_some_and(|prior| prior != m) {
                                a.conflict = true;
                            }
                        }
                    }
                    for c in start..start.saturating_add(n).min(MAX as u16 + 1) {
                        self.echoes.insert((base, c as u8));
                    }
                    continue;
                }
            }
            if let Some(i) = own {
                self.record(i, n);
            }
        }
    }
    fn pack(&mut self, root: &Path) {
        for f in paths(&root.join("database"), false) {
            if f.extension()
                .is_some_and(|s| s.eq_ignore_ascii_case("json"))
            {
                if let Some(txt) = read(&f) {
                    self.db(&txt)
                }
            }
        }
        if let Some((rows, _)) = read(&root.join("ui/param/database/ui_chara_db.prcxml"))
            .and_then(|s| xml(&s, "costume"))
        {
            for r in rows {
                let Some(n) = number(&r, "color_num").and_then(|v| u16::try_from(v).ok()) else {
                    continue;
                };
                let i = if field(&r, "ui_chara_id").is_empty() {
                    number(&r, "__index")
                        .and_then(|v| FIGHTERS.iter().position(|f| i32::from(f.row) == v))
                } else {
                    index(field(&r, "ui_chara_id"))
                };
                if let Some(i) = i {
                    self.record(i, n)
                }
            }
        }
        for name in ["msg_name.xmsbt", "msg_name+us_en.xmsbt"] {
            let path = root.join("ui/message").join(name);
            let Some(txt) = read(&path).or_else(|| {
                if path.metadata().ok()?.len() > 4 * 1024 * 1024 {
                    return None;
                }
                let data = std::fs::read(&path).ok()?;
                let words = data.strip_prefix(&[255, 254])?;
                String::from_utf16(
                    &words
                        .chunks_exact(2)
                        .map(|a| u16::from_le_bytes([a[0], a[1]]))
                        .collect::<Vec<_>>(),
                )
                .ok()
            }) else {
                continue;
            };
            if let Some((_, labels)) = xml(&txt, "fighter_label") {
                for (key, label) in labels {
                    let Some(slug) = key
                        .strip_prefix("nam_chr0_00_")
                        .filter(|s| valid_slug(s) && index(s).is_none())
                    else {
                        continue;
                    };
                    if label.chars().count() <= 48 && !label.is_empty() {
                        self.inventory
                            .assets
                            .entry(slug.to_owned())
                            .or_default()
                            .label = label;
                    }
                }
            }
        }
        for d in ["replace", "replace_patch"] {
            let ui = root.join(format!("ui/{d}/chara"));
            if ui.is_dir() {
                self.ui_roots.push(ui.clone());
            }
            for family in ["chara_4", "chara_2"] {
                let prefix = format!("{family}_");
                for f in paths(&ui.join(family), false) {
                    let Some(name) = f.file_name().and_then(|s| s.to_str()) else {
                        continue;
                    };
                    let lower = name.to_ascii_lowercase();
                    let Some((slug, c)) = lower
                        .strip_prefix(&prefix)
                        .and_then(|s| s.strip_suffix(".bntx"))
                        .and_then(|s| s.rsplit_once('_'))
                    else {
                        continue;
                    };
                    let Some(n) = id(c) else { continue };
                    if let Some(i) = index(slug) {
                        if family == "chara_4" {
                            self.art.insert((i, n), f);
                        }
                    } else if valid_slug(slug) {
                        let assets = self.inventory.assets.entry(slug.to_owned()).or_default();
                        if family == "chara_4" {
                            assets.art.insert(n, f);
                        } else {
                            assets.icons.insert(n, f);
                        }
                    }
                }
            }
        }

        for d in paths(&root.join("fighter"), true) {
            let Some(i) = d.file_name().and_then(|s| s.to_str()).and_then(index) else {
                continue;
            };
            for body in paths(&d.join("model/body"), true) {
                let Some(c) = body
                    .file_name()
                    .and_then(|s| s.to_str())
                    .and_then(|s| s.strip_prefix('c'))
                    .and_then(|s| {
                        if s.len() == 3
                            && !s.starts_with('0')
                            && s.bytes().all(|b| b.is_ascii_digit())
                        {
                            s.parse().ok()
                        } else {
                            id(s)
                        }
                    })
                else {
                    continue;
                };
                if c < 8 {
                    continue;
                }
                // Shared meshes may have only recolor textures in the new directory.
                let files = paths(&body, false);
                if files.iter().any(|p| {
                    p.extension()
                        .and_then(|v| v.to_str())
                        .is_some_and(|v| matches!(v, "numdlb" | "numshb" | "nutexb" | "numatb"))
                        && p.metadata().is_ok_and(|m| m.len() != 0)
                }) {
                    if c <= MAX {
                        self.bodies.insert((i, c));
                    }
                    if body
                        .join("model.numdlb")
                        .metadata()
                        .is_ok_and(|m| m.len() != 0)
                        && body
                            .join("model.numshb")
                            .metadata()
                            .is_ok_and(|m| m.len() != 0)
                    {
                        self.inventory.bodies.insert((i, c));
                        for file in &files {
                            let Some(name) = file.file_name().and_then(|v| v.to_str()) else {
                                continue;
                            };
                            let lower = name.to_ascii_lowercase();
                            if let Some(stem) = lower.strip_suffix(".marker") {
                                if !stem.is_empty() && stem.len() <= 64 {
                                    self.markers.insert((i, c, stem.into(), true));
                                }
                            } else if lower.len() <= 64
                                && lower.split('.').count() == 2
                                && lower.split('.').all(|s| {
                                    !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric())
                                })
                                && file.metadata().is_ok_and(|m| m.len() == 0)
                            {
                                // Some mods use an empty two-word filename as the marker.
                                // Match both words against an exact unique character label.
                                self.markers.insert((i, c, lower, false));
                            }
                        }
                    }
                }
            }
        }
        if root.join("config.json").is_file() {
            self.configs.push(root.join("config.json"))
        }
    }
    fn connect_markers(&mut self) {
        fn normalized(s: &str) -> String {
            s.bytes()
                .filter(|c| c.is_ascii_alphanumeric())
                .map(|c| c.to_ascii_lowercase() as char)
                .collect()
        }
        let mut labels = Map::<String, Set<String>>::new();
        for (slug, a) in &self.inventory.assets {
            if a.icons.is_empty() || a.art.is_empty() {
                continue;
            }
            for text in [slug, &a.label] {
                let key = normalized(text);
                if !key.is_empty() {
                    labels.entry(key).or_default().insert(slug.clone());
                }
            }
        }
        for (base, color, token, standard) in &self.markers {
            if *color == 255 {
                continue;
            }
            let Some(matches) = labels.get(&normalized(token)) else {
                continue;
            };
            let slug = if *standard && matches.contains(token) {
                token
            } else if matches.len() == 1 {
                matches.first().unwrap()
            } else {
                continue;
            };
            let a = self.inventory.assets.get_mut(slug).unwrap();
            if !*standard && normalized(&a.label) != normalized(token) {
                continue;
            }
            if a.marked_base.is_some_and(|b| b != *base) {
                a.conflict = true;
                continue;
            }
            a.marked_base = Some(*base);
            a.marked.insert(*color);
            self.echoes.insert((*base, *color));
        }
    }
    fn finish(self) -> Catalog {
        let mut out = costumes::stock();
        let mut configs = Set::new();
        // Binary-only count patches can still have explicit ARCropolis slot folders.
        // Avoid reading large config files when the editable rows cover the models.
        if self
            .bodies
            .iter()
            .any(|&(i, c)| !self.counts.contains_key(&i) && !self.echoes.contains(&(i, c)))
        {
            #[derive(serde::Deserialize)]
            struct Dirs {
                #[serde(rename = "new-dir-infos", default)]
                dirs: Vec<String>,
            }
            for file in self.configs {
                if let Some(v) = read(&file).and_then(|s| serde_json::from_str::<Dirs>(&s).ok()) {
                    for dir in v.dirs {
                        let Some((who, c)) = dir
                            .strip_prefix("fighter/")
                            .and_then(|v| v.split_once("/c"))
                        else {
                            continue;
                        };
                        if let (Some(i), Some(c)) = (index(who), id(c)) {
                            configs.insert((i, c));
                        }
                    }
                }
            }
        }
        for (i, c) in self.bodies {
            if self.echoes.contains(&(i, c)) {
                continue;
            }
            // Movesets can inflate the parent's color count while publishing
            // all their art under a different fighter. Require a matching UI
            // identity, checking smaller portraits only when chara_4 is absent.
            let slug = FIGHTERS[i].slug;
            if !self.art.contains_key(&(i, c))
                && !self.ui_roots.iter().any(|root| {
                    [1, 3, 0, 2].iter().any(|n| {
                        root.join(format!("chara_{n}/chara_{n}_{slug}_{c:02}.bntx"))
                            .is_file()
                    })
                })
            {
                continue;
            }
            if self
                .counts
                .get(&i)
                .map_or_else(|| configs.contains(&(i, c)), |n| u16::from(c) < *n)
            {
                out[i].push(Slot { id: c, image: None });
            }
        }
        for (i, colors) in out.iter_mut().enumerate() {
            for slot in colors {
                slot.image = self.art.get(&(i, slot.id)).cloned();
            }
        }
        out
    }
}
#[cfg(test)]
pub fn discover(root: &Path, enabled: impl Fn(&Path) -> bool) -> Catalog {
    scan(root, enabled).0
}
pub fn scan(root: &Path, enabled: impl Fn(&Path) -> bool) -> (Catalog, crate::movesets::Inventory) {
    let mut data = Records::default();
    for folder in paths(root, true) {
        if enabled(&folder) {
            data.pack(&folder)
        }
    }
    data.connect_markers();
    let mut inv = std::mem::take(&mut data.inventory);
    inv.assets
        .retain(|_, a| a.declared.is_some() || (!a.art.is_empty() && !a.icons.is_empty()));
    (data.finish(), inv)
}
