//! Native wearable and mushroom power-ups, 13.0.5. No new hooks or item assets.
use smash::{app::{self,lua_bind::*,sv_battle_object,BattleObjectModuleAccessor as B},lib::lua_const::*};
use std::sync::Mutex;
use crate::power_policy::{Equipment,EquipAction,Mushroom,SizePhase,SizeAction,LEASE};
// Super Leaf is the parent wearable. Its native attach event creates the tail
// (0x63); attaching that child directly would omit the fighter's power-up flag.
const KINDS:[i32;5]=[0x61,0x62,0x65,0x60,0x64];
#[derive(Clone,Copy)]
struct State {object:u32,equip:[Equipment;5],size:Mushroom}
const EMPTY:State=State{object:u32::MAX,equip:[Equipment::EMPTY;5],size:Mushroom::EMPTY};
static STATES:Mutex<[State;8]>=Mutex::new([EMPTY;8]);
extern "C" {
    #[link_name="_ZN3lib9SingletonIN3app11ItemManagerEE9instance_E"]
    static ITEM_MANAGER:*mut app::ItemManager;
}
pub fn clear(entry:usize){STATES.lock().unwrap()[entry]=EMPTY;}
pub fn retry(entry:usize,row:usize){
    let mut states=STATES.lock().unwrap();let s=&mut states[entry];
    if row==7 {for e in &mut s.equip {e.refused=false;}s.size.refused=false;}
    else if (23..=27).contains(&row){s.equip[row-23].refused=false;}
    else if row>=28 {s.size.refused=false;}
}
pub fn feedback(entry:usize,row:usize)->&'static str {
    let s=STATES.lock().unwrap()[entry];
    if (23..=27).contains(&row) && s.equip[row-23].refused || row>=28 && s.size.refused {
        "Native request refused; toggle OFF/ON to retry."
    }else if row>=28 && matches!(s.size.phase,SizePhase::Ending){"Returning to normal first."}
    else{"Changes apply after resuming normal movement."}
}
// Native ItemModule::get_attach_item copies a 32-byte record. We retain only
// the live battle-object ID, never the borrowed pointer, across callbacks.
unsafe fn attached(b:*mut B,kind:i32)->Option<u32>{
    let module=*((b as *const u8).add(0xc8) as *const *mut u8);
    if module.is_null(){return None;}
    let get:unsafe extern "C" fn(*mut u8,i32,*mut u64)->bool=
        std::mem::transmute(crate::native_ui::offset_to_addr(0x473c40));
    let mut record=[0u64;4];
    if !get(module,kind,record.as_mut_ptr()) || record[0] as i32!=kind || record[1]==0{return None;}
    let item=record[1] as *const u8;
    let id=*(item.add(8) as *const u32);
    if !sv_battle_object::is_active(id){return None;}
    let accessor=sv_battle_object::module_accessor(id);
    if accessor.is_null() || *(item.add(0x20) as *const *mut B)!=accessor{return None;}
    Some(id)
}
unsafe fn neutral(b:*mut B)->bool {
    [*FIGHTER_STATUS_KIND_WAIT,*FIGHTER_STATUS_KIND_WALK,*FIGHTER_STATUS_KIND_DASH,*FIGHTER_STATUS_KIND_RUN,
     *FIGHTER_STATUS_KIND_SQUAT_WAIT,*FIGHTER_STATUS_KIND_GUARD,*FIGHTER_STATUS_KIND_FALL,
     *FIGHTER_STATUS_KIND_JUMP,*FIGHTER_STATUS_KIND_JUMP_AERIAL].contains(&StatusModule::status_kind(b))
}
unsafe fn maintain_equipment(b:*mut B,i:usize,id:u32){
    // Same item action used by native permanent equipment at 6693d4,
    // 669440, 6695dc, 66967c and 6696fc. No detach/recreate cycle.
    let action=match i {
        0=>*ITEM_USAGIHAT_ACTION_INFINITY,1=>*ITEM_SUPERLEAF_ACTION_INFINITY,
        2=>*ITEM_ROCKETBELT_ACTION_INFINITY,3=>*ITEM_SCREW_ACTION_INFINITY,
        _=>*ITEM_BACKSHIELD_ACTION_INFINITY,
    };
    let item=sv_battle_object::module_accessor(id);
    if item.is_null(){return;}
    let flag=match i {
        0=>*ITEM_USAGIHAT_INSTANCE_WORK_FLAG_HAVE_INFINITY,
        1=>*ITEM_SUPERLEAF_INSTANCE_WORK_FLAG_HAVE_INFINITY,
        2=>*ITEM_ROCKETBELT_INSTANCE_WORK_FLAG_HAVE_INFINITY,
        3=>*ITEM_SCREW_INSTANCE_WORK_FLAG_HAVE_INFINITY,
        _=>*ITEM_BACKSHIELD_INSTANCE_WORK_FLAG_LIFE_INFINITY,
    };
    if !WorkModule::is_flag(item,flag){
        ItemModule::set_attach_item_action(b,app::ItemKind(KINDS[i]),action,1.0);
    }
    if i==2 {
        // Native getter returns the game's configured full fuel, rather than
        // a guessed value. Fighter attach initializes this same energy field.
        let maximum:unsafe extern "C" fn()->f32=
            std::mem::transmute(crate::native_ui::offset_to_addr(0x166fc60));
        let fuel=maximum();
        if fuel.is_finite() && fuel>0.0 {
            WorkModule::set_float(b,fuel,*FIGHTER_INSTANCE_WORK_ID_FLOAT_ROCKETBELT_BURNER_ENERGY_VALUE);
        }
    }
}
pub unsafe fn tick(b:*mut B,entry:usize,wearables:u8,wanted_size:i32){
    let mut s=STATES.lock().unwrap()[entry];
    if s.object!=(*b).battle_object_id {s=EMPTY;s.object=(*b).battle_object_id;}
    if [*FIGHTER_STATUS_KIND_DEAD,*FIGHTER_STATUS_KIND_REBIRTH,*FIGHTER_STATUS_KIND_ENTRY].contains(&StatusModule::status_kind(b)) {clear(entry);return;}
    // Maintenance is allowed during transition/Final/hitstop frames. Creation
    // and removal remain below the safety gate. Never adopt another item's ID.
    for (i,&kind) in KINDS.iter().enumerate(){
        if s.equip[i].owned.is_some() && s.equip[i].maintain(wearables&(1<<i)!=0,attached(b,kind)) {
            maintain_equipment(b,i,s.equip[i].owned.unwrap());
        }
    }
    if s.size.maintain(wanted_size,
        WorkModule::get_int(b,*FIGHTER_INSTANCE_WORK_ID_INT_SCALING_KIND),
        WorkModule::get_int(b,*FIGHTER_INSTANCE_WORK_ID_INT_SCALING_STATUS),
        WorkModule::is_flag(b,*FIGHTER_INSTANCE_WORK_ID_FLAG_KINOKO),
        WorkModule::get_int(b,*FIGHTER_INSTANCE_WORK_ID_INT_KINOKO_FRAME)) {
        WorkModule::set_int(b,LEASE,*FIGHTER_INSTANCE_WORK_ID_INT_KINOKO_FRAME);
    }
    if StopModule::is_stop(b) || StatusModule::is_changing(b) || app::Fighter::is_final_status_or_stage_transition(){return;}
    if wearables==0 && wanted_size==0 && s.equip.iter().all(|e|e.owned.is_none()) && s.size.phase==SizePhase::None {
        STATES.lock().unwrap()[entry]=s;return;
    }
    let Some(body)=crate::gameplay::native_fighter(entry,b) else{return;};
    if *((body as *const u8).add(0x440) as *const usize)!=*((b as *const u8).add(0x50) as *const usize){return;}
    let ready=neutral(b) && !WorkModule::is_flag(b,*FIGHTER_INSTANCE_WORK_ID_FLAG_ON_SCALING);
    for (i,&kind) in KINDS.iter().enumerate(){
        let wanted=wearables&(1<<i)!=0;
        if !wanted && s.equip[i].owned.is_none(){s.equip[i]=Equipment::EMPTY;continue;}
        let current=attached(b,kind);
        match s.equip[i].step(wanted,current,ready){
            EquipAction::Attach=>{
                // Avoid confusing a failed record validation with an empty slot.
                if ItemModule::is_attach_item(b,app::ItemKind(kind)){continue;}
                if ITEM_MANAGER.is_null() || ItemManager::get_num_of_active_item_all(ITEM_MANAGER)>=48 {continue;}
                ItemModule::attach_item(b,app::ItemKind(kind),0,false);
                s.equip[i].attached(attached(b,kind));
                if let Some(id)=s.equip[i].owned{maintain_equipment(b,i,id);}
            },
            EquipAction::Remove=>{ItemModule::eject_attach(b,app::ItemKind(kind),true,true);},
            EquipAction::None=>(),
        }
    }
    let kind=WorkModule::get_int(b,*FIGHTER_INSTANCE_WORK_ID_INT_SCALING_KIND);
    let status=WorkModule::get_int(b,*FIGHTER_INSTANCE_WORK_ID_INT_SCALING_STATUS);
    let active=WorkModule::is_flag(b,*FIGHTER_INSTANCE_WORK_ID_FLAG_KINOKO);
    let timer=WorkModule::get_int(b,*FIGHTER_INSTANCE_WORK_ID_INT_KINOKO_FRAME);
    let can_start=ready && !WorkModule::is_flag(b,*FIGHTER_INSTANCE_WORK_ID_FLAG_DISABLE_SCALING)
        && !WorkModule::is_flag(b,*FIGHTER_INSTANCE_WORK_ID_FLAG_DISABLE_INTERRUPT_SCALING);
    match s.size.step(wanted_size,kind,status,active,timer,can_start){
        SizeAction::Start(mode)=>{
            // Same handler called by the actual mushroom pickup, without spawning
            // a mushroom. The game chooses its own scale, stats, sounds and curve.
            let start:unsafe extern "C" fn(*mut app::Fighter,i32,i32)=
                std::mem::transmute(crate::native_ui::offset_to_addr(0x663fe0));
            start(body,4,if mode==1 {0}else{1});
            let after=WorkModule::get_int(b,*FIGHTER_INSTANCE_WORK_ID_INT_SCALING_STATUS);
            if WorkModule::get_int(b,*FIGHTER_INSTANCE_WORK_ID_INT_SCALING_KIND)!=4
                || ![if mode==1 {3}else{5},if mode==1 {4}else{6}].contains(&after){s.size.start_failed();}
        },
        SizeAction::Refresh=>WorkModule::set_int(b,LEASE,*FIGHTER_INSTANCE_WORK_ID_INT_KINOKO_FRAME),
        // Native timer expiry (66136c -> 6629c0 -> init/exit_big_small) performs
        // the complete return-to-normal lifecycle; never force scale or flags.
        SizeAction::Expire=>WorkModule::set_int(b,1,*FIGHTER_INSTANCE_WORK_ID_INT_KINOKO_FRAME),
        SizeAction::None=>(),
    }
    STATES.lock().unwrap()[entry]=s;
}
pub unsafe fn verify()->bool {
    SIGNATURES.iter().all(|&(at,words)|crate::v1304::same(at,words))
}
const SIGNATURES:&[(usize,&[u32])]=&[
    (0x2099010, &[0xf9406400, 0xf9400008, 0xf9414103, 0xd61f0060]),
    (0x474c10, &[0xfc1c0fe8, 0xa90157f6, 0xa9024ff4, 0xa9037bfd]),
    (0x474c80, &[0x8b081528, 0xf9400500, 0xf9400008, 0xf942a508]),
    (0x6693d4, &[0xf9400268, 0xf942a508, 0x1e2e1000, 0xaa1303e0]),
    (0x669440, &[0xf9400268, 0xf942a508, 0x1e2e1000, 0xaa1303e0]),
    (0x6695dc, &[0xf9400268, 0xf942a508, 0x1e2e1000, 0xaa1303e0]),
    (0x66967c, &[0xf9400268, 0xf942a508, 0x1e2e1000, 0xaa1303e0]),
    (0x6696fc, &[0xf9400268, 0xf942a508, 0x1e2e1000, 0xaa1303e0]),
    (0x166fc60, &[0xb001e268, 0xf941d908, 0xf9402908, 0xbd4efd00]),
    (0x6696d0, &[0xf94002a8, 0xbd4043e0, 0x52800441, 0xaa1503e0]),

    (0x473c40, &[0xf940140c, 0xb400026c, 0xf9400988, 0xb4000268]),
    (0x473ca0, &[0xa94025a8, 0x320003e0, 0xa9412daa, 0xa9012c4a]),
    (0x2098ee0, &[0xf9406400, 0xf9400008, 0xf940f904, 0x12000063]),
    (0x4735d0, &[0xd10203ff, 0xa90557f6, 0xa9064ff4, 0xa9077bfd]),
    (0x4737b0, &[0xd10203ff, 0xa90367fa, 0xa9045ff8, 0xa90557f6]),
    (0x2098fc0, &[0xf9406400, 0xf9400008, 0xf9412904, 0x12000042]),
    (0x474330, &[0xa9bc5ff8, 0xa90157f6, 0xa9024ff4, 0xa9037bfd]),
    (0x474120, &[0xd101c3ff, 0xf90013f9, 0xa9035ff8, 0xa90457f6]),
    (0x669518, &[0x52800c61, 0x2a1f03e2, 0x2a1703e3, 0xd63f0100]),
    (0x669e24, &[0xf9425e60, 0xf9400008, 0xf9412908, 0x710002df]),
    (0x663fe0, &[0xfc1a0fe8, 0xa90167fa, 0xa9025ff8, 0xa90357f6]),
    (0x664104, &[0xd285ae22, 0xf2a760a2, 0xf2c000c1, 0xf2c00182]),
    (0x66136c, &[0x71000718, 0x5400024c, 0xf9428ac0, 0xf9400008]),
    (0x6613ec, &[0x321e03e1, 0xaa1603e0, 0x94000573, 0xf9400268]),
    (0x6629c0, &[0xa9bc5ff8, 0xa90157f6, 0xa9024ff4, 0xa9037bfd]),
    (0x693280, &[0xf81b0ff9, 0xa9015ff8, 0xa90257f6, 0xa9034ff4]),
    (0x66a9a0, &[0xfc190fea, 0x6d00a3e9, 0xf9000ffb, 0xa90267fa]),
];
