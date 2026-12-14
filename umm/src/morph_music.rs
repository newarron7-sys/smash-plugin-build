//! The stage music listener has two ways to send a new song to the audio
//! engine. A destination can queue one while loading or supply it directly
//! once it is active. Leave the existing playback handle and cursor alone.
use super::{
    base, check, read, singleton, stages, AtomicUsize, Ordering, PARAM, SIZE, SLOT, WATCH,
};
use skyline::hooks::InlineCtx;

static SKIPPED: AtomicUsize = AtomicUsize::new(0);
pub(super) fn clear_count() {
    SKIPPED.store(0, Ordering::Relaxed);
}
pub(super) fn count() -> usize {
    SKIPPED.load(Ordering::Relaxed)
}

unsafe fn keep_playing(ctx: &mut InlineCtx) {
    let ticket = WATCH.load(Ordering::Acquire);
    if ticket == 0 || ctx.registers[20].x() == 0 {
        return;
    }
    let Some(target) = stages().get(ticket - 1) else {
        return;
    };
    let Ok(manager) = singleton(0x532a9d8) else {
        return;
    };
    let slot = read::<usize>(base(SLOT), 0);
    if slot > 1
        || !(1..=12).contains(&read::<u32>(manager, 0xbc))
        || read::<u64>(base(PARAM + slot * SIZE), 8) != target.group
    {
        return;
    }

    // X20 is a temporary copy of the incoming sound hash. Both sites
    // already branch to unlock on zero, then run native cleanup. Do not
    // clear the stage's stored song, cancel the event or call Play again.
    ctx.registers[20].set_x(0);
    SKIPPED.fetch_add(1, Ordering::Relaxed);
}

#[skyline::hook(offset = crate::v1304::o(0x3152fec), inline)]
unsafe fn umm233_stage_queue(ctx: &mut InlineCtx) {
    keep_playing(ctx);
}

#[skyline::hook(offset = crate::v1304::o(0x31537e4), inline)]
unsafe fn umm233_stage_live(ctx: &mut InlineCtx) {
    keep_playing(ctx);
}

// Only install on known 13.0.5 load, lock, branch, play and unlock paths.
// No hook on general music playback, Match Music or audio mixer functions.
const SITES: &[(usize, &[u32])] = &[
    (0x2607708, &[0xf9001008, 0xf9400008, 0xf9402d08, 0xd63f0100]),
    (0x3152fdc, &[0xf9479d13, 0x39408268, 0x35000228, 0xf9400ab4]),
    (0x3152fec, &[0xaa1303e0, 0x9421ba94, 0xb4000174, 0xf9401676]),
    (0x3153010, &[0x910042c0, 0x9100a3e1, 0x910023e2, 0x97cb131d]),
    (0x3153020, &[0xaa1303e0, 0x9421ba8b, 0x9100e6a0, 0x940000a1]),
    (0x31537d4, &[0xf9479d13, 0x39408268, 0x35000228, 0xf9400694]),
    (0x31537e4, &[0xaa1303e0, 0x9421b896, 0xb4000174, 0xf9401676]),
    (0x3153808, &[0x910042c0, 0x9100a3e1, 0x910023e2, 0x97cb111f]),
    (0x3153818, &[0xaa1303e0, 0x9421b88d, 0x394002a8, 0x35000a88]),
];
pub fn install_music() {
    if SITES.iter().all(|&(at, words)| unsafe { check(at, words) }) {
        skyline::install_hooks!(umm233_stage_queue, umm233_stage_live);
    } else {
        skyline::println!("[UMM] Stage music hooks unavailable. Using native stage audio.");
    }
}
