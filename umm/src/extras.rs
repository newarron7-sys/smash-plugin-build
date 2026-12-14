//! Saved global choices; runtime ownership is kept separately in extra_powers.
use std::{path::Path,sync::{Mutex,atomic::{AtomicU32,Ordering}}};
use crate::{extra_policy,extra_save};
const PATH:&str="sd:/ultimate/ultimate_mod_menu_extras.toml";
static BITS:AtomicU32=AtomicU32::new(0);
static SAVE:Mutex<SaveState>=Mutex::new(SaveState{blocked:false,message:"Saved across matches and restarts"});
struct SaveState{blocked:bool,message:&'static str}
pub fn enabled(index:usize)->bool {index<extra_policy::COUNT && BITS.load(Ordering::Acquire)&(1<<index)!=0}
pub fn value(index:usize)->String {if enabled(index){"ON"}else{"OFF"}.into()}
pub fn message()->&'static str {SAVE.lock().unwrap().message}
pub fn load(){
    match extra_save::load(Path::new(PATH)){
        Ok(bits)=>{BITS.store(bits,Ordering::Release);skyline::println!("[UMM] Extra saved options loaded: {:04x}",bits);},
        Err(error)=>{let mut state=SAVE.lock().unwrap();state.blocked=true;state.message="Config unreadable: saved file preserved";skyline::println!("[UMM] Extra config preserved; cannot load: {}",error);}
    }
}
pub fn toggle(index:usize){
    if index>=extra_policy::COUNT{return;}
    let mut state=SAVE.lock().unwrap();if state.blocked{return;}
    let next=BITS.load(Ordering::Acquire)^(1<<index);
    match extra_save::save(Path::new(PATH),next){
        Ok(())=>{BITS.store(next,Ordering::Release);state.message="Saved - applies to every matching fighter";
            skyline::println!("[UMM] Extra {} = {} saved",extra_policy::KEYS[index],next&(1<<index)!=0);},
        Err(error)=>{state.message="Save failed - option unchanged";skyline::println!("[UMM] Extra save failed: {}",error);}
    }
}
