//! Query-time modifiers: never overwrite native parameter tables or armor state.
use std::sync::atomic::{AtomicU32,AtomicUsize,Ordering};
use smash::app::BattleObjectModuleAccessor;
use crate::settings::Settings;
use crate::native_ui::game::hash40;
const EMPTY:u32=u32::MAX;
const MOVE_KEYS:[u64;12]=[hash40("walk_speed_max"),hash40("walk_accel_mul"),hash40("walk_accel_add"),hash40("dash_speed"),hash40("run_speed_max"),
    hash40("run_accel_mul"),hash40("run_accel_add"),hash40("air_speed_x_stable"),hash40("air_accel_x_mul"),hash40("air_accel_x_add"),hash40("jump_speed_x"),hash40("jump_speed_x_max")];
const JUMP_KEYS:[u64;3]=[hash40("jump_speed_y"),hash40("mini_jump_speed_y"),hash40("jump_aerial_speed_y")];
const SHIELD_KEYS:[u64;3]=[hash40("shield_dec1"),hash40("shield_dec2"),hash40("shield_damage_mul")];
struct Slot { seen:AtomicU32, work:AtomicUsize, object:AtomicU32, flags:AtomicU32, speed:AtomicU32, jump:AtomicU32 }
impl Slot {const fn new()->Self {Self {seen:AtomicU32::new(0),work:AtomicUsize::new(0),object:AtomicU32::new(EMPTY),flags:AtomicU32::new(0),speed:AtomicU32::new(100),jump:AtomicU32::new(100)}}}
static SLOTS:[Slot;8]=[const {Slot::new()};8];
pub unsafe fn publish(entry:usize,b:*mut BattleObjectModuleAccessor,s:Settings) {
    let object=(*b).battle_object_id;
    let slot=&SLOTS[entry];
    slot.work.store(0,Ordering::Release);
    slot.object.store(EMPTY,Ordering::Release);
    slot.flags.store((s.armor as u32)|((s.shield as u32)<<1),Ordering::Relaxed);
    if slot.speed.load(Ordering::Relaxed)!=s.speed as u32 || slot.jump.load(Ordering::Relaxed)!=s.jump_height as u32 {slot.seen.store(0,Ordering::Relaxed);}
    slot.speed.store(s.speed as u32,Ordering::Relaxed);
    slot.jump.store(s.jump_height as u32,Ordering::Relaxed);
    if s.armor || s.shield || s.speed!=100 || s.jump_height!=100 {
        slot.object.store(object,Ordering::Release);
        // Exact13.0.5 lua_bind getter208de50 resolves WorkModule at boma+50.
        slot.work.store(*((b as *const u8).add(0x50) as *const usize),Ordering::Release);
    }
}
pub fn forget(entry:usize){let slot=&SLOTS[entry];slot.work.store(0,Ordering::Release);slot.object.store(EMPTY,Ordering::Release);slot.seen.store(0,Ordering::Relaxed);}
pub fn clear() {for slot in &SLOTS {slot.work.store(0,Ordering::Release);slot.object.store(EMPTY,Ordering::Release);}}
unsafe fn slot(b:*mut BattleObjectModuleAccessor)->Option<&'static Slot> {
    if b.is_null() {return None;}
    let object=(*b).battle_object_id;
    if object==EMPTY {return None;}
    SLOTS.iter().find(|s|s.object.load(Ordering::Acquire)==object)
}

// Both raw/script slot268 and native slot270 must be covered. Normal
// status scripts use the raw path, as does the existing param_config plugin.
// Match the published WorkModule pointer directly; do not dereference an
// arbitrary parameter-query caller to discover its owning fighter.
fn parameter_slot(module:*mut u8)->Option<&'static Slot> {
    if module.is_null(){return None;}
    SLOTS.iter().find(|s|s.work.load(Ordering::Acquire)==module as usize)
}
fn factor(s:&Slot,table:u64,key:u64)->f32 {
    if key==0 {
        if MOVE_KEYS.contains(&table){return s.speed.load(Ordering::Relaxed) as f32/100.0;}
        if JUMP_KEYS.contains(&table){return (s.jump.load(Ordering::Relaxed) as f32/100.0).sqrt();}
    }
    if s.flags.load(Ordering::Relaxed)&2!=0 && table==hash40("common") && SHIELD_KEYS.contains(&key){return 0.0;}
    1.0
}
unsafe fn read_parameter(module:*mut u8,table:u64,key:u64,original:unsafe extern "C" fn(*mut u8,u64,u64)->f32)->f32 {
    let Some(s)=parameter_slot(module)else{return original(module,table,key);};
    let multiplier=factor(s,table,key);
    if multiplier==1.0 {return original(module,table,key);}
    let scope=crate::parameter_scope::Scope::enter(module as usize,table,key);
    let value=original(module,table,key);
    if scope.outer && value.is_finite(){
        let next=value*multiplier;
        let category=if key==0 && MOVE_KEYS.contains(&table){1}else if key==0 && JUMP_KEYS.contains(&table){2}else{0};
        if category!=0 && s.seen.fetch_or(category,Ordering::Relaxed)&category==0 {
            skyline::println!("[UMM] {} query applied: {:.3} -> {:.3}",if category==1 {"Movement"}else{"Jump"},value,next);
        }
        next
    }else{value}
}
#[skyline::hook(offset = crate::v1304::o(0x4e53f0))]
unsafe extern "C" fn umm161_parameter(module:*mut u8,table:u64,key:u64)->f32 {
    read_parameter(module,table,key,original!())
}
#[skyline::hook(offset = crate::v1304::o(0x4e53e0))]
unsafe extern "C" fn umm161_script_parameter(module:*mut u8,table:u64,key:u64)->f32 {
    read_parameter(module,table,key,original!())
}

// All native armor tests converge here with their computed boolean in w3.
// Override that one call's argument, preserving every native armor timer,
// threshold and reset. The normal damage transactor still runs.
#[skyline::hook(offset = crate::v1304::o(0x3ffa88),inline)]
unsafe fn umm161_armor(ctx:&mut skyline::hooks::InlineCtx) {
    let module=ctx.registers[0].x() as *const u8;
    if module.is_null() {return;}
    let b=*(module.add(8) as *const *mut BattleObjectModuleAccessor);
    if slot(b).is_some_and(|s|s.flags.load(Ordering::Relaxed)&1!=0) {ctx.registers[3].set_w(1);}
}

pub const SIGNATURES:&[(usize,&[u32])]=&[
    // Raw slot 0x268 may already be hooked by param_config. Verify the next
    // slot's body before installing our native slot 0x270 hook.
    (0x4e53f0, &[0xf9401c00,0xf9400008,0xf9401d03,0xd61f0060]),
    (0x3ffa88, &[0xf9403c08,0xf9400109,0xf9400401,0xaa0803e0]),
    (0x46a680, &[0x37000082,0xb940016a,0x6b01015f,0x5400006a]), // force=false preserves longer invincibility
];
pub unsafe fn verify()->bool {
    let base=skyline::hooks::getRegionAddress(skyline::hooks::Region::Text) as *const u8;
    let _ = base;
    for &(at,words) in SIGNATURES {
        if !crate::v1304::same(at,words) {
            skyline::println!("[UMM] Disabled: gameplay signature mismatch at {:#x}",at);return false;
        }
    }
    true
}
pub fn install() {skyline::install_hooks!(umm161_parameter,umm161_script_parameter,umm161_armor);}
