use super::super::sounds::{self, Sounds};
use super::{Menu, Scene};
use crate::{
    album_nav::{Selection, ROWS, TILES},
    library::library,
};
use std::sync::Mutex;

static LAST: Mutex<Selection> = Mutex::new(Selection {
    album: 0,
    song: 0,
    in_album: false,
});

pub(super) struct Music {
    browser: Option<Sounds>,
    return_page: u8,
    direct: bool,
    unavailable: bool,
}

impl Menu {
    pub(crate) unsafe fn open_music(&mut self, direct: bool) {
        let mut browser = Sounds::new();
        if let Some(picker) = &mut browser {
            picker.selection = *LAST.lock().unwrap();
            picker.selection.in_album = false;
        }
        self.music = Some(Music {
            browser,
            return_page: self.page,
            direct,
            unavailable: false,
        });
        self.page = 4;
        self.editing = false;
        self.refresh();
    }

    pub(super) unsafe fn music_input(&mut self, edge: u64, direction: u64) -> bool {
        let music = self.music.as_mut().unwrap();
        let back = edge & 2 != 0;
        if back && !music.browser.as_ref().is_some_and(|b| b.selection.in_album) {
            let close = music.direct;
            self.page = music.return_page;
            self.music = None;
            if !close {
                self.refresh();
            }
            return !close;
        }
        let Some(picker) = &mut music.browser else {
            return true;
        };
        if !picker.ready() {
            if !picker.load() {
                music.browser = None;
            } else if !picker.ready() {
                return true;
            }
            self.refresh();
            return true;
        }

        let selection = &mut picker.selection;
        if back {
            selection.in_album = false;
        } else if edge & 1 != 0 {
            if selection.in_album {
                let track = library().albums[selection.album].tracks[selection.song];
                if sounds::play(library().songs[track].0) {
                    return false;
                }
                music.unavailable = true;
                self.refresh();
                return true;
            }
            selection.in_album = true;
        } else {
            let old = (selection.album, selection.song);
            selection.navigate(direction);
            if old == (selection.album, selection.song) {
                return true;
            }
        }
        music.unavailable = false;
        *LAST.lock().unwrap() = *selection;
        if !picker.refresh() {
            music.browser = None;
        }
        self.refresh();
        true
    }
}

// Long unbroken custom names must fit the same panes as stock titles.
fn lines_for(text: &str, width: usize) -> Vec<String> {
    let mut result = Vec::new();
    for line in crate::dashboard::wrap(text, width) {
        let mut part = String::new();
        let mut count = 0;
        for c in line.chars() {
            if count == width {
                result.push(std::mem::take(&mut part));
                count = 0;
            }
            part.push(c);
            count += 1;
        }
        if !part.is_empty() {
            result.push(part);
        }
    }
    result
}

impl Music {
    pub(super) fn draw(&self, s: &mut Scene) {
        let back = if self.direct { "Pause" } else { "Back" };
        let Some(browser) = self.browser.as_ref().filter(|b| b.ready()) else {
            let status = if self.browser.is_some() {
                "Loading albums..."
            } else {
                "Music library unavailable"
            };
            s.txt("center", 960, 526, 1600, 43, status);
            s.footer(&[("B", back)]);
            return;
        };
        let Selection {
            album,
            song,
            in_album,
        } = browser.selection;
        let group = &library().albums[album];
        let count = group.tracks.len();
        let (index, total, per_page) = if in_album {
            (song, count, ROWS)
        } else {
            (album, library().albums.len(), TILES)
        };
        let page = index / per_page + 1;
        let pages = total.div_ceil(per_page);
        s.txt(
            "sect",
            108,
            186,
            620,
            26,
            if in_album {
                "SELECTED TRACK"
            } else {
                "SELECTED ALBUM"
            },
        );
        let chosen = &library().songs[group.tracks[song]];
        let title = if in_album { &chosen.2 } else { &group.title };
        let lines = lines_for(title, 22);
        let size = if lines.len() > 3 { 34 } else { 41 };
        for (i, line) in lines.iter().take(5).enumerate() {
            s.txt("title", 108, 257 + i as i32 * 48, 647, size, line);
        }
        let detail = if in_album {
            format!("Track {} of {count}", song + 1)
        } else {
            format!("{count} {}", if count == 1 { "track" } else { "tracks" })
        };
        s.txt(
            "note",
            108,
            276 + lines.len().min(5) as i32 * 48,
            640,
            29,
            &detail,
        );
        s.block("rule", 108, 558, 617, 2);
        if in_album {
            s.txt(
                "sect",
                108,
                618,
                600,
                25,
                if self.unavailable {
                    "TRACK UNAVAILABLE"
                } else {
                    "FROM"
                },
            );
            for (i, line) in lines_for(&chosen.1, 34).iter().take(3).enumerate() {
                s.txt("note", 108, 672 + i as i32 * 37, 640, 28, line);
            }
        } else {
            s.txt("sect", 108, 611, 610, 25, "IN THIS ALBUM");
            for (i, &track) in group.tracks.iter().take(3).enumerate() {
                let title = &library().songs[track].2;
                let mut sample = title.chars().take(32).collect::<String>();
                if sample.len() < title.len() {
                    sample.push_str("...");
                }
                s.txt("note", 108, 661 + i as i32 * 46, 640, 26, &sample);
            }
        }
        s.txt(
            "label",
            108,
            867,
            320,
            28,
            &format!("Page {page} of {pages}"),
        );
        if !in_album {
            s.txt(
                "dim",
                725,
                867,
                274,
                26,
                &format!("{} / {total}", index + 1),
            );
        }
        s.block("track", 108, 910, 617, 7);
        s.block("mark", 108, 910, (617 * page / pages).max(3) as i32, 7);
        s.footer(&[
            ("A", if in_album { "Play" } else { "Open" }),
            ("L/R", "Page"),
            ("B", if in_album { "Albums" } else { back }),
        ]);
    }
}
