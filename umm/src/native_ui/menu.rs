use super::{
    game::{hash40, layout::*, loading::LoadingList},
    Hash40,
};
use crate::{
    dashboard::{self, OPTIONS, PLAYER},
    extra_policy, extras, gameplay,
    settings::{numeric, Repeat},
};
const LAYOUT: Hash40 = Hash40(hash40(
    "ui/layout/menu/ultimate_mod_menu/dashboard/layout.arc",
));
#[path = "canvas.rs"]
mod canvas;
#[path = "design.rs"]
mod design;
use design::{Scene, Theme, THEME_PATH};
use std::path::Path;
#[path = "costume_preview.rs"]
mod costume_preview;
#[path = "music_page.rs"]
mod music_page;
#[path = "stage_page.rs"]
mod stage_page;
#[path = "switch_page.rs"]
mod switch_page;
const NAMES: [&str; 7] = [
    "Player",
    "Extras",
    "Power-ups",
    "Switch Fighter",
    "Match Music",
    "Stage Select",
    "Themes",
];
const THEMES: u8 = 6;
const EXTRAS: u64 = 1 << 2; // X
const FIGHTER: u64 = 1 << 3; // Y
const POWERS: u64 = 1 << 4; // left stick press
const PALETTE: u64 = 1 << 5; // right stick press
const MUSIC: u64 = 1 << 8; // ZL
const STAGES: u64 = 1 << 9; // ZR
pub struct Menu {
    origin: u8,
    preview: usize,
    picker: switch_page::Picker,
    music: Option<music_page::Music>,
    // Native layouts die before the shared archive loading reference.
    layout: Option<LayoutRootCell>,
    // Keep stage texture owners alive through native layout destruction.
    canvas: canvas::Canvas,
    stages: stage_page::Browser,
    portrait: costume_preview::Portrait,
    icons: switch_page::icons::Pool,
    drawn: Vec<design::Node>,
    theme: Theme,
    theme_saved: bool,
    invalid: bool,
    loading: Option<LoadingList>,
    frames: u32,
    selected: usize,
    editing: bool,
    page: u8,
    power_selected: usize,
    extra_selected: usize,
    input: Repeat,
}
unsafe impl Send for Menu {}
impl Menu {
    pub unsafe fn new() -> Option<Box<Self>> {
        #[cfg(feature = "verbose-trace")]
        crate::ability_trace::report();
        let list = LoadingList::new()?;
        list.queue(&LAYOUT);
        // queue() silently rejects an unknown file. An empty loading list is
        // "ready", but building its missing archive enters the native builder
        // with the invalid index 0xffffff. Check before suspending stock pause.
        if !list.contains_file(&LAYOUT) {
            missing_menu_files();
            return None;
        }
        Some(Box::new(Self {
            origin: 0,
            preview: 0,
            canvas: Default::default(),
            picker: Default::default(),
            music: None,
            stages: Default::default(),
            portrait: Default::default(),
            icons: Default::default(),
            layout: None,
            drawn: Vec::new(),
            theme: Theme::read(Path::new(THEME_PATH)),
            theme_saved: true,
            invalid: false,
            loading: Some(list),
            frames: 0,
            selected: 0,
            editing: false,
            page: 0,
            power_selected: 0,
            extra_selected: 0,
            input: Repeat::default(),
        }))
    }
    pub fn prime_input(&mut self, bits: u64) {
        self.input.tick(bits);
    }
    pub unsafe fn tick(&mut self, bits: u64) -> bool {
        self.canvas.advance();
        if self.invalid {
            return false;
        }
        let (edge, repeat) = self.input.tick(bits);
        if edge & ((1 << 10) | (1 << 11)) != 0 {
            return false;
        }
        if self.music.is_some() && self.layout.is_some() {
            return self.music_input(edge, edge | if repeat { bits & 0xff000 } else { 0 });
        }
        if self.page == 5 {
            return self.stage_input(edge, edge | if repeat { bits & 0xff000 } else { 0 });
        }
        if self.page == 3 {
            self.picker_input(edge, edge | if repeat { bits & 0xff000 } else { 0 });
            return true;
        }
        if self.page == THEMES {
            self.theme_input(edge, edge | if repeat { bits & 0xff000 } else { 0 });
            return true;
        }
        if edge & (1 << 1) != 0 {
            if self.editing {
                self.editing = false;
                self.refresh();
                return true;
            }
            if self.page != 0 {
                self.page = 0;
                self.refresh();
                return true;
            }
            return false;
        }
        if self.layout.is_none() {
            self.frames += 1;
            if self.frames >= 300 {
                skyline::println!("[UMM] Menu resource timeout.");
                return false;
            }
            if !self.loading.as_ref().is_some_and(|l| l.is_ready()) {
                return true;
            }
            if !self
                .loading
                .as_ref()
                .is_some_and(|l| l.contains_file(&LAYOUT))
            {
                return false;
            }
            return self.build();
        }
        // A single rising edge selects a tool. Never interpret L/R as a
        // chord or allow a held shortcut to open another screen on return.
        if !self.editing {
            match edge & (EXTRAS | FIGHTER | POWERS | PALETTE | MUSIC | STAGES) {
                STAGES => {
                    self.open_stages();
                    return true;
                }
                MUSIC => {
                    self.open_music(false);
                    return true;
                }
                FIGHTER => {
                    self.open_picker();
                    return true;
                }
                key @ (EXTRAS | POWERS | PALETTE) => {
                    match key {
                        EXTRAS => self.page = 1,
                        POWERS => self.page = 2,
                        _ => {
                            self.origin = self.page;
                            self.preview = self.theme as usize;
                            self.page = THEMES;
                        }
                    }
                    self.refresh();
                    return true;
                }
                _ => {}
            }
        }
        if bits & 0xc0 == 0xc0 && edge & 0xc0 != 0 {
            return true;
        }
        if self.page == 1 {
            let direction = edge | if repeat { bits & 0xff000 } else { 0 };
            let dx = if direction & ((1 << 12) | (1 << 16)) != 0 {
                -1
            } else if direction & ((1 << 14) | (1 << 18)) != 0 {
                1
            } else {
                0
            };
            let dy = if direction & ((1 << 13) | (1 << 17)) != 0 {
                -1
            } else if direction & ((1 << 15) | (1 << 19)) != 0 {
                1
            } else {
                0
            };
            if dx != 0 || dy != 0 {
                self.extra_selected = extra_policy::navigate(self.extra_selected, dx, dy);
                self.refresh();
            } else if edge & 1 != 0 {
                extras::toggle(self.extra_selected);
                self.refresh();
            }
            return true;
        }
        if self.page == 2 {
            if edge & ((1 << 6) | (1 << 7)) != 0 {
                gameplay::change(9, if edge & (1 << 6) != 0 { -1 } else { 1 });
                self.editing = false;
                self.refresh();
                return true;
            }
            let rows = self.lab_rows();
            let selected = self.lab_selected();
            let id = rows[selected];
            let direction = edge | if repeat { bits & 0xff000 } else { 0 };
            let dx = if direction & ((1 << 12) | (1 << 16)) != 0 {
                -1
            } else if direction & ((1 << 14) | (1 << 18)) != 0 {
                1
            } else {
                0
            };
            let dy = if direction & ((1 << 13) | (1 << 17)) != 0 {
                -1
            } else if direction & ((1 << 15) | (1 << 19)) != 0 {
                1
            } else {
                0
            };
            if self.editing {
                if dx != 0 {
                    gameplay::change(id, dx);
                    self.refresh();
                }
                if edge & 1 != 0 {
                    self.editing = false;
                    self.refresh();
                }
            } else if dx != 0 || dy != 0 {
                let next = crate::lab_policy::power_navigate(selected, dx, dy);
                self.power_selected = next;
                self.refresh();
            } else if edge & 1 != 0 {
                if numeric(id) {
                    self.editing = true;
                } else {
                    gameplay::change(id, 1);
                }
                self.refresh();
            }
            return true;
        }
        // Shoulder shortcuts change the selected player on the main page.
        if edge & ((1 << 6) | (1 << 7)) != 0 {
            gameplay::change(9, if edge & (1 << 6) != 0 { -1 } else { 1 });
            self.editing = false;
            self.refresh();
            return true;
        }
        let direction = edge | if repeat { bits & 0xff000 } else { 0 };
        let dx = if direction & ((1 << 12) | (1 << 16)) != 0 {
            -1
        } else if direction & ((1 << 14) | (1 << 18)) != 0 {
            1
        } else {
            0
        };
        let dy = if direction & ((1 << 13) | (1 << 17)) != 0 {
            -1
        } else if direction & ((1 << 15) | (1 << 19)) != 0 {
            1
        } else {
            0
        };
        let id = OPTIONS[self.selected];
        if self.editing {
            if dx != 0 && (numeric(id) || edge & direction != 0) {
                gameplay::change(id, dx);
                self.refresh();
            }
            if edge & 1 != 0 {
                self.editing = false;
                self.refresh();
            }
        } else if dx != 0 || dy != 0 {
            if self.selected == PLAYER && dx != 0 {
                gameplay::change(9, dx);
            } else {
                self.selected =
                    dashboard::navigate(self.selected, dx, dy, gameplay::selected_cpu());
            }
            self.refresh();
        } else if edge & 1 != 0 {
            if dashboard::edit_mode(id) {
                self.editing = true;
            } else {
                gameplay::change(id, 1);
            }
            self.refresh();
        }
        true
    }
    unsafe fn build(&mut self) -> bool {
        let Some(mut cell) = LayoutRootCell::create() else {
            return false;
        };
        cell.build(self.loading.as_ref().unwrap(), &LAYOUT, 1);
        if cell.handle().is_null() || cell.view_payload().is_null() {
            return false;
        }
        if let Some(v) = cell.view0() {
            v.clear_assign();
        }
        cell.set_enable_input(false);
        let v = cell.view_handle();
        for name in [b"template\0".as_slice(), b"bg\0", b"anim_Rs_L_00\0"] {
            show_pane(v, name, false);
        }
        self.layout = Some(cell);
        self.refresh();
        if self.invalid {
            missing_menu_files();
            return false;
        }
        self.layout.as_ref().unwrap().activate(0, 0x2000);
        skyline::println!("[UMM] Dashboard ready, {:?}", self.theme);
        true
    }
    unsafe fn theme_input(&mut self, edge: u64, bits: u64) {
        let step = i32::from(bits & 0xcc000 != 0) - i32::from(bits & 0x33000 != 0);
        if edge & 2 != 0 {
            self.page = self.origin;
        } else if edge & 1 != 0 {
            self.theme = Theme::ALL[self.preview];
            self.theme_saved = self.theme.save(Path::new(THEME_PATH));
            self.page = self.origin;
        } else if step != 0 {
            self.preview =
                (self.preview as i32 + step).rem_euclid(Theme::ALL.len() as i32) as usize;
        } else {
            return;
        }
        self.refresh();
    }
    fn lab_rows(&self) -> &'static [usize] {
        crate::lab_policy::POWER_ROWS
    }
    fn lab_selected(&self) -> usize {
        self.power_selected
    }
    unsafe fn refresh(&mut self) {
        let Some(cell) = self.layout.as_ref() else {
            return;
        };
        let view = cell.view_handle();
        let palette = if self.page == THEMES {
            Theme::ALL[self.preview]
        } else {
            self.theme
        };
        let mut scene = Scene::new(palette, self.page, self.theme_saved, self.editing);
        match self.page {
            THEMES => scene.themes(self.preview, self.theme),
            5 => self.stages.draw(&mut scene),
            4 => self.music.as_ref().unwrap().draw(&mut scene),
            3 => self.refresh_picker(&mut scene),
            1 => self.refresh_extra(&mut scene),
            2 => self.refresh_lab(&mut scene),
            _ => self.refresh_player(&mut scene),
        }
        #[cfg(test)]
        canvas::capture(&scene, palette);
        #[cfg(not(test))]
        self.canvas.present(view, &mut scene, palette);
        #[cfg(test)]
        if canvas::TEST_BIND.get() {
            self.canvas.present(view, &mut scene, palette);
        }
        // Diff the visible panes. No layout rebuild on theme change and no
        // persistent pointers into a native layout after the menu closes.
        for old in &self.drawn {
            if !scene.nodes.iter().any(|p| p.key == old.key) {
                show_pane(view, &with_nul(&old.key), false);
            }
        }
        for node in &scene.nodes {
            let old = self.drawn.iter().find(|p| p.key == node.key);
            if old == Some(node) {
                continue;
            }
            let h = PaneHandle::get(view, &with_nul(&node.key));
            let Some(p) = h.pane().as_mut() else {
                self.invalid = true;
                return;
            };
            p.set_translate((node.x - 960) as f32, (540 - node.y) as f32);
            p.set_visible(true);
            if let Some(text) = &node.text {
                if h.text_box().is_null() {
                    self.invalid = true;
                    return;
                }
                let scale = node.h as f32 / 30.;
                p.set_size(node.w as f32 / scale, 64.);
                p.set_scale(scale, scale);
                if old.and_then(|n| n.text.as_ref()) != Some(text) {
                    h.set_plain_text(text);
                }
            } else {
                p.set_size(node.w as f32, node.h as f32);
            }
        }
        self.drawn = scene.nodes;
    }
    unsafe fn refresh_player(&mut self, s: &mut Scene) {
        let cpu = gameplay::selected_cpu();
        let next = dashboard::normalize(self.selected, cpu);
        if next != self.selected {
            self.selected = next;
            self.editing = false;
        }
        s.target(
            &gameplay::value(9),
            gameplay::selected_kind(),
            self.selected == PLAYER,
            self.editing,
        );
        for (col, first, second) in [
            (0, "POWER & MOVEMENT", "ABILITIES"),
            (1, "DEFENSE", "PLAYER TOOLS"),
        ] {
            s.section(col, 228, first);
            s.section(col, 539, second);
        }
        for (i, &id) in OPTIONS.iter().enumerate() {
            if i == PLAYER || !dashboard::visible(i, cpu) {
                continue;
            }
            let (col, idx) = match i {
                17 => (0, 8),
                18 => (1, 8),
                19 => (1, if cpu { 9 } else { 8 }),
                _ => (i as i32 / 8, i as i32 % 8),
            };
            let y = if idx < 5 {
                277 + idx * 52
            } else {
                588 + (idx - 5) * 52
            };
            let value = gameplay::value(id);
            // For one-shot actions the label already says what A does.
            // Keep live feedback such as "On resume" in the value column.
            let display = match (id, value.as_str()) {
                (7, "Reset") | (14, "Heal") | (18, "Break shield") => "",
                _ => value.as_str(),
            };
            s.row(
                col,
                y,
                46,
                gameplay::label(id),
                display,
                i == self.selected,
                self.editing,
            );
        }
        let id = OPTIONS[self.selected];
        let title = if self.editing {
            format!("Adjusting   /   {}", gameplay::label(id))
        } else {
            gameplay::label(id).into()
        };
        s.help(&title, &gameplay::help_text(id));
        let action = match id {
            9 => "Player",
            7 => "Reset",
            14 => "Heal",
            18 => "Break",
            _ if dashboard::edit_mode(id) => "Edit",
            _ => "Toggle",
        };
        s.actions(0, self.editing, action);
    }
    unsafe fn refresh_lab(&self, s: &mut Scene) {
        s.target(&gameplay::value(9), gameplay::selected_kind(), false, false);
        s.section(0, 231, "COATINGS");
        s.section(1, 231, "ATTACK & DEFENSE");
        s.section(0, 469, "MOVEMENT");
        s.section(1, 469, "SIZE");
        let selected = self.lab_selected();
        for (i, &id) in self.lab_rows().iter().enumerate() {
            s.row(
                i as i32 / 5,
                match i % 5 {
                    n @ 0..=1 => 304 + n as i32 * 92,
                    n => 544 + (n as i32 - 2) * 96,
                },
                46,
                gameplay::label(id),
                &gameplay::value(id),
                i == selected,
                self.editing,
            );
        }
        let id = self.lab_rows()[selected];
        s.help(gameplay::label(id), &gameplay::help_text(id));
        s.actions(2, self.editing, if numeric(id) { "Edit" } else { "Toggle" });
    }
    fn refresh_extra(&self, s: &mut Scene) {
        s.txt("title", 108, 160, 800, 35, "All matching fighters");
        s.txt("dim", 1810, 160, 880, 26, extras::message());
        for i in 0..extra_policy::COUNT {
            s.extra(
                i,
                extra_policy::LABELS[i],
                &extras::value(i),
                i == self.extra_selected,
            );
        }
        s.help(
            extra_policy::LABELS[self.extra_selected],
            extra_policy::HELP[self.extra_selected],
        );
        s.actions(1, false, "Toggle");
    }
}

// The applet's 4 KiB stack object must not inflate the successful open path.
#[cold]
#[inline(never)]
fn missing_menu_files() {
    skyline::error::show_error(1001,"Ultimate Mod Menu: menu files missing",
        "Close the game and reinstall the COMPLETE Ultimate Mod Menu folder, including config.json and ui. Enable the mod in ARCropolis and restart. Your match has not been changed.");
}

#[cfg(test)]
#[test]
#[ignore = "Run alone with a fresh album selection via test_switch.py"]
fn all_sections_bind_only_private_type() {
    use crate::game::layout::frame;
    canvas::TEST_BIND.set(true);
    unsafe {
        let mut m = Menu::new().unwrap();
        let check = || {
            let log = frame();
            assert_eq!(log.matches("set_pic_u_band_").count(), 18);
            assert!(!log.contains("set_txt_"));
        };
        assert!(m.tick(0));
        check();
        let mut tap = |b| {
            assert!(m.tick(b));
            assert!(m.tick(0));
            check();
        };
        tap(EXTRAS);
        tap(POWERS);
        tap(FIGHTER);
        assert_eq!(frame().matches("_stock_").count(), 40);
        tap(2);
        tap(MUSIC);
        assert!(!frame().contains("_album_"));
        tap(1);
        tap(2);
        tap(2);
        tap(STAGES);
        assert_eq!(frame().matches("_map_").count(), 39);
        tap(2);
        tap(PALETTE);
        for _ in 0..8 {
            tap(32768);
        }
        tap(2);
        tap(2);
        assert_eq!(frame().matches("_stock_").count(), 1);
        tap(STAGES);
        tap(16384);
        assert!(!m.tick(1));
        assert!(m.stage_closing());
        for _ in 0..6 {
            assert!(m.drain_stage().is_none());
        }
        let plan = (0..16)
            .find_map(|_| m.drain_stage())
            .expect("close must finish");
        assert_eq!(plan.0, 1);
        assert!(m.drain_stage().is_none());
    }
    canvas::TEST_BIND.set(false);
}
