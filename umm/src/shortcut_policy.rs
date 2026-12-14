//! One fresh Minus press, one bounded native-pause request.
pub const WINDOW_MS:u64=2000;
#[derive(Clone,Copy)]
struct Request {slot:usize,deadline:u64}
pub struct Shortcut {sources:[usize;9],held:[bool;9],pending:Option<Request>}
impl Shortcut {
    pub const fn new()->Self{Self{sources:[0;9],held:[false;9],pending:None}}
    pub fn sample(&mut self,slot:usize,source:usize,minus:bool,plus:bool,eligible:bool,now:u64)->bool{
        if slot>=9 || source==0{return false;}
        if self.pending.is_some_and(|r|now>=r.deadline){self.pending=None;}
        if self.sources[slot]!=source {
            self.sources[slot]=source;self.held[slot]=minus;
            if self.pending.is_some_and(|r|r.slot==slot){self.pending=None;}
            return false;
        }
        let fresh=minus && !self.held[slot];self.held[slot]=minus;
        if !eligible {self.pending=None;return false;}
        if fresh && !plus && self.pending.is_none(){
            self.pending=Some(Request{slot,deadline:now.saturating_add(WINDOW_MS)});
            return true;
        }
        false
    }
    pub fn holding(&mut self,slot:usize,now:u64)->bool{
        if self.pending.is_some_and(|r|now>=r.deadline){self.pending=None;}
        self.pending.is_some_and(|r|r.slot==slot) && self.held[slot]
    }
    pub fn take(&mut self,now:u64)->Option<usize>{
        self.pending.take().filter(|r|now<r.deadline).map(|r|r.slot)
    }
}
pub fn device_slot(style:u32,device:u32)->Option<usize>{
    if !(1..=7).contains(&style){return None;}
    if device<8 {Some(device as usize)}
    else if style==1 && (device==8 || device==32){Some(8)}else{None}
}
#[cfg(test)]mod tests{
 use super::*;
 fn ready()->Shortcut{let mut s=Shortcut::new();assert!(!s.sample(0,1,false,false,true,0));s}
 #[test]fn one_press_one_request(){let mut s=ready();assert!(s.sample(0,1,true,false,true,1));for t in 2..100{assert!(!s.sample(0,1,true,false,true,t));assert!(s.holding(0,t));}assert_eq!(s.take(100),Some(0));assert_eq!(s.take(100),None);assert!(!s.sample(0,1,true,false,true,101));}
 #[test]fn held_on_connect_does_not_open(){let mut s=Shortcut::new();assert!(!s.sample(0,1,true,false,true,0));assert!(!s.sample(0,1,true,false,true,1));s.sample(0,1,false,false,true,2);assert!(s.sample(0,1,true,false,true,3));}
 #[test]fn countdown_pause_and_final_do_not_queue(){let mut s=ready();assert!(!s.sample(0,1,true,false,false,1));assert!(!s.sample(0,1,true,false,true,2));assert_eq!(s.take(3),None);}
 #[test]fn failed_native_pause_expires_without_later_open(){let mut s=ready();s.sample(0,1,true,false,true,1);assert!(!s.holding(0,2001));assert_eq!(s.take(3000),None);assert!(!s.sample(0,1,true,false,true,4000));}
 #[test]fn tap_release_still_opens_once(){let mut s=ready();s.sample(0,1,true,false,true,1);s.sample(0,1,false,false,true,2);assert!(!s.holding(0,3));assert_eq!(s.take(3),Some(0));}
 #[test]fn plus_keeps_vanilla_route(){let mut s=ready();assert!(!s.sample(0,1,true,true,true,1));assert_eq!(s.take(2),None);}
 #[test]fn first_controller_wins_and_replacement_cancels(){let mut s=ready();s.sample(1,2,false,false,true,0);assert!(s.sample(1,2,true,false,true,1));assert!(!s.sample(0,1,true,false,true,2));assert_eq!(s.take(3),Some(1));s.sample(0,1,false,false,true,4);s.sample(0,1,true,false,true,5);s.sample(0,3,true,false,true,6);assert_eq!(s.take(7),None);}
 #[test]fn device_mapping_includes_handheld(){assert_eq!(device_slot(5,7),Some(7));assert_eq!(device_slot(1,8),Some(8));assert_eq!(device_slot(1,32),Some(8));assert_eq!(device_slot(5,8),None);assert_eq!(device_slot(99,0),None);}
}
