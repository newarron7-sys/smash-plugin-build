//! Ultimate 13.0.5. Use the game's inactive StageParam and request event.
//! No fake scene change, forced timer, phase writes, fighter reset or file loads here.
use crate::{
    native_ui::offset_to_addr as addr,
    stage_policy::{self as policy, stages, Stage},
};
use std::sync::atomic::{AtomicUsize, Ordering};
type Ptr = *mut u8;
type Error = &'static str;
const SLOT: usize = 0x52c55c0;
const PARAM: usize = 0x52c55d0;
const SIZE: usize = 0xb0;
static WATCH: AtomicUsize = AtomicUsize::new(0);
static FRAMES: AtomicUsize = AtomicUsize::new(0);
#[path = "morph_music.rs"]
mod music;
pub use music::install_music;
unsafe fn read<T: Copy>(p: Ptr, off: usize) -> T {
    p.add(off).cast::<T>().read_unaligned()
}
unsafe fn base(at: usize) -> Ptr {
    addr(at) as Ptr
}
unsafe fn child(p: Ptr, off: usize) -> Result<Ptr, Error> {
    let v = read::<Ptr>(p, off);
    if v.is_null() || v as usize & 7 != 0 {
        Err("Stage controller unavailable.")
    } else {
        Ok(v)
    }
}
unsafe fn singleton(at: usize) -> Result<Ptr, Error> {
    child(child(base(at), 0)?, 0)
}
unsafe fn check(at: usize, words: &[u32]) -> bool {
    crate::v1304::same(at, words)
}
unsafe fn verified() -> bool {
    check(0x14a2e30, &[0xf81e0ff3, 0xa9017bfd, 0x910043fd, 0xa941cc08])
        && check(0x14a5280, &[0x39434008, 0x34000108, 0xb980bc08, 0x71004d1f])
        && check(0x14a52c0, &[0xd102c3ff, 0xa9094ff4, 0xa90a7bfd, 0x910283fd])
        && check(0x14a5970, &[0xf81e0ff3, 0xa9017bfd, 0x910043fd, 0xf9400413])
        && check(0x178a9c0, &[0xd103c3ff, 0xf9004bfb, 0xa90a67fa, 0xa90b5ff8])
        && check(0x178ab14, &[0xb9000118, 0xf9022d2b, 0x3911812a, 0xb94003ea])
        && check(0x26074e0, &[0xf0016908, 0xf944e900, 0xb940b262, 0xaa1303e1])
}
fn trace(msg: String) {
    crate::ability_trace::log(format!("Stage | {}", msg));
}
struct Session {
    controller: Ptr,
    state: Ptr,
    slot: usize,
    current: Option<usize>,
}
unsafe fn session() -> Result<Session, Error> {
    if !verified() {
        return Err("Stage setup differs from Ultimate 13.0.4.");
    }
    // Online paths use the network-specific descriptor branch. Training has a
    // separate reset lifecycle. Only service normal local battles from pause.
    if !crate::gameplay::in_match()
        || read::<u32>(base(0x53050f0), 0) & 0x7f000000 == 0x03000000
        || matches!(read::<u8>(base(0x52c51b0), 0), 0x20 | 0xc)
    {
        return Err("Open this during a local Smash match.");
    }
    if (0..8).any(crate::switch::blocked)
        || smash::app::Fighter::is_final_status_or_stage_transition()
    {
        return Err("Finish the current transition first.");
    }
    let controller = singleton(0x52c3618)?;
    let manager = singleton(0x532a9d8)?;
    let task = child(controller, 0x18)?;
    let state = child(task, 8)?;
    if read::<Ptr>(state, 0) != controller
        || read::<Ptr>(state, 0x30) != base(0x14a5280)
        || read::<Ptr>(state, 0x40) != base(0x14a52c0)
        || read::<Ptr>(state, 0x50) != base(0x14a5680)
        || read::<Ptr>(state, 0x60) != base(0x14a5790)
    {
        return Err("Unexpected Stage Morph task. No change made.");
    }
    let depth = read::<u32>(state, 0xbc) as usize;
    if depth >= 19 {
        return Err("Stage Morph is not ready.");
    }
    let slot = read::<usize>(base(SLOT), 0);
    if !policy::idle(
        slot,
        read(manager, 0x17c),
        read(manager, 0xbc),
        read(state, 0xc0),
        read(state, 0x70 + depth * 4),
        read(state, 0xd0),
    ) {
        return Err("Stage Morph busy. Resume and try again.");
    }
    let resident = child(base(0x532a9d0), 0)?;
    let loaded = child(resident, slot * 8)?;
    if read::<u32>(loaded, 0) | 2 != 3
        || !read::<Ptr>(resident, (1 - slot) * 8).is_null()
        || read::<Ptr>(manager, 0x110 + slot * 8).is_null()
        || !read::<Ptr>(manager, 0x110 + (1 - slot) * 8).is_null()
    {
        return Err("The other stage slot is still in use.");
    }
    let current = base(PARAM + SIZE * slot);
    let kind = read::<u32>(current, 0);
    if kind >= 364 || kind == 325 || read::<u32>(loaded, 0x20) != kind {
        return Err("Current stage is not a standard battle stage.");
    }
    Ok(Session {
        controller,
        state,
        slot,
        current: policy::identify(kind, read(current, 8)),
    })
}
pub unsafe fn status() -> (Option<usize>, Option<Error>) {
    let result = session().and_then(|s| select_callback().map(|_| s));
    let mode = read::<u32>(base(0x53050f0), 0);
    let slot = read::<usize>(base(SLOT), 0);
    let mut details = String::new();
    if verified() && crate::gameplay::in_match() {
        if let Ok(m) = singleton(0x532a9d8) {
            details = format!(
                "active={} phase={}",
                read::<u32>(m, 0x17c),
                read::<u32>(m, 0xbc)
            );
        }
    }
    match result {
        Err(e) => {
            trace(format!("mode={mode:x} slot={slot} {details} {e}"));
            (None, Some(e))
        }
        Ok(s) => {
            trace(format!(
                "mode={mode:x} slot={slot} {details} current={:?}",
                s.current
            ));
            (s.current, None)
        }
    }
}
// CSK's exported selection callback takes the register snapshot used by its
// pre-match selector. The installed version reads X8 and W23 only. Check
// both its signature and the paired setup hook before using this contract.
#[repr(C, align(16))]
struct Selection([u64; 104]);
static PENDING: std::sync::Mutex<Option<Vec<Stage>>> = std::sync::Mutex::new(None);
pub fn publish(rows: Vec<Stage>) {
    *PENDING.lock().unwrap() = Some(rows);
}
pub unsafe fn ready() -> bool {
    if !stages().is_empty() {
        return true;
    }
    let Some(mut rows) = PENDING.lock().unwrap().take() else {
        return false;
    };
    let routing = matches!(select_callback(), Ok(Some(_)));
    if !routing {
        rows.retain(|s| s.stock.is_some());
        for s in &mut rows {
            if let Some(i) = s.stock {
                s.group = policy::STOCK[i].group;
            }
        }
    }
    trace(format!(
        "{} stages, {} custom, routing={routing}",
        rows.len(),
        rows.iter().filter(|s| s.stock.is_none()).count()
    ));
    let _ = policy::CATALOG.set(rows);
    true
}
type Callback = unsafe extern "C" fn(*const Selection);
unsafe fn select_callback() -> Result<Option<Callback>, Error> {
    let mut callback = 0usize;
    let mut setup = 0usize;
    skyline::nn::ro::LookupSymbol(&mut callback, b"set_selected_stage_hash\0".as_ptr());
    skyline::nn::ro::LookupSymbol(&mut setup, b"setup_stage_offseted\0".as_ptr());
    if callback == 0 && setup == 0 {
        return Ok(None);
    }
    if callback == 0
        || setup != callback + 0x58
        || std::slice::from_raw_parts(callback as *const u32, 4)
            != [0xaa0003e8, 0xb940b800, 0x7100081f, 0x540001e8]
        || std::slice::from_raw_parts(setup as *const u32, 4)
            != [0xd10343ff, 0xa90967fa, 0x910043e8, 0xd503201f]
    {
        return Err("Unsupported stage routing plugin.");
    }
    Ok(Some(std::mem::transmute(callback)))
}
// Carry identifiers only. All native pointers must be resolved again once
// the dashboard has been released and ordinary pause owns the display.
pub(crate) struct Plan {
    index: usize,
    source: Option<usize>,
    slot: usize,
    group: u64,
}
pub(crate) unsafe fn plan(index: usize) -> Result<Plan, Error> {
    let s = session()?;
    let target = stages().get(index).ok_or("Stage missing.")?;
    if s.current == Some(index) {
        return Err("Already on this stage.");
    }
    if select_callback()?.is_none() && target.stock.is_none() {
        return Err("This stage requires CSK.");
    }
    if WATCH.load(Ordering::Acquire) != 0 {
        return Err("A stage change is pending. Resume first.");
    }
    let group = read::<u64>(base(PARAM + SIZE * s.slot), 8);
    trace(format!(
        "Queued {:?} -> {}. Closing dashboard",
        s.current, target.title
    ));
    Ok(Plan {
        index,
        source: s.current,
        slot: s.slot,
        group,
    })
}
pub(crate) unsafe fn apply(plan: Plan) -> Result<(), Error> {
    let index = plan.index;
    let s = session()?;
    if s.slot != plan.slot
        || s.current != plan.source
        || read::<u64>(base(PARAM + SIZE * s.slot), 8) != plan.group
        || WATCH.load(Ordering::Acquire) != 0
    {
        return Err("Stage changed while the menu was closing.");
    }
    let target = stages().get(index).ok_or("Stage missing.")?;
    if s.current == Some(index) {
        return Err("Already on this stage.");
    }
    let set = select_callback()?;
    let other = 1 - s.slot;
    let src = base(PARAM + s.slot * SIZE);
    let dest = base(PARAM + other * SIZE);
    let before = read::<[u8; SIZE]>(dest, 0);
    let mut context = Selection([0; 104]);
    context.0[8] = target.uid;
    context.0[23] = other as u64;
    let bgm = read::<u64>(src, 0x28);
    let hazards = read::<u8>(src, 0x10) & 1;
    // Run the normal setup, including the pack's existing inline routing.
    let prepare: unsafe extern "C" fn(usize, u32, u64, u32, u32) =
        std::mem::transmute(addr(0x178a9c0));
    if let Some(set) = set {
        set(&context);
    } else if target.stock.is_none() {
        return Err("This stage requires CSK.");
    }
    prepare(other, target.kind, bgm, hazards as u32, 0);
    let group = read::<u64>(dest, 8);
    if read::<u32>(dest, 0) != target.kind
        || group != target.group
        || read::<u64>(dest, 0x28) != bgm
    {
        dest.cast::<[u8; SIZE]>().write(before);
        trace(format!(
            "Rejected {} group={group:x} expected={:x}",
            target.title, target.group
        ));
        return Err("Stage resources differ. Swap cancelled.");
    }
    let request: unsafe extern "C" fn(Ptr) = std::mem::transmute(addr(0x14a2e30));
    request(s.controller);
    if read::<u8>(s.state, 0xd0) != 1 {
        dest.cast::<[u8; SIZE]>().write(before);
        return Err("Stage Morph did not accept the request.");
    }
    FRAMES.store(0, Ordering::Relaxed);
    music::clear_count();
    WATCH.store(index + 1, Ordering::Release);
    trace(format!(
        "Accepted {} slot {} -> {} kind={} group={group:x}",
        target.title, s.slot, other, target.kind
    ));
    Ok(())
}
pub fn reset() {
    WATCH.store(0, Ordering::Release);
}
pub unsafe fn observe() {
    let id = WATCH.load(Ordering::Acquire);
    if id == 0 {
        return;
    }
    let Ok(m) = singleton(0x532a9d8) else {
        reset();
        return;
    };
    let frames = FRAMES.fetch_add(1, Ordering::Relaxed) + 1;
    let phase = read::<u32>(m, 0xbc);
    let slot = read::<usize>(base(SLOT), 0);
    let t = &stages()[id - 1];
    if phase == 0
        && slot < 2
        && read::<u32>(m, 0x17c) as usize == slot
        && read::<u64>(base(PARAM + slot * SIZE), 8) == t.group
    {
        trace(format!("Complete {} after {frames} frames, music requests skipped={}", t.title, music::count()));
        reset();
    } else if matches!(frames, 1 | 15 | 60 | 180 | 600 | 1800) {
        trace(format!("{} t={frames} phase={phase} slot={slot}", t.title));
        if frames >= 1800 {
            reset();
        }
    }
}
