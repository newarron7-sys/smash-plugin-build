//! Slot numbers are native color IDs, not positions in the picker.
use std::{path::PathBuf, sync::OnceLock};
pub struct Fighter {
    pub slug: &'static str,
    pub kind: i32,
    pub row: u16,
    pub patch: u8,
}
include!("costume_keys.rs");
pub const MAX: u8 = 99;
#[derive(Clone, Debug)]
pub struct Slot {
    pub id: u8,
    pub image: Option<PathBuf>,
}
pub type Catalog = Vec<Vec<Slot>>;
pub static CATALOG: OnceLock<Catalog> = OnceLock::new();
pub fn stock() -> Catalog {
    FIGHTERS
        .iter()
        .map(|_| (0..8).map(|id| Slot { id, image: None }).collect())
        .collect()
}
pub fn slots(index: usize) -> &'static [Slot] {
    if let Some(f) = crate::movesets::get(index) {
        return &f.slots;
    }
    static DEFAULT: OnceLock<Catalog> = OnceLock::new();
    CATALOG
        .get()
        .unwrap_or_else(|| DEFAULT.get_or_init(stock))
        .get(index)
        .map_or(&[], Vec::as_slice)
}
pub fn available(index: usize, id: u8) -> bool {
    slots(index).iter().any(|s| s.id == id)
}
pub fn cycle(list: &[Slot], id: u8, delta: i32) -> u8 {
    if list.is_empty() {
        return 0;
    }
    let i = list.iter().position(|s| s.id == id).unwrap_or(0);
    list[(i as i32 + delta).rem_euclid(list.len() as i32) as usize].id
}
pub fn original(index: usize, id: u8) -> Option<String> {
    let f = FIGHTERS.get(index)?;
    if id >= 8 {
        return None;
    }
    let dir = if f.patch & (1 << id) != 0 {
        "replace_patch"
    } else {
        "replace"
    };
    Some(format!(
        "ui/{dir}/chara/chara_4/chara_4_{}_{id:02}.bntx",
        f.slug
    ))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sparse_wrap() {
        let v: Vec<_> = [0, 1, 7, 8, 23, 30, 99]
            .into_iter()
            .map(|id| Slot { id, image: None })
            .collect();
        assert_eq!(cycle(&v, 23, 1), 30);
        assert_eq!(cycle(&v, 30, -1), 23);
        assert_eq!(cycle(&v, 99, 1), 0);
        assert_eq!(cycle(&v, 0, -1), 99);
        for i in 0..80 {
            for c in 0..8 {
                assert!(original(i, c).is_some())
            }
            assert!(original(i, 8).is_none());
        }
    }
}
