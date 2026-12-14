//! Public roster. Asset discovery runs on a worker. The paused game thread
//! joins candidates to the loaded character database and CSK registrations.
use crate::{
    costumes::{Slot, FIGHTERS},
    switch_policy::{PAGE, ROSTER, ROWS},
};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::PathBuf,
    sync::OnceLock,
};
pub const BASE: usize = ROSTER.len();
pub const MASK: u64 = 0xffffffffff;
pub const TAG: u64 = 0xc1ffff0000000000;
#[derive(Default)]
pub struct Assets {
    pub label: String,
    pub icons: BTreeMap<u8, PathBuf>,
    pub art: BTreeMap<u8, PathBuf>,
    pub declared: Option<Mapping>,
    pub marked_base: Option<usize>,
    pub marked: BTreeSet<u8>,
    pub conflict: bool,
}
#[derive(Default)]
pub struct Inventory {
    pub assets: BTreeMap<String, Assets>,
    pub bodies: BTreeSet<(usize, u8)>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mapping {
    pub base: usize,
    pub start: u8,
    pub count: u8,
}
pub struct Fighter {
    pub title: String,
    pub key: u64,
    pub route: Mapping,
    pub slots: Vec<Slot>,
    pub icon: Option<PathBuf>,
    pub reason: Option<&'static str>,
}
pub static INVENTORY: OnceLock<Inventory> = OnceLock::new();
pub static LIST: OnceLock<Vec<Fighter>> = OnceLock::new();
pub fn list() -> &'static [Fighter] {
    LIST.get().map_or(&[], Vec::as_slice)
}
pub fn get(index: usize) -> Option<&'static Fighter> {
    list().get(index.checked_sub(BASE)?)
}
pub fn target(i: usize) -> Option<(i32, &'static str)> {
    if let Some(v) = ROSTER.get(i) {
        return Some(*v);
    }
    let f = get(i)?;
    Some((ROSTER.get(f.route.base)?.0, &f.title))
}
pub fn owner(kind: i32, color: u8) -> Option<usize> {
    list()
        .iter()
        .position(|f| {
            f.reason.is_none()
                && ROSTER[f.route.base].0 == kind
                && f.slots.iter().any(|s| s.id == color)
        })
        .map(|v| v + BASE)
}
pub fn title(kind: i32, color: u8) -> &'static str {
    owner(kind, color)
        .and_then(get)
        .map(|f| f.title.as_str())
        .or_else(|| crate::switch_policy::name(kind))
        .unwrap_or("Current")
}
pub fn display(i: usize, c: u8) -> u8 {
    get(i).map_or(c, |f| c.saturating_sub(f.route.start))
}
pub fn initial(i: usize) -> u8 {
    get(i).and_then(|f| f.slots.first()).map_or(0, |s| s.id)
}
impl Assets {
    pub fn marker_route(&self) -> Option<Mapping> {
        let base = self.marked_base?;
        let start = *self.marked.first()?;
        let last = *self.marked.last()?;
        if start < 8 || last == 255 || base >= BASE {
            return None;
        }
        if let Some(row) = self.declared {
            if row.base != base
                || start < row.start
                || last as u16 >= row.start as u16 + row.count as u16
            {
                return None;
            }
            return Some(row);
        }
        Some(Mapping {
            base,
            start,
            count: last - start + 1,
        })
    }
}
// Resolve by the UI resource key. A source pack can supply the models and
// a separate active pack can supply names, icons or registration data.
pub fn marked(inv: &Inventory, key: u64, hash: impl Fn(&str) -> u64) -> Option<Mapping> {
    let mut rows = inv.assets.iter().filter(|(slug, a)| {
        a.marked_base.is_some() && (TAG | hash(&format!("ui_chara_{slug}"))) == key
    });
    let (_, asset) = rows.next()?;
    if rows.next().is_some() || asset.conflict {
        return None;
    }
    asset.marker_route()
}
pub fn declared(inv: &Inventory, key: u64, hash: impl Fn(&str) -> u64) -> Option<Mapping> {
    let mut rows = inv.assets.iter().filter(|(slug, asset)| {
        asset.declared.is_some()
            && !asset.conflict
            && TAG | hash(&format!("ui_chara_{slug}")) == key
    });
    let (_, first) = rows.next()?;
    if rows.next().is_some() {
        return None;
    }
    first.declared
}
pub fn assemble(
    inv: &Inventory,
    hash: impl Fn(&str) -> u64,
    lookup: impl Fn(u64) -> Option<Mapping>,
) -> Vec<Fighter> {
    let mut fighters = vec![];
    for (slug, assets) in &inv.assets {
        let key = TAG | hash(&format!("ui_chara_{slug}"));
        let verified = lookup(key);
        let Some(route) = verified.or_else(|| assets.marker_route()) else {
            continue;
        };
        let Mapping { base, start, count } = route;
        if base >= BASE || start < 8 || count == 0 || u16::from(start) + u16::from(count) > 255 {
            continue;
        }
        let mut slots = vec![];
        let mut icon = None;
        for local in 0..count {
            let id = start + local;
            if assets.marked_base.is_some()
                && assets.declared.is_none()
                && !assets.marked.contains(&id)
            {
                continue;
            }
            if !inv.bodies.contains(&(base, id)) {
                continue;
            }
            // Each selectable slot needs both HUD resources on its own identity.
            if let (Some(art), Some(stock)) = (assets.art.get(&local), assets.icons.get(&local)) {
                if icon.is_none() {
                    icon = Some(stock.clone());
                }
                slots.push(Slot {
                    id,
                    image: Some(art.clone()),
                });
            }
        }
        let reason = if assets.conflict
            || assets.declared.is_some_and(|m| m != route)
            || (assets.marked_base.is_some() && assets.marker_route() != Some(route))
        {
            Some("Conflicting moveset registrations.")
        } else if verified.is_none() {
            Some("Model found, but this fighter is absent from the loaded roster.")
        } else if slots.is_empty() {
            Some("Missing body, stock icon or fighter portrait.")
        } else {
            None
        };
        let title = if assets.label.is_empty() {
            slug.split('_')
                .map(|w| {
                    let mut cs = w.chars();
                    cs.next()
                        .map(|c| format!("{}{}", c.to_ascii_uppercase(), cs.as_str()))
                        .unwrap_or_default()
                })
                .collect::<Vec<_>>()
                .join(" ")
        } else {
            assets.label.clone()
        };
        fighters.push(Fighter {
            title,
            key,
            route,
            slots,
            icon,
            reason,
        });
    }
    let mut ids = BTreeMap::new();
    let mut keys = BTreeSet::new();
    for i in 0..fighters.len() {
        if fighters[i].reason.is_some() {
            continue;
        }
        let f = &fighters[i];
        if !keys.insert(f.key) {
            return vec![];
        }
        let mut conflicts = vec![];
        for s in &f.slots {
            if let Some(other) = ids.insert((f.route.base, s.id), i) {
                conflicts.push(other)
            }
        }
        for j in conflicts {
            for x in [i, j] {
                fighters[x].reason = Some("Two movesets claim this costume.");
            }
        }
    }
    fighters.sort_by_key(|f| f.title.to_lowercase());
    fighters
}
#[derive(Default, Clone, Copy, PartialEq, Debug)]
pub enum Filter {
    #[default]
    All,
    Original,
    Custom,
}
impl Filter {
    pub fn next(self) -> Self {
        match self {
            Self::All => Self::Original,
            Self::Original => Self::Custom,
            Self::Custom => Self::All,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::Original => "Original",
            Self::Custom => "Custom",
        }
    }
    pub fn range(self) -> std::ops::Range<usize> {
        match self {
            Self::All => 0..BASE + list().len(),
            Self::Original => 0..BASE,
            Self::Custom => BASE..BASE + list().len(),
        }
    }
}
pub fn navigate(range: std::ops::Range<usize>, index: usize, dx: i32, dy: i32, page: i32) -> usize {
    if range.is_empty() {
        return 0;
    }
    let index = if range.contains(&index) {
        index
    } else {
        range.start
    };
    let at = index - range.start;
    let offset = at % PAGE;
    let p = (at / PAGE) as i32;
    if page != 0 {
        let new = (p + page).rem_euclid(range.len().div_ceil(PAGE) as i32) as usize;
        return (range.start + new * PAGE + offset).min(range.end - 1);
    }
    let start = index - offset;
    let len = (range.end - start).min(PAGE);
    let col = offset / ROWS;
    let column = (col as i32 + dx).rem_euclid(len.div_ceil(ROWS) as i32) as usize;
    let height = ROWS.min(len - column * ROWS);
    let row = if dx != 0 {
        (offset % ROWS).min(height - 1)
    } else {
        (offset as i32 % ROWS as i32 + dy).rem_euclid(height as i32) as usize
    };
    start + column * ROWS + row
}
#[cfg(not(test))]
pub fn publish() {
    if LIST.get().is_some() {
        return;
    }
    let Some(inv) = INVENTORY.get() else { return };
    let found = assemble(inv, crate::discovery::hash, |key| unsafe {
        crate::switch::registration(key)
    });
    let mut trace = format!(
        "Roster scan: {} candidates, {} with slot markers, {} recognized",
        inv.assets.len(),
        inv.assets
            .values()
            .filter(|a| a.marked_base.is_some())
            .count(),
        found.len()
    );
    for f in &found {
        use std::fmt::Write;
        let _ = write!(
            &mut trace,
            "\n{} -> {} c{:02} / {} slots / {}",
            f.title,
            FIGHTERS[f.route.base].slug,
            f.route.start,
            f.slots.len(),
            f.reason.unwrap_or("available")
        );
        skyline::println!(
            "[UMM] {} -> {} c{:02} / {} costumes {:?}",
            f.title,
            FIGHTERS[f.route.base].slug,
            f.route.start,
            f.slots.len(),
            f.reason
        );
    }
    skyline::println!(
        "[UMM] {} custom fighters available",
        found.iter().filter(|f| f.reason.is_none()).count()
    );
    crate::ability_trace::log(trace);
    if !found.is_empty() {
        let _ = LIST.set(found);
    }
}
#[cfg(test)]
pub fn publish() {}
