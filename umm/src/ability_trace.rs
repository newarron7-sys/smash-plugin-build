//! Bounded diagnostics. Observes existing callbacks; never applies modifiers.
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering::Relaxed};
use std::io::Write;
use smash::{app::lua_bind::*, lib::lua_const::*, lua2cpp::L2CFighterCommon};

struct Counters {
    counts: [AtomicU64; 9],
    object: AtomicU64,
    status: AtomicU64,
    motion: AtomicU64,
    guard: AtomicU64,
}
impl Counters {
    const fn new() -> Self { Self { counts: [const {AtomicU64::new(0)};9],
        object:AtomicU64::new(0),status:AtomicU64::new(0),motion:AtomicU64::new(0),guard:AtomicU64::new(0) } }
}
// Main, resolved, eligible, Exec, jumps refreshed, Turbo granted,
// Final requested, outside match, matching taunt observed.
static PLAYERS: [Counters;8] = [const {Counters::new()};8];
static LINES:AtomicUsize=AtomicUsize::new(0);
pub fn event(entry:usize,kind:usize) {PLAYERS[entry].counts[kind].fetch_add(1,Relaxed);}
pub unsafe fn sample(entry:usize,b:*mut smash::app::BattleObjectModuleAccessor) {
    let p=&PLAYERS[entry];p.object.store((*b).battle_object_id as u64,Relaxed);
    p.status.store(StatusModule::status_kind(b) as u64,Relaxed);
    p.motion.store(MotionModule::motion_kind(b),Relaxed);
    p.guard.store(u64::from(StatusModule::is_changing(b)) | (u64::from(StopModule::is_stop(b))<<1),Relaxed);
}
pub fn log(message:String) {
    if LINES.fetch_add(1,Relaxed)>=512{return;}
    skyline::println!("[UMM ability trace] {}",message);
    if let Ok(mut f)=std::fs::OpenOptions::new().create(true).append(true).open("sd:/ultimate/ultimate_mod_menu_trace.txt") {
        let _=writeln!(f,"{}",message);
    }
}
pub fn init() {
    let _=std::fs::write("sd:/ultimate/ultimate_mod_menu_trace.txt",b"UMM 2.3.3 / 13.0.4 (port)\nCounters: main,resolved,eligible,exec,jump_refills,turbo_grants,final_requests,outside_match,matching_taunts\n");
}
pub fn report() {
    log("Menu reopened: cumulative callback snapshot".into());
    for (i,p) in PLAYERS.iter().enumerate() {
        let counts=p.counts.each_ref().map(|c|c.load(Relaxed));
        if counts.iter().any(|v|*v!=0) {
            log(format!("P{} counters={:?} object={:#x} status={:#x} motion={:#x} guard(change=1,stop=2)={}",
                i+1,counts,p.object.load(Relaxed),p.status.load(Relaxed),p.motion.load(Relaxed),p.guard.load(Relaxed)));
        }
    }
}
unsafe extern "C" fn observe_exec(f:&mut L2CFighterCommon) {
    let b=f.module_accessor;if b.is_null(){return;}
    let entry=WorkModule::get_int(b,*FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID);
    if (0..8).contains(&entry) {event(entry as usize,3);}
}
pub fn install() {smashline::Agent::new("fighter").on_line(smashline::Exec,observe_exec).install();}
