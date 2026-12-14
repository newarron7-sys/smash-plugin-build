//! Three-frame native leases expire even if a fighter is swapped out or its
//! callback stops. Never adopt or remove an existing item/Spirits coating.
pub const LEASE_FRAMES:i32=3;
#[derive(Clone,Copy,Debug,PartialEq)]
pub enum Action {None,Start,Refresh,Release}
#[derive(Default)]
pub struct Lease {pub object:Option<u32>,pub mode:i32}
impl Lease {
    pub fn maintain(&self,object:u32,wanted:i32,active:bool,timer:i32,types:i32)->bool {
        self.object==Some(object) && self.mode!=0 && wanted==self.mode
            && active && types&2!=0 && timer>0 && timer<=LEASE_FRAMES
    }
    pub fn step(&mut self,object:u32,wanted:i32,active:bool,timer:i32,types:i32)->Action {
        if self.object!=Some(object) {self.object=Some(object);self.mode=0;}
        if self.mode!=0 {
            // A native pickup extends the timer: its effect now belongs to the
            // game. Do not shorten it or remove its shared timed-owner bit.
            if !active || types&2==0 || timer>LEASE_FRAMES {self.mode=0;return Action::None;}
            if wanted!=self.mode {self.mode=0;return Action::Release;}
            return Action::Refresh;
        }
        if wanted!=0 && !active && types==0 {self.mode=wanted;Action::Start}else{Action::None}
    }
}
#[cfg(test)] mod tests {
 use super::*;
 #[test] fn maintenance_only_renews_enabled_owned_coating(){let mut l=Lease::default();assert!(!l.maintain(1,1,true,2,2));l.step(1,1,false,0,0);for _ in 0..1200 {assert!(l.maintain(1,1,true,2,2));}assert!(!l.maintain(2,1,true,2,2));assert!(!l.maintain(1,0,true,2,2));assert!(!l.maintain(1,1,true,600,2));assert!(!l.maintain(1,1,false,2,2));assert!(!l.maintain(1,1,true,2,1));}
 #[test] fn native_items_are_never_claimed_or_removed(){let mut l=Lease::default();assert_eq!(l.step(1,1,true,600,2),Action::None);assert_eq!(l.step(1,0,true,599,2),Action::None);}
 #[test] fn refresh_and_release(){let mut l=Lease::default();assert_eq!(l.step(1,1,false,0,0),Action::Start);assert_eq!(l.step(1,1,true,2,2),Action::Refresh);assert_eq!(l.step(1,0,true,2,2),Action::Release);}
 #[test] fn external_pickup_takes_ownership(){let mut l=Lease::default();l.step(1,2,false,0,0);assert_eq!(l.step(1,2,true,780,2),Action::None);assert_eq!(l.step(1,0,true,779,2),Action::None);}
 #[test] fn object_change_never_releases_old_pointer(){let mut l=Lease::default();l.step(1,1,false,0,0);assert_eq!(l.step(2,0,false,0,0),Action::None);assert_eq!(l.mode,0);}
 #[test] fn switching_releases_before_new_mode(){let mut l=Lease::default();l.step(1,1,false,0,0);assert_eq!(l.step(1,2,true,2,2),Action::Release);assert_eq!(l.step(1,2,false,0,0),Action::Start);}
}
