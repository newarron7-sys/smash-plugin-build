//! Native timed Metal and Gold power-ups for the selected active fighter.
//! 13.0.5: Fighter setters perform material, physics/effect and armor lifecycle.
use smash::{app::{self,lua_bind::*,BattleObjectModuleAccessor as Boma},lib::lua_const::*};
use std::sync::Mutex;
use crate::coating_policy::{Action,Lease,LEASE_FRAMES};
static LEASES:Mutex<[Lease;8]>=Mutex::new([const{Lease{object:None,mode:0}};8]);
pub fn clear(entry:usize){LEASES.lock().unwrap()[entry]=Lease::default();}
unsafe fn native(body:*mut app::Fighter,mode:i32,on:bool){
    if mode==1 {
        let call:unsafe extern "C" fn(*mut app::Fighter,bool,bool,i32,i32,bool)=
            std::mem::transmute(crate::native_ui::offset_to_addr(0x661bd0));
        call(body,on,false,1,LEASE_FRAMES,true);
    }else if mode==2 {
        let call:unsafe extern "C" fn(*mut app::Fighter,bool,bool,i32,i32,bool,bool)=
            std::mem::transmute(crate::native_ui::offset_to_addr(0x669fe0));
        call(body,on,false,1,LEASE_FRAMES,true,true);
    }
}
pub unsafe fn tick(b:*mut Boma,entry:usize,wanted:i32){
    if wanted==0 && LEASES.lock().unwrap()[entry].mode==0 {return;}
    let status=StatusModule::status_kind(b);
    if [*FIGHTER_STATUS_KIND_DEAD,*FIGHTER_STATUS_KIND_REBIRTH,*FIGHTER_STATUS_KIND_ENTRY].contains(&status){clear(entry);return;}
    // Keep our existing lease alive even when a transition blocks native
    // creation/removal. A real pickup's extended timer remains untouched.
    {
        let leases=LEASES.lock().unwrap();let lease=&leases[entry];
        let (flag,timer,types,other,suspend)=if lease.mode==2 {
            (*FIGHTER_INSTANCE_WORK_ID_FLAG_GOLD,*FIGHTER_INSTANCE_WORK_ID_INT_GOLD_FRAME,*FIGHTER_INSTANCE_WORK_ID_INT_GOLD_TYPE,*FIGHTER_INSTANCE_WORK_ID_FLAG_METAL,*FIGHTER_INSTANCE_WORK_ID_FLAG_GOLD_SUSPEND)
        }else{
            (*FIGHTER_INSTANCE_WORK_ID_FLAG_METAL,*FIGHTER_INSTANCE_WORK_ID_INT_METAL_FRAME,*FIGHTER_INSTANCE_WORK_ID_INT_METAL_TYPE,*FIGHTER_INSTANCE_WORK_ID_FLAG_GOLD,*FIGHTER_INSTANCE_WORK_ID_FLAG_METAL_SUSPEND)
        };
        if !WorkModule::is_flag(b,other) && !WorkModule::is_flag(b,suspend)
            && lease.maintain((*b).battle_object_id,wanted,WorkModule::is_flag(b,flag),WorkModule::get_int(b,timer),WorkModule::get_int(b,types)) {
            WorkModule::set_int(b,LEASE_FRAMES,timer);
        }
    }
    if StopModule::is_stop(b) || StatusModule::is_changing(b)
        || app::Fighter::is_final_status_or_stage_transition(){return;}
    let Some(body)=crate::gameplay::native_fighter(entry,b) else{return;};
    // Verify the native cached WorkModule belongs to the current accessor.
    if *((body as *const u8).add(0x440) as *const usize)!=*((b as *const u8).add(0x50) as *const usize){return;}
    let mut leases=LEASES.lock().unwrap();let lease=&mut leases[entry];
    let mode=if lease.object==Some((*b).battle_object_id) && lease.mode!=0 {lease.mode}else{wanted};
    let (flag,timer,types)=if mode==2 {(*FIGHTER_INSTANCE_WORK_ID_FLAG_GOLD,*FIGHTER_INSTANCE_WORK_ID_INT_GOLD_FRAME,*FIGHTER_INSTANCE_WORK_ID_INT_GOLD_TYPE)}
        else{(*FIGHTER_INSTANCE_WORK_ID_FLAG_METAL,*FIGHTER_INSTANCE_WORK_ID_INT_METAL_FRAME,*FIGHTER_INSTANCE_WORK_ID_INT_METAL_TYPE)};
    // Never force an overlap with another native coating (or Hero's Kaclang).
    let other=if mode==2 {*FIGHTER_INSTANCE_WORK_ID_FLAG_METAL}else{*FIGHTER_INSTANCE_WORK_ID_FLAG_GOLD};
    let suspend=if mode==2 {*FIGHTER_INSTANCE_WORK_ID_FLAG_GOLD_SUSPEND}else{*FIGHTER_INSTANCE_WORK_ID_FLAG_METAL_SUSPEND};
    let wanted=if WorkModule::is_flag(b,other) || WorkModule::is_flag(b,suspend){0}else{wanted};
    let action=lease.step((*b).battle_object_id,wanted,WorkModule::is_flag(b,flag),WorkModule::get_int(b,timer),WorkModule::get_int(b,types));
    match action {Action::Start|Action::Refresh=>native(body,mode,true),Action::Release=>native(body,mode,false),Action::None=>()}
}
pub unsafe fn verify()->bool {
    SIGNATURES.iter().all(|&(at,words)|crate::v1304::same(at,words))
}
const SIGNATURES:&[(usize,&[u32])]=&[
    (0x661bd0, &[0xd103c3ff, 0xfd0043e8, 0xa9096ffc, 0xa90a67fa]),
    (0x661bf4, &[0xf9422013, 0xf9400268, 0xf9404d08, 0x528012d9]),
    (0x661c58, &[0x528003d7, 0x72a40017, 0x36000d56, 0x7100075f]),
    (0x661d38, &[0xf9400268, 0xf9404d08, 0xaa1303e0, 0x2a1903e1]),
    (0x661e48, &[0x71000f5f, 0x54000200, 0xf9400268, 0xf9404d08]),
    (0x661f18, &[0xf94236a0, 0xf9400008, 0xf9413508, 0x320003e1]),
    (0x669fe0, &[0xd10343ff, 0xfd0033e8, 0xa9076ffc, 0xa90867fa]),
    (0x66a004, &[0xf9422014, 0xaa0003f3, 0x2a0303f8, 0x2a0203f6]),
    (0x66a06c, &[0x36000179, 0xf9424e60, 0xf9400008, 0xf9408d08]),
    (0x66a098, &[0xf9400288, 0xf9404d08, 0x528012f9, 0x72a20019]),
    (0x66a1d0, &[0x71000f1f, 0x540003c0, 0xf9400288, 0xf9404d08]),
    (0x66a56c, &[0x2a1f03f7, 0xf9423660, 0xf9400008, 0xf9413d08]),
];
