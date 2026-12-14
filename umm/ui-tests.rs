//! Host smoke test. Use the real menu/input/diff code against a recording layout.
#![allow(dead_code, unused_variables, unused_imports)]
extern crate self as native_ui;
extern crate self as skyline;
#[path = "src/costumes.rs"]
mod costumes;
#[path = "src/movesets.rs"]
mod movesets;
#[path = "src/portrait.rs"]
mod portrait;
#[path = "src/stage_art.rs"]
mod stage_art;
pub use std::println;
#[path = "src/stage_policy.rs"]
mod stage_policy;
mod stage {
    pub unsafe fn ready() -> bool {
        true
    }
    pub unsafe fn status() -> (Option<usize>, Option<&'static str>) {
        (Some(0), None)
    }
    pub struct Plan(pub usize);
    pub unsafe fn plan(index: usize) -> Result<Plan, &'static str> {
        if index == 0 {
            Err("Already on this stage.")
        } else {
            Ok(Plan(index))
        }
    }
}
pub mod error {
    pub fn show_error(_: i32, _: &str, msg: &str) {
        panic!("{}", msg)
    }
}
#[path = "src/album_nav.rs"]
mod album_nav;
#[path = "src/albums.rs"]
mod albums;
#[path = "src/dashboard.rs"]
mod dashboard;
#[path = "src/extra_policy.rs"]
mod extra_policy;
#[path = "src/lab_policy.rs"]
mod lab_policy;
#[path = "src/library.rs"]
mod library;
#[path = "src/native_ui/menu.rs"]
mod menu;
#[path = "src/settings.rs"]
mod settings;
#[path = "src/switch_policy.rs"]
mod switch_policy;
#[path = "src/tracks.rs"]
mod tracks;
#[path = "src/vitals.rs"]
mod vitals;
mod sounds {
    pub static SUPPORTED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);
    use crate::album_nav::Selection;
    use std::sync::atomic::{AtomicU64, Ordering};
    pub static PLAYED: AtomicU64 = AtomicU64::new(0);
    #[derive(Default)]
    pub struct Sounds {
        pub selection: Selection,
        loaded: bool,
    }
    impl Sounds {
        pub fn new() -> Option<Self> {
            Some(Self::default())
        }
        pub fn ready(&self) -> bool {
            self.loaded
        }
        pub fn load(&mut self) -> bool {
            self.loaded = true;
            true
        }
        pub fn refresh(&mut self) -> bool {
            self.loaded
        }
    }
    pub fn play(track: u64) -> bool {
        PLAYED.store(track, Ordering::SeqCst);
        true
    }
}
pub struct Hash40(u64);
mod ability_trace {
    pub fn log(_: String) {}
}
mod extras {
    pub fn toggle(_: usize) {}
    pub fn message() -> &'static str {
        "Saved - applies to every matching fighter"
    }
    pub fn value(i: usize) -> String {
        if i % 3 == 0 { "ON" } else { "OFF" }.into()
    }
}
mod gameplay {
    pub fn label(id: usize) -> &'static str {
        crate::settings::LABELS[id]
    }
    pub fn value(id: usize) -> String {
        match id {
            9 => "P2 (CPU)".into(),
            20 => "Lv. 0 (Stay)".into(),
            30 => "3".into(),
            _ => {
                let mut s = crate::settings::Settings::DEFAULT;
                s.jumps = true;
                s.final_taunt = 3;
                s.armor = true;
                s.wearables = 9;
                s.value(id)
            }
        }
    }
    pub fn help_text(id: usize) -> String {
        crate::settings::help(id).into()
    }
    pub fn change(_: usize, _: i32) {}
    pub fn selected_kind() -> Option<i32> {
        Some(35)
    }
    pub fn selected_cpu() -> bool {
        true
    }
    pub fn selected_entry() -> usize {
        1
    }
}
mod switch {
    #[derive(Clone, Copy)]
    pub struct Snapshot {
        pub slot: usize,
        pub old: i32,
        pub color: u8,
        pub stocks: u32,
        pub damage: f32,
        pub hp_max: Option<f32>,
    }
    pub fn inspect(slot: usize) -> Result<Snapshot, &'static str> {
        Ok(Snapshot {
            slot,
            old: 35,
            color: 0,
            stocks: 3,
            damage: 27.5,
            hp_max: Some(150.),
        })
    }
    pub struct Job {
        pub step: u8,
        pub ticks: u32,
        pub before: Snapshot,
    }
    impl Job {
        pub fn start(
            before: Snapshot,
            _: crate::switch_policy::Choice,
        ) -> Result<Self, &'static str> {
            Ok(Self {
                before,
                step: 0,
                ticks: 0,
            })
        }
        pub fn pump(&mut self) -> Result<bool, &'static str> {
            self.step += 1;
            self.ticks += 60;
            Ok(self.step == 13)
        }
    }
}
mod game {
    pub mod texture {
        pub struct MemoryTexture;
        impl MemoryTexture {
            pub fn create(b: &[u8]) -> Option<Self> {
                assert!(
                    matches!(b.len(), 135272 | 36968 | 495720),
                    "unexpected texture size {}",
                    b.len()
                );
                Some(Self)
            }
            pub fn slot_registered(&self) -> bool {
                true
            }
            pub fn bind(&self, v: *mut super::layout::Mock) {
                assert!(!v.is_null());
            }
        }
    }
    pub const fn hash40(_: &str) -> u64 {
        0
    }
    pub mod loading {
        pub struct LoadingList;
        impl LoadingList {
            pub fn new() -> Option<Self> {
                Some(Self)
            }
            pub fn queue(&self, _: &crate::Hash40) {}
            pub fn contains_file(&self, _: &crate::Hash40) -> bool {
                true
            }
            pub fn is_ready(&self) -> bool {
                true
            }
        }
    }
    pub mod layout {
        pub struct LayoutViewHandle;
        use std::{cell::RefCell, collections::BTreeMap};
        #[derive(Default)]
        pub struct Mock {
            visible: bool,
            x: i32,
            y: i32,
            w: f32,
            h: f32,
            scale: f32,
            text: String,
        }
        impl Mock {
            pub fn set_visible(&mut self, b: bool) {
                self.visible = b
            }
            pub fn set_translate(&mut self, x: f32, y: f32) {
                self.x = 960 + x as i32;
                self.y = 540 - y as i32
            }
            pub fn set_scale(&mut self, x: f32, _: f32) {
                self.scale = x
            }
            pub fn set_size(&mut self, w: f32, h: f32) {
                self.w = w;
                self.h = h
            }
        }
        thread_local! {static V:RefCell<BTreeMap<Vec<u8>,Box<Mock>>>=RefCell::new(BTreeMap::new());}
        pub fn frame() -> String {
            V.with(|v| {
                v.borrow()
                    .iter()
                    .filter(|(_, m)| m.visible)
                    .map(|(k, m)| {
                        let t = k.starts_with(b"set_txt");
                        assert!(!t || !m.text.is_empty());
                        let w = if t { (m.w * m.scale).round() } else { m.w };
                        let h = if t { (30. * m.scale).round() } else { m.h };
                        format!(
                            "{}\t{}\t{}\t{}\t{}\t{}\n",
                            std::str::from_utf8(k).unwrap().trim_end_matches('\0'),
                            m.x,
                            m.y,
                            w,
                            h,
                            m.text
                        )
                    })
                    .collect()
            })
        }
        pub struct LayoutRootCell;
        impl LayoutRootCell {
            pub fn create() -> Option<Self> {
                // A second native layout has its own pane table. The previous
                // match's stage grid must not leak into this menu's snapshot.
                V.with(|v| v.borrow_mut().clear());
                Some(Self)
            }
            pub fn build(&mut self, _: &super::loading::LoadingList, _: &crate::Hash40, _: i32) {}
            pub fn handle(&self) -> *const Self {
                self
            }
            pub fn view_payload(&self) -> *const Self {
                self
            }
            pub fn view0(&mut self) -> Option<&mut Self> {
                Some(self)
            }
            pub fn clear_assign(&self) {}
            pub fn set_enable_input(&self, _: bool) {}
            pub fn view_handle(&self) -> *mut LayoutViewHandle {
                std::ptr::NonNull::dangling().as_ptr()
            }
            pub fn deactivate(&self) {}
            pub fn activate(&self, _: i32, _: i32) {}
        }
        pub fn with_nul(s: &str) -> Vec<u8> {
            format!("{}\0", s).into_bytes()
        }
        pub fn show_pane(v: *mut LayoutViewHandle, k: &[u8], b: bool) {
            unsafe {
                (*PaneHandle::get(v, k).0).visible = b;
            }
        }
        pub struct PaneHandle(*mut Mock);
        impl PaneHandle {
            pub fn get(_: *mut LayoutViewHandle, k: &[u8]) -> Self {
                V.with(|v| Self(&mut **v.borrow_mut().entry(k.to_vec()).or_default()))
            }
            pub fn picture(&self) -> *mut Mock {
                self.0
            }
            pub fn pane(&self) -> *mut Mock {
                self.0
            }
            pub fn text_box(&self) -> *mut Mock {
                self.0
            }
            pub unsafe fn set_plain_text(&self, s: &str) {
                (*self.0).text = s.into()
            }
        }
    }
}
#[test]
fn screens_and_actual_button_edges() {
    use game::layout::frame;
    let mut log = String::new();
    let mut snap = |k: &str| {
        log.push_str(&format!("@{}\n{}", k, frame()));
    };
    unsafe {
        let path = "checks-switch/test-theme.txt";
        std::fs::write(path, "dark").unwrap();
        let mut m = menu::Menu::new().unwrap();
        assert!(m.tick(0));
        let tap = |m: &mut menu::Menu, b| {
            assert!(m.tick(b));
            assert!(m.tick(0));
        };
        snap("dark");
        for label in [
            "Turbo",
            "Scale",
            "CPU level",
            "Infinite air dodge",
            "Stocks remaining",
            "Y",
            "Switch Fighter",
            "ZL",
            "Match Music",
            "ZR",
            "Stages",
            "Extras",
            "LS Click",
            "Power-ups",
            "RS Click",
            "Themes",
            "Change player",
        ] {
            assert!(frame().contains(label), "{label} hidden at open");
        }
        assert!(!frame().contains("All sections") && !frame().contains("L+R"));
        let initial = frame();
        tap(&mut m, 192);
        assert_eq!(frame(), initial);
        tap(&mut m, 32);
        assert!(frame().contains("LIVE PREVIEW"));
        tap(&mut m, 2);
        assert_eq!(frame(), initial);
        tap(&mut m, 512);
        assert!(frame().contains("PAGE  1 / 3"));
        assert!(frame().contains("Battlefield"));
        assert_eq!(frame().matches("set_pic_u_map_").count(), 39);
        tap(&mut m, 1);
        assert!(frame().contains("Already on this stage."));
        tap(&mut m, 64);
        assert_eq!(frame().matches("set_pic_u_map_").count(), 37);
        tap(&mut m, 4096);
        assert!(frame().contains(stage_policy::STOCK[90].title));
        snap("stage-last");
        tap(&mut m, 128);
        snap("stage-first");
        tap(&mut m, 2);
        assert!(!frame().contains("set_pic_u_map_"));
        tap(&mut m, 512);
        tap(&mut m, 16384);
        assert!(frame().contains("Small Battlefield"));
        assert!(!m.tick(1));
        assert!(m.stage_closing());
        for _ in 0..4 {
            assert!(m.drain_stage().is_none());
        }
        assert_eq!(m.drain_stage().unwrap().0, 1);
        assert!(!m.stage_closing() && m.drain_stage().is_none());
        m = menu::Menu::new().unwrap();
        assert!(m.tick(0));
        tap(&mut m, 256);
        snap("music");
        assert!(frame().contains("SELECTED ALBUM"));
        tap(&mut m, 128);
        tap(&mut m, 128);
        for _ in 0..8 {
            tap(&mut m, 16384);
        }
        assert!(frame().contains("KINGDOM HEARTS"));
        snap("music-fm");
        tap(&mut m, 1);
        tap(&mut m, 128);
        snap("music-track");
        assert!(frame().contains("SELECTED TRACK"));
        tap(&mut m, 2);
        tap(&mut m, 2);
        assert!(frame().contains("Change player"));
        assert!(!frame().contains("_slash_"));
        assert!(frame().contains("set_pic_u_stock_21"));
        tap(&mut m, 8192);
        snap("target");
        assert!(frame().contains("Change player"));
        tap(&mut m, 1);
        snap("target-edit");
        tap(&mut m, 2);
        tap(&mut m, 32768);
        let dark = frame();
        tap(&mut m, 4);
        assert!(frame().contains("All matching fighters"));
        tap(&mut m, 2);
        assert_eq!(frame(), dark);
        tap(&mut m, 16);
        assert!(frame().contains("COATINGS"));
        tap(&mut m, 2);
        assert_eq!(frame(), dark);
        tap(&mut m, 32);
        snap("themes");
        assert!(frame().contains("LIVE PREVIEW"));
        for i in 1..=8 {
            tap(&mut m, 32768);
            snap(&format!("theme-{}", i % 8));
        }
        tap(&mut m, 32768);
        tap(&mut m, 2);
        assert_eq!(frame(), dark);
        assert_eq!(std::fs::read_to_string(path).unwrap(), "dark");
        for k in [32, 32768, 1] {
            tap(&mut m, k);
        }
        let light = frame();
        assert!(light.contains("set_txt_l_"));
        assert!(m.tick(512));
        assert!(frame().contains("Battlefield"));
        assert!(m.tick(512 | 2));
        for _ in 0..50 {
            assert!(m.tick(512));
            assert_eq!(light, frame());
        }
        assert!(m.tick(0));
        snap("light");
        assert_eq!(std::fs::read_to_string(path).unwrap(), "light\n");
        tap(&mut m, 1);
        snap("editing");
        assert!(frame().contains("Adjust"));
        tap(&mut m, 512);
        assert!(frame().contains("Adjust"));
        tap(&mut m, 2);
        for _ in 0..11 {
            tap(&mut m, 32768);
            snap("player");
        }
        for k in [32, 8192, 1] {
            tap(&mut m, k);
        }
        tap(&mut m, 4);
        assert!(frame().contains("All matching fighters"));
        snap("extras");
        for _ in 0..7 {
            tap(&mut m, 32768);
            snap("extras-next");
        }
        tap(&mut m, 16);
        assert!(frame().contains("COATINGS"));
        snap("powers");
        for _ in 0..9 {
            tap(&mut m, 32768);
            snap("power-next");
        }
        tap(&mut m, 8);
        snap("roster");
        assert_eq!(frame().matches("set_pic_u_stock_").count(), 40);
        assert!(frame().contains("ROSTER     1 / 2"));
        for _ in 0..2 {
            tap(&mut m, 512);
            snap("roster-next");
            assert!(!frame().contains("set_txt_l_"));
        }
        tap(&mut m, 2);
        assert!(frame().contains("COATINGS"));
        for k in [32, 32768, 1] {
            tap(&mut m, k);
        }
        tap(&mut m, 8);
        assert!(frame().contains("set_txt_l_"));
        snap("roster-light");
        tap(&mut m, 256);
        assert!(frame().contains("ROSTER     2 / 2"));
        snap("roster-light-next");
        tap(&mut m, 256);
        tap(&mut m, 16384);
        assert!(frame().contains("set_pic_u_stock_08"));
        snap("roster-right");
        tap(&mut m, 4096);
        for _ in 0..7 {
            tap(&mut m, 32768);
        }
        tap(&mut m, 1);
        assert_eq!(frame().matches("set_pic_u_stock_").count(), 1);
        assert!(frame().contains("COSTUME PREVIEW"));
        snap("review");
        assert!(frame().contains("122.5 HP"));
        assert!(frame().contains("Cloud"));
        for _ in 0..3 {
            tap(&mut m, 32768);
            snap("review-next");
        }
        assert!(m.tick(1));
        assert!(m.loading_fighter());
        for _ in 0..12 {
            assert!(m.pump_switch(0));
            snap("loading");
        }
        assert!(m.pump_switch(0));
        assert!(!m.loading_fighter());
        assert!(frame().contains("Switched."));
        tap(&mut m, 2);
        snap("returned");
        tap(&mut m, 256);
        snap("music-light");
        assert!(frame().contains("KINGDOM HEARTS"));
        tap(&mut m, 1);
        assert!(!m.tick(1));
        assert_eq!(
            sounds::PLAYED.load(std::sync::atomic::Ordering::SeqCst),
            tracks::SONGS[albums::ALBUMS[38].tracks[8]].0
        );
        drop(m);
        let mut direct = menu::Menu::new().unwrap();
        direct.prime_input(64);
        direct.open_music(true);
        assert!(direct.tick(64));
        assert!(direct.tick(64));
        assert!(frame().contains("KINGDOM HEARTS"));
        assert!(!direct.tick(2));
        std::fs::remove_file(path).unwrap();
    }
    std::fs::write("checks-switch/screens.tsv", log).unwrap();
}

// The library is immutable for a game session. Run this fixture in its own process.
#[test]
#[ignore]
fn custom_selection_plays_exact_id() {
    use game::layout::frame;
    let mut lib = library::Library::stock();
    let first = lib.songs.len();
    for i in 0..10 {
        lib.songs
            .push((0x1234567000 + i, "Demo".into(), format!("Song {i}")));
    }
    lib.albums.insert(
        1,
        library::Group {
            title: "Custom".into(),
            tracks: (first..first + 10).collect(),
            icon: &[],
        },
    );
    assert!(library::CATALOG.set(lib).is_ok());
    unsafe {
        let mut m = menu::Menu::new().unwrap();
        assert!(m.tick(0));
        for key in [256, 16384] {
            assert!(m.tick(key));
            assert!(m.tick(0));
        }
        assert!(frame().contains("Custom"));
        for key in [1, 128, 32768] {
            assert!(m.tick(key));
            assert!(m.tick(0));
        }
        assert!(frame().contains("Song 9"));
        assert!(!m.tick(1));
        assert_eq!(
            sounds::PLAYED.load(std::sync::atomic::Ordering::SeqCst),
            0x1234567009
        );
    }
}

// Separate process because the catalog is deliberately immutable during play.
#[test]
#[ignore]
fn installed_stage_pages() {
    use game::layout::frame;
    use std::{fs, path::PathBuf, time::Duration};
    let mut list = stage_policy::stock();
    let tmp = PathBuf::from("checks-switch/mock.bntx");
    let bytes = include_bytes!("src/preview_header.bin");
    let mut b = vec![0; 135272];
    b[..4096].copy_from_slice(&bytes[..4096]);
    b[135168..].copy_from_slice(&bytes[4096..]);
    fs::write(&tmp, b).unwrap();
    for i in 115..171 {
        list.push(stage_policy::Stage {
            uid: i,
            kind: 3,
            group: i,
            stock: None,
            title: format!("New Stage {i}"),
            art: if i == 170 { None } else { Some(tmp.clone()) },
        });
    }
    assert!(stage_policy::CATALOG.set(list).is_ok());
    unsafe {
        let mut menu = menu::Menu::new().unwrap();
        let tap = |m: &mut menu::Menu, key| {
            assert!(m.tick(key));
            assert!(m.tick(0));
        };
        assert!(menu.tick(0));
        tap(&mut menu, 512);
        for _ in 0..3 {
            tap(&mut menu, 128);
        }
        let mut log = String::new();
        for (count, page) in [(39, 4), (14, 5), (39, 4)] {
            for _ in 0..500 {
                if frame().matches("set_pic_u_mapx_").count() == count {
                    break;
                }
                std::thread::sleep(Duration::from_millis(2));
                assert!(menu.tick(0));
            }
            let rendered = frame();
            assert_eq!(rendered.matches("set_pic_u_mapx_").count(), count);
            assert_eq!(rendered.matches("set_pic_u_zoomx_").count(), 1);
            assert!(rendered.contains(&format!("PAGE  {} / 5", page)));
            log.push_str(&rendered);
            if page == 5 {
                tap(&mut menu, 32768);
                tap(&mut menu, 16384);
                assert!(frame().contains("New Stage 170"));
                assert!(frame().contains("Custom stage"));
                log.push_str(&frame());
                tap(&mut menu, 64);
            } else {
                tap(&mut menu, 128);
            }
        }
        tap(&mut menu, 2);
        assert!(!frame().contains("set_pic_u_mapx_"));
        // Confirm a stage with all 39 custom previews resident. A request
        // cannot escape until both picture bindings have lost their owner.
        tap(&mut menu, 512);
        for _ in 0..3 {
            tap(&mut menu, 128);
        }
        for _ in 0..8 {
            tap(&mut menu, 16384);
        }
        for _ in 0..300 {
            if frame().matches("set_pic_u_mapx_").count() == 39 {
                break;
            }
            std::thread::sleep(Duration::from_millis(2));
            assert!(menu.tick(0));
        }
        assert_eq!(frame().matches("set_pic_u_mapx_").count(), 39);
        assert!(!menu.tick(1));
        for _ in 0..8 {
            assert!(menu.drain_stage().is_none());
        }
        assert_eq!(menu.drain_stage().unwrap().0, 125);
        assert!(menu.drain_stage().is_none());
        fs::write("checks-switch/custom-pages.tsv", log).unwrap();
    }
    fs::remove_file(tmp).unwrap();
}

#[test]
#[ignore]
fn added_costume_review() {
    use costumes::Slot;
    use game::layout::frame;
    let file = std::path::PathBuf::from("checks-switch/preview-fixture.bntx");
    std::fs::write(&file, portrait::sample()).unwrap();
    let mut v = costumes::stock();
    for (f, r) in costumes::FIGHTERS.iter().zip(switch_policy::ROSTER) {
        assert_eq!(f.kind, r.0);
    }
    v[0].push(Slot {
        id: 11,
        image: Some(file.clone()),
    });
    v[0].push(Slot {
        id: 28,
        image: None,
    });
    assert!(costumes::CATALOG.set(v).is_ok());
    unsafe {
        let mut m = menu::Menu::new().unwrap();
        assert!(m.tick(0));
        let tap = |m: &mut menu::Menu, b| {
            assert!(m.tick(b));
            assert!(m.tick(0));
        };
        tap(&mut m, 8);
        tap(&mut m, 1);
        assert!(frame().contains("c00"));
        tap(&mut m, 4096);
        assert!(frame().contains("c28"));
        tap(&mut m, 4096);
        assert!(frame().contains("c11"));
        for _ in 0..100 {
            if frame().contains("set_pic_u_costume_00") {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
            assert!(m.tick(0));
        }
        assert!(frame().contains("set_pic_u_costume_00"), "{}", frame());
        std::fs::write("checks-switch/costume.tsv", frame()).unwrap();
        tap(&mut m, 16384);
        assert!(frame().contains("c28") && !frame().contains("set_pic_u_costume_00"));
        for _ in 0..100 {
            if frame().contains("Preview unavailable") {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
            assert!(m.tick(0));
        }
        assert!(frame().contains("Preview unavailable"));
        tap(&mut m, 1);
        assert!(frame().contains("c00"));
        tap(&mut m, 2);
        assert!(frame().contains("ROSTER"));
    }
    std::fs::remove_file(file).unwrap();
}

#[test]
#[ignore]
fn custom_moveset_pages() {
    use game::layout::frame;
    use movesets::*;
    let file = std::path::PathBuf::from("checks-switch/icon-fixture.bntx");
    std::fs::write(&file, portrait::sample()).unwrap();
    let mut v = vec![];
    for i in 0..43 {
        let route = Mapping {
            base: i,
            start: 103,
            count: 8,
        };
        v.push(Fighter {
            title: format!("Guest {i:02}"),
            key: TAG | i as u64 + 1,
            route,
            slots: vec![costumes::Slot {
                id: 103,
                image: Some(file.clone()),
            }],
            icon: Some(file.clone()),
            reason: if i == 42 { Some("Missing body.") } else { None },
        });
    }
    assert!(LIST.set(v).is_ok());
    let mut log = String::new();
    unsafe {
        let mut m = menu::Menu::new().unwrap();
        assert!(m.tick(0));
        let tap = |m: &mut menu::Menu, b| {
            assert!(m.tick(b));
            assert!(m.tick(0));
        };
        tap(&mut m, 8);
        assert!(frame().contains("ROSTER     1 / 4"));
        tap(&mut m, 4);
        assert!(frame().contains("ROSTER     1 / 2") && frame().contains("Original"));
        tap(&mut m, 4);
        for _ in 0..120 {
            if frame().matches("set_pic_u_echo_").count() == 40 {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
            assert!(m.tick(0));
        }
        assert_eq!(frame().matches("set_pic_u_echo_").count(), 40);
        log += &frame();
        assert!(!frame().contains("set_pic_u_stock_"));
        tap(&mut m, 512);
        assert!(frame().contains("Guest 40") && !frame().contains("Guest 00"));
        tap(&mut m, 8192);
        tap(&mut m, 1);
        assert!(frame().contains("Missing body.") && !m.loading_fighter());
        tap(&mut m, 32768);
        tap(&mut m, 1);
        assert!(frame().contains("c00") && frame().contains("c103"));
        tap(&mut m, 16384);
        assert!(frame().contains("c00"));
        for _ in 0..50 {
            if frame().contains("set_pic_u_costume_00") {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
            assert!(m.tick(0));
        }
        assert!(frame().contains("set_pic_u_costume_00"));
        log += &frame();
        for _ in 0..3 {
            tap(&mut m, 32768)
        }
        assert!(m.tick(1));
        assert!(m.loading_fighter());
        for _ in 0..13 {
            assert!(m.pump_switch(0));
        }
        assert!(!m.loading_fighter());
        assert!(frame().contains("Switched."));
        tap(&mut m, 4);
        assert!(frame().contains("ROSTER     1 / 4") && !frame().contains("set_pic_u_echo_"));
        tap(&mut m, 1);
        assert!(frame().contains("c00") && !frame().contains("c103"));
    }
    std::fs::write("checks-switch/roster.tsv", log).unwrap();
    std::fs::remove_file(file).unwrap();
}
