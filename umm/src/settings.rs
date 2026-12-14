//! Pure menu policy; also compiled separately for host tests.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    pub wearables: u8,
    pub mushroom: i32, // 0=normal, 1=Mega, 2=Mini
    pub coating: i32, // 0=normal, 1=Metal, 2=Gold; full native power-ups
    pub scale: i32,
    pub damage: i32,
    pub knockback: i32,
    pub turbo: bool,
    pub jumps: bool,
    pub air_dodge: bool,
    pub final_taunt: i32,
    pub invincible: bool,
    pub armor: bool,
    pub damage_lock: bool,
    pub lock_percent: i32,
    pub speed: i32,
    pub jump_height: i32,
    pub shield: bool,
}
impl Settings {
    pub const DEFAULT: Self = Self { wearables: 0, mushroom: 0, coating: 0, scale: 100, damage: 100, knockback: 100, turbo: false, jumps: false, air_dodge: false, final_taunt: 0,
        invincible: false, armor: false, damage_lock: false, lock_percent: 0, speed: 100, jump_height: 100, shield: false };
    pub fn change(&mut self, row: usize, step: i32) {
        match row {
            1 => {self.mushroom=0; self.scale = (self.scale + step * 5).clamp(25, 300);},
            2 => self.damage = (self.damage + step * 10).clamp(0, 500),
            3 => self.knockback = (self.knockback + step * 10).clamp(0, 500),
            5 => self.turbo = !self.turbo,
            6 => self.jumps = !self.jumps,
            23..=27 => self.wearables ^= 1 << (row-23),
            28 | 29 => {let mode=(row-27) as i32; self.mushroom=if self.mushroom==mode {0}else{mode}; if self.mushroom!=0 {self.scale=100;}},
            21 | 22 => { let mode = (row - 20) as i32; self.coating = if self.coating == mode { 0 } else { mode }; },
            19 => self.air_dodge = !self.air_dodge,
            7 => *self = Self::DEFAULT,
            8 => self.final_taunt = (self.final_taunt + step).rem_euclid(4),
            10 => self.invincible = !self.invincible,
            11 => self.armor = !self.armor,
            12 => self.damage_lock = !self.damage_lock,
            13 => self.lock_percent = (self.lock_percent + step * 5).clamp(0,999),
            15 => self.speed = (self.speed + step * 10).clamp(25,300),
            16 => self.jump_height = (self.jump_height + step * 10).clamp(25,300),
            17 => self.shield = !self.shield,
            _ => (),
        }
    }
    pub fn value(self, row: usize) -> String {
        match row {
            0 => "B: Back".into(),
            1 => format!("{:.2}x", self.scale as f32 / 100.0),
            2 => format!("{:.1}x", self.damage as f32 / 100.0),
            3 => format!("{:.1}x", self.knockback as f32 / 100.0),
            5 => if self.turbo { "ON" } else { "OFF" }.into(),
            6 => if self.jumps { "ON" } else { "OFF" }.into(),
            19 => on_off(self.air_dodge),
            23..=27 => on_off(self.wearables & (1 << (row-23)) != 0),
            28 | 29 => on_off(self.mushroom == (row-27) as i32),
            21 | 22 => on_off(self.coating == (row - 20) as i32),
            8 => ["Off", "Up taunt", "Side taunt", "Down taunt"][self.final_taunt as usize].into(),
            10 => on_off(self.invincible),
            11 => on_off(self.armor),
            12 => on_off(self.damage_lock),
            13 => format!("{}%",self.lock_percent),
            14 => "Heal".into(),
            15 => format!("{:.2}x",self.speed as f32/100.0),
            16 => format!("{:.2}x",self.jump_height as f32/100.0),
            17 => on_off(self.shield),
            18 => "Break shield".into(),
            _ => "Reset".into(),
        }
    }
}
fn on_off(value:bool)->String {if value {"ON"} else {"OFF"}.into()}
pub const LABELS: [&str; 31] = ["Ultimate Mod Menu", "Scale", "Damage dealt", "Knockback dealt", "", "Turbo", "Infinite jumps", "Reset selected player", "Taunt to Final Smash",
    "Target player", "Invincibility", "Super armor", "Damage lock", "Lock percentage", "Heal to 0%", "Movement speed", "Jump height", "Infinite shield", "Shield break", "Infinite air dodge", "CPU level", "Metal power-up", "Gold power-up", "Bunny Hood", "Tanooki tail", "Rocket Belt", "Screw Attack", "Back Shield", "Mega Mushroom", "Mini Mushroom", "Stocks remaining"];
pub const MENU_ROWS: &[usize] = &[9,1,2,3,10,11,12,13,14,15,16,17,18,5,6,8,7,19,20,30];
pub fn numeric(id:usize)->bool {matches!(id,1|2|3|13|15|16|20|30)}
pub fn action(id:usize)->bool {matches!(id,7|14|18)}
pub fn next_target(current:usize,step:i32,available:u8)->usize {
    for offset in 1..=8 {
        let next=(current as i32+offset*step.signum()).rem_euclid(8) as usize;
        if available&(1<<next)!=0 {return next;}
    }
    current
}
pub fn help(id: usize) -> &'static str {
    match id {
        1 => "Set size from 0.25x to 3x. Changing size clears Mushroom effects.",
        2 => "Set how much damage attacks deal. 1x is normal.",
        3 => "Set how far attacks launch opponents. 1x is normal.",
        5 => "Cancel an attack into the next move after it hits.",
        6 => "Keep jumping in midair without landing.",
        7 => "Restore this player's defaults and clear queued actions.",
        8 => "Choose which taunt triggers a Final Smash.",
        9 => "Each player has separate settings. Use left or right to change players.",
        10 => "Ignore incoming hits.",
        11 => "Take damage without flinching. Grabs still work.",
        12 => "Hold damage at the percentage set below.",
        13 => "Set the damage lock in steps of 5%.",
        14 => "Heal on resume and reset any active damage lock to 0%.",
        15 => "Adjust walking, running and air speed.",
        16 => "Adjust the height of the next jump.",
        17 => "Keep the shield at full strength.",
        18 => "Break the shield on resume. Requires a neutral grounded state and turns off Infinite shield.",
        19 => "Restore the air dodge after each recovery.",
        20 => "Level 0 stays still and recovers. Levels 1 to 9 use normal CPU behavior.",
        21 => "Stay metal until switched off. Replaces Gold.",
        22 => "Keep gold armor until switched off. Replaces Metal.",
        23 => "Move faster and jump higher while equipped.",
        24 => "Use tail attacks and fall more slowly.",
        25 => "Keep the Rocket Belt equipped with full fuel.",
        26 => "Hit opponents with a spinning jump.",
        27 => "Block attacks from behind.",
        28 => "Grow until switched off. Replaces Mini and resets Scale to 1x.",
        29 => "Shrink until switched off. Replaces Mega and resets Scale to 1x.",
        30 => "Choose how many stocks this fighter has left, from 1 to 99.",
        _ => "Up / Down: scroll     B / +: back",
    }
}

/// Preserve a native multiplier until the engine replaces it. Never multiply
/// our previous result again, and never divide by a user-selected zero value.
#[derive(Clone, Copy, Default)]
pub struct Multiplier { pub(crate) baseline: f32, pub(crate) last: Option<f32> }
impl Multiplier {
    pub fn apply(&mut self, current: f32, factor: f32) -> f32 {
        if !current.is_finite() || current < 0.0 { return current; }
        if self.last.is_none_or(|last| (current - last).abs() > 0.0001) { self.baseline = current; }
        let next = self.baseline * factor;
        self.last = Some(next);
        next
    }
}

#[derive(Default)]
pub struct Repeat { previous: u64, held: u32 }
impl Repeat {
    pub fn tick(&mut self, bits: u64) -> (u64, bool) {
        let edge = bits & !self.previous;
        self.held = if bits == self.previous && bits != 0 { self.held.saturating_add(1) } else { 0 };
        self.previous = bits;
        (edge, self.held >= 24 && (self.held - 24) % 6 == 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn wearable_toggles_stack_and_reset_only_selected_player() {
        let mut p=[Settings::DEFAULT;8];
        for row in 23..=27 {p[4].change(row,1);assert_eq!(p[4].value(row),"ON");}
        assert_eq!(p[4].wearables,31);p[4].change(24,1);
        assert_eq!(p[4].wearables,29);assert_eq!(p[0],Settings::DEFAULT);
        p[4].change(28,1);p[4].change(7,1);assert_eq!(p,[Settings::DEFAULT;8]);
    }
    #[test] fn mushroom_modes_are_exclusive_and_manual_scale_returns_control() {
        let mut s=Settings::DEFAULT;s.scale=175;s.change(28,1);
        assert_eq!((s.mushroom,s.scale),(1,100));s.change(29,1);
        assert_eq!(s.value(28),"OFF");assert_eq!(s.value(29),"ON");
        s.change(29,1);assert_eq!(s.mushroom,0);
        s.change(28,1);s.change(1,1);assert_eq!((s.mushroom,s.scale),(0,105));
    }
    #[test] fn mushroom_scale_baseline_returns_without_compounding() {
        let mut m=Multiplier::default();assert_eq!(m.apply(1.,1.5),1.5);
        assert_eq!(m.apply(1.5,1.),1.); // enabling size clears manual multiplier
        m=Multiplier::default(); // native curve owns the intervening frames
        assert_eq!(m.apply(1.,1.05),1.05);
        for _ in 0..100 {assert_eq!(m.apply(1.05,1.05),1.05);}
    }
    #[test] fn coatings_are_exclusive_and_reset_per_player() {
        let mut p=[Settings::DEFAULT;8];
        p[2].change(21,1);assert_eq!(p[2].coating,1);
        p[2].change(22,1);assert_eq!(p[2].coating,2);
        p[2].change(22,1);assert_eq!(p[2].coating,0);
        p[2].change(21,1);p[2].change(7,1);assert_eq!(p,[Settings::DEFAULT;8]);
    }
    #[test] fn modifiers_never_compound_and_restore_after_zero() {
        let mut m = Multiplier::default();
        let mut v = 1.3;
        for _ in 0..100 { v = m.apply(v, 2.0); }
        assert!((v - 2.6).abs() < 0.001);
        v = m.apply(v, 0.0); assert_eq!(v, 0.0);
        assert!((m.apply(v, 1.0) - 1.3).abs() < 0.001);
        assert_eq!(m.apply(0.8, 2.0), 1.6);
    }
    #[test] fn safe_bounds_and_reset() {
        let mut s = Settings::DEFAULT;
        for _ in 0..1000 { for r in 1..4 { s.change(r, -1); } }
        assert_eq!((s.scale,s.damage,s.knockback),(25,0,0));
        for _ in 0..1000 { for r in 1..4 { s.change(r, 1); } }
        assert_eq!((s.scale,s.damage,s.knockback),(300,500,500));
        s.change(5,1); s.change(6,1); s.change(7,1); assert_eq!(s,Settings::DEFAULT);
    }
    #[test] fn press_and_hold_are_distinct() {
        let mut r = Repeat::default(); assert_eq!(r.tick(128), (128,false));
        for _ in 0..23 { assert_eq!(r.tick(128), (0,false)); }
        assert_eq!(r.tick(128),(0,true)); r.tick(0); assert_eq!(r.tick(128).0,128);
    }
    #[test] fn selectors_wrap_and_reset_with_all_options() {
        let mut s=Settings::DEFAULT;
        assert_eq!(s.value(8),"Off");
        s.change(8,-1); assert_eq!(s.final_taunt,3);
        s.change(8,1); assert_eq!(s.final_taunt,0);
        s.change(8,2); assert_eq!(s.final_taunt,2);
        s.change(7,1); assert_eq!(s,Settings::DEFAULT);
        let mut ids=MENU_ROWS.to_vec();ids.sort();
        assert_eq!(ids,vec![1,2,3,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,30]);
    }
    #[test] fn separate_players_and_reset() {
        let mut players=[Settings::DEFAULT;8];
        for id in MENU_ROWS {if *id!=7 {players[5].change(*id,1);}}
        for i in [0,1,2,3,4,6,7] {assert_eq!(players[i],Settings::DEFAULT);}
        assert!(players[5].invincible && players[5].armor && players[5].shield);
        players[5].change(7,1);assert_eq!(players,[Settings::DEFAULT;8]);
    }
    #[test] fn target_wrap_skips_missing_slots() {
        assert_eq!(next_target(0,1,0b10001001),3);
        assert_eq!(next_target(0,-1,0b10001001),7);
        assert_eq!(next_target(7,1,0b10001001),0);
        assert_eq!(next_target(3,1,0b00001000),3);
        assert_eq!(next_target(3,1,0),3);
    }
    #[test] fn new_ranges_and_action_policy() {
        let mut s=Settings::DEFAULT;
        for _ in 0..1100 {for id in [13,15,16] {s.change(id,1);}}
        assert_eq!((s.lock_percent,s.speed,s.jump_height),(999,300,300));
        for _ in 0..1100 {for id in [13,15,16] {s.change(id,-1);}}
        assert_eq!((s.lock_percent,s.speed,s.jump_height),(0,25,25));
        for id in [7,14,18] {assert!(action(id));assert!(!numeric(id));}
    }
}
