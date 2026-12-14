//! Native 13.0.5 power lifecycles and resource refills for all matching actors.
use smash::{app::{self,lua_bind::*,BattleObjectModuleAccessor as Boma},lib::lua_const::*,hash40};
use crate::{extras::enabled,extra_wing,gameplay};
use std::sync::Mutex;
struct Owner {object:u32,rage:bool,rage_done:bool}
impl Owner {const fn new()->Self{Self{object:u32::MAX,rage:false,rage_done:false}}}
static OWNERS:Mutex<[Owner;8]>=Mutex::new([const{Owner::new()};8]);
unsafe fn rage(b:*mut Boma,on:bool){
    let call:unsafe extern "C" fn(*mut Boma,bool)=std::mem::transmute(crate::native_ui::offset_to_addr(0x931ac0));call(b,on);
}
pub unsafe fn reset(entry:usize){
    extra_wing::release(entry);
    let mut owners=OWNERS.lock().unwrap();let owner=&mut owners[entry];
    if owner.rage && app::sv_battle_object::is_active(owner.object){
        let b=app::sv_battle_object::module_accessor(owner.object);
        if !b.is_null() && app::utility::get_kind(&mut *b)==*FIGHTER_KIND_DEMON{
            rage(b,false);WorkModule::set_flag(b,owner.rage_done,*FIGHTER_DEMON_INSTANCE_WORK_ID_FLAG_ENABLE_RAGE_SYSTEM_DONE);
        }
    }
    *owner=Owner::new();
}
unsafe fn eligible(b:*mut Boma,index:usize,kind:i32)->bool {
    !b.is_null() && enabled(index) && gameplay::in_match() && app::utility::get_kind(&mut *b)==kind
}
// Native GO and Aura query hooks keep normal animation, effects and HUD paths.
#[skyline::hook(offset = crate::v1304::o(0x971250))]
unsafe extern "C" fn umm161_go(work:*mut u8,damage:*mut u8)->u64 {
    let b=if work.is_null(){std::ptr::null_mut()}else{*(work.add(8) as *const *mut Boma)};
    if eligible(b,5,*FIGHTER_KIND_DOLLY){1}else{original!()(work,damage)}
}
unsafe fn max_aura(b:*mut Boma,hp:bool)->Option<f32>{
    if !eligible(b,7,*FIGHTER_KIND_LUCARIO){return None;}
    // The native Aura cap lives in FighterParamAccessor's Lucario tables.
    // param_auracharge is a WuBor-only extension and is absent in vanilla.
    // Native normal: c5c064 -> manager+a10 -> e0, clamp upper at+20.
    // Native HP: c5be80 -> manager+a10 -> f8, clamp upper at+18.
    let manager=*(crate::native_ui::offset_to_addr(0x52bc3b0) as *const *const u8);
    if manager.is_null(){return None;}
    let lucario=*(manager.add(0xa10) as *const *const u8);
    if lucario.is_null(){return None;}
    let table=*(lucario.add(if hp {0xf8}else{0xe0}) as *const *const u8);
    if table.is_null(){return None;}
    let max=*(table.add(if hp {0x18}else{0x20}) as *const f32);
    (max.is_finite() && max>0.0).then_some(max)
}
#[skyline::hook(offset = crate::v1304::o(0xc5c010))]
unsafe extern "C" fn umm161_aura(b:*mut Boma)->f32{max_aura(b,false).unwrap_or_else(||original!()(b))}
#[skyline::hook(offset = crate::v1304::o(0xc5be40))]
unsafe extern "C" fn umm161_aura_hp(work:*mut u8)->f32{
    let b=if work.is_null(){std::ptr::null_mut()}else{*(work.add(8) as *const *mut Boma)};
    max_aura(b,true).unwrap_or_else(||original!()(work))
}
pub fn install(){skyline::install_hooks!(umm161_go,umm161_aura,umm161_aura_hp);}

pub unsafe fn frame(b:*mut Boma,entry:usize){
    let object=(*b).battle_object_id;
    let old=OWNERS.lock().unwrap()[entry].object;
    if old!=object {reset(entry);OWNERS.lock().unwrap()[entry].object=object;}
    let status=StatusModule::status_kind(b);
    if [*FIGHTER_STATUS_KIND_ENTRY,*FIGHTER_STATUS_KIND_DEAD,*FIGHTER_STATUS_KIND_REBIRTH].contains(&status){reset(entry);return;}
    if StopModule::is_stop(b) || StatusModule::is_changing(b) || app::Fighter::is_final_status_or_stage_transition(){return;}
    let kind=app::utility::get_kind(&mut *b);
    let neutral=[*FIGHTER_STATUS_KIND_WAIT,*FIGHTER_STATUS_KIND_WALK,*FIGHTER_STATUS_KIND_DASH,*FIGHTER_STATUS_KIND_RUN,
        *FIGHTER_STATUS_KIND_FALL,*FIGHTER_STATUS_KIND_FALL_AERIAL,*FIGHTER_STATUS_KIND_JUMP,*FIGHTER_STATUS_KIND_JUMP_AERIAL,
        *FIGHTER_STATUS_KIND_SQUAT_WAIT,*FIGHTER_STATUS_KIND_GUARD,*FIGHTER_STATUS_KIND_APPEAL].contains(&status);
    if kind==*FIGHTER_KIND_EDGE {extra_wing::tick(b,entry,enabled(0));}
    if kind==*FIGHTER_KIND_CLOUD && enabled(1){
        if !WorkModule::is_flag(b,*FIGHTER_CLOUD_INSTANCE_WORK_ID_FLAG_LIMIT_BREAK) && neutral {
            let call:unsafe extern "C" fn(*mut Boma,f32,bool)=std::mem::transmute(crate::native_ui::offset_to_addr(0x8dc160));
            call(b,100.0,false);
        }
        if WorkModule::is_flag(b,*FIGHTER_CLOUD_INSTANCE_WORK_ID_FLAG_LIMIT_BREAK){
            WorkModule::set_int(b,900,*FIGHTER_CLOUD_INSTANCE_WORK_ID_INT_LIMIT_BREAK_CLEAR_FRAME);
        }
    }
    if kind==*FIGHTER_KIND_DEMON {
        let mut owners=OWNERS.lock().unwrap();let owner=&mut owners[entry];
        if enabled(2){
            if !owner.rage {owner.rage_done=WorkModule::is_flag(b,*FIGHTER_DEMON_INSTANCE_WORK_ID_FLAG_ENABLE_RAGE_SYSTEM_DONE);owner.rage=true;}
            if neutral && !WorkModule::is_flag(b,*FIGHTER_DEMON_INSTANCE_WORK_ID_FLAG_ENABLE_RAGE_SYSTEM){rage(b,true);}
        }else if owner.rage && neutral {
            rage(b,false);WorkModule::set_flag(b,owner.rage_done,*FIGHTER_DEMON_INSTANCE_WORK_ID_FLAG_ENABLE_RAGE_SYSTEM_DONE);owner.rage=false;
        }
    }
    if kind==*FIGHTER_KIND_BRAVE && enabled(3){
        let max=WorkModule::get_float(b,*FIGHTER_BRAVE_INSTANCE_WORK_ID_FLOAT_MAX_SP);
        if max.is_finite() && max>0.0 && WorkModule::get_float(b,*FIGHTER_BRAVE_INSTANCE_WORK_ID_FLOAT_SP)<max {
            if let Some(body)=gameplay::native_fighter(entry,b){app::FighterSpecializer_Brave::set_sp(body,max,false);}
        }
    }
    if kind==*FIGHTER_KIND_JACK && enabled(4){
        let article=*FIGHTER_JACK_GENERATE_ARTICLE_DOYLE;
        if ArticleModule::is_exist(b,article) && WorkModule::is_flag(b,*FIGHTER_JACK_INSTANCE_WORK_ID_FLAG_DOYLE_EXIST)
            && !WorkModule::is_flag(b,*FIGHTER_JACK_INSTANCE_WORK_ID_FLAG_DOYLE_END){
            ArticleModule::set_float(b,article,1800.0,*WEAPON_JACK_DOYLE_INSTANCE_WORK_ID_FLOAT_LIFE);
            WorkModule::set_float(b,100.0,*FIGHTER_JACK_INSTANCE_WORK_ID_FLOAT_REBEL_GAUGE);
        }else if neutral && !WorkModule::is_flag(b,*FIGHTER_JACK_INSTANCE_WORK_ID_FLAG_DOYLE_SUMMON) && !WorkModule::is_flag(b,*FIGHTER_JACK_INSTANCE_WORK_ID_FLAG_DOYLE_END){
            app::FighterSpecializer_Jack::add_rebel_gauge(b,app::FighterEntryID(entry as i32),100.0);
            WorkModule::on_flag(b,*FIGHTER_JACK_INSTANCE_WORK_ID_FLAG_DOYLE_SUMMON);
            app::FighterSpecializer_Jack::check_doyle_summon_dispatch(b,true,false);
        }
    }
    if kind==*FIGHTER_KIND_LITTLEMAC && enabled(6) && neutral {
        WorkModule::set_float(b,100.0,*FIGHTER_LITTLEMAC_INSTANCE_WORK_ID_FLOAT_KO_GAGE);
    }
    if kind==*FIGHTER_KIND_WARIO && enabled(8) && neutral {
        let max=WorkModule::get_param_float(b,hash40("param_special_lw"),hash40("gass_max_time"));
        if max.is_finite() && max>0.0 {
            WorkModule::set_int(b,(max*60.0) as i32,*FIGHTER_WARIO_INSTANCE_WORK_ID_INT_GASS_COUNT);
            WorkModule::set_int(b,*FIGHTER_WARIO_GASS_LEVEL_FLY,*FIGHTER_WARIO_INSTANCE_WORK_ID_INT_GASS_LEVEL);
        }
    }
    if kind==*FIGHTER_KIND_REFLET && enabled(9){
        app::FighterSpecializer_Reflet::charge_points(b.cast());
        // A positive revival countdown means Levin is still unavailable.
        // Let the native countdown reach zero and perform its own restoration.
        if WorkModule::get_int(b,*FIGHTER_REFLET_INSTANCE_WORK_ID_INT_THUNDER_SWORD_REVIVAL_COUNT)>1{
            WorkModule::set_int(b,1,*FIGHTER_REFLET_INSTANCE_WORK_ID_INT_THUNDER_SWORD_REVIVAL_COUNT);
        }
    }
    if kind==*FIGHTER_KIND_BUDDY && enabled(10){WorkModule::set_int(b,5,*FIGHTER_BUDDY_INSTANCE_WORK_ID_INT_SPECIAL_S_REMAIN);}
    if kind==*FIGHTER_KIND_INKLING && enabled(11){
        if let Some(body)=gameplay::native_fighter(entry,b){
            let max=app::FighterSpecializer_Inkling::get_ink_max(body);
            if max.is_finite() && max>0.0 && WorkModule::get_float(b,*FIGHTER_INKLING_INSTANCE_WORK_ID_FLOAT_INK)<max {
                app::FighterSpecializer_Inkling::change_ink(body,max);
            }
        }
    }
    if kind==*FIGHTER_KIND_ROBOT {
        if enabled(12){
            // Exact 13.0.5 native fill/clamp keys at105c004 and105c738.
            let max=WorkModule::get_param_float(b,0x1086bc4a93,0x10a36a7385);
            if max.is_finite() && max>0.0 {WorkModule::set_float(b,max,*FIGHTER_ROBOT_INSTANCE_WORK_ID_FLOAT_BURNER_ENERGY_VALUE);}
        }
        if enabled(13) && neutral {
            let max=WorkModule::get_param_float(b,0x0f899192aa,0x136d75687b);
            // Leave the last charge tick to the native routine105c684, which
            // creates its ready effect once and clamps to the real maximum.
            if max.is_finite() && max>1.0 && WorkModule::get_float(b,*FIGHTER_ROBOT_INSTANCE_WORK_ID_FLOAT_BEAM_ENERGY_VALUE)<max-1.0 {
                WorkModule::set_float(b,max-1.0,*FIGHTER_ROBOT_INSTANCE_WORK_ID_FLOAT_BEAM_ENERGY_VALUE);
            }
        }
    }
}

pub unsafe fn verify()->bool {
    for &(at,expected) in SIGNATURES {
        if !crate::v1304::same(at,expected){skyline::println!("[UMM] Extra native mismatch: {:x}",at);return false;}
    }
    true
}
// Generated from the exact supported executable; checked again before install.
const SIGNATURES:&[(usize,&[u32])]=&[
    (0xc5c064, &[0x90023308, 0xf941d908, 0xf9450908, 0xf9407114]),
    (0xc5c174, &[0xbd402e81, 0x1e210860, 0x2d438a81, 0x1e222000]),
    (0xc5be80, &[0xb0023308, 0xf941d908, 0xaa1403e0, 0xf9450908]),
    (0xc5bfdc, &[0x2d428a61, 0xa9414ff4, 0x1e222000, 0x1e20cc42]),
    (0x8dbb60, &[0xf9400268, 0xf9404d08, 0x11001ec1, 0xaa1303e0]),

    (0x931ac0, &[0xd10283ff, 0xa9046ffc, 0xa90567fa, 0xa9065ff8]),
    (0x8dc160, &[0xd10303ff, 0x6d0523e9, 0xa9066ffc, 0xa90767fa]),
    (0x971250, &[0x6dbc2beb, 0x6d0123e9, 0xa9024ff4, 0xa9037bfd]),
    (0xc5c010, &[0x6dba33ed, 0x6d012beb, 0x6d0223e9, 0xa90357f6]),
    (0xc5be40, &[0xfc1d0fe8, 0xf90007f5, 0xa9014ff4, 0xa9027bfd]),
    (0x105c004, &[0xf94002c8, 0xf9413908, 0xd2895261, 0xf2b0d781]),
    (0x105c684, &[0xf9400268, 0xf9413908, 0xd2925541, 0xf2b13221]),
    (0x105c738, &[0xf9402ab3, 0xf9400268, 0xf9413908, 0xd2895274]),
];
