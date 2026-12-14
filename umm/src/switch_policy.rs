//! Portable fighter selection and native transition policy. IDs are FighterKind,
//! not CSS positions. Only single-body fighters with registered colors.
pub const ROSTER: &[(i32, &str)] = &[
    (84, "Banjo & Kazooie"),
    (64, "Bayonetta"),
    (15, "Bowser"),
    (58, "Bowser Jr."),
    (86, "Byleth"),
    (11, "Captain Falcon"),
    (27, "Chrom"),
    (62, "Cloud"),
    (63, "Corrin"),
    (13, "Daisy"),
    (31, "Dark Pit"),
    (4, "Dark Samus"),
    (39, "Diddy Kong"),
    (1, "Donkey Kong"),
    (18, "Dr. Mario"),
    (59, "Duck Hunt"),
    (20, "Falco"),
    (7, "Fox"),
    (24, "Ganondorf"),
    (53, "Greninja"),
    (83, "Hero"),
    (35, "Ike"),
    (71, "Incineroar"),
    (65, "Inkling"),
    (70, "Isabelle"),
    (12, "Jigglypuff"),
    (82, "Joker"),
    (92, "Kazuya"),
    (61, "Ken"),
    (42, "King Dedede"),
    (69, "King K. Rool"),
    (6, "Kirby"),
    (2, "Link"),
    (52, "Little Mac"),
    (44, "Lucario"),
    (40, "Lucas"),
    (22, "Lucina"),
    (9, "Luigi"),
    (0, "Mario"),
    (21, "Marth"),
    (49, "Mega Man"),
    (29, "Meta Knight"),
    (25, "Mewtwo"),
    (87, "Min Min"),
    (28, "Mr. Game & Watch"),
    (10, "Ness"),
    (43, "Olimar"),
    (55, "Pac-Man"),
    (54, "Palutena"),
    (14, "Peach"),
    (19, "Pichu"),
    (8, "Pikachu"),
    (81, "Piranha Plant"),
    (30, "Pit"),
    (45, "R.O.B."),
    (68, "Richter"),
    (66, "Ridley"),
    (56, "Robin"),
    (51, "Rosalina & Luma"),
    (26, "Roy"),
    (60, "Ryu"),
    (3, "Samus"),
    (89, "Sephiroth"),
    (16, "Sheik"),
    (57, "Shulk"),
    (67, "Simon"),
    (34, "Snake"),
    (41, "Sonic"),
    (93, "Sora"),
    (88, "Steve"),
    (85, "Terry"),
    (46, "Toon Link"),
    (48, "Villager"),
    (33, "Wario"),
    (50, "Wii Fit Trainer"),
    (47, "Wolf"),
    (5, "Yoshi"),
    (23, "Young Link"),
    (17, "Zelda"),
    (32, "Zero Suit Samus"),
];
pub fn name(kind: i32) -> Option<&'static str> {
    ROSTER.iter().find(|p| p.0 == kind).map(|p| p.1)
}
pub const ROWS: usize = 8;
pub const COLUMNS: usize = 5;
pub const PAGE: usize = ROWS * COLUMNS;
pub const PAGES: usize = ROSTER.len() / PAGE;
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Choice {
    pub index: usize,
    pub color: u8,
    pub keep_damage: bool,
    pub keep_mods: bool,
}
impl Default for Choice {
    fn default() -> Self {
        Self {
            index: 0,
            color: 0,
            keep_damage: true,
            keep_mods: true,
        }
    }
}
impl Choice {
    #[cfg(test)]
    pub fn navigate(&mut self, dx: i32, dy: i32, page: i32) {
        let page_index = (self.index as i32 / PAGE as i32 + page).rem_euclid(PAGES as i32);
        // Column-major, matching the alphabetized switcher. Shoulder paging
        // keeps the same cell, even if a directional input repeats that frame.
        let (dx, dy) = if page == 0 { (dx, dy) } else { (0, 0) };
        let col = ((self.index % PAGE / ROWS) as i32 + dx).rem_euclid(COLUMNS as i32);
        let row = ((self.index % ROWS) as i32 + dy).rem_euclid(ROWS as i32);
        self.index = page_index as usize * PAGE + col as usize * ROWS + row as usize;
    }
    pub fn toggle(&mut self, row: usize) {
        match row {
            1 => self.keep_damage = !self.keep_damage,
            2 => self.keep_mods = !self.keep_mods,
            _ => {}
        }
    }
}
#[derive(Debug, PartialEq)]
pub enum Progress {
    Loading,

    Ready,
    Unexpected,
}
pub fn progress(state: u8, step: u8, pending: u8) -> Progress {
    match (state, step, pending) {
        (3, 0..=13, 1) => Progress::Loading,

        (6, 14, 0) => Progress::Ready,
        _ => Progress::Unexpected,
    }
}
pub fn panel_key(tag: u64, color: u32) -> Option<u64> {
    let hash = tag & 0xffffffffff;
    (tag >> 56 == 0xc1 && hash != 0 && color < 255).then_some(hash | (color as u64) << 40)
}
#[test]
fn panel_keeps_costumes_distinct() {
    let tag = 0xc1ffff1122334455;
    assert_ne!(panel_key(tag, 0), panel_key(tag, 1));
    assert_ne!(panel_key(tag, 0), panel_key(tag + 1, 0));
    assert_ne!(panel_key(tag, 8), panel_key(tag, 30));
    assert_ne!(panel_key(tag, 103), None);
    assert_eq!(panel_key(tag, 255), None);
    assert_eq!(panel_key(0xc1ffff0000000000, 0), None);
}
pub const PARAM_SIZE: usize = 0x70;
#[repr(C, align(16))]
pub struct Descriptor(pub [u8; PARAM_SIZE]);
impl Descriptor {
    #[cfg(test)]
    pub fn target(&mut self, kind: i32, color: u8) -> bool {
        color <= 99 && self.registered(kind, color)
    }
    pub fn registered(&mut self, kind: i32, color: u8) -> bool {
        if name(kind).is_none() || color == 255 {
            return false;
        }
        self.0[0x14..0x18].copy_from_slice(&1i32.to_le_bytes());
        self.0[0x18..0x1c].copy_from_slice(&kind.to_le_bytes());
        self.0[0x1c..0x24].fill(0xff);
        self.0[0x28..0x2c].copy_from_slice(&1i32.to_le_bytes());
        self.0[0x41] = color;
        self.0[0x43] = 0;
        true
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_single_fighters_once() {
        let mut ids: Vec<_> = ROSTER.iter().map(|item| item.0).collect();
        ids.sort_unstable();
        assert_eq!(
            ids,
            (0..36)
                .chain(39..72)
                .chain(81..90)
                .chain(92..94)
                .collect::<Vec<_>>()
        );
        assert_eq!(PAGES * PAGE, ROSTER.len());
    }
    #[test]
    fn navigation_is_total_and_reversible() {
        let mut seen = [false; ROSTER.len()];
        let mut c = Choice::default();
        for _ in 0..PAGES {
            for _ in 0..COLUMNS {
                for _ in 0..ROWS {
                    seen[c.index] = true;
                    c.navigate(0, 1, 0);
                }
                c.navigate(1, 0, 0);
            }
            c.navigate(0, 0, 1);
        }
        assert!(seen.into_iter().all(|s| s));
        assert_eq!(c, Choice::default());
        assert_eq!((PAGES, PAGE), (2, 40));
        for i in 0..ROSTER.len() {
            let mut a = Choice {
                index: i,
                ..Default::default()
            };
            a.navigate(1, 1, 1);
            assert_eq!(a.index, (i + PAGE) % ROSTER.len());
            a.navigate(0, 0, -1);
            for (dx, dy) in [(1, 0), (0, 1), (-1, 0), (0, -1)] {
                a.navigate(dx, dy, 0);
                assert_eq!(a.index / PAGE, i / PAGE);
                a.navigate(-dx, -dy, 0);
                assert_eq!(a.index, i);
            }
        }
        c.navigate(0, 0, -1);
        c.navigate(-1, -1, 0);
        assert_eq!(c.index, ROSTER.len() - 1);
        c.toggle(1);
        assert!(c.keep_mods && !c.keep_damage);
    }
    #[test]
    fn descriptors_keep_team_controller_and_entry() {
        for &(kind, _) in ROSTER {
            for color in 0..=99 {
                let mut d = Descriptor([0xa5; PARAM_SIZE]);
                assert!(d.target(kind, color));
                assert_eq!(&d.0[0x18..0x1c], &kind.to_le_bytes());
                assert_eq!(d.0[0x41], color);
                for j in 0..PARAM_SIZE {
                    if !matches!(j,0x14..=0x23|0x28..=0x2b|0x41|0x43) {
                        assert_eq!(d.0[j], 0xa5);
                    }
                }
            }
        }
        let mut d = Descriptor([3; PARAM_SIZE]);
        assert!(!d.target(36, 0));
        assert!(!d.target(0, 100));
        assert_eq!(d.0, [3; PARAM_SIZE]);
        for n in 100..=254 {
            assert!(d.registered(0, n));
            assert_eq!(d.0[0x41], n);
        }
        assert!(!d.registered(0, 255));
    }
    #[test]
    fn loading_cannot_activate_early() {
        for step in 0..14 {
            assert_eq!(progress(3, step, 1), Progress::Loading);
        }
        assert_eq!(progress(1, 14, 1), Progress::Unexpected);
        assert_eq!(progress(1, 14, 0), Progress::Unexpected);
        assert_eq!(progress(6, 14, 0), Progress::Ready);
        assert_eq!(progress(6, 0, 0), Progress::Unexpected);
    }
}
