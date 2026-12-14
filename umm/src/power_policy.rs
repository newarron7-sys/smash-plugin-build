//! Ownership and transition policy, independent of native pointers.
pub const LEASE:i32=3;
#[derive(Clone,Copy,Debug,PartialEq)]
pub enum EquipAction {None,Attach,Remove}
#[derive(Clone,Copy,Debug,Default)]
pub struct Equipment {pub owned:Option<u32>,pub refused:bool,pub cooldown:u8}
impl Equipment {
    pub const EMPTY:Self=Self{owned:None,refused:false,cooldown:0};
    pub fn maintain(&self,wanted:bool,current:Option<u32>)->bool {
        wanted && self.owned.is_some() && self.owned==current
    }
    pub fn step(&mut self,wanted:bool,current:Option<u32>,ready:bool)->EquipAction {
        if self.owned.is_some() && self.owned!=current {self.owned=None;self.cooldown=60;}
        if !wanted {self.refused=false;self.cooldown=0;}
        if self.cooldown>0 {self.cooldown-=1;}
        if !ready{return EquipAction::None;}
        if !wanted && self.owned.is_some(){self.owned=None;return EquipAction::Remove;}
        if wanted && current.is_none() && !self.refused && self.cooldown==0 {return EquipAction::Attach;}
        EquipAction::None
    }
    pub fn attached(&mut self,result:Option<u32>){self.owned=result;self.refused=result.is_none();self.cooldown=60;}
}
#[derive(Clone,Copy,Debug,PartialEq)]
pub enum SizePhase {None,Growing(i32),Owned(i32),Ending}
#[derive(Clone,Copy,Debug,PartialEq)]
pub enum SizeAction {None,Start(i32),Refresh,Expire}
#[derive(Clone,Copy,Debug)]
pub struct Mushroom {pub phase:SizePhase,pub refused:bool}
impl Mushroom {
    pub const EMPTY:Self=Self{phase:SizePhase::None,refused:false};
    pub fn maintain(&self,wanted:i32,kind:i32,status:i32,active:bool,timer:i32)->bool {
        matches!(self.phase,SizePhase::Owned(mode) if wanted==mode
            && kind==4 && active && timer>0 && timer<=LEASE
            && status==if mode==1 {3}else{5})
    }
    pub fn step(&mut self,wanted:i32,kind:i32,status:i32,active:bool,timer:i32,ready:bool)->SizeAction {
        if wanted==0 {self.refused=false;}
        match self.phase {
            SizePhase::Growing(mode)=>{
                if kind!=4 {self.phase=SizePhase::None;return SizeAction::None;}
                let completed=if mode==1 {3}else{5};
                if active && status==completed {
                    if wanted==mode {self.phase=SizePhase::Owned(mode);return SizeAction::Refresh;}
                    self.phase=SizePhase::Ending;return SizeAction::Expire;
                }
                if status==0 || status==1 || status==2 {self.phase=SizePhase::Ending;}
            },
            SizePhase::Owned(mode)=>{
                // Native pickups extend the timer. They become foreign effects;
                // OFF must not erase a genuine pickup or another size source.
                if kind!=4 || !active || timer>LEASE || timer<=0 || status!=if mode==1 {3}else{5} {
                    self.phase=SizePhase::None;return SizeAction::None;
                }
                if wanted!=mode {self.phase=SizePhase::Ending;return SizeAction::Expire;}
                return SizeAction::Refresh;
            },
            SizePhase::Ending=>{if status==0 && !active {self.phase=SizePhase::None;}},
            SizePhase::None=>{
                if wanted!=0 && !self.refused && ready && status==0 && !active && kind==-1 {
                    self.phase=SizePhase::Growing(wanted);return SizeAction::Start(wanted);
                }
            },
        }
        SizeAction::None
    }
    pub fn start_failed(&mut self){self.phase=SizePhase::None;self.refused=true;}
}
#[cfg(test)] mod tests {
 use super::*;
 #[test] fn continuous_equipment_requires_current_owned_id_and_enabled_toggle(){let mut e=Equipment::EMPTY;assert!(!e.maintain(true,Some(2)));e.attached(Some(2));assert!(e.maintain(true,Some(2)));assert!(!e.maintain(false,Some(2)));assert!(!e.maintain(true,Some(3)));assert!(!e.maintain(true,None));}
 #[test] fn size_maintenance_survives_long_transition_without_restarting(){for mode in [1,2]{let mut m=started(mode);let status=if mode==1 {3}else{5};m.step(mode,4,status,true,600,true);for _ in 0..1200 {assert!(m.maintain(mode,4,status,true,LEASE-1));}assert!(!m.maintain(0,4,status,true,2));assert!(!m.maintain(mode,4,status,true,400));assert!(!m.maintain(mode,1,status,true,2));assert!(!m.maintain(mode,4,status,false,2));assert!(!m.maintain(mode,4,status,true,0));}}
 #[test] fn never_remove_foreign_equipment(){let mut e=Equipment::EMPTY;assert_eq!(e.step(true,Some(9),true),EquipAction::None);assert_eq!(e.step(false,Some(9),true),EquipAction::None);}
 #[test] fn ownership_follows_item_id_not_kind(){let mut e=Equipment::EMPTY;e.attached(Some(2));assert_eq!(e.step(false,Some(3),true),EquipAction::None);assert_eq!(e.owned,None);}
 #[test] fn own_equipment_removes_only_on_safe_frame(){let mut e=Equipment::EMPTY;e.attached(Some(2));assert_eq!(e.step(false,Some(2),false),EquipAction::None);assert_eq!(e.step(false,Some(2),true),EquipAction::Remove);}
 #[test] fn creation_refusal_needs_new_toggle(){let mut e=Equipment::EMPTY;e.attached(None);for _ in 0..500 {assert_eq!(e.step(true,None,true),EquipAction::None);}e.step(false,None,true);assert_eq!(e.step(true,None,true),EquipAction::Attach);}
 #[test] fn equipment_loss_has_cooldown(){let mut e=Equipment::EMPTY;e.attached(Some(2));for _ in 0..59 {assert_eq!(e.step(true,None,true),EquipAction::None);}assert_eq!(e.step(true,None,true),EquipAction::Attach);}
 fn started(mode:i32)->Mushroom{let mut m=Mushroom::EMPTY;assert_eq!(m.step(mode,-1,0,false,0,true),SizeAction::Start(mode));m}
 #[test] fn size_waits_for_native_completion(){let mut m=started(1);assert_eq!(m.step(1,4,4,false,0,true),SizeAction::None);assert_eq!(m.step(1,4,3,true,600,true),SizeAction::Refresh);for _ in 0..100 {assert_eq!(m.step(1,4,3,true,2,true),SizeAction::Refresh);}}
 #[test] fn off_during_growth_expires_after_completion(){let mut m=started(2);assert_eq!(m.step(0,4,6,false,0,true),SizeAction::None);assert_eq!(m.step(0,4,5,true,600,true),SizeAction::Expire);assert_eq!(m.phase,SizePhase::Ending);}
 #[test] fn switching_waits_for_native_shrink_back(){let mut m=started(1);m.step(1,4,3,true,600,true);assert_eq!(m.step(2,4,3,true,2,true),SizeAction::Expire);assert_eq!(m.step(2,4,2,true,0,true),SizeAction::None);assert_eq!(m.step(2,-1,0,false,0,true),SizeAction::None);assert_eq!(m.step(2,-1,0,false,0,true),SizeAction::Start(2));}
 #[test] fn size_does_not_adopt_other_effects_or_pickups(){let mut m=Mushroom::EMPTY;for (kind,status,active) in [(4,3,true),(1,3,false),(-1,4,false)]{assert_eq!(m.step(2,kind,status,active,600,true),SizeAction::None);}let mut m=started(1);m.step(1,4,3,true,600,true);assert_eq!(m.step(0,4,3,true,400,true),SizeAction::None);assert_eq!(m.phase,SizePhase::None);}
 #[test] fn size_rejection_and_unsafe_start_are_bounded(){let mut m=Mushroom::EMPTY;assert_eq!(m.step(1,-1,0,false,0,false),SizeAction::None);m.start_failed();for _ in 0..500 {assert_eq!(m.step(1,-1,0,false,0,true),SizeAction::None);}m.step(0,-1,0,false,0,true);assert_eq!(m.step(2,-1,0,false,0,true),SizeAction::Start(2));}
}
