//! Private 44 px Inter masks. No game font IDs, layout tags or global hooks.
use super::{Band, Node};
const DATA: &[u8] = include_bytes!("lettering.bin");
fn word(i: usize) -> usize {
    u16::from_le_bytes([DATA[i], DATA[i + 1]]) as usize
}
#[derive(Clone, Copy)]
struct Glyph {
    left: i32,
    top: i32,
    w: i32,
    h: i32,
    advance: i32,
    pixels: &'static [u8],
}
fn index(c: char) -> Option<usize> {
    let c = if c == '～' { '~' } else { c };
    if c.is_ascii_graphic() || c == ' ' {
        return Some(c as usize - 32);
    }
    let (mut lo, mut hi) = (0, word(0));
    while lo < hi {
        let m = (lo + hi) / 2;
        let v = word(2 + 12 * m);
        match v.cmp(&(c as usize)) {
            std::cmp::Ordering::Less => lo = m + 1,
            std::cmp::Ordering::Greater => hi = m,
            _ => return Some(m),
        }
    }
    None
}
pub(super) fn supported(s: &str) -> bool {
    s.chars().all(|c| index(c).is_some())
}
fn glyph(c: char, bold: bool) -> Glyph {
    let count = word(0);
    let o = 2 + 12 * (index(c).unwrap_or(31) + if bold { count } else { 0 });
    let pos = 2 + 24 * count + word(o + 2) + (word(o + 4) << 16);
    Glyph {
        left: DATA[o + 6] as i8 as i32,
        top: DATA[o + 7] as i8 as i32,
        w: DATA[o + 8] as i32,
        h: DATA[o + 9] as i32,
        advance: word(o + 10) as i32,
        pixels: &DATA[pos..],
    }
}
impl Glyph {
    fn alpha(&self, x: i32, y: i32) -> i32 {
        if (0..self.w).contains(&x) && (0..self.h).contains(&y) {
            self.pixels[(y * self.w + x) as usize] as i32
        } else {
            0
        }
    }
    fn sample(&self, x: i32, y: i32) -> i32 {
        let (a, b) = (x & 255, y & 255);
        let (x, y) = (x >> 8, y >> 8);
        let top = self.alpha(x, y) * (256 - a) + self.alpha(x + 1, y) * a;
        let bot = self.alpha(x, y + 1) * (256 - a) + self.alpha(x + 1, y + 1) * a;
        (top * (256 - b) + bot * b + 32768) >> 16
    }
}
pub(super) fn draw(b: &mut Band, n: &Node, role: &str, s: &str, color: u32) {
    let bold = !matches!(role, "note" | "dim" | "label" | "hint" | "alt");
    let align = match role {
        "val" | "dim" | "on" | "picked" | "changed" => 2,
        "button" | "primary" | "hint" | "center" | "alt" | "tab" | "active" => 1,
        _ => 0,
    };
    let chars: Vec<_> = s.chars().take(240).map(|c| glyph(c, bold)).collect();
    let advance = chars.iter().map(|g| g.advance).sum::<i32>().max(1);
    let size = n.h.min(((n.w - 4) * 44 * 64) / advance).max(1);
    let width = (advance * size + 1408) / 2816;
    let mut cursor = (n.x - width * align / 2) * 256;
    let baseline = n.y * 256 + size * 91;
    let step = 44 * 256 / size;
    for g in chars {
        let x0 = cursor + g.left * size * 256 / 44;
        let y0 = baseline + g.top * size * 256 / 44;
        cursor += g.advance * size * 4 / 44;
        let sx = (x0 >> 8) - 1;
        let sy = (y0 >> 8) - 1;
        let bottom = (sy + g.h * size / 44 + 4).min(b.top + 64);
        let right = (sx + g.w * size / 44 + 4).min(1920);
        for y in sy.max(b.top)..bottom {
            let ty = (y * 256 + 128 - y0) * step / 256 - 128;
            let mut tx = (sx.max(0) * 256 + 128 - x0) * step / 256 - 128;
            for x in sx.max(0)..right {
                let a = g.sample(tx, ty);
                if a != 0 {
                    b.mix(x, y, color, a)
                }
                tx += step;
            }
        }
    }
}
