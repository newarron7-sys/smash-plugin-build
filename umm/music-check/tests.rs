#![cfg(test)]
#![allow(dead_code)]
#[path = "../src/album_nav.rs"]
mod album_nav;
#[path = "../src/albums.rs"]
mod albums;
#[path = "../src/discovery.rs"]
mod discovery;
#[path="../src/stage_policy.rs"] mod stage_policy;
#[path="../src/stage_scan.rs"] mod stage_scan;
#[path="../src/stage_art.rs"] mod stage_art;
mod stage_tests;
#[path="../src/costumes.rs"] mod costumes;
#[path="../src/movesets.rs"] mod movesets;
#[path="../src/switch_policy.rs"] mod switch_policy;
mod roster_tests;
#[path="../src/portrait.rs"] mod portrait;
#[path="../src/costume_scan.rs"] mod costume_scan;
mod costume_tests;
#[path = "../src/library.rs"]
mod library;
#[path = "../src/music_keys.rs"]
mod music_keys;
#[path = "../src/tracks.rs"]
mod tracks;
use discovery::Scan;
use std::{collections::BTreeSet, fs, path::PathBuf};

struct Temp(PathBuf);
impl Temp {
    fn new(tag: &str) -> Self {
        let path =
            std::env::temp_dir().join(format!("umm-music-test-{tag}-{}", std::process::id()));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
    fn put(&self, s: &str, data: &str) {
        let p = self.0.join(s);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, data).unwrap();
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn validate(lib: &library::Library) {
    let mut all = BTreeSet::new();
    for group in &lib.albums {
        assert!(!group.tracks.is_empty());
        let mut seen = BTreeSet::new();
        for &i in &group.tracks {
            let (id, _, title) = &lib.songs[i];
            assert!(!title.is_empty() && *id > 0 && id >> 40 == 0);
            assert!(seen.insert(*id));
            all.insert(i);
        }
    }
    assert_eq!(lib.albums[0].tracks.len(), lib.songs.len());
    assert_eq!(all.len(), lib.songs.len());
    assert_eq!(
        lib.songs.iter().map(|s| s.0).collect::<BTreeSet<_>>().len(),
        lib.songs.len()
    );
}
#[test]
fn empty_or_malformed() {
    let t = Temp::new("bad");
    t.put(
        "disabled/database/bgm.json",
        r#"{"bgm_database_entries":[{"ui_bgm_id":"ui_bgm_inactive","name_id":"inactive"}]}"#,
    );
    t.put("bad/database/broken.json", "{\"bgm_database_entries\":[");
    t.put("bad/ui/message/msg_bgm.xmsbt", "<xmsbt><entry>");
    t.put(
        ".off/database/inactive.json",
        r#"{"bgm_database_entries":[{"ui_bgm_id":"ui_bgm_disabled","name_id":"disabled"}]}"#,
    );
    let lib = Scan::from_root(&t.0, |f| !f.ends_with("disabled")).finish(|_| true);
    validate(&lib);
    assert_eq!(lib.songs.len(), 1078);
    assert_eq!(lib.albums.len(), 40);
}
#[test]
fn merge_and_filter() {
    let t = Temp::new("merge");
    let data = r#"{"bgm_database_entries":[
 {"ui_bgm_id":"ui_bgm_demo","name_id":"demo","ui_gametitle_id":"ui_gametitle_test"},
 {"ui_bgm_id":"ui_bgm_duplicate","name_id":"different","is_selectable_original":false},
 {"ui_bgm_id":"ui_bgm_missing","name_id":"bad"},
 {"ui_bgm_id":"ui_bgm_hidden","stream_set_id":"set_hidden"},
 {"ui_bgm_id":"ui_bgm_song2","name_id":"second","ui_gametitle_id":"ui_gametitle_mariobros"}]}"#;
    t.put("one/database/song.json", data);
    t.put("two/database/duplicate.json", data);
    t.put("one/database/album.json",r#"{"gametitle_database_entries":[{"ui_gametitle_id":"ui_gametitle_test","ui_series_id":"ui_series_demo","name_id":"demo"}],"series_database_entries":[{"ui_series_id":"ui_series_demo","name_id":"demo","disp_order_sound":42}]}"#);
    t.put(
        "two/ui/message/msg_bgm.xmsbt",
        r#"<xmsbt><entry label="bgm_title_demo"><text>Z &amp; 🎵</text></entry></xmsbt>"#,
    );
    t.put(
        "one/ui/message/msg_title.xmsbt",
        r#"<xmsbt><entry label="tit_series_snd_demo"><text>My series</text></entry></xmsbt>"#,
    );
    let lib = Scan::from_root(&t.0, |f| !f.ends_with("disabled"))
        .finish(|id| id != discovery::hash("ui_bgm_missing"));
    validate(&lib);
    assert_eq!(lib.songs.len(), 1080);
    assert_eq!(lib.albums[1].title, "Custom");
    assert_eq!(lib.albums[1].tracks.len(), 2);
    let a = lib.albums.iter().find(|a| a.title == "My series").unwrap();
    assert_eq!(lib.songs[a.tracks[0]].2, "Z & 🎵");
    assert!(lib
        .albums
        .iter()
        .find(|a| a.title == "Mario")
        .unwrap()
        .tracks
        .iter()
        .any(|&i| lib.songs[i].2 == "second"));
    assert_eq!(lib.songs[a.tracks[0]].0, discovery::hash("ui_bgm_demo"));
}
#[test]
fn prc_and_replacement() {
    let t = Temp::new("prc");
    t.put("music/ui/param/database/ui_bgm_db.prcxml",r#"<struct><list hash="db_root"><struct index="0"><hash40 hash="ui_bgm_id">ui_bgm_new</hash40><string hash="name_id">new_track</string></struct></list></struct>"#);
    let (uid, name, _) = music_keys::TITLES[0];
    t.put(
        "replace/ui/message/msg_bgm.xmsbt",
        &format!(r#"<xmsbt><entry label="bgm_title_{name}"><text>Replaced</text></entry></xmsbt>"#),
    );
    let lib = Scan::from_root(&t.0, |f| !f.ends_with("disabled")).finish(|_| true);
    validate(&lib);
    assert_eq!(lib.songs.len(), 1079);
    assert_eq!(lib.albums[1].tracks.len(), 2);
    assert_eq!(lib.songs.iter().find(|s| s.0 == uid).unwrap().2, "Replaced");
}
#[test]
fn optional_local_pack() {
    let Some(folder) = std::env::var_os("UMM_TEST_MODS") else {
        return;
    };
    let result = Scan::from_root(&PathBuf::from(folder), |_| true).finish(|_| true);
    validate(&result);
    assert!(library::CATALOG.set(result).is_ok());
    let result = library::library();
    let mut cursor = album_nav::Selection::default();
    for (a, group) in result.albums.iter().enumerate() {
        assert_eq!(cursor.album, a);
        cursor.in_album = true;
        for (t, &idx) in group.tracks.iter().enumerate() {
            assert_eq!(cursor.song, t);
            let selected = &result.albums[cursor.album];
            assert_eq!(
                result.songs[selected.tracks[cursor.song]].0,
                result.songs[idx].0
            );
            cursor.navigate(1 << 15);
        }
        cursor.in_album = false;
        cursor.navigate(1 << 14);
    }
    println!(
        "{} tracks. Albums: {:?}",
        result.songs.len(),
        result
            .albums
            .iter()
            .map(|g| (&g.title, g.tracks.len()))
            .collect::<Vec<_>>()
    );
    assert!(result.songs.len() > 1078);
    if let Some(save) = std::env::var_os("UMM_TEST_OUTPUT") {
        fs::write(save, serde_json::to_vec(&result.songs).unwrap()).unwrap();
    }
}
