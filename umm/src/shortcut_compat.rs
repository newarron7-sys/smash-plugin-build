//! Accept the stock mapper or Skyline's aligned absolute detour, never a
//! blanket signature bypass. Unknown patches leave the pause/R route available.
pub const MAPPER: usize = 0x1750dd0;
pub const PREFIX: [u32; 4] = [0xd10203ff, 0xf90023f7, 0xa90557f6, 0xa9064ff4];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Entry {
    Stock,
    Chained(u64),
}

pub fn classify(words: [u32; 4], address: u64, body_matches: bool) -> Option<Entry> {
    if !body_matches {
        return None;
    }
    if words == PREFIX {
        return Some(Entry::Stock);
    }
    if is_detour(words, address) {
        Some(Entry::Chained(words[2] as u64 | ((words[3] as u64) << 32)))
    } else {
        None
    }
}
pub fn is_detour(words: [u32; 4], address: u64) -> bool {
    let target = words[2] as u64 | ((words[3] as u64) << 32);
    // MAPPER is 8-byte aligned: Skyline writes LDR X17,#8; BR X17; u64 target.
    // Its trampoline relocates this detour, so original!() retains earlier hooks.
    words[0] == 0x58000051
        && words[1] == 0xd61f0220
        && target >= 0x10000
        && target < 1u64 << 48
        && target & 3 == 0
        && !(address..address.saturating_add(16)).contains(&target)
}

#[cfg(test)]
mod tests {
    use super::*;
    const AT: u64 = 0x81ec1dd0;
    fn jump(target: u64) -> [u32; 4] {
        [0x58000051, 0xd61f0220, target as u32, (target >> 32) as u32]
    }
    #[test]
    fn accepts_stock_only_with_verified_body() {
        assert_eq!(classify(PREFIX, AT, true), Some(Entry::Stock));
        assert_eq!(classify(PREFIX, AT, false), None);
    }
    #[test]
    fn accepts_observed_monado_detour_without_bypassing_it() {
        let target = 0x7ca8a4d7d8;
        assert_eq!(
            classify(jump(target), AT, true),
            Some(Entry::Chained(target))
        );
        assert_eq!(classify(jump(target), AT, false), None);
    }
    #[test]
    fn rejects_invalid_and_self_referential_targets() {
        for target in [
            0,
            4,
            0xffff,
            0x10001,
            1u64 << 48,
            AT,
            AT + 4,
            AT + 8,
            AT + 12,
        ] {
            assert_eq!(classify(jump(target), AT, true), None, "{target:x}");
        }
    }
    #[test]
    fn rejects_unrecognized_patches() {
        for words in [
            [0x14000000, 0, 0, 0],
            [0xd503201f, 0x58000051, 0xd61f0220, 0],
            [0x58000050, 0xd61f0220, 0x10000, 0],
            [0x58000051, 0xd61f0200, 0x10000, 0],
        ] {
            assert_eq!(classify(words, AT, true), None);
        }
    }
}
