//! One immutable view per game session. All navigation, labels and playback
//! refer to this same table. A worker reads files, never native game memory.
use std::sync::OnceLock;
pub struct Group {
    pub title: String,
    pub icon: &'static [u8],
    pub tracks: Vec<usize>,
}
pub struct Library {
    pub songs: Vec<(u64, String, String)>,
    pub albums: Vec<Group>,
}
impl Library {
    pub fn stock() -> Self {
        Self {
            songs: crate::tracks::SONGS
                .iter()
                .map(|&(id, g, t)| (id, g.to_owned(), t.to_owned()))
                .collect(),
            albums: crate::albums::ALBUMS
                .iter()
                .map(|a| Group {
                    title: a.title.to_owned(),
                    icon: a.icon,
                    tracks: a.tracks.to_vec(),
                })
                .collect(),
        }
    }
}
pub(crate) static CATALOG: OnceLock<Library> = OnceLock::new();
pub fn library() -> &'static Library {
    CATALOG.get_or_init(Library::stock)
}

#[cfg(not(test))]
mod startup {
    use super::*;
    use crate::discovery::Scan;
    use std::{path::Path, sync::Mutex};
    static SCAN: Mutex<Option<Scan>> = Mutex::new(None);
    // ARCropolis API 1.8+. Older installs and legacy mode may have no
    // preset at all. Confirm the current plugin is known before filtering.
    fn active_filter() -> impl Fn(&Path) -> bool {
        type Enabled = unsafe extern "C" fn(u64) -> bool;
        let mut addr = 0usize;
        let enabled = unsafe {
            skyline::nn::ro::LookupSymbol(&mut addr, b"arcrop_is_mod_enabled\0".as_ptr());
            if addr == 0 {
                None
            } else {
                let f: Enabled = std::mem::transmute(addr);
                f(crate::discovery::hash(
                    "sd:/ultimate/mods/Ultimate Mod Menu",
                ))
                .then_some(f)
            }
        };
        move |path: &Path| {
            enabled.map_or(true, |f| {
                path.to_str()
                    .is_some_and(|s| unsafe { f(crate::discovery::hash(s)) })
            })
        }
    }
    pub fn start() {
        let launched = std::thread::Builder::new()
            .stack_size(1024 * 1024)
            .spawn(|| {
                let (skins, inventory) =
                    crate::costume_scan::scan(Path::new("sd:/ultimate/mods"), active_filter());
                skyline::println!(
                    "[UMM] {} additional costumes",
                    skins.iter().map(|v| v.len() - 8).sum::<usize>()
                );
                let _ = crate::costumes::CATALOG.set(skins);
                let _ = crate::movesets::INVENTORY.set(inventory);
                let scan = Scan::from_root(Path::new("sd:/ultimate/mods"), active_filter());
                *SCAN.lock().unwrap() = Some(scan);
                let stages = crate::stage_scan::discover(
                    Path::new("sd:/ultimate/mods"),
                    active_filter(),
                    true,
                );
                crate::stage::publish(stages);
            });
        if launched.is_err() {
            let _ = CATALOG.set(Library::stock());
            let _ = crate::costumes::CATALOG.set(crate::costumes::stock());
            crate::stage::publish(crate::stage_policy::stock());
        }
    }
    pub fn prepare(registered: impl Fn(u64) -> bool) -> bool {
        if CATALOG.get().is_some() {
            return true;
        }
        let Some(scan) = SCAN.lock().unwrap().take() else {
            return false;
        };
        let ready = scan.finish(registered);
        skyline::println!(
            "[UMM] Match Music: {} tracks, {} albums",
            ready.songs.len(),
            ready.albums.len()
        );
        let _ = CATALOG.set(ready);
        true
    }
}
#[cfg(not(test))]
pub use startup::{prepare, start};
