//! Smash 13.0.4 support for a plugin written against 13.0.5.
//!
//! Every offset in this source is still the 13.0.5 value; `o()` turns it into the 13.0.4 one.
//! The shift between the two executables comes from ARCropolis' tools/addresses.toml (commit
//! fafcfea), which records 69 addresses for both versions:
//!   - code up to 0x1af90b0 (13.0.5) has not moved;
//!   - from 0x235cb00 to 0x2363730 it moved by 0x450;
//!   - from 0x323b9e0 to the end of the code it moved by 0x5b0;
//!   - read-only data and data moved by 0x1000.
//! Between those ranges, the shift is 0 or 0x450, then 0x450 or 0x5b0: those addresses are
//! resolved at boot by checking the code that 13.0.5 has there (CLUSTERS) at both places.
//! Instruction checks tolerate the PC-relative instructions (B, BL, ADRP) whose encoding changes
//! when code and target moved by different amounts.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

const UNKNOWN: usize = usize::MAX;

/// Ambiguous 13.0.5 ranges, each checked with the 13.0.5 code UMM itself verifies there.
static CLUSTERS: &[(usize, usize, &[usize], &[(usize, &[u32])])] = &[
    (0x1b7c000, 0x1b7e000, &[0, 0x450], &[
        (0x1b7d014, &[0x321e03e3, 0xaa1603e1, 0x2a1703e2, 0x93407f1a]),
        (0x1b7d0f8, &[0x321f03e3, 0xaa1503e1, 0x2a1603e2, 0x945b088b]),
    ]),
    (0x2098000, 0x209a000, &[0, 0x450], &[
        (0x2098ee0, &[0xf9406400, 0xf9400008, 0xf940f904, 0x12000063]),
        (0x2098fc0, &[0xf9406400, 0xf9400008, 0xf9412904, 0x12000042]),
        (0x2099010, &[0xf9406400, 0xf9400008, 0xf9414103, 0xd61f0060]),
    ]),
    (0x20c9000, 0x20cb000, &[0, 0x450], &[
        (0x20c9e80, &[0xf9400408, 0xb940d900, 0xd65f03c0]),
    ]),
    (0x2607000, 0x2608000, &[0x450, 0x5b0], &[
        (0x26074e0, &[0xf0016908, 0xf944e900, 0xb940b262, 0xaa1303e1]),
        (0x2607708, &[0xf9001008, 0xf9400008, 0xf9402d08, 0xd63f0100]),
    ]),
    (0x3152000, 0x3154000, &[0x450, 0x5b0], &[
        (0x3152fdc, &[0xf9479d13, 0x39408268, 0x35000228, 0xf9400ab4]),
        (0x3152fec, &[0xaa1303e0, 0x9421ba94, 0xb4000174, 0xf9401676]),
        (0x3153010, &[0x910042c0, 0x9100a3e1, 0x910023e2, 0x97cb131d]),
        (0x3153020, &[0xaa1303e0, 0x9421ba8b, 0x9100e6a0, 0x940000a1]),
        (0x31537d4, &[0xf9479d13, 0x39408268, 0x35000228, 0xf9400694]),
        (0x31537e4, &[0xaa1303e0, 0x9421b896, 0xb4000174, 0xf9401676]),
        (0x3153808, &[0x910042c0, 0x9100a3e1, 0x910023e2, 0x97cb111f]),
        (0x3153818, &[0xaa1303e0, 0x9421b88d, 0x394002a8, 0x35000a88]),
    ]),
];
static RESOLVED: [AtomicUsize; 5] = [
    AtomicUsize::new(UNKNOWN),
    AtomicUsize::new(UNKNOWN),
    AtomicUsize::new(UNKNOWN),
    AtomicUsize::new(UNKNOWN),
    AtomicUsize::new(UNKNOWN),
];

static REPORT: Mutex<String> = Mutex::new(String::new());

pub fn note(line: &str) {
    if let Ok(mut r) = REPORT.lock() {
        if r.len() < 16 * 1024 {
            r.push_str(line);
            r.push('\n');
        }
    }
    skyline::println!("[UMM 13.0.4] {}", line);
}

/// Boot report, written once: sd:/ultimate/ultimate_mod_menu_1304.txt
pub fn write_report(ok: bool) {
    let text = REPORT.lock().map(|r| r.clone()).unwrap_or_default();
    let _ = std::fs::write(
        "sd:/ultimate/ultimate_mod_menu_1304.txt",
        format!("UMM 2.3.3 port 13.0.4 : {}\n{}", if ok { "OK" } else { "DESACTIVE" }, text),
    );
}

fn cluster(x: usize) -> Option<usize> {
    CLUSTERS.iter().position(|c| (c.0..c.1).contains(&x))
}

/// Candidate shifts for a 13.0.5 address (never resolves, so it is safe inside checks).
fn deltas(x: usize) -> &'static [usize] {
    const D0: &[usize] = &[0];
    const D450: &[usize] = &[0x450];
    const D5B0: &[usize] = &[0x5b0];
    const D1000: &[usize] = &[0x1000];
    const B: &[usize] = &[0, 0x450];
    const D: &[usize] = &[0x450, 0x5b0];
    if let Some(i) = cluster(x) {
        return match RESOLVED[i].load(Ordering::Acquire) {
            0 => D0,
            0x450 => D450,
            0x5b0 => D5B0,
            _ => CLUSTERS[i].2,
        };
    }
    match x {
        0..=0x1af90ff => D0,
        0x1af9100..=0x235caff => B,
        0x235cb00..=0x23637ff => D450,
        0x2363800..=0x323b9df => D,
        0x323b9e0..=0x3ffffff => D5B0,
        _ => D1000,
    }
}

fn text() -> usize {
    unsafe { skyline::hooks::getRegionAddress(skyline::hooks::Region::Text) as usize }
}

/// 13.0.5 offset -> 13.0.4 offset.
pub fn o(x: usize) -> usize {
    if let Some(i) = cluster(x) {
        let mut d = RESOLVED[i].load(Ordering::Acquire);
        if d == UNKNOWN {
            d = resolve(i);
        }
        return x.wrapping_sub(d);
    }
    x - deltas(x)[0]
}

fn resolve(i: usize) -> usize {
    let (lo, _, cands, sigs) = CLUSTERS[i];
    let ok: Vec<usize> = cands
        .iter()
        .copied()
        .filter(|&d| sigs.iter().all(|&(at, w)| unsafe { matches_at(at, at - d, w) }))
        .collect();
    let d = if ok.len() == 1 { ok[0] } else { cands[0] };
    if ok.len() != 1 {
        note(&format!("zone {:#x} : decalage introuvable ({:?} valides), {:#x} pris par defaut", lo, ok, d));
    } else {
        note(&format!("zone {:#x} : decalage {:#x}", lo, d));
    }
    RESOLVED[i].store(d, Ordering::Release);
    d
}

fn sext(v: u64, bits: u32) -> i64 {
    ((v << (64 - bits)) as i64) >> (64 - bits)
}

/// One 13.0.5 word `w` at 13.0.5 offset `a5`, against the live word at 13.0.4 offset `a4`.
fn word_ok(a5: usize, a4: usize, w: u32, live: u32) -> bool {
    if live == w {
        return true;
    }
    // B / BL: same opcode, target moved by its own region's shift
    if (w & 0x7c00_0000) == 0x1400_0000 && (w & 0xfc00_0000) == (live & 0xfc00_0000) {
        let t5 = a5 as i64 + (sext((w & 0x03ff_ffff) as u64, 26) << 2);
        if t5 < 0 {
            return false;
        }
        return deltas(t5 as usize).iter().any(|&d| {
            let t4 = t5 - d as i64;
            (((t4 - a4 as i64) >> 2) as u32 & 0x03ff_ffff) == (live & 0x03ff_ffff)
        });
    }
    // ADRP: same register, page of the moved target
    if (w & 0x9f00_0000) == 0x9000_0000 && (live & 0x9f00_001f) == (w & 0x9f00_001f) {
        let imm = |x: u32| sext((((x >> 5) & 0x7ffff) << 2 | ((x >> 29) & 3)) as u64, 21) << 12;
        let p5 = (a5 as i64 & !0xfff) + imm(w);
        let p4 = (a4 as i64 & !0xfff) + imm(live);
        if p5 < 0 {
            return false;
        }
        return deltas(p5 as usize).iter().any(|&d| {
            p4 == ((p5 - d as i64) & !0xfff) || p4 == ((p5 + 0xfff - d as i64) & !0xfff)
        });
    }
    false
}

unsafe fn matches_at(at5: usize, at4: usize, words: &[u32]) -> bool {
    let base = text();
    words.iter().enumerate().all(|(i, &w)| {
        let live = ((base + at4 + i * 4) as *const u32).read();
        word_ok(at5 + i * 4, at4 + i * 4, w, live)
    })
}

/// The 13.0.5 code `words` expected at 13.0.5 offset `at` is present on this executable.
pub unsafe fn same(at: usize, words: &[u32]) -> bool {
    let at4 = o(at);
    let ok = matches_at(at, at4, words);
    if !ok {
        let base = text();
        let live: Vec<String> = (0..words.len())
            .map(|i| format!("{:08x}", ((base + at4 + i * 4) as *const u32).read()))
            .collect();
        note(&format!(
            "different : 13.0.5 {:#x} -> 13.0.4 {:#x} attendu {:08x?} trouve [{}]",
            at, at4, words, live.join(", ")
        ));
    }
    ok
}

/// One 13.0.5 word at 13.0.5 offset `at`.
pub unsafe fn same_word(at: usize, word: u32) -> bool {
    same(at, &[word])
}
