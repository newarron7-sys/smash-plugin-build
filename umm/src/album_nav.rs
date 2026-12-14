use crate::library::library;

pub const COLUMNS: usize = 5;
pub const TILES: usize = 15;
pub const ROWS: usize = 8;

#[derive(Clone, Copy, Default)]
pub struct Selection {
    pub album: usize,
    pub song: usize,
    pub in_album: bool,
}

impl Selection {
    pub fn navigate(&mut self, buttons: u64) {
        let left = buttons & ((1 << 12) | (1 << 16)) != 0;
        let right = buttons & ((1 << 14) | (1 << 18)) != 0;
        let up = buttons & ((1 << 13) | (1 << 17)) != 0;
        let down = buttons & ((1 << 15) | (1 << 19)) != 0;
        let page = if buttons & (1 << 6) != 0 {
            -1
        } else if buttons & (1 << 7) != 0 {
            1
        } else {
            0
        };
        if self.in_album {
            let count = library().albums[self.album].tracks.len();
            let delta = down as isize - up as isize
                + (right as isize - left as isize + page) * ROWS as isize;
            self.song = self.song.saturating_add_signed(delta).min(count - 1);
        } else {
            let delta = right as isize - left as isize
                + (down as isize - up as isize) * COLUMNS as isize
                + page * TILES as isize;
            let next = self
                .album
                .saturating_add_signed(delta)
                .min(library().albums.len() - 1);
            if self.album != next {
                self.album = next;
                self.song = 0;
            }
        }
    }
}
