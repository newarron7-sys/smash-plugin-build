#[path = "src/albums.rs"] mod albums;
#[path = "src/tracks.rs"] mod tracks;
#[path = "src/album_nav.rs"] mod album_nav;
#[path = "src/library.rs"] mod library;
use std::collections::HashSet;
use album_nav::{Selection, TILES, ROWS, COLUMNS};
use albums::ALBUMS;

#[test]
fn native_albums_cover_library() {
    let all: HashSet<_> = (0..tracks::SONGS.len()).collect();
    assert_eq!(ALBUMS[0].tracks.iter().copied().collect::<HashSet<_>>(), all);
    assert_eq!(ALBUMS[1..].iter().flat_map(|a| a.tracks.iter().copied()).collect::<HashSet<_>>(), all);
    assert!(ALBUMS[0].icon.is_empty());
    for album in &ALBUMS[1..] {
        assert!(!album.title.is_empty() && !album.tracks.is_empty());
        assert!(album.icon.starts_with(b"BNTX") && album.icon.windows(4).any(|s| s == b"BRTI"));
        assert_eq!(album.tracks.iter().collect::<HashSet<_>>().len(), album.tracks.len());
    }
    assert_eq!(tracks::SONGS.len(), 1078);
    assert_eq!(ALBUMS.len(), 40);
    assert_eq!(ALBUMS[2].title, "Mario");
}

#[test]
fn every_album_and_song_can_be_reached_and_selected() {
    let mut s = Selection::default();
    for (index, album) in ALBUMS.iter().enumerate() {
        assert_eq!(s.album, index);
        assert_eq!(s.song, 0);
        s.in_album = true;
        for i in 0..album.tracks.len() {
            assert_eq!(s.song, i);
            assert!(tracks::SONGS[album.tracks[s.song]].0 > 0);
            s.navigate(1 << 15);
        }
        assert_eq!(s.song, album.tracks.len() - 1);
        s.in_album = false;
        s.navigate(1 << 14);
    }
    assert_eq!(s.album, ALBUMS.len() - 1);
}

#[test]
fn grid_stick_and_shoulder_pages() {
    let mut s = Selection::default();
    s.navigate(1 << 16);
    assert_eq!(s.album, 0);
    s.navigate(1 << 19);
    assert_eq!(s.album, COLUMNS);
    s.navigate(1 << 7);
    assert_eq!(s.album, TILES + COLUMNS);
    s.navigate(1 << 6);
    s.navigate(1 << 17);
    assert_eq!(s.album, 0);
    s.in_album = true;
    s.navigate(1 << 7);
    assert_eq!(s.song, ROWS);
    s.navigate(1 << 12);
    assert_eq!(s.song, 0);
}

