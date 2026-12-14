//! One snapshot per boot. The worker reads registrations only. A custom stage
//! needs both a selectable row and a unique, matching normal-form resource.
use crate::discovery::{clean, field, hash, number, paths, read, xml, Row};
use crate::stage_policy::{Stage, STOCK};
use serde_json::Value;
use std::{
    collections::{BTreeMap as Map, BTreeSet as Set},
    path::{Path, PathBuf},
};
const LIMIT: usize = 4096;
fn key(s: &str) -> Option<u64> {
    if s.is_empty() || s.len() > 255 || s.chars().any(|c| c.is_control()) {
        return None;
    }
    let v = if let Some(a) = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
        u64::from_str_radix(a, 16).ok()?
    } else {
        hash(s)
    };
    (v > 0 && v >> 40 == 0).then_some(v)
}
fn uid(s: &str) -> Option<u64> {
    if !s.starts_with("ui_stage_") && !s.starts_with("0x") {
        return None;
    }
    key(s)
}
fn valid_group(s: &str) -> Option<u64> {
    if !(s.starts_with("stage/") && s.len() > 6 && !s.contains("..") || s.starts_with("0x")) {
        return None;
    }
    key(s)
}
#[derive(Default)]
struct Scan {
    rows: Map<u64, Row>,
    routes: Map<(u64, u64), u64>,
    labels: Map<String, String>,
    art: Map<String, PathBuf>,
}
impl Scan {
    fn merge(&mut self, row: Row) {
        if self.rows.len() >= LIMIT {
            return;
        }
        if let Some(id) = uid(field(&row, "ui_stage_id")) {
            self.rows.entry(id).or_default().extend(row);
        }
    }
    fn database(&mut self, data: &str) {
        if !(data.contains("stage_database_entries")
            || data.contains("stage_resource_redirection_entries"))
        {
            return;
        }
        let Ok(v) = serde_json::from_str::<Value>(data) else {
            return;
        };
        if let Some(rows) = v["stage_database_entries"].as_array() {
            for r in rows.iter().take(LIMIT).filter_map(Value::as_object) {
                self.merge(r.clone().into_iter().collect());
            }
        }
        if let Some(routes) = v["stage_resource_redirection_entries"].as_object() {
            for (place, entries) in routes {
                let Some(p) = key(place) else { continue };
                let Some(list) = entries.as_array() else {
                    continue;
                };
                for e in list {
                    if self.routes.len() >= LIMIT * 3 {
                        return;
                    }
                    let Some(k) = e["ui_stage_id"].as_str().and_then(uid) else {
                        continue;
                    };
                    let Some(g) = e["resources"]["normal"]["stage_load_group_hash"]
                        .as_str()
                        .and_then(valid_group)
                    else {
                        continue;
                    };
                    self.routes
                        .entry((k, p))
                        .and_modify(|old| {
                            if *old != g {
                                *old = 0
                            }
                        })
                        .or_insert(g);
                }
            }
        }
    }
    fn pack(&mut self, root: &Path) {
        for f in paths(&root.join("database"), false) {
            if f.extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("json"))
            {
                if let Some(txt) = read(&f) {
                    self.database(&txt);
                }
            }
        }
        if let Some((rows, _)) =
            read(&root.join("ui/param/database/ui_stage_db.prcxml")).and_then(|d| xml(&d, "stage"))
        {
            for r in rows {
                self.merge(r);
            }
        }
        for suffix in ["", "+us_en"] {
            if let Some((_, labels)) =
                read(&root.join(format!("ui/message/msg_name{suffix}.xmsbt")))
                    .and_then(|d| xml(&d, "stage_label"))
            {
                for (k, v) in labels
                    .into_iter()
                    .take(LIMIT.saturating_sub(self.labels.len()))
                {
                    self.labels.insert(k.to_ascii_lowercase(), v);
                }
            }
        }
        for dir in ["replace", "replace_patch"] {
            for path in paths(&root.join(format!("ui/{dir}/stage/stage_2")), false) {
                if self.art.len() >= LIMIT {
                    break;
                }
                let Some(file) = path.file_name().and_then(|s| s.to_str()) else {
                    continue;
                };
                let lower = file.to_ascii_lowercase();
                if let Some(k) = lower
                    .strip_prefix("stage_2_")
                    .and_then(|v| v.strip_suffix(".bntx"))
                {
                    self.art.insert(k.to_owned(), path);
                }
            }
        }
    }
    // Resolve the donor after scanning every folder. Chained clones and split
    // DB/resource packs need not be installed in topological order.
    fn place(&self, mut id: u64) -> Option<u64> {
        for _ in 0..16 {
            let stock = STOCK.iter().find(|x| x.uid == id);
            let Some(r) = self.rows.get(&id) else {
                return stock.map(|s| s.place);
            };
            let place = field(r, "stage_place_id");
            if !place.is_empty() {
                return key(place);
            }
            let parent = field(r, "clone_from_ui_stage_id");
            if parent.is_empty() {
                return stock.map(|s| s.place);
            }
            id = uid(parent)?;
        }
        None
    }
    fn finish(self, routing: bool) -> Vec<Stage> {
        let mut out = Vec::new();
        let mut seen = Set::new();
        for (i, b) in STOCK.iter().enumerate() {
            let row = self.rows.get(&b.uid);
            let order = row
                .and_then(|r| number(r, "disp_order"))
                .unwrap_or(i as i32 + 1);
            let n = b.name.to_string();
            let title = self
                .labels
                .get(&format!("nam_stg1_{n}"))
                .cloned()
                .unwrap_or_else(|| b.title.into());
            let group = if routing {
                self.routes
                    .get(&(b.uid, b.place))
                    .copied()
                    .filter(|g| *g != 0)
                    .unwrap_or(b.group)
            } else {
                b.group
            };
            seen.insert((b.kind, group));
            out.push((
                order,
                i,
                Stage {
                    title,
                    uid: b.uid,
                    kind: b.kind,
                    group,
                    stock: Some(i),
                    art: self.art.get(&n).cloned(),
                },
            ));
        }
        if routing {
            for (&id, r) in &self.rows {
                if STOCK.iter().any(|s| s.uid == id) {
                    continue;
                }
                if r.get("can_select") == Some(&Value::Bool(false))
                    || number(r, "can_select") == Some(0)
                    || field(r, "can_select").eq_ignore_ascii_case("false")
                {
                    continue;
                }
                let order = number(r, "disp_order").unwrap_or(998);
                if !(1..999).contains(&order) {
                    continue;
                }
                let Some(p) = self.place(id) else { continue };
                let Some(base) = STOCK.iter().find(|s| s.place == p) else {
                    continue;
                };
                let Some(&group) = self.routes.get(&(id, p)) else {
                    continue;
                };
                if group == 0 || group == base.group || !seen.insert((base.kind, group)) {
                    continue;
                }
                let mut name = field(r, "name_id");
                if name.is_empty() {
                    name = field(r, "ui_stage_id").trim_start_matches("ui_stage_");
                }
                let n = name.to_ascii_lowercase();
                let title = self
                    .labels
                    .get(&format!("nam_stg1_{n}"))
                    .cloned()
                    .unwrap_or_else(|| clean(&name.replace('_', " ")));
                let title = if title.is_empty() {
                    format!("Stage {}", out.len() + 1)
                } else {
                    title
                };
                out.push((
                    order,
                    out.len(),
                    Stage {
                        title,
                        uid: id,
                        kind: base.kind,
                        group,
                        stock: None,
                        art: self.art.get(&n).cloned(),
                    },
                ));
            }
        }
        out.sort_by_key(|v| (v.0, v.1));
        out.into_iter().map(|v| v.2).collect()
    }
}
pub fn discover(root: &Path, enabled: impl Fn(&Path) -> bool, routing: bool) -> Vec<Stage> {
    let mut scan = Scan::default();
    for folder in paths(root, true) {
        if enabled(&folder) {
            scan.pack(&folder)
        }
    }
    scan.finish(routing)
}
