use std::sync::Mutex;
use smash::{app::{self, lua_bind::*, sv_battle_object, sv_information}, lib::lua_const::*, lua2cpp::L2CFighterCommon};
use crate::settings::{Settings, Multiplier, next_target};

extern "C" {
    #[link_name = "_ZN3lib9SingletonIN3app14FighterManagerEE9instance_E"]
    pub(crate) static FIGHTER_MANAGER: *mut app::FighterManager;
}
const HEAL:u8=1;
const BREAK_SHIELD:u8=2;
struct Player {
    settings:Settings,
    cpu:crate::cpu::Override,
    hp_max:Option<f32>,
    vitals_known:bool,
    objects:Vec<(u32,[Multiplier;3])>,
    taunt_object:u32,
    taunt_latched:bool,
    pending:Option<(u32,u8)>,
    feedback:&'static str,
    feedback_row:usize,
}
impl Player {const fn new()->Self {Self {settings:Settings::DEFAULT,cpu:crate::cpu::Override::new(),hp_max:None,vitals_known:false,objects:Vec::new(),taunt_object:u32::MAX,taunt_latched:false,pending:None,feedback:"",feedback_row:0}}}
struct State {players:[Player;8], selected:usize}
static STATE:Mutex<State>=Mutex::new(State {players:[const {Player::new()};8],selected:0});

pub(crate) unsafe fn in_match()->bool {
    !FIGHTER_MANAGER.is_null() && sv_information::is_ready_go() && !FighterManager::is_result_mode(FIGHTER_MANAGER)
}
/// Enumerate native entries before resolving one: missing slots must never be
/// sent to get_fighter_entry. Resolve CURRENT actor every time for EIA/forms.
pub unsafe fn resolve(entry:usize)->Option<*mut app::BattleObjectModuleAccessor> {
    if entry>=8 || crate::switch::blocked(entry) || !in_match() {return None;}
    let count=FighterManager::entry_count(FIGHTER_MANAGER).clamp(0,8);
    if !(0..count).any(|i|FighterManager::get_entry_id(FIGHTER_MANAGER,i)==entry as i32) {return None;}
    let ptr=FighterManager::get_fighter_entry(FIGHTER_MANAGER,app::FighterEntryID(entry as i32)) as *mut app::FighterEntry;
    if ptr.is_null() {return None;}
    let id=FighterEntry::current_fighter_id(ptr) as u32;
    if !sv_battle_object::is_active(id) {return None;}
    let b=sv_battle_object::module_accessor(id);
    if b.is_null() || WorkModule::get_int(b,*FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID)!=entry as i32 {return None;}
    Some(b)
}
// Resolve the CURRENT native Fighter, and validate it against the callback body.
pub(crate) unsafe fn native_fighter(entry:usize,b:*mut app::BattleObjectModuleAccessor)->Option<*mut app::Fighter> {
    if resolve(entry)!=Some(b){return None;}
    let e=FighterManager::get_fighter_entry(FIGHTER_MANAGER,app::FighterEntryID(entry as i32)) as *const u8;
    if e.is_null(){return None;}
    let member=*e.add(0x5918) as usize;if member>=3{return None;}
    let body=*(e.add(0x4160+member*8) as *const *mut app::Fighter);
    if body.is_null() || *((body as *const u8).add(0x20) as *const *mut app::BattleObjectModuleAccessor)!=b {return None;}
    Some(body)
}
pub unsafe fn player()->Option<*mut app::BattleObjectModuleAccessor> {(0..8).find_map(|i|resolve(i))}
unsafe fn available()->u8 {(0..8).fold(0,|mask,i|mask|if resolve(i).is_some(){1<<i}else{0})}
fn selection(mask:u8)->usize {
    let mut state=STATE.lock().unwrap();
    if mask&(1<<state.selected)==0 {state.selected=next_target(state.selected,1,mask);}
    state.selected
}
pub unsafe fn selected_entry()->usize {selection(available())}
pub unsafe fn selected_kind() -> Option<i32> {
    let body = resolve(selected_entry())?;
    Some(app::utility::get_kind(&mut *body))
}
unsafe fn sync_vitals(b:*mut app::BattleObjectModuleAccessor,entry:usize)->Option<f32> {
    let hp_max=if app::FighterUtil::is_hp_mode(b) {
        let info=FighterManager::get_fighter_information(FIGHTER_MANAGER,app::FighterEntryID(entry as i32));
        if info.is_null(){None}else{let max=FighterInformation::hit_point_max(info,false);
            if max.is_finite() && max>=1.0 {Some(max)}else{None}}
    }else{None};
    let mut state=STATE.lock().unwrap();let p=&mut state.players[entry];
    if !p.vitals_known || p.hp_max.is_some()!=hp_max.is_some() {
        // A new stamina player starts at their current remaining HP, not 0HP.
        p.settings.lock_percent=hp_max.map_or(0,|max|crate::vitals::clamp_target((max-DamageModule::damage(b,0)).round() as i32,hp_max));
        p.vitals_known=true;
    }
    p.hp_max=hp_max;
    p.settings.lock_percent=crate::vitals::clamp_target(p.settings.lock_percent,hp_max);
    hp_max
}
unsafe fn cpu_context(entry:usize)->Option<crate::cpu::Context> {
    resolve(entry)?;
    let info=FighterManager::get_fighter_information(FIGHTER_MANAGER,app::FighterEntryID(entry as i32));
    if info.is_null() || !FighterInformation::is_operation_cpu(info){return None;}
    crate::cpu::Context::new(FighterManager::get_fighter_entry(FIGHTER_MANAGER,app::FighterEntryID(entry as i32)) as *mut app::FighterEntry)
}
pub unsafe fn selected_cpu()->bool {
    let entry=selection(available());
    if resolve(entry).is_none(){return false;}
    let info=FighterManager::get_fighter_information(FIGHTER_MANAGER,app::FighterEntryID(entry as i32));
    !info.is_null() && FighterInformation::is_operation_cpu(info)
}
unsafe fn selected_hp()->Option<f32> {
    let entry=selection(available());resolve(entry).and_then(|b|sync_vitals(b,entry))
}
pub unsafe fn label(row:usize)->&'static str {
    if matches!(row,12|13|14) && selected_hp().is_some() {
        return match row {12=>"HP lock",13=>"Lock HP",_=>"Heal to full HP"};
    }
    crate::settings::LABELS[row]
}
pub unsafe fn help_text(row:usize)->String {
    if matches!(row,12|13|14) {
        if let Some(max)=selected_hp() {return match row {
            12=>"Hold this fighter at the HP set below.".into(),
            13=>format!("Choose a target from 1 to {} HP in steps of 5.",max.floor() as i32),
            _=>"Restore full starting HP on resume. Also updates an active HP lock.".into(),
        };}
    }
    if (23..=29).contains(&row) {
        return format!("{} {}",crate::settings::help(row),crate::native_powerups::feedback(selected_entry(),row));
    }
    crate::settings::help(row).into()
}
pub fn title()->String {"Ultimate Mod Menu".into()}
pub unsafe fn value(row:usize)->String {
    let entry=selection(available());
    if row==30 {return stocks_for(entry).map_or_else(|| "Unavailable".into(), |(_, count)| count.to_string());}
    if row==20 {return cpu_context(entry).map_or("Unavailable".into(),|c| {
        let level=STATE.lock().unwrap().players[entry].cpu.display_level(c.rank());
        if level==0 {"Lv. 0 (Stay)".into()}else{format!("Lv. {}",level)}
    });}
    if row==9 {
        if resolve(entry).is_none() {return "Unavailable".into();}
        let info=FighterManager::get_fighter_information(FIGHTER_MANAGER,app::FighterEntryID(entry as i32));
        let cpu=!info.is_null() && FighterInformation::is_operation_cpu(info);
        return format!("P{}{}",entry+1,if cpu {" (CPU)"}else{""});
    }
    let hp_max=resolve(entry).and_then(|b|sync_vitals(b,entry));
    let state=STATE.lock().unwrap();let p=&state.players[entry];
    if row==13 && hp_max.is_some(){return format!("{} HP",p.settings.lock_percent);}
    if row==p.feedback_row && !p.feedback.is_empty() {return p.feedback.into();}
    p.settings.value(row)
}
unsafe fn can_edit_body(b:*mut app::BattleObjectModuleAccessor)->bool {
    let status=StatusModule::status_kind(b);
    status!=*FIGHTER_STATUS_KIND_DEAD && status!=*FIGHTER_STATUS_KIND_REBIRTH && status!=*FIGHTER_STATUS_KIND_ENTRY
}
unsafe fn can_break(b:*mut app::BattleObjectModuleAccessor)->bool {
    let status=StatusModule::status_kind(b);
    StatusModule::situation_kind(b)==*SITUATION_KIND_GROUND
        && [*FIGHTER_STATUS_KIND_WAIT,*FIGHTER_STATUS_KIND_WALK,*FIGHTER_STATUS_KIND_DASH,*FIGHTER_STATUS_KIND_RUN,
            *FIGHTER_STATUS_KIND_SQUAT,*FIGHTER_STATUS_KIND_SQUAT_WAIT,*FIGHTER_STATUS_KIND_GUARD_ON,
            *FIGHTER_STATUS_KIND_GUARD,*FIGHTER_STATUS_KIND_GUARD_OFF].contains(&status)
}
pub(crate) unsafe fn stocks_for(entry: usize) -> Option<(*mut app::FighterInformation, u32)> {
    let body = resolve(entry)?;
    if !can_edit_body(body) || app::Fighter::is_final_status_or_stage_transition()
        || FighterManager::is_final(FIGHTER_MANAGER) { return None; }
    let info = FighterManager::get_fighter_information(FIGHTER_MANAGER, app::FighterEntryID(entry as i32));
    crate::stocks::current(FIGHTER_MANAGER, info).map(|count| (info, count))
}

pub unsafe fn change(row:usize,step:i32) {
    let mask=available();let entry=selection(mask);
    if row==9 {STATE.lock().unwrap().selected=next_target(entry,step,mask);return;}
    let Some(b)=resolve(entry) else{return;};
    if row == 30 {
        if let Some((info, current)) = stocks_for(entry) {
            if let Some(next) = crate::stocks::adjusted(current, step) {
                crate::stocks::set(info, next);
            }
        }
        return;
    }
    if row==7 || (23..=29).contains(&row) {crate::native_powerups::retry(entry,row);}
    let hp_max=sync_vitals(b,entry);
    if row==20 {
        let Some(cpu)=cpu_context(entry) else{return;};
        {let mut state=STATE.lock().unwrap();state.players[entry].cpu.change(cpu.rank(),cpu.behavior(),step);}
        apply(b,entry);return;
    }
    if matches!(row,14|18) {
        let allowed=can_edit_body(b) && !app::Fighter::is_final_status_or_stage_transition() && !FighterManager::is_final(FIGHTER_MANAGER);
        let mut state=STATE.lock().unwrap();let p=&mut state.players[entry];
        p.feedback_row=row;
        if !allowed || row==18 && !can_break(b) {p.feedback=if row==18 {"Ground neutral"}else{"Unavailable"};return;}
        let object=(*b).battle_object_id;
        let previous=p.pending.filter(|(id,_)|*id==object).map_or(0,|(_,bits)|bits);
        p.pending=Some((object,previous|if row==14 {HEAL}else{BREAK_SHIELD}));
        p.feedback="On resume";
        if row==18 {p.settings.shield=false;}
    } else {
        let mut state=STATE.lock().unwrap();let p=&mut state.players[entry];
        if row==13 {
            p.settings.lock_percent=crate::vitals::clamp_target(p.settings.lock_percent+step*5,hp_max);
        }else{p.settings.change(row,step);}
        p.feedback="";
        if row==7 {p.cpu.reset();p.pending=None;p.settings.lock_percent=crate::vitals::healed_target(hp_max);}
    }
    apply(b,entry);
    crate::ability_trace::log(format!("P{} edit row={} step={} object={:#x} settings={:?}",entry+1,row,step,(*b).battle_object_id,STATE.lock().unwrap().players[entry].settings));
}
unsafe fn apply(b:*mut app::BattleObjectModuleAccessor,entry:usize) {
    if let Some(cpu)=cpu_context(entry) {
        let target={let mut state=STATE.lock().unwrap();let cp=&mut state.players[entry].cpu;
            cp.observe(cpu.rank());cp.target()};
        if let Some(rank)=target{cpu.apply(rank);}
    }
    let hp_max=sync_vitals(b,entry);
    let current=[PostureModule::scale(b),AttackModule::power_mul(b),AttackModule::reaction_mul(b)];
    let (s,next)={
        let mut state=STATE.lock().unwrap();let p=&mut state.players[entry];let id=(*b).battle_object_id;
        let index=match p.objects.iter().position(|(object,_)|*object==id) {
            Some(i)=>i,
            None=>{
                p.objects.retain(|(object,_)|sv_battle_object::is_active(*object));
                p.objects.push((id,[Multiplier::default();3]));p.objects.len()-1
            }
        };
        let s=p.settings;let factors=[s.scale,s.damage,s.knockback];let mut next=current;
        for i in 0..3 {
            // The mushroom animation owns scale through growth and shrink-back.
            // Restart our baseline afterwards, so a manual scale never fights it.
            if i==0 && (WorkModule::is_flag(b,*FIGHTER_INSTANCE_WORK_ID_FLAG_KINOKO)
                || WorkModule::is_flag(b,*FIGHTER_INSTANCE_WORK_ID_FLAG_ON_SCALING)) {
                p.objects[index].1[i]=Multiplier::default(); continue;
            }
            next[i]=p.objects[index].1[i].apply(current[i],factors[i] as f32/100.0);
        }
        (s,next)
    };
    crate::modifiers::publish(entry,b,s);
    for i in 0..3 {
        if next[i].is_finite() && (next[i]-current[i]).abs()>0.0001 {
            match i {
                0=>PostureModule::set_scale(b,next[i],false),
                1=>{AttackModule::set_power_mul(b,next[i]);},
                _=>{AttackModule::set_reaction_mul(b,next[i]);},
            }
        }
    }
    if !can_edit_body(b) {return;}
    // Refresh every frame: checking only NORMAL would leave expiry-frame gaps.
    // force=false uses max(existing_timer,2), verified at native 46a680;
    // a star/respawn's longer timer and separate XLU protection stay intact.
    if s.invincible {
        HitModule::set_invincible_frame_global(b,2,false,0);
    }
    if s.damage_lock {set_percent(b,crate::vitals::target_damage(s.lock_percent,hp_max));}
    if s.shield {
        let max=WorkModule::get_float(b,*FIGHTER_INSTANCE_WORK_ID_FLOAT_GUARD_SHIELD_MAX);
        if max.is_finite() && max>0.0 {WorkModule::set_float(b,max,*FIGHTER_INSTANCE_WORK_ID_FLOAT_GUARD_SHIELD);}
    }
}
unsafe fn set_percent(b:*mut app::BattleObjectModuleAccessor,percent:f32) {
    let current=DamageModule::damage(b,0);
    if current.is_finite() && (percent-current).abs()>0.001 {DamageModule::add_damage(b,percent-current,0);}
}
pub(crate) fn swap_lock(entry:usize)->Option<i32>{
    let s=STATE.lock().unwrap().players[entry].settings;
    s.damage_lock.then_some(s.lock_percent)
}
/// The player owns settings and CPU rank. All actor-specific state dies with
/// the outgoing body, even if the object allocator recycled the same ID.
pub(crate) unsafe fn finish_switch(entry:usize,b:*mut app::BattleObjectModuleAccessor,
    stocks:u32,damage:f32,hp_max:Option<f32>,keep:bool)->Result<(),&'static str>{
    {
        let mut state=STATE.lock().unwrap();
        let p=&mut state.players[entry];
        p.objects.clear();p.taunt_object=u32::MAX;p.taunt_latched=false;
        p.pending=None;p.feedback="";p.feedback_row=0;
        if !keep {p.settings=Settings::DEFAULT;p.vitals_known=false;}
    }
    crate::coatings::clear(entry);
    crate::native_powerups::clear(entry);
    let info=FighterManager::get_fighter_information(FIGHTER_MANAGER,app::FighterEntryID(entry as i32));
    if info.is_null(){return Err("Missing stock data after switch.")}
    let current=crate::stocks::current(FIGHTER_MANAGER,info).ok_or("Stock check failed after switch.")?;
    if current!=stocks {crate::stocks::set(info,stocks);}
    if app::FighterUtil::is_hp_mode(b)!=hp_max.is_some() || sync_vitals(b,entry)!=hp_max {
        return Err("Player HP rules changed. Check before resuming.");
    }
    set_percent(b,damage);
    apply(b,entry);
    if crate::stocks::current(FIGHTER_MANAGER,info)!=Some(stocks){return Err("Check stocks before resuming.")}
    let settings=STATE.lock().unwrap().players[entry].settings;
    let target=crate::vitals::swap_damage(damage,true,settings.damage_lock.then_some(settings.lock_percent),hp_max);
    let actual=DamageModule::damage(b,0);
    if !crate::vitals::live(actual,hp_max) || (actual-target).abs()>0.05{
        return Err(if hp_max.is_some() {"Check remaining HP before resuming."} else {"Check damage before resuming."});
    }
    if let Some(max)=hp_max {crate::ability_trace::log(format!("Swap P{} HP={}/{} stocks={}",entry+1,max-actual,max,stocks));}
    Ok(())
}
unsafe fn actions(b:*mut app::BattleObjectModuleAccessor,entry:usize) {
    let pending=STATE.lock().unwrap().players[entry].pending.take();
    let Some((object,actions))=pending else{return;};
    let valid=object==(*b).battle_object_id && can_edit_body(b)
        && !app::Fighter::is_final_status_or_stage_transition() && !FighterManager::is_final(FIGHTER_MANAGER);
    if !valid {
        STATE.lock().unwrap().players[entry].feedback="Cancelled";return;
    }
    if actions&HEAL!=0 {
        let hp_max=sync_vitals(b,entry);
        {let mut state=STATE.lock().unwrap();let p=&mut state.players[entry];if p.settings.damage_lock {p.settings.lock_percent=crate::vitals::healed_target(hp_max);}}
        set_percent(b,0.0);
    }
    let mut feedback="Done";
    if actions&BREAK_SHIELD!=0 {
        if can_break(b) && !StatusModule::is_changing(b) && !StopModule::is_stop(b) {
            WorkModule::set_float(b,0.0,*FIGHTER_INSTANCE_WORK_ID_FLOAT_GUARD_SHIELD);
            StatusModule::change_status_request_from_script(b,*FIGHTER_STATUS_KIND_SHIELD_BREAK_FLY,true);
        } else {feedback="Break cancelled";}
    }
    STATE.lock().unwrap().players[entry].feedback=feedback;
}
unsafe fn taunt_final(fighter:&mut L2CFighterCommon,entry:usize,s:Settings,status:i32)->bool {
    let b=fighter.module_accessor;
    let id=(*b).battle_object_id;
    let mut guard=STATE.lock().unwrap();
    let state=&mut guard.players[entry];
    if state.taunt_object!=id || status!=*FIGHTER_STATUS_KIND_APPEAL {
        state.taunt_object=id;state.taunt_latched=false;
    }
    if s.final_taunt==0 || state.taunt_latched || status!=*FIGHTER_STATUS_KIND_APPEAL {return false;}
    let motion=MotionModule::motion_kind(b);
    let motions=match s.final_taunt {
        1=>[smash::hash40("appeal_hi_l"),smash::hash40("appeal_hi_r")],
        2=>[smash::hash40("appeal_s_l"),smash::hash40("appeal_s_r")],
        _=>[smash::hash40("appeal_lw_l"),smash::hash40("appeal_lw_r")],
    };
    if !motions.contains(&motion) {return false;}
    crate::ability_trace::event(entry,8);
    state.taunt_latched=true;
    drop(guard);
    // Only a real, freshly entered taunt may activate this. Never interrupt
    // damage/capture, respawn, a cinematic, or another player's Final Smash.
    if MotionModule::frame(b)>3.0 || StatusModule::situation_kind(b)!=*SITUATION_KIND_GROUND
        || app::Fighter::is_final_status_or_stage_transition()
        || FighterManager::is_final(FIGHTER_MANAGER) {return false;}
    if !WorkModule::is_flag(b,*FIGHTER_INSTANCE_WORK_ID_FLAG_FINAL_AVAILABLE) {
        app::Fighter::set_final(fighter.lua_state_agent,0,id);
    }
    if WorkModule::is_flag(b,*FIGHTER_INSTANCE_WORK_ID_FLAG_FINAL_AVAILABLE) {
        StatusModule::change_status_request_from_script(b,*FIGHTER_STATUS_KIND_FINAL,true);
        crate::ability_trace::event(entry,6);
        return true;
    }
    false
}
unsafe extern "C" fn frame(fighter:&mut L2CFighterCommon) {
    let b=fighter.module_accessor;
    if b.is_null() {return;}
    let entry=WorkModule::get_int(b,*FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID);
    if !(0..8).contains(&entry) {return;}
    crate::ability_trace::event(entry as usize,0);
    crate::ability_trace::sample(entry as usize,b);
    if !in_match() {
        crate::ability_trace::event(entry as usize,7);
        let mut state=STATE.lock().unwrap();
        for p in &mut state.players {*p=Player::new();}
        state.selected=0;crate::modifiers::clear();crate::switch::reset_match();crate::stage::reset();
        crate::extra_powers::reset(entry as usize);crate::coatings::clear(entry as usize);crate::native_powerups::clear(entry as usize);return;
    }
    let entry=entry as usize;
    if resolve(entry)!=Some(b) {return;}
    if entry==0 {crate::stage::observe();}
    crate::ability_trace::event(entry,1);
    // Apply behavior changes on resume, never reset AI while drawing the menu.
    if !StopModule::is_stop(b) && !StatusModule::is_changing(b)
        && !app::Fighter::is_final_status_or_stage_transition() {
        if let Some(cpu)=cpu_context(entry) {
            let target=STATE.lock().unwrap().players[entry].cpu.behavior_target(cpu.behavior());
            if let Some(kind)=target {
                cpu.apply_behavior(kind);
            }
        }
    }
    crate::extra_powers::frame(b,entry);
    actions(b,entry);
    apply(b,entry);
    let s=STATE.lock().unwrap().players[entry].settings;
    crate::coatings::tick(b,entry,s.coating);
    crate::native_powerups::tick(b,entry,s.wearables,s.mushroom);
    let status=StatusModule::status_kind(b);
    if !can_edit_body(b) || StatusModule::is_changing(b) || StopModule::is_stop(b) {return;}
    crate::ability_trace::event(entry,2);
    if taunt_final(fighter,entry,s,status) {return;}
    if s.turbo && AttackModule::is_infliction_status(b,*COLLISION_KIND_MASK_HIT) {CancelModule::enable_cancel(b);crate::ability_trace::event(entry,5);}
    // Only refresh during ordinary aerial states. Never cancel an active
    // dodge, helpless recovery, hitstun, capture, or Final Smash.
    if s.air_dodge && StatusModule::situation_kind(b)==*SITUATION_KIND_AIR
        && [*FIGHTER_STATUS_KIND_FALL,*FIGHTER_STATUS_KIND_FALL_AERIAL,
            *FIGHTER_STATUS_KIND_JUMP,*FIGHTER_STATUS_KIND_JUMP_AERIAL,
            *FIGHTER_STATUS_KIND_ATTACK_AIR].contains(&status) {
        WorkModule::off_flag(b,*FIGHTER_INSTANCE_WORK_ID_FLAG_DISABLE_ESCAPE_AIR);
    }
    if s.jumps && StatusModule::situation_kind(b)==*SITUATION_KIND_AIR {
        if WorkModule::get_int(b,*FIGHTER_INSTANCE_WORK_ID_INT_JUMP_COUNT)>1 {WorkModule::set_int(b,1,*FIGHTER_INSTANCE_WORK_ID_INT_JUMP_COUNT);crate::ability_trace::event(entry,4);}
    }
}
pub fn install() {smashline::Agent::new("fighter").on_line(smashline::Main,frame).install();}
