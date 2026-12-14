//! Native layout helpers adapted from stock ARCropolis 4.1.1 (GPL-3.0).
//! No ARC hooks, patched binaries, scene-table edits or replacement UI files.
#![allow(dead_code, unused_imports)]
pub mod game;
pub mod offsets;
mod guards;
pub mod menu;
mod sounds;
#[derive(Clone,Copy)]
pub struct Hash40(pub u64);
pub fn offset_to_addr(offset:usize)->*const () {
    unsafe {(skyline::hooks::getRegionAddress(skyline::hooks::Region::Text) as usize+crate::v1304::o(offset)) as *const ()}
}
pub unsafe fn verify()->bool {
    let base=skyline::hooks::getRegionAddress(skyline::hooks::Region::Text) as *const u8;
    // Only native helper bodies used by this overlay; +16 skips existing entry hooks.
    for &(at,words) in guards::SIGNATURES {
        let used = (0x3773210..=0x3773780).contains(&at)
            || [0x37a2280,0x32cbf40,0x3776100,0x3775dd0,0x37a28b0,0x377a130,0x377a4b0,
                0x3778310,0x3779660,0x3776920,0x3776650,0x3781a30,0x3783c20,
                0x377cc90,0x323bec0,0x323cb90,0x323b9f0,0x392e2a0,0x392eb50].contains(&at);
        if !used { continue; }
        if !crate::v1304::same(at,words) {
            skyline::println!("[UMM] Disabled: 13.0.4 native helper mismatch at {:#x}",at);
            return false;
        }
    }
    sounds::check_support(base);
    crate::pause::verify(base)
}
