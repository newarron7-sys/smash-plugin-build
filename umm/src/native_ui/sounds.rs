use super::{
    game::{hash40, layout::*, loading::LoadingList, texture::MemoryTexture},
    Hash40,
};
use crate::{
    album_nav::{Selection, ROWS, TILES},
    library::library,
};

use std::sync::atomic::{AtomicBool, Ordering};
const SCALE: f32 = 0.82;
const CENTER_X: f32 = 339.0;
const CENTER_Y: f32 = 11.0;
pub(super) static SUPPORTED: AtomicBool = AtomicBool::new(false);
const ARCHIVE: Hash40 = Hash40(hash40(
    "ui/layout/menu/colle_sound_test_series/colle_sound_test_series/layout.arc",
));

pub struct Sounds {
    // The layout releases its texture bindings before their owners are dropped.
    cell: Option<LayoutRootCell>,
    textures: Vec<Option<MemoryTexture>>,
    loading: LoadingList,
    pub selection: Selection,
    wait: u16,
    displayed_mode: Option<bool>,
}
unsafe impl Send for Sounds {}

unsafe fn text(view: *mut LayoutViewHandle, name: &[u8], value: &str) -> bool {
    let handle = PaneHandle::get(view, name);
    if handle.text_box().is_null() {
        return false;
    }
    handle.set_plain_text(value);
    true
}

impl Sounds {
    pub unsafe fn new() -> Option<Self> {
        if !SUPPORTED.load(Ordering::Acquire) {
            return None;
        }
        let selection = Selection::default();
        let loading = LoadingList::new()?;
        loading.queue(&ARCHIVE);
        if !loading.contains_file(&ARCHIVE) {
            return None;
        }
        Some(Self {
            cell: None,
            textures: Vec::new(),
            loading,
            selection,
            wait: 0,
            displayed_mode: None,
        })
    }

    unsafe fn emblem(&mut self, view: *mut LayoutViewHandle, album: usize, label_name: &[u8]) {
        let tile = &library().albums[album];
        let handle = PaneHandle::get(view, b"set_rep_ser_pic\0");
        let picture = handle.picture();
        if !tile.icon.is_empty() && !picture.is_null() && self.textures[album].is_none() {
            self.textures[album] = MemoryTexture::create(tile.icon).filter(|t| t.slot_registered());
        }
        let art = self.textures[album].as_ref().filter(|_| !picture.is_null());
        let mode: &[u8] = if art.is_some() {
            b"mark_ser\0"
        } else {
            b"mark_all\0"
        };
        play_animation((*view).payload(), mode, ANIM_FRAME_STILL);
        if let Some(texture) = art {
            texture.bind(picture)
        }
        show_pane(view, b"set_rep_ser_pic\0", art.is_some());
        show_pane(view, label_name, art.is_none());
        if art.is_none() {
            let short = if tile.title.chars().count() > 7 {
                format!("{}…", tile.title.chars().take(6).collect::<String>())
            } else {
                tile.title.clone()
            };
            text(view, label_name, &short);
        }
    }

    unsafe fn grid(&mut self, view: *mut LayoutViewHandle) -> bool {
        let selected = self.selection.album;
        let first = selected / TILES * TILES;
        for slot in 0..30 {
            let key = format!("part_{slot:02}\0");
            let album = first + slot;
            let visible = slot < TILES && album < library().albums.len();
            show_pane(view, key.as_bytes(), visible);
            if !visible {
                continue;
            }
            let Some(mut part) = PartsHandle::get_checked(view, key.as_bytes(), 0) else {
                return false;
            };
            let tile = part.view_handle();
            let highlight: &[u8] = if album == selected {
                b"select_on\0"
            } else {
                b"select_off\0"
            };
            play_animation((*tile).payload(), highlight, ANIM_FRAME_STILL);
            show_pane(tile, b"set_parts_new\0", false);
            show_pane(tile, b"select\0", album == selected);
            self.emblem(tile, album, b"set_txt_rep_ser_all\0");
        }
        true
    }

    unsafe fn songs(&self, view: *mut LayoutViewHandle) -> bool {
        let album = &library().albums[self.selection.album];
        let first = self.selection.song / ROWS * ROWS;
        for slot in 0..11 {
            let key = format!("music_title_{slot:02}\0");
            let position = first + slot;
            let visible = slot < ROWS && position < album.tracks.len();
            show_pane(view, key.as_bytes(), visible);
            if !visible {
                continue;
            }
            let Some(mut part) = PartsHandle::get_checked(view, key.as_bytes(), 0) else {
                return false;
            };
            let row = part.view_handle();
            let highlight: &[u8] = if position == self.selection.song {
                b"select_on\0"
            } else {
                b"select_off\0"
            };
            play_animation((*row).payload(), highlight, ANIM_FRAME_STILL);
            for decoration in [
                b"make_delite\0".as_slice(),
                b"switch_order\0",
                b"set_parts_new\0",
                b"arrange_mark\0",
                b"set_mark_playing_00\0",
                b"set_txt_detail_song_time\0",
            ] {
                show_pane(row, decoration, false)
            }
            show_pane(row, b"mark_select\0", position == self.selection.song);
            text(
                row,
                b"set_txt_detail_s_num_on\0",
                &format!("{}", position + 1),
            );
            let Some(mut title) = PartsHandle::get_checked(row, b"set_parts_text_scroll\0", 0)
            else {
                return false;
            };
            let title = title.view_handle();
            let track = &library().songs[album.tracks[position]].2;
            show_pane(title, b"set_txt_mask\0", false);
            if !text(title, b"set_txt_main\0", track) {
                return false;
            }
        }
        true
    }

    pub unsafe fn refresh(&mut self) -> bool {
        let view = self.cell.as_ref().unwrap().view_handle();
        if view.is_null() {
            return false;
        }
        let album = &library().albums[self.selection.album];
        if self.displayed_mode != Some(self.selection.in_album) {
            if self.displayed_mode.is_none() {
                play_animation((*view).payload(), b"in\0", ANIM_FRAME_STILL);
            }
            let tag: &[u8] = if self.selection.in_album {
                b"music_list\0"
            } else {
                b"ser_list\0"
            };
            play_animation((*view).payload(), tag, ANIM_FRAME_STILL);
            self.displayed_mode = Some(self.selection.in_album);
        }
        if !text(view, b"set_txt_album_nam\0", &album.title) {
            return false;
        }
        text(
            view,
            b"set_txt_song_n\0",
            &format!("{}", album.tracks.len()),
        );
        show_pane(view, b"ser_select_onoff\0", !self.selection.in_album);
        show_pane(view, b"music_title_all\0", self.selection.in_album);
        for n in [
            b"set_song_time\0".as_slice(),
            b"keyhelp\0",
            b"cursor\0",
            b"scr_bg\0",
            b"scr_knob\0",
            b"scr_bg_music_title\0",
            b"scr_knob_music_title\0",
        ] {
            show_pane(view, n, false)
        }
        let Some(mut header) = PartsHandle::get_checked(view, b"set_part_album_image\0", 0) else {
            return false;
        };
        self.emblem(
            header.view_handle(),
            self.selection.album,
            b"set_rep_ser_all\0",
        );
        if self.selection.in_album {
            self.songs(view)
        } else {
            self.grid(view)
        }
    }

    pub fn ready(&self) -> bool {
        self.cell.is_some()
    }

    pub unsafe fn load(&mut self) -> bool {
        if self.textures.is_empty() {
            if !crate::library::prepare(|id| registered(id)) {
                return true;
            }
            self.textures.resize_with(library().albums.len(), || None);
        }
        self.wait += 1;
        if self.wait > 300 {
            return false;
        }
        if !self.loading.is_ready() {
            return true;
        }
        let Some(mut cell) = LayoutRootCell::create() else {
            return false;
        };
        cell.build(&self.loading, &ARCHIVE, 1);
        if cell.handle().is_null() || cell.root().is_null() || cell.view_payload().is_null() {
            return false;
        }
        let Some(view) = cell.view0() else {
            return false;
        };
        view.clear_assign();
        // The stock Sounds panel spans (-292, -540)..(960, 444) around
        // (334, -48). Scale it into the right side of the UMM content area.
        let handle = cell.view_handle();
        let root = PaneHandle::get(handle, b"RootPane\0");
        let Some(pane) = root.pane().as_mut() else {
            return false;
        };
        pane.set_scale(SCALE, SCALE);
        pane.set_translate(CENTER_X - 334.0 * SCALE, CENTER_Y + 48.0 * SCALE);
        drop(root);
        // Keep both scrolling regions inside their masks. Moving the mask
        // itself would expose off-page tiles or cut off the selection.
        for (key, x, y) in [
            (b"scr_item\0".as_slice(), -52., -32.5),
            (b"scr_ctrl_music_title\0", 41., -47.5),
            (b"scr_item_music_title\0", -79., 0.),
            (b"set_part_album_image\0", -168., 518.),
            (b"set_txt_album_nam\0", -53., 519.),
            (b"ser_soung_n_time\0", -152., 0.),
        ] {
            let handle = PaneHandle::get(handle, key);
            let Some(pane) = handle.pane().as_mut() else {
                return false;
            };
            pane.set_translate(x, y);
        }
        cell.set_enable_input(false);
        self.cell = Some(cell);
        if !self.refresh() {
            return false;
        }
        self.cell.as_ref().unwrap().activate(0, 0x2050);
        skyline::println!("[UMM] Sounds album grid ready");
        true
    }
}
#[skyline::from_offset(crate::v1304::o(0x325ce30))]
unsafe fn lookup(db: *const u8, id: u64) -> u64;
#[skyline::from_offset(crate::v1304::o(0x3314bc0))]
unsafe fn native_play(id: u64) -> u32;
unsafe fn registered(id: u64) -> bool {
    if id == 0 || id >> 40 != 0 {
        return false;
    }
    let slot = crate::native_ui::offset_to_addr(0x532f730) as *const *const u8;
    if (*slot).is_null() {
        return false;
    }
    let mgr = *((*slot).add(8) as *const *const u8);
    if mgr.is_null() {
        return false;
    }
    let db = *(mgr.add(0x278) as *const *const u8);
    let tagged = id | 0xd9ffff0000000000;
    !db.is_null() && lookup(db, tagged) != 0
}
pub unsafe fn play(id: u64) -> bool {
    registered(id) && native_play(id | 0xd9ffff0000000000) & 1 != 0
}

pub unsafe fn check_support(base: *const u8) {
    // Unavailable audio or texture helpers disable only the Music tab.
    let mut signatures = 0;
    for &(at, words) in super::guards::SIGNATURES {
        if [0x37a31f0, 0x31110, 0x37a2eb0, 0x37a29c0, 0x379e9d0].contains(&at) {
            if !crate::v1304::same(at, words) {
                return;
            }
            signatures += 1;
        }
    }
    if signatures != 5 {
        return;
    }
    for (at, words) in [
        (0x3314bc0, [0x92481c08, 0xd2fb2009, 0xeb09011f, 0x54000501]),
        (0x325ce30, [0xd10103ff, 0xf90013f3, 0xa9037bfd, 0x9100c3fd]),
    ] {
        if !crate::v1304::same(at, &words) {
            return;
        }
    }
    SUPPORTED.store(true, Ordering::Release);
}
