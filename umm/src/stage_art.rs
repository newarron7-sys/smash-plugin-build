//! Accept only standard, single-image stage previews. Copy the compressed
//! pixel plane into a known container. No pointers or relocation records
//! from another mod enter the native texture parser.
use std::{
    fs::File,
    io::{Read, Seek, SeekFrom},
    path::Path,
};
const TEMPLATE: &[u8] = include_bytes!("preview_header.bin");
fn word(v: &[u8], i: usize) -> Option<u32> {
    Some(u32::from_le_bytes(
        v.get(i..i.checked_add(4)?)?.try_into().ok()?,
    ))
}
pub fn load(path: &Path) -> Option<Vec<u8>> {
    let mut f = File::open(path).ok()?;
    let len = f.metadata().ok()?.len();
    if !(69632..=1048576).contains(&len) {
        return None;
    }
    let mut h = vec![0; 4096];
    f.read_exact(&mut h).ok()?;
    if &h[..8] != b"BNTX\0\0\0\0"
        || &h[32..36] != b"NX  "
        || word(&h, 36)? != 1
        || word(&h, 28)? as u64 != len
    {
        return None;
    }
    let p = h.windows(4).position(|x| x == b"BRTI")?;
    if p > 3500
        || h[p + 16..p + 24] != TEMPLATE[512..520]
        || word(&h, p + 36)? != 512
        || !(256..=320).contains(&word(&h, p + 40)?)
        || word(&h, p + 44)? != 1
        || word(&h, p + 48)? != 1
        || word(&h, p + 52)? != 3
    {
        return None;
    }
    let format = word(&h, p + 28)?;
    let n: usize = match format {
        0x2001 | 0x2006 => 131072,
        0x1a01 | 0x1a06 => 65536,
        _ => return None,
    };
    let offsets = word(&h, p + 112)? as usize;
    if word(&h, offsets)? != 4096 || word(&h, p + 80)? < n as u32 || (4096 + n) as u64 > len {
        return None;
    }
    let mut b = vec![0; 135272];
    b[..4096].copy_from_slice(&TEMPLATE[..4096]);
    b[135168..].copy_from_slice(&TEMPLATE[4096..]);
    b[524..528].copy_from_slice(&format.to_le_bytes());
    b[576..580].copy_from_slice(&(n as u32).to_le_bytes());
    f.seek(SeekFrom::Start(4096)).ok()?;
    f.read_exact(&mut b[4096..4096 + n]).ok()?;
    Some(b)
}
