//! Only validated top-level pixels from chara_4 enter our own BNTX layout.
//! Never pass a mod's pointer table, mips or relocations to the native parser.
use std::{fs::File, io::Read, path::Path};
pub const CAP: usize = 512 * 1024;
const TEMPLATE: &[u8] = include_bytes!("preview_header.bin");
pub struct Image {
    pub bytes: Vec<u8>,
    pub w: i32,
    pub h: i32,
}
fn read32(b: &[u8], i: usize) -> Option<usize> {
    Some(u32::from_le_bytes(b.get(i..i.checked_add(4)?)?.try_into().ok()?) as usize)
}
pub fn decode(b: &[u8]) -> Option<Image> {
    if b.len() < 4096
        || b.len() > CAP
        || &b[..8] != b"BNTX\0\0\0\0"
        || &b[32..36] != b"NX  "
        || read32(b, 36)? != 1
        || read32(b, 28)? != b.len()
    {
        return None;
    }
    let p = b[..3500].windows(4).position(|s| s == b"BRTI")?;
    let u = |off: usize| read32(b, p + off);
    if b[p + 16..p + 22] != TEMPLATE[512..518]
        || !(1..=12).contains(&b[p + 22])
        || u(44)? != 1
        || u(48)? != 1
    {
        return None;
    }
    let (w, h, bh, fmt) = (u(36)?, u(40)?, u(52)?, u(28)?);
    if !(32..=512).contains(&w) || !(32..=512).contains(&h) || bh > 5 {
        return None;
    }
    let (block, unit) = match fmt {
        0x2001 | 0x2006 | 0x1c01 | 0x1c06 => (4, 16),
        0x1a01 | 0x1a06 => (4, 8),
        0xb01 | 0xb06 => (1, 4),
        _ => return None,
    };
    let pitch = (w.div_ceil(block) * unit).next_multiple_of(64);
    let size = pitch * h.div_ceil(block).next_multiple_of(8 << bh);
    let off = u(112)?;
    if off > 4088 || read32(b, off)? != 4096 || u(80)? < size || size > CAP - 4200 {
        return None;
    }
    let end = 4096 + size;
    let raw = b.get(4096..end)?;
    let mut dst = vec![0; end + 104];
    dst[..4096].copy_from_slice(&TEMPLATE[..4096]);
    dst[4096..end].copy_from_slice(raw);
    dst[end..].copy_from_slice(&TEMPLATE[4096..]);
    for (offset, value) in [
        (24, end),
        (28, end + 104),
        (4088, size + 16),
        (end + 4, end),
        (end + 52, size + 16),
        (524, fmt),
        (532, w),
        (536, h),
        (548, bh),
        (576, size),
    ] {
        dst[offset..offset + 4].copy_from_slice(&(value as u32).to_le_bytes());
    }
    Some(Image {
        bytes: dst,
        w: w as i32,
        h: h as i32,
    })
}
pub fn from_disk(path: &Path) -> Option<Image> {
    let f = File::open(path).ok()?;
    if f.metadata().ok()?.len() > CAP as u64 {
        return None;
    }
    let mut data = Vec::new();
    f.take(CAP as u64 + 1).read_to_end(&mut data).ok()?;
    decode(&data)
}
#[cfg(test)]
pub fn sample() -> Vec<u8> {
    let mut b = vec![0; 135272];
    b[..4096].copy_from_slice(&TEMPLATE[..4096]);
    b[135168..].copy_from_slice(&TEMPLATE[4096..]);
    b
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sanitized_header() {
        let mut b = sample();
        assert_eq!(decode(&b).unwrap().bytes, b);
        b[0x314] = 0xba;
        assert_eq!(decode(&b).unwrap().bytes[0x314], TEMPLATE[0x314]);
        b[608..612].fill(255);
        assert!(decode(&b).is_none());
        assert!(decode(&b[..512]).is_none());
    }
}
