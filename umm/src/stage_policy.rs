use std::{path::PathBuf, sync::OnceLock};
pub struct Stock {
    pub title: &'static str,
    pub uid: u64,
    pub kind: u32,
    pub group: u64,
    pub place: u64,
    pub name: &'static str,
}
include!("stage_data.rs");
#[derive(Debug, Clone)]
pub struct Stage {
    pub title: String,
    pub uid: u64,
    pub kind: u32,
    pub group: u64,
    pub stock: Option<usize>,
    pub art: Option<PathBuf>,
}
pub fn stock() -> Vec<Stage> {
    STOCK
        .iter()
        .enumerate()
        .map(|(i, v)| Stage {
            title: v.title.to_owned(),
            uid: v.uid,
            kind: v.kind,
            group: v.group,
            stock: Some(i),
            art: None,
        })
        .collect()
}
pub static CATALOG: OnceLock<Vec<Stage>> = OnceLock::new();
pub fn stages() -> &'static [Stage] {
    #[cfg(test)]
    {
        CATALOG.get_or_init(stock)
    }
    #[cfg(not(test))]
    {
        CATALOG.get().map_or(&[], Vec::as_slice)
    }
}
pub const COLS: usize = 13;
pub const PAGE: usize = COLS * 3;
pub fn cursor(i: usize, dx: i32, dy: i32, page: i32, len: usize) -> usize {
    if len == 0 || i >= len {
        return 0;
    }
    let start = i / PAGE * PAGE;
    let count = (len - start).min(PAGE);
    let (row, col) = ((i - start) / COLS, i % COLS);
    if page != 0 {
        let next = ((i / PAGE) as i32 + page).rem_euclid(len.div_ceil(PAGE) as i32) as usize * PAGE;
        let last = (len - next).min(PAGE) - 1;
        return next + (row.min(last / COLS) * COLS + col).min(last);
    }
    if dy != 0 {
        let rows = (count - 1 - col) / COLS + 1;
        return start + (row as i32 + dy).rem_euclid(rows as i32) as usize * COLS + col;
    }
    let n = (count - row * COLS).min(COLS);
    start + row * COLS + (col as i32 + dx).rem_euclid(n as i32) as usize
}
pub fn identify(kind: u32, group: u64) -> Option<usize> {
    stages()
        .iter()
        .position(|s| s.kind == kind && s.group == group)
}
pub fn idle(slot: usize, active: u32, phase: u32, task: i32, next: i32, queued: u8) -> bool {
    slot < 2 && slot == active as usize && phase == 0 && task == 0 && next == 0 && queued == 0
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_page_sizes() {
        for len in 1..=260 {
            for i in 0..len {
                for (x, y, p) in [
                    (1, 0, 0),
                    (0, 1, 0),
                    (0, 0, 1),
                    (-1, 0, 0),
                    (0, -1, 0),
                    (0, 0, -1),
                ] {
                    let j = cursor(i, x, y, p, len);
                    assert!(j < len);
                    if p == 0 {
                        assert_eq!(cursor(j, -x, -y, 0, len), i);
                    }
                }
            }
        }
    }
    #[test]
    fn stock_identity() {
        assert_eq!(STOCK.len(), 115);
        for (i, s) in STOCK.iter().enumerate() {
            assert_eq!(identify(s.kind, s.group), Some(i));
        }
    }
    #[test]
    fn transition_guard() {
        for i in 0..=1 {
            assert!(idle(i, i as u32, 0, 0, 0, 0));
            assert!(!idle(i, i as u32, 0, 0, 0, 1));
            assert!(!idle(i, 1 - i as u32, 0, 0, 0, 0));
            assert!(!idle(i, i as u32, 0, 0, 1, 0));
            for phase in 1..=12 {
                assert!(!idle(i, i as u32, phase, 0, 0, 0));
            }
        }
        assert!(!idle(2, 2, 0, 0, 0, 0));
    }
}
