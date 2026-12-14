//! Layout coordinates use the game's 1920 x 1080 canvas, measured from top left.
//! Pictures use their center, text uses its native left, center or right anchor.
use std::{fs, path::Path};
#[cfg(test)]
pub const THEME_PATH: &str = "checks-switch/test-theme.txt";
#[cfg(not(test))]
pub const THEME_PATH: &str = "sd:/ultimate/ultimate_mod_menu_theme.txt";
#[derive(Default, Clone, Copy, PartialEq, Debug)]
pub enum Theme {
    #[default]
    Dark,
    Light,
    Black,
    Red,
    Blue,
    Green,
    Yellow,
    Purple,
}
impl Theme {
    pub const ALL: [Self; 8] = [
        Self::Dark,
        Self::Light,
        Self::Black,
        Self::Red,
        Self::Blue,
        Self::Green,
        Self::Yellow,
        Self::Purple,
    ];
    fn name(self) -> &'static str {
        [
            "dark",
            "light",
            "true-dark",
            "red",
            "blue",
            "green",
            "yellow",
            "purple",
        ][self as usize]
    }
    pub fn label(self) -> &'static str {
        [
            "Dark",
            "Light",
            "True Dark",
            "Red",
            "Blue",
            "Green",
            "Yellow",
            "Purple",
        ][self as usize]
    }
    pub fn read(path: &Path) -> Self {
        let name = fs::read_to_string(path).unwrap_or_default();
        Self::ALL
            .into_iter()
            .find(|t| t.name() == name.trim())
            .unwrap_or_default()
    }
    pub fn save(self, path: &Path) -> bool {
        fs::write(path, format!("{}\n", self.name())).is_ok()
    }
    pub fn color(self, role: &str) -> u32 {
        // Surface, chrome, row, panel, highlight, subtle highlight, divider.
        let [base, bar, row, card, accent, tint, rule] = match self {
            Self::Dark => [
                0x0c1017, 0x111823, 0x171f2b, 0x1e2938, 0x77e6d1, 0x17443f, 0x303e51,
            ],
            Self::Light => [
                0xeff3f8, 0xffffff, 0xffffff, 0xffffff, 0x08695e, 0xd9f6ee, 0xcdd9e4,
            ],
            Self::Black => [0, 0, 0x101010, 0x171717, 0xf1f1f1, 0x323232, 0x353535],
            Self::Red => [
                0x190f14, 0x21151b, 0x291a20, 0x35232a, 0xfa9894, 0x53262f, 0x52343c,
            ],
            Self::Blue => [
                0x0b1321, 0x101c30, 0x17263b, 0x1b2f4b, 0x96c4ff, 0x213e63, 0x304966,
            ],
            Self::Green => [
                0x0b1613, 0x10211a, 0x172c24, 0x1d372b, 0x99dcb1, 0x214938, 0x345245,
            ],
            Self::Yellow => [
                0x191710, 0x211e14, 0x2a271c, 0x353122, 0xf3d47e, 0x524327, 0x514936,
            ],
            Self::Purple => [
                0x14111d, 0x1b1728, 0x231e33, 0x2d2543, 0xc8adfc, 0x42305e, 0x493858,
            ],
        };
        let light = self == Self::Light;
        let ink = if light { 0x17283d } else { 0xf4f6fa };
        let inverse = if light { 0xffffff } else { 0x0b1018 };
        match role {
            "base" => base,
            "bar" => bar,
            "row" => row,
            "card" => card,
            "rule" | "track" => rule,
            "focus" | "mark" | "sect" | "on" | "active" | "main" => accent,
            "badge" => tint,
            "chip" => ink,
            "pick" | "picked" | "button" | "primary" => inverse,
            "adjust" | "changed" => 0x271c0e,
            "edit" => 0xffdb99,
            "note" => {
                if light {
                    0x374960
                } else {
                    0xd1d8e1
                }
            }
            "hint" | "dim" | "tab" => {
                if light {
                    0x526177
                } else {
                    0xaab5c5
                }
            }
            _ => ink,
        }
    }
}
#[derive(Clone, PartialEq, Debug)]
pub struct Node {
    pub key: String,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub text: Option<String>,
}
pub struct Scene {
    pub nodes: Vec<Node>,
    theme: Theme,
}
impl Scene {
    pub fn new(theme: Theme, page: u8, saved: bool, editing: bool) -> Self {
        let mut s = Self {
            nodes: Vec::with_capacity(168),
            theme,
        };
        s.block("base", 0, 540, 1920, 1080);
        s.block("bar", 0, 52, 1920, 104);
        s.block("bar", 0, 1017, 1920, 126);
        s.block("rule", 0, 104, 1920, 2);
        s.block("rule", 0, 954, 1920, 2);
        s.txt("title", 108, 52, 384, 32, "Ultimate Mod Menu");
        s.block("rule", 470, 52, 2, 34);
        s.txt("sect", 506, 53, 720, 30, super::NAMES[page as usize]);
        if page < 3 && !editing {
            for (x, w, button, caption, width) in [
                (934, 54, "Y", "Switch Fighter", 218),
                (1260, 66, "ZL", "Match Music", 191),
                (1572, 66, "ZR", "Stages", 150),
            ] {
                s.key(x, 52, w, button, false);
                s.txt("prompt", x + w + 17, 53, width, 27, caption);
            }
            if !saved {
                s.txt("dim", 1800, 91, 320, 17, "Theme not saved");
            }
        }
        s
    }
    pub fn themes(&mut self, index: usize, committed: Theme) {
        self.txt("sect", 108, 166, 650, 24, "COLOR THEME");
        for (i, theme) in Theme::ALL.iter().enumerate() {
            let y = 241 + i as i32 * 87;
            let active = i == index;
            self.block(if active { "focus" } else { "row" }, 108, y, 680, 76);
            self.txt(
                if active { "pick" } else { "label" },
                196,
                y,
                340,
                31,
                theme.label(),
            );
            if *theme == committed {
                self.txt(
                    if active { "picked" } else { "on" },
                    753,
                    y,
                    174,
                    24,
                    "Applied",
                );
            }
            self.block("track", 143, y, 26, 26);
        }
        self.block("card", 852, 545, 960, 684);
        self.txt("sect", 913, 282, 785, 24, "LIVE PREVIEW");
        self.txt("title", 913, 385, 810, 55, self.theme.label());
        self.txt(
            "note",
            913,
            455,
            825,
            28,
            "Use the D-pad to preview. Press A to save.",
        );
        self.block("rule", 913, 540, 836, 2);
        self.txt("label", 924, 624, 510, 30, "Movement speed");
        self.txt("val", 1735, 624, 290, 30, "1.0x");
        self.txt("label", 924, 724, 520, 30, "Infinite jumps");
        self.block("badge", 1642, 724, 98, 46);
        self.txt("on", 1713, 724, 91, 26, "ON");
        self.footer(&[("A", "Apply"), ("B", "Cancel")]);
    }
    fn push(&mut self, role: &str, x: i32, y: i32, w: i32, h: i32, text: Option<String>) {
        let kind = if text.is_none() { "pic" } else { "txt" };
        let theme = if self.theme != Theme::Light { "d" } else { "l" };
        let prefix = format!("set_{kind}_{theme}_{role}_");
        let i = self
            .nodes
            .iter()
            .filter(|p| p.key.starts_with(&prefix))
            .count();
        self.nodes.push(Node {
            key: format!("{prefix}{i:02}"),
            x,
            y,
            w,
            h,
            text,
        });
    }
    pub fn block(&mut self, role: &str, left: i32, y: i32, w: i32, h: i32) {
        self.push(role, left + w / 2, y, w, h, None);
    }
    pub fn txt(&mut self, role: &str, x: i32, y: i32, w: i32, size: i32, text: &str) {
        if !text.is_empty() {
            self.push(role, x, y, w, size, Some(text.into()));
        }
    }
    fn key(&mut self, x: i32, y: i32, w: i32, text: &str, primary: bool) {
        let role = if primary { "main" } else { "chip" };
        // Four mirrored 26px quadrants, then the straight center. Each
        // quadrant includes a 1px transparent gutter outside the key.
        // Order matches the UVs in make_ui.py. Never stretch the curves.
        debug_assert!(w > 50 && w % 2 == 0);
        for dy in [-13, 13] {
            self.block(role, x - 1, y + dy, 26, 26);
            self.block(role, x + w - 25, y + dy, 26, 26);
        }
        self.block(role, x + 25, y, w - 50, 50);
        self.txt(
            if primary { "primary" } else { "button" },
            x + w / 2,
            y,
            w - 4,
            if text.len() > 3 { 24 } else { 30 },
            text,
        );
    }
    pub fn footer(&mut self, keys: &[(&str, &str)]) {
        let widths: Vec<_> = keys
            .iter()
            .map(|(key, label)| {
                let w = match key.len() {
                    1 => 54,
                    2 => 66,
                    3 => 82,
                    8 => 128,
                    _ => 110,
                };
                (w, w + 18 + label.len() as i32 * 18)
            })
            .collect();
        let total: i32 = widths.iter().map(|v| v.1).sum();
        let gap = ((1704 - total) / (keys.len() as i32 - 1).max(1)).min(137);
        let mut x = (1920 - total - gap * (keys.len() as i32 - 1)) / 2;
        for (&(key, label), (w, group)) in keys.iter().zip(widths) {
            self.key(x, 1013, w, key, key == "A");
            self.txt("prompt", x + w + 18, 1013, group - w + 43, 31, label);
            x += group + gap;
        }
    }
    pub fn actions(&mut self, page: u8, editing: bool, action: &str) {
        if editing {
            self.footer(&[("< >", "Adjust"), ("A", "Done"), ("B", "Back")]);
            return;
        }
        let mut keys = vec![("A", action)];
        if page != 1 {
            keys.push(("X", "Extras"));
        }
        if page != 2 {
            keys.push(("LS Click", "Power-ups"));
        }
        keys.push(("RS Click", "Themes"));
        keys.push(("B", if page == 0 { "Close" } else { "Player" }));
        self.footer(&keys);
    }
    pub fn section(&mut self, col: i32, y: i32, text: &str) {
        self.txt("sect", 110 + col * 864, y, 840, 25, text);
    }
    // All themes share the same native, unmodified c00 stock artwork.
    pub fn stock(&mut self, index: usize, cx: i32, cy: i32, size: i32) {
        self.nodes.push(Node {
            key: format!("set_pic_u_stock_{index:02}"),
            x: cx,
            y: cy,
            w: size,
            h: size,
            text: None,
        });
    }
    pub fn fighter_icon(&mut self, i: usize, x: i32, y: i32, size: i32, ready: bool) {
        if i < crate::movesets::BASE {
            self.stock(i, x, y, size);
        } else if ready {
            self.nodes.push(Node {
                key: format!("set_pic_u_echo_{:02}", i % crate::switch_policy::PAGE),
                x,
                y,
                w: size,
                h: size,
                text: None,
            });
        }
    }
    pub fn fighter(&mut self, index: usize, selected: bool, current: bool, icon: bool) {
        use crate::switch_policy::{PAGE, ROWS};
        let left = 108 + (index % PAGE / ROWS) as i32 * 344;
        let y = 262 + (index % ROWS) as i32 * 71;
        let (_, title) = crate::movesets::target(index).unwrap();
        self.block(if selected { "focus" } else { "row" }, left, y, 328, 62);
        if current && !selected {
            self.block("mark", left, y, 5, 62);
        }
        self.fighter_icon(index, left + 36, y, 54, icon);
        let short = title.chars().take(20).collect::<String>();
        let title = short.as_str();
        let sz = match title.len() {
            0..=12 => 27,
            13..=14 => 25,
            15..=17 => 22,
            _ => 19,
        };
        self.txt(
            if selected { "pick" } else { "label" },
            left + 73,
            y,
            247,
            sz,
            title,
        );
    }
    // The target is also a selectable setting on the Player tab.
    pub fn target(&mut self, player: &str, kind: Option<i32>, selected: bool, editing: bool) {
        let (bg, text) = match (selected, editing) {
            (true, true) => ("edit", "adjust"),
            (true, false) => ("focus", "pick"),
            _ => ("card", "title"),
        };
        self.block(bg, 108, 160, 1704, 76);
        let roster = crate::switch_policy::ROSTER;
        let fighter = roster.iter().position(|&(id, _)| Some(id) == kind);
        let (x, line) = if let Some(i) = fighter {
            self.stock(i, 154, 160, 60);
            (208, format!("{player}    /    {}", roster[i].1))
        } else {
            (136, player.to_owned())
        };
        self.txt(text, x, 160, 1170, 33, &line);
        if selected {
            self.txt(
                if editing { "changed" } else { "picked" },
                1786,
                160,
                380,
                27,
                "<   Change player   >",
            );
        } else {
            self.txt("note", 1454, 160, 346, 27, "L/R    Change player");
        }
    }

    pub fn row(
        &mut self,
        col: i32,
        y: i32,
        height: i32,
        title: &str,
        value: &str,
        selected: bool,
        editing: bool,
    ) {
        self.setting(col, y, height, title, value, selected, editing, 26);
    }

    pub fn extra(&mut self, i: usize, title: &str, value: &str, selected: bool) {
        // Kinds follow the saved extra_policy keys, including both R.O.B. options.
        const KINDS: [i32; crate::extra_policy::COUNT] =
            [89, 62, 92, 83, 82, 85, 52, 44, 33, 56, 84, 65, 45, 45];
        let col = i as i32 / 7;
        let y = 256 + i as i32 % 7 * 82;
        let x = 150 + col * 864;
        self.setting(col, y, 72, title, value, selected, false, 88);
        if i == 13 {
            self.nodes.push(Node {
                key: "set_pic_u_repeat_00".into(),
                x,
                y,
                w: 54,
                h: 54,
                text: None,
            });
        } else if let Some(index) = crate::switch_policy::ROSTER
            .iter()
            .position(|&(kind, _)| kind == KINDS[i])
        {
            self.stock(index, x, y, 54);
        }
    }

    fn setting(
        &mut self,
        col: i32,
        y: i32,
        height: i32,
        title: &str,
        value: &str,
        selected: bool,
        editing: bool,
        inset: i32,
    ) {
        let (x, w) = (108 + 864 * col, 840);
        let (bg, label, val) = if selected && editing {
            ("edit", "adjust", "changed")
        } else if selected {
            ("focus", "pick", "picked")
        } else {
            (
                "row",
                "label",
                match value {
                    "ON" | "Keep" | "Current" => "on",
                    "OFF" | "Off" => "dim",
                    _ => "val",
                },
            )
        };
        self.block(bg, x, y, w, height);
        if !selected && value == "ON" {
            self.block("badge", x + w - 103, y, 90, 36);
        }
        let size = if height > 84 {
            33
        } else if height >= 58 {
            30
        } else {
            27
        };
        let val = (!value.is_empty()).then_some(val);
        self.txt(
            label,
            x + inset,
            y,
            if inset > 26 {
                w - inset - 122
            } else if val.is_some() {
                w - 316
            } else {
                w - 50
            },
            size,
            title,
        );
        if let Some(role) = val {
            let v = if selected && editing {
                format!("<  {value}  >")
            } else {
                value.into()
            };
            self.txt(
                role,
                x + w - if value == "ON" { 36 } else { 26 },
                y,
                257,
                if v.len() > 14 {
                    22
                } else if value == "ON" || value == "OFF" {
                    26
                } else {
                    size
                },
                &v,
            );
        }
    }
    pub fn help(&mut self, title: &str, text: &str) {
        self.block("rule", 108, 834, 1704, 2);
        let lines = crate::dashboard::wrap(text, 76);
        if lines.len() <= 2 {
            self.txt("sect", 110, 894, 415, 26, title);
            for (i, line) in lines.iter().enumerate() {
                self.txt(
                    "note",
                    565,
                    if lines.len() == 1 {
                        894
                    } else {
                        875 + i as i32 * 37
                    },
                    1242,
                    26,
                    line,
                );
            }
        } else {
            for (i, line) in crate::dashboard::wrap(text, 100).iter().take(3).enumerate() {
                self.txt("note", 110, 859 + i as i32 * 34, 1695, 25, line);
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn theme_roundtrip() {
        let p = std::env::temp_dir().join(format!("umm-theme-{}.txt", std::process::id()));
        fs::write(&p, "invalid").unwrap();
        assert_eq!(Theme::read(&p), Theme::Dark);
        for theme in Theme::ALL {
            assert!(theme.save(&p));
            assert_eq!(Theme::read(&p), theme);
        }
        fs::remove_file(p).unwrap();
    }
    #[test]
    fn contrast() {
        fn l(c: u32) -> f64 {
            let f = |v: u32| {
                let x = (v & 255) as f64 / 255.;
                if x < 0.04045 {
                    x / 12.92
                } else {
                    ((x + 0.055) / 1.055).powf(2.4)
                }
            };
            0.2126 * f(c >> 16) + 0.7152 * f(c >> 8) + 0.0722 * f(c)
        }
        for theme in Theme::ALL {
            for (fg, bg) in [
                ("pick", "focus"),
                ("label", "row"),
                ("sect", "base"),
                ("on", "badge"),
                ("dim", "card"),
                ("note", "card"),
                ("primary", "main"),
                ("button", "chip"),
            ] {
                let (a, b) = (l(theme.color(fg)), l(theme.color(bg)));
                assert!(
                    (a.max(b) + 0.05) / (a.min(b) + 0.05) >= 4.5,
                    "{:?} {fg}",
                    theme
                );
            }
        }
    }
}
