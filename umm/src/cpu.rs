//! Standard CPU levels use non-linear internal ranks, not level * 10.
pub const RANKS: [i32;9] = [0,15,21,31,42,48,60,75,100];
pub fn level(rank:i32)->i32 {
    if rank==-1{return 0;}
    (RANKS.iter().enumerate().min_by_key(|(_,r)|(**r-rank).abs()).unwrap().0+1) as i32
}
#[derive(Default)]
pub struct Override { original:Option<i32>, requested:Option<i32>, original_type:Option<u8>, requested_type:Option<u8> }
impl Override {
    pub const fn new()->Self {Self{original:None,requested:None,original_type:None,requested_type:None}}
    pub fn observe(&mut self,rank:i32) {if self.original.is_none(){self.original=Some(rank);}}
    pub fn change(&mut self,current:i32,kind:u8,step:i32) {
        self.observe(current);
        self.observe_behavior(kind);
        let next=(level(self.requested.unwrap_or(current))+step).clamp(0,9);
        self.requested=Some(if next==0 {-1}else{RANKS[(next-1) as usize]});
        self.requested_type=Some(if next==0 {1}else{0});
    }
    pub fn reset(&mut self) {if self.requested.is_some(){self.requested=self.original;self.requested_type=self.original_type;}}
    // Stay uses the native recovery logic at full competence. It has no attack
    // selection; rank is independent from the displayed Level 0 behavior.
    pub fn target(&self)->Option<i32>{self.requested.map(|rank|if rank==-1 {100}else{rank})}
    pub fn display_level(&self,current:i32)->i32{level(self.requested.unwrap_or(current))}
    pub fn observe_behavior(&mut self,kind:u8){if self.original_type.is_none(){self.original_type=Some(kind);}}
    pub fn behavior_target(&mut self,current:u8)->Option<u8>{self.observe_behavior(current);self.requested_type}
}

#[cfg(not(test))]
mod native {
    use smash::app;
    // Verified native setter refreshes AI rank, derived reaction value and
    // decision data, including the linked partner AI. Never write rank alone.
    pub const SIGNATURES:&[(usize,&[u32])]=&[
        (0x6b82b0, &[0xd0025fe8, 0xf947ed08, 0xb4000188, 0xf9402c00]),
        (0x6b82bc, &[0xf9402c00, 0x39302001, 0xf0025fe8, 0xf9407508]),
        (0x6b83ec, &[0xb9400d08, 0x320003e1, 0x39313008, 0x17f08252]),
        (0x2d8d40, &[0xf81c0ff7, 0xa90157f6, 0xa9024ff4, 0xa9037bfd]),
        (0x361280, &[0xf85f8008, 0x39702100, 0xd65f03c0, 0x00000000]),
        (0x64f8e0, &[0xf9407e68, 0x39424908, 0x3940d661, 0x35000068]),
        (0x151c4a0, &[0x39406274, 0xf960bea0, 0xb4000060, 0x2a1403e1]),
        (0x1558fa4, &[0xf960bd20, 0x320003e1, 0x97c57cc1, 0xf9427ec8]),
        (0x2d9184, &[0x39702269, 0x5100052a, 0x7100655f, 0x54000488]),
        (0x2d91a8, &[0x321f03e1, 0x7100491f, 0x54000408, 0x320003ea]),

        (0x6b8400, &[0xf81d0ff5,0xa9014ff4,0xa9027bfd,0x910083fd]),
        (0x361270, &[0xf85f8008,0xbd4c0d00,0x5e21d800,0xd65f03c0]),
        (0x64f8f8, &[0xf960be74,0xaa1403e0,0x9401a26c,0x3940de61]),
    ];
    pub unsafe fn verify()->bool {
        let base=skyline::hooks::getRegionAddress(skyline::hooks::Region::Text) as *const u8;
        let _ = base;
        for &(at,words) in SIGNATURES {
            if !crate::v1304::same(at,words) {
                skyline::println!("[UMM] Disabled: CPU helper mismatch at {:#x}",at);return false;
            }
        }
        true
    }
    pub struct Context {entry:*mut u8,controller:*mut u8,agent:*mut u8}
    impl Context {
        /// Caller must first confirm the entry exists and is CPU-operated.
        pub unsafe fn new(entry:*mut app::FighterEntry)->Option<Self> {
            if entry.is_null(){return None;}
            let entry=entry.cast::<u8>();
            let controller=(entry.add(0x4178) as *const *mut u8).read();
            if controller.is_null(){return None;}
            let agent=(controller.add(0x58) as *const *mut u8).read();
            if agent.is_null(){return None;}
            let context=Self{entry,controller,agent};
            (0..=100).contains(&context.rank()).then_some(context)
        }
        pub unsafe fn rank(&self)->i32 {(self.agent.add(0xc0c) as *const i32).read()}
        pub unsafe fn behavior(&self)->u8 {self.agent.add(0xc08).read()}
        pub unsafe fn apply_behavior(&self,kind:u8) {
            if kind>=0x2a{return;}
            if self.behavior()!=kind {
                // Native setter refreshes the CP-type flags and resets the AI
                // decision state. Used by Training's Stay selection too.
                let setter:unsafe extern "C" fn(*mut u8,u8)=std::mem::transmute(crate::native_ui::offset_to_addr(0x6b82b0));
                setter(self.controller,kind);
            }
            // Native initialization and body swaps read this type byte.
            self.entry.add(0x35).write(kind);
        }
        pub unsafe fn apply(&self,rank:i32) {
            if !(0..=100).contains(&rank){return;}
            if self.rank()!=rank {
                let setter:unsafe extern "C" fn(*mut u8,i32)=std::mem::transmute(crate::native_ui::offset_to_addr(0x6b8400));
                setter(self.controller,rank);
                skyline::println!("[UMM] CPU rank applied: {}",rank);
            }
            // Native callers persist this entry byte for respawns/forms.
            self.entry.add(0x37).write(rank as u8);
        }
    }
}
#[cfg(not(test))]
pub use native::*;

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn levels_use_native_ranks_and_clamp() {
        for (i,rank) in RANKS.iter().enumerate(){assert_eq!(level(*rank),i as i32+1);}
        let mut state=Override::new();assert_eq!(state.target(),None);
        state.change(31,0,100);assert_eq!(state.target(),Some(100));
        state.change(100,0,-100);assert_eq!(state.display_level(100),0);
        assert_eq!(state.target(),Some(100));assert_eq!(state.behavior_target(0),Some(1));
        state.reset();assert_eq!(state.target(),Some(31));
    }
    #[test] fn reset_preserves_exact_starting_rank_and_other_players() {
        let mut a=Override::new();let mut b=Override::new();
        a.observe(77);b.observe(15);b.reset();assert_eq!(b.target(),None);
        a.change(77,0,1);a.observe(100);a.reset();assert_eq!(a.target(),Some(77));
        assert_eq!(b.target(),None);
    }
    #[test] fn zero_and_one_have_different_behaviors_and_ranks(){
        let mut a=Override::new();a.change(0,0,-1);
        assert_eq!(a.display_level(100),0);assert_eq!(a.behavior_target(0),Some(1));
        a.change(100,1,1);assert_eq!(a.display_level(100),1);
        assert_eq!(a.target(),Some(0));assert_eq!(a.behavior_target(1),Some(0));
    }
    #[test] fn reset_restores_original_native_type_and_exact_rank(){
        let mut a=Override::new();a.change(77,7,-100);
        a.observe(100);a.observe_behavior(1);a.reset();
        assert_eq!(a.target(),Some(77));assert_eq!(a.behavior_target(1),Some(7));
    }
    #[test] fn no_edit_never_changes_native_behavior(){
        let mut a=Override::new();a.observe(75);assert_eq!(a.behavior_target(3),None);
        a.reset();assert_eq!(a.target(),None);assert_eq!(a.behavior_target(3),None);
    }
    #[test] fn every_level_reachable_and_zero_persists_across_rank_refresh(){
        let mut a=Override::new();a.change(0,0,-1);
        for expected in 0..=9 {assert_eq!(a.display_level(100),expected);if expected<9 {a.change(100,0,1);}}
        a.change(100,0,-100);a.observe(100);assert_eq!(a.display_level(100),0);
        assert_eq!(a.behavior_target(0),Some(1));
    }
}
