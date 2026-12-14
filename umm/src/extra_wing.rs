#![allow(static_mut_refs)]

use smash::{
    app::{lua_bind::*, BattleObjectModuleAccessor},
    lib::lua_const::*,
};


const PLAYER_COUNT: usize = 8;
const ACTIVATION_IDLE: u8 = 0;
const ACTIVATION_WAIT_TEARDOWN: u8 = 1;
const ACTIVATION_FORCE_FIRST: u8 = 2;
const ACTIVATION_FORCE_REPEAT: u8 = 3;
const REQUIRED_STABLE_FRAMES: u16 = 5;
const TEARDOWN_TIMEOUT_FRAMES: u16 = 600;
const ACTIVATION_TIMEOUT_FRAMES: u16 = 30;
const NATIVE_STATE_NONE: i32 = -1;

// These values are deliberately stored by this plugin instead of borrowing
// Sephiroth work IDs. The actual form is still entirely the game's native
// FIGHTER_EDGE One-Winged state.
static mut CONTROLLED: [bool; PLAYER_COUNT] = [false; PLAYER_COUNT];
static mut DESIRED_WING: [bool; PLAYER_COUNT] = [false; PLAYER_COUNT];
static mut OBJECT: [u32; PLAYER_COUNT] = [u32::MAX; PLAYER_COUNT];
static mut FAILED: [bool; PLAYER_COUNT] = [false; PLAYER_COUNT];

static mut FORCE_FLAGS_ACTIVE: [bool; PLAYER_COUNT] = [false; PLAYER_COUNT];
static mut SAVED_RULE_HP: [bool; PLAYER_COUNT] = [false; PLAYER_COUNT];
static mut SAVED_SUDDEN_DEATH: [bool; PLAYER_COUNT] = [false; PLAYER_COUNT];
static mut ACTIVATION_PHASE: [u8; PLAYER_COUNT] = [ACTIVATION_IDLE; PLAYER_COUNT];
static mut ACTIVATION_FRAMES: [u16; PLAYER_COUNT] = [0; PLAYER_COUNT];
static mut STABLE_TEARDOWN_FRAMES: [u16; PLAYER_COUNT] = [0; PLAYER_COUNT];

unsafe fn native_wing_is_active(boma: *mut BattleObjectModuleAccessor) -> bool {
    WorkModule::is_flag(
        boma,
        *FIGHTER_EDGE_INSTANCE_WORK_ID_FLAG_ONE_WINGED_ACTIVATED,
    )
}

unsafe fn restore_native_rule_flags(boma: *mut BattleObjectModuleAccessor, entry: usize) {
    if !FORCE_FLAGS_ACTIVE[entry] {
        return;
    }

    WorkModule::set_flag(
        boma,
        SAVED_RULE_HP[entry],
        *FIGHTER_EDGE_INSTANCE_WORK_ID_FLAG_IS_RULE_HP,
    );
    WorkModule::set_flag(
        boma,
        SAVED_SUDDEN_DEATH[entry],
        *FIGHTER_EDGE_INSTANCE_WORK_ID_FLAG_SUDDEN_DEATH,
    );
    FORCE_FLAGS_ACTIVE[entry] = false;
}

unsafe fn request_native_wing_on(boma: *mut BattleObjectModuleAccessor, entry: usize) {
    // Sephiroth's native routine guarantees Wing in the Stamina sudden-death
    // case. These are cleared as soon as the real ACTIVATED flag appears.
    if !FORCE_FLAGS_ACTIVE[entry] {
        SAVED_RULE_HP[entry] =
            WorkModule::is_flag(boma, *FIGHTER_EDGE_INSTANCE_WORK_ID_FLAG_IS_RULE_HP);
        SAVED_SUDDEN_DEATH[entry] =
            WorkModule::is_flag(boma, *FIGHTER_EDGE_INSTANCE_WORK_ID_FLAG_SUDDEN_DEATH);
        FORCE_FLAGS_ACTIVE[entry] = true;
    }
    WorkModule::on_flag(boma, *FIGHTER_EDGE_INSTANCE_WORK_ID_FLAG_IS_RULE_HP);
    WorkModule::on_flag(boma, *FIGHTER_EDGE_INSTANCE_WORK_ID_FLAG_SUDDEN_DEATH);
}

unsafe fn native_teardown_is_complete(boma: *mut BattleObjectModuleAccessor) -> bool {
    !native_wing_is_active(boma)
        && WorkModule::get_int(
            boma,
            *FIGHTER_EDGE_INSTANCE_WORK_ID_INT_ONE_WINGED_WING_STATE,
        ) == NATIVE_STATE_NONE
        && WorkModule::get_int(
            boma,
            *FIGHTER_EDGE_INSTANCE_WORK_ID_INT_ONE_WINGED_HAIR_STATE,
        ) == 0
        && WorkModule::get_int(
            boma,
            *FIGHTER_EDGE_INSTANCE_WORK_ID_INT_ONE_WINGED_MOTION_BLEND_STATE,
        ) == NATIVE_STATE_NONE
        && WorkModule::get_int(
            boma,
            *FIGHTER_EDGE_INSTANCE_WORK_ID_INT_ONE_WINGED_DEACTIVATE_WING_FRAME,
        ) <= 0
        && WorkModule::is_flag(
            boma,
            *FIGHTER_EDGE_INSTANCE_WORK_ID_FLAG_ONE_WINGED_HAIR_OFF_CHANGED,
        )
        && !WorkModule::is_flag(
            boma,
            *FIGHTER_EDGE_INSTANCE_WORK_ID_FLAG_ONE_WINGED_HAIR_OFF_REQ,
        )
        && !WorkModule::is_flag(
            boma,
            *FIGHTER_EDGE_INSTANCE_WORK_ID_FLAG_ONE_WINGED_FLARE_EFFECT_ON,
        )
        && !WorkModule::is_flag(
            boma,
            *FIGHTER_EDGE_INSTANCE_WORK_ID_FLAG_ONE_WINGED_FLARE_EFFECT_FLICKER_ON,
        )
        && !WorkModule::is_flag(
            boma,
            *FIGHTER_EDGE_INSTANCE_WORK_ID_FLAG_ONE_WINGED_WING_OFF_REQ,
        )
}

unsafe fn reset_completed_native_cycle(boma: *mut BattleObjectModuleAccessor) {
    // This is only called after the native wing and hair teardown helpers have
    // reported their fully idle states for several consecutive frames. Put
    // every transient they own back at the same idle values before releasing
    // vanilla's once-per-stock lock.
    WorkModule::set_float(
        boma,
        0.0,
        *FIGHTER_EDGE_INSTANCE_WORK_ID_FLOAT_ONE_WINGED_ACTIVATE_POINT,
    );
    WorkModule::set_float(
        boma,
        0.0,
        *FIGHTER_EDGE_INSTANCE_WORK_ID_FLOAT_ONE_WINGED_DEACTIVATE_POINT,
    );
    WorkModule::set_float(
        boma,
        1.0,
        *FIGHTER_EDGE_INSTANCE_WORK_ID_FLOAT_ONE_WINGED_ATTACK_POWER_MUL,
    );

    WorkModule::set_int(
        boma,
        0,
        *FIGHTER_EDGE_INSTANCE_WORK_ID_INT_ONE_WINGED_HAIR_STATE,
    );
    WorkModule::set_int(
        boma,
        0,
        *FIGHTER_EDGE_INSTANCE_WORK_ID_INT_ONE_WINGED_MOTION_BLEND_FRAME,
    );
    WorkModule::set_int(
        boma,
        NATIVE_STATE_NONE,
        *FIGHTER_EDGE_INSTANCE_WORK_ID_INT_ONE_WINGED_MOTION_BLEND_STATE,
    );
    WorkModule::set_int(
        boma,
        0,
        *FIGHTER_EDGE_INSTANCE_WORK_ID_INT_ONE_WINGED_DEACTIVATE_WING_FRAME,
    );
    WorkModule::set_int(
        boma,
        NATIVE_STATE_NONE,
        *FIGHTER_EDGE_INSTANCE_WORK_ID_INT_ONE_WINGED_WING_STATE,
    );
    WorkModule::set_int(
        boma,
        0,
        *FIGHTER_EDGE_INSTANCE_WORK_ID_INT_ONE_WINGED_FLARE_EFFECT_FRAME,
    );
    WorkModule::set_int(
        boma,
        0,
        *FIGHTER_EDGE_INSTANCE_WORK_ID_INT_ONE_WINGED_PROCESS,
    );

    WorkModule::off_flag(
        boma,
        *FIGHTER_EDGE_INSTANCE_WORK_ID_FLAG_ONE_WINGED_HAIR_OFF_REQ,
    );
    WorkModule::on_flag(
        boma,
        *FIGHTER_EDGE_INSTANCE_WORK_ID_FLAG_ONE_WINGED_HAIR_OFF_CHANGED,
    );
    WorkModule::off_flag(
        boma,
        *FIGHTER_EDGE_INSTANCE_WORK_ID_FLAG_ONE_WINGED_JUMP_PLUS,
    );
    WorkModule::off_flag(
        boma,
        *FIGHTER_EDGE_INSTANCE_WORK_ID_FLAG_ONE_WINGED_CANNOT_JUMP_PLUS,
    );
    WorkModule::off_flag(
        boma,
        *FIGHTER_EDGE_INSTANCE_WORK_ID_FLAG_ONE_WINGED_JUMP_PLUS_ON,
    );
    WorkModule::off_flag(
        boma,
        *FIGHTER_EDGE_INSTANCE_WORK_ID_FLAG_ONE_WINGED_FLARE_EFFECT_ON,
    );
    WorkModule::off_flag(
        boma,
        *FIGHTER_EDGE_INSTANCE_WORK_ID_FLAG_ONE_WINGED_FLARE_EFFECT_FLICKER_ON,
    );
    WorkModule::off_flag(
        boma,
        *FIGHTER_EDGE_INSTANCE_WORK_ID_FLAG_ONE_WINGED_WING_OFF_REQ,
    );

    // Clear this last. The native OPFF will not see the unlocked state until
    // the following frame, after all teardown-owned fields are already idle.
    WorkModule::off_flag(
        boma,
        *FIGHTER_EDGE_INSTANCE_WORK_ID_FLAG_ONE_WINGED_END_ACTIVATE,
    );
}

unsafe fn start_native_activation(
    boma: *mut BattleObjectModuleAccessor,
    entry: usize,
    repeat: bool,
) {
    if repeat {
        reset_completed_native_cycle(boma);
        ACTIVATION_PHASE[entry] = ACTIVATION_FORCE_REPEAT;
    } else {
        ACTIVATION_PHASE[entry] = ACTIVATION_FORCE_FIRST;
    }
    ACTIVATION_FRAMES[entry] = 0;
    STABLE_TEARDOWN_FRAMES[entry] = 0;
    request_native_wing_on(boma, entry);
}

unsafe fn schedule_native_activation(boma: *mut BattleObjectModuleAccessor, entry: usize) {
    if WorkModule::is_flag(
        boma,
        *FIGHTER_EDGE_INSTANCE_WORK_ID_FLAG_ONE_WINGED_END_ACTIVATE,
    ) {
        // A repeated cycle must pass through the real wing-removal countdown
        // before END_ACTIVATE is touched. Require several stable frames so a
        // single transition frame cannot be mistaken for completion.
        restore_native_rule_flags(boma, entry);
        ACTIVATION_PHASE[entry] = ACTIVATION_WAIT_TEARDOWN;
        ACTIVATION_FRAMES[entry] = 0;
        STABLE_TEARDOWN_FRAMES[entry] = 0;
    } else {
        start_native_activation(boma, entry, false);
    }
}

unsafe fn abort_native_activation(
    boma: *mut BattleObjectModuleAccessor,
    entry: usize,
    restore_end_lock: bool,
    reason: &str,
) {
    restore_native_rule_flags(boma, entry);
    if restore_end_lock {
        WorkModule::on_flag(
            boma,
            *FIGHTER_EDGE_INSTANCE_WORK_ID_FLAG_ONE_WINGED_END_ACTIVATE,
        );
    }
    ACTIVATION_PHASE[entry] = ACTIVATION_IDLE;
    ACTIVATION_FRAMES[entry] = 0;
    STABLE_TEARDOWN_FRAMES[entry] = 0;
    DESIRED_WING[entry] = false;
    FAILED[entry] = true;
    WorkModule::set_float(boma,0.0,*FIGHTER_EDGE_INSTANCE_WORK_ID_FLOAT_ONE_WINGED_ACTIVATE_POINT);
    skyline::println!(
        "[sephiroth_one_wing_toggle] player {} activation safely aborted: {}",
        entry + 1,
        reason
    );
}

unsafe fn request_native_wing_off(boma: *mut BattleObjectModuleAccessor, entry: usize) {
    restore_native_rule_flags(boma, entry);

    // The native routine ends One-Winged mode when the live deactivation
    // point reaches its calculated threshold. Meeting that condition makes
    // the game perform the complete real teardown on the following frame.
    let threshold = WorkModule::get_float(
        boma,
        *FIGHTER_EDGE_INSTANCE_WORK_ID_FLOAT_ONE_WINGED_THRESHOLD_DEACTIVATE_POINT,
    );
    WorkModule::set_float(
        boma,
        threshold + 1.0,
        *FIGHTER_EDGE_INSTANCE_WORK_ID_FLOAT_ONE_WINGED_DEACTIVATE_POINT,
    );
}

unsafe fn keep_native_wing_on(boma: *mut BattleObjectModuleAccessor) {
    // Normal One-Winged mode can end after Sephiroth scores a KO. While the
    // user toggle is ON, keep the native deactivation meter below threshold;
    // all of Wing's actual movement, damage, armor and third-jump behavior is
    // still supplied by the game's own activated state.
    WorkModule::set_float(
        boma,
        -100_000.0,
        *FIGHTER_EDGE_INSTANCE_WORK_ID_FLOAT_ONE_WINGED_DEACTIVATE_POINT,
    );
}

unsafe fn keep_native_wing_off(boma: *mut BattleObjectModuleAccessor) {
    // Once the user explicitly toggles Wing OFF, stop ordinary damage from
    // immediately satisfying the normal activation meter on the same stock.
    WorkModule::set_float(
        boma,
        -100_000.0,
        *FIGHTER_EDGE_INSTANCE_WORK_ID_FLOAT_ONE_WINGED_ACTIVATE_POINT,
    );
}


// Called only on the game's frame thread. Object identity prevents a new EIA
// body from inheriting temporary flags captured from the previous actor.
pub unsafe fn release(entry:usize) {
    let id=OBJECT[entry];
    if id!=u32::MAX && smash::app::sv_battle_object::is_active(id) {
        let b=smash::app::sv_battle_object::module_accessor(id);
        if !b.is_null() && smash::app::utility::get_kind(&mut *b)==*FIGHTER_KIND_EDGE {
            restore_native_rule_flags(b,entry);
            if CONTROLLED[entry] {
                WorkModule::set_float(b,0.0,*FIGHTER_EDGE_INSTANCE_WORK_ID_FLOAT_ONE_WINGED_ACTIVATE_POINT);
                if native_wing_is_active(b){request_native_wing_off(b,entry);}
                else {WorkModule::set_float(b,0.0,*FIGHTER_EDGE_INSTANCE_WORK_ID_FLOAT_ONE_WINGED_DEACTIVATE_POINT);}
            }
        }
    }
    OBJECT[entry]=u32::MAX;CONTROLLED[entry]=false;DESIRED_WING[entry]=false;
    FORCE_FLAGS_ACTIVE[entry]=false;FAILED[entry]=false;ACTIVATION_PHASE[entry]=ACTIVATION_IDLE;
    ACTIVATION_FRAMES[entry]=0;STABLE_TEARDOWN_FRAMES[entry]=0;
}
pub unsafe fn tick(b:*mut BattleObjectModuleAccessor,entry:usize,enabled:bool){
    if OBJECT[entry]!=(*b).battle_object_id {release(entry);OBJECT[entry]=(*b).battle_object_id;}
    if !enabled {release(entry);return;}
    if FAILED[entry]{return;}
    CONTROLLED[entry]=true;DESIRED_WING[entry]=true;
    if native_wing_is_active(b) {
        restore_native_rule_flags(b,entry);ACTIVATION_PHASE[entry]=ACTIVATION_IDLE;
        ACTIVATION_FRAMES[entry]=0;STABLE_TEARDOWN_FRAMES[entry]=0;keep_native_wing_on(b);
    }else if ACTIVATION_PHASE[entry]==ACTIVATION_WAIT_TEARDOWN {
        restore_native_rule_flags(b,entry);keep_native_wing_off(b);
        ACTIVATION_FRAMES[entry]=ACTIVATION_FRAMES[entry].saturating_add(1);
        STABLE_TEARDOWN_FRAMES[entry]=if native_teardown_is_complete(b){STABLE_TEARDOWN_FRAMES[entry].saturating_add(1)}else{0};
        if STABLE_TEARDOWN_FRAMES[entry]>=REQUIRED_STABLE_FRAMES {start_native_activation(b,entry,true);}
        else if ACTIVATION_FRAMES[entry]>=TEARDOWN_TIMEOUT_FRAMES {abort_native_activation(b,entry,false,"teardown timeout");}
    }else if ACTIVATION_PHASE[entry]==ACTIVATION_FORCE_FIRST || ACTIVATION_PHASE[entry]==ACTIVATION_FORCE_REPEAT {
        request_native_wing_on(b,entry);ACTIVATION_FRAMES[entry]=ACTIVATION_FRAMES[entry].saturating_add(1);
        if ACTIVATION_FRAMES[entry]>=ACTIVATION_TIMEOUT_FRAMES {abort_native_activation(b,entry,ACTIVATION_PHASE[entry]==ACTIVATION_FORCE_REPEAT,"activation timeout");}
    }else{schedule_native_activation(b,entry);}
}
