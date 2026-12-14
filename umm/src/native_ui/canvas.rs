//! Opaque, independently cached bands, behind the game's stock and preview art.
//! Only render on screen changes. Two pixels of overscan on both edges keep
//! bilinear samples continuous across the 60 px joins.
use super::{
    design::{Node, Scene, Theme},
    with_nul, LayoutViewHandle, PaneHandle,
};
use crate::native_ui::{game::texture::MemoryTexture, sounds};
use std::sync::atomic::Ordering;
#[path = "lettering.rs"]
mod lettering;
const WIDTH: usize = 1920;
const HEIGHT: usize = 64;
const COUNT: usize = 18;
const SIZE: usize = WIDTH * HEIGHT * 4;
const HEADER: &[u8] = include_bytes!("../preview_header.bin");
pub(super) struct Band {
    top: i32,
    p: Vec<u32>,
}
impl Band {
    fn new(i: usize, base: u32) -> Self {
        Self {
            top: i as i32 * 60 - 2,
            p: vec![base; WIDTH * HEIGHT],
        }
    }
    fn mix(&mut self, x: i32, y: i32, c: u32, a: i32) {
        let dst = &mut self.p[((y - self.top) * 1920 + x) as usize];
        let a = a as u32;
        let mix =
            |s: u32| ((((*dst >> s) & 255) * (255 - a) + ((c >> s) & 255) * a + 127) / 255) << s;
        *dst = mix(0) | mix(8) | mix(16)
    }
    fn rect(&mut self, l: i32, y: i32, w: i32, h: i32, r: i32, c: u32) {
        let t = y - h / 2;
        let r = r.min(h / 2).min(w / 2);
        for j in self.top.max(t)..(t + h).min(self.top + 64) {
            let dy = (r - 1 - (j - t).min(t + h - 1 - j)) as f32 + 0.5;
            let cut = if dy > 0. {
                r as f32 - ((r * r) as f32 - dy * dy).sqrt()
            } else {
                0.
            };
            let q = cut.ceil() as i32;
            let (a, b) = ((l + q).max(0), (l + w - q).min(1920));
            let offset = ((j - self.top) * 1920) as usize;
            if b > a {
                self.p[offset + a as usize..offset + b as usize].fill(c);
            }
            if q > 0 {
                let alpha = ((q as f32 - cut) * 255.) as i32;
                for x in [l + q - 1, l + w - q] {
                    if (0..1920).contains(&x) {
                        self.mix(x, j, c, alpha)
                    }
                }
            }
        }
    }
    fn paint(&mut self, n: &Node, pal: Theme) {
        let role = n.key[10..].rsplit_once('_').unwrap().0;
        let color = pal.color(if role == "alt" && n.w >= 156 {
            "pick"
        } else {
            role
        });
        if let Some(s) = &n.text {
            lettering::draw(self, n, role, s, color);
            return;
        }
        if role == "base" {
            return;
        }
        if matches!(role, "chip" | "main") {
            if n.h == 50 {
                self.rect(n.x - n.w / 2 - 25, n.y, n.w + 50, 50, 19, color);
            }
            return;
        }
        if role == "track" && n.h == 140 {
            self.rect(n.x - 70, n.y, 140, 140, 23, 0x18243a);
            return;
        }
        if role == "track" && n.h == 26 {
            let id = (n.y - 241) / 87;
            if let Some(&theme) = Theme::ALL.get(id as usize) {
                self.rect(
                    n.x - 15,
                    n.y,
                    30,
                    30,
                    15,
                    if theme == Theme::Black {
                        0x797979
                    } else {
                        0x5e6672
                    },
                );
                self.rect(
                    n.x - 12,
                    n.y,
                    24,
                    24,
                    12,
                    match theme {
                        Theme::Light => 0xffffff,
                        Theme::Black => 0,
                        _ => theme.color("focus"),
                    },
                );
            }
            return;
        }
        let r = match role {
            "card" => 20,
            "badge" => 16,
            "row" | "focus" | "edit" => 11,
            _ => 0,
        };
        self.rect(n.x - n.w / 2, n.y, n.w, n.h, r, color);
    }
    // RGBA8 sRGB, Tegra X1 block-linear, 8 GOBs high, 16 pixels wide.
    fn texture(&self) -> Vec<u8> {
        let end = 4096 + SIZE;
        let mut b = vec![0; end + 104];
        b[..4096].copy_from_slice(&HEADER[..4096]);
        b[end..].copy_from_slice(&HEADER[4096..]);
        for (pos, v) in [
            (24, end),
            (28, end + 104),
            (4088, SIZE + 16),
            (end + 4, end),
            (end + 52, SIZE + 16),
            (524, 0xb06),
            (532, WIDTH),
            (536, HEIGHT),
            (548, 3),
            (576, SIZE),
        ] {
            b[pos..pos + 4].copy_from_slice(&(v as u32).to_le_bytes());
        }
        for (y, row) in self.p.chunks_exact(WIDTH).enumerate() {
            let dy = 4096 + (y / 8) * 512 + (y % 8 / 2) * 64 + (y % 2) * 16;
            for (x, &rgb) in row.iter().enumerate() {
                let offset =
                    dy + (x / 16) * 4096 + (x % 16 / 8) * 256 + (x % 8 / 4) * 32 + (x % 4) * 4;
                b[offset..offset + 4].copy_from_slice(&[
                    (rgb >> 16) as u8,
                    (rgb >> 8) as u8,
                    rgb as u8,
                    255,
                ]);
            }
        }
        b
    }
}
fn external(n: &Node) -> bool {
    n.key.starts_with("set_pic_u_") || n.text.as_deref().is_some_and(|s| !lettering::supported(s))
}
// Index suffixes only identify fallback panes. Reassigning one does not
// change the pixels of the other rows below the cursor.
fn signature(n: &Node) -> (&str, i32, i32, i32, i32, Option<&str>) {
    (
        &n.key[..n.key.len() - 3],
        n.x,
        n.y,
        n.w,
        n.h,
        n.text.as_deref(),
    )
}
fn overlaps(n: &Node, i: usize) -> bool {
    let half = if n.text.is_some() { n.h } else { (n.h + 1) / 2 };
    let t = i as i32 * 60 - 2;
    n.y - half < t + 64 && n.y + half >= t
}
fn render(i: usize, pal: Theme, nodes: &[Node]) -> Band {
    let mut b = Band::new(i, pal.color("base"));
    for text in [false, true] {
        for n in nodes
            .iter()
            .filter(|n| n.text.is_some() == text && overlaps(n, i))
        {
            b.paint(n, pal);
        }
    }
    b
}
#[derive(Default)]
pub(super) struct Canvas {
    previous: Vec<Node>,
    theme: Option<Theme>,
    live: Vec<Option<MemoryTexture>>,
    retired: Vec<(u8, MemoryTexture)>,
    failed: bool,
}
impl Canvas {
    // Called only after the native layout and all its pictures are gone.
    pub fn drain_after_close(&mut self, budget: &mut usize) {
        while *budget > 0 {
            if self.retired.pop().is_some() {
                *budget -= 1;
                continue;
            }
            match self.live.pop() {
                Some(Some(_)) => *budget -= 1,
                Some(None) => {}
                None => break,
            }
        }
    }
    pub fn advance(&mut self) {
        self.retired.retain_mut(|(ttl, _)| {
            *ttl -= 1;
            *ttl != 0
        });
    }
    pub unsafe fn present(&mut self, view: *mut LayoutViewHandle, scene: &mut Scene, theme: Theme) {
        if self.failed || !sounds::SUPPORTED.load(Ordering::Acquire) {
            return;
        }
        let (mut keep, content): (Vec<Node>, Vec<Node>) = std::mem::take(&mut scene.nodes)
            .into_iter()
            .partition(external);
        self.live.resize_with(COUNT, || None);
        let mut updates = vec![];
        for i in 0..COUNT {
            let key = format!("set_pic_u_band_{i:02}");
            let changed = self.theme != Some(theme)
                || !self
                    .previous
                    .iter()
                    .filter(|n| overlaps(n, i))
                    .map(signature)
                    .eq(content.iter().filter(|n| overlaps(n, i)).map(signature));
            if changed {
                let pic = PaneHandle::get(view, &with_nul(&key)).picture();
                let tex = if pic.is_null() {
                    None
                } else {
                    MemoryTexture::create(&render(i, theme, &content).texture())
                        .filter(|t| t.slot_registered())
                };
                let Some(tex) = tex else {
                    // Keep all old bindings alive through layout destruction.
                    // Switch the whole menu to its native pane fallback.
                    self.failed = true;
                    scene.nodes = content;
                    scene.nodes.extend(
                        keep.into_iter()
                            .filter(|n| !n.key.starts_with("set_pic_u_band_")),
                    );
                    skyline::println!("[UMM] Falling back to native dashboard.");
                    return;
                };
                updates.push((i, tex));
            }
            keep.push(Node {
                key,
                x: 960,
                y: i as i32 * 60 + 30,
                w: 1920,
                h: 60,
                text: None,
            });
        }
        for (i, tex) in updates {
            let h = PaneHandle::get(view, &with_nul(&format!("set_pic_u_band_{i:02}")));
            tex.bind(h.picture());
            if let Some(old) = self.live[i].replace(tex) {
                self.retired.push((3, old))
            }
        }
        self.previous = content;
        self.theme = Some(theme);
        scene.nodes = keep;
    }
}

#[cfg(test)]
thread_local! {pub(crate) static TEST_BIND:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn private_text_and_binding() {
        assert!(lettering::supported("Café • Pokémon… 1.25x – 100%"));
        assert!(!lettering::supported("曲名"));
        let mut canvas = Canvas::default();
        let v = std::ptr::NonNull::dangling().as_ptr();
        for attempt in 0..3 {
            let mut s = Scene::new(Theme::Dark, 0, true, false);
            s.txt(
                "title",
                128,
                220,
                400,
                33,
                if attempt == 2 { "Damage" } else { "Scale" },
            );
            s.txt("note", 128, 400, 400, 32, "曲名");
            s.stock(2, 900, 240, 72);
            unsafe { canvas.present(v, &mut s, Theme::Dark) }
            assert_eq!(s.nodes.len(), 20);
            assert_eq!(s.nodes.iter().filter(|n| n.text.is_some()).count(), 1);
            assert_eq!(
                s.nodes
                    .iter()
                    .filter(|n| n.key.starts_with("set_pic_u_band_"))
                    .count(),
                18
            );
            if attempt != 2 {
                assert!(canvas.retired.is_empty())
            } else {
                assert_eq!(canvas.retired.len(), 2)
            }
        }
        for _ in 0..3 {
            canvas.advance();
        }
        assert!(canvas.retired.is_empty());
    }
    #[test]
    fn band_pixels_and_edges() {
        let mut s = Scene::new(Theme::Dark, 0, true, false);
        s.txt("title", 100, 120, 600, 49, "Fighter 02 / Costume");
        let a = render(1, Theme::Dark, &s.nodes);
        let b = render(2, Theme::Dark, &s.nodes);
        assert_eq!(&a.p[60 * WIDTH..], &b.p[..4 * WIDTH]);
        assert!(a.p[60 * WIDTH..]
            .iter()
            .any(|&x| x == Theme::Dark.color("title")));
        let buf = a.texture();
        let at = |i: usize| u32::from_le_bytes(buf[i..i + 4].try_into().unwrap()) as usize;
        assert_eq!(at(28), buf.len());
        assert_eq!(at(524), 0xb06);
        assert_eq!((at(532), at(536), at(548)), (1920, 64, 3));
        assert_eq!(at(24), buf.len() - 104);
        for pos in 0..WIDTH * HEIGHT {
            let o = pos * 4;
            let x = (o / 4096) * 16 + (o >> 8 & 1) * 8 + (o >> 5 & 1) * 4 + (o >> 2 & 3);
            let y = (o >> 9 & 7) * 8 + (o >> 6 & 3) * 2 + (o >> 4 & 1);
            let c = a.p[y * WIDTH + x];
            assert_eq!(
                &buf[o + 4096..o + 4100],
                &[(c >> 16) as u8, (c >> 8) as u8, c as u8, 255]
            );
        }
    }
}
#[cfg(test)]
pub(super) fn capture(scene: &Scene, theme: Theme) {
    let Ok(dir) = std::env::var("UMM_CAPTURE") else {
        return;
    };
    let title = scene
        .nodes
        .iter()
        .find(|n| n.x == 506 && n.y == 53)
        .and_then(|n| n.text.as_deref())
        .unwrap_or("Other");
    let has = |k: &str| scene.nodes.iter().any(|n| n.text.as_deref() == Some(k));
    if title == "Match Music" && !has("ALBUMS") && !has("TRACKS") {
        return;
    }
    let title = if has("PLAYER TOOLS") {
        "Tools"
    } else if has("TRACKS") {
        "Tracks"
    } else if has("COSTUME PREVIEW") {
        "Review"
    } else {
        title
    };
    let path = std::path::Path::new(&dir).join(format!("{}-{}.rgb", theme.label(), title));
    if path.exists() {
        return;
    }
    let mut bytes = Vec::new();
    let mut nodes = scene.nodes.clone();
    nodes.retain(|n| !external(n));
    for i in 0..COUNT {
        let b = render(i, theme, &nodes);
        for &c in &b.p[2 * WIDTH..62 * WIDTH] {
            bytes.extend_from_slice(&[(c >> 16) as u8, (c >> 8) as u8, c as u8]);
        }
    }
    let mut art = String::new();
    for n in scene.nodes.iter().filter(|n| external(n)) {
        art.push_str(&format!("{}\t{}\t{}\t{}\t{}\n", n.key, n.x, n.y, n.w, n.h));
    }
    std::fs::write(path.with_extension("layers"), art).unwrap();
    std::fs::write(path, bytes).unwrap();
}
