//! Only a checked local controller can ask the normal game pause path to run.
use std::sync::{Mutex,OnceLock,atomic::{AtomicBool,Ordering}};
use std::time::Instant;
use crate::shortcut_policy::{Shortcut,device_slot};
static INPUT:Mutex<Shortcut>=Mutex::new(Shortcut::new());
static PAUSED:AtomicBool=AtomicBool::new(false);
static CLOCK:OnceLock<Instant>=OnceLock::new();
fn now()->u64{CLOCK.get_or_init(Instant::now).elapsed().as_millis() as u64}
pub fn enter()->Option<usize>{PAUSED.store(true,Ordering::Release);INPUT.lock().unwrap().take(now())}
pub fn exit(){PAUSED.store(false,Ordering::Release);INPUT.lock().unwrap().take(now());}
unsafe fn read<T:Copy>(p:*const u8,off:usize)->T{std::ptr::read_unaligned(p.add(off).cast())}

// Exact 13.0.5 mapper and wrapper layout, independently checked against its
// native callers. Unique exported hook name avoids other mods' symbol names.
#[skyline::hook(offset = crate::v1304::o(0x1750dd0))]
unsafe extern "C" fn umm160_minus_mapper(mapping:*mut u8,port:i32,out:*mut u8,wrapper:*mut u8,arg:bool)->u64{
    let result=original!()(mapping,port,out,wrapper,arg);
    after_mapping(port,out,wrapper);
    result
}
unsafe fn after_mapping(port:i32,out:*mut u8,wrapper:*mut u8){
    if !(0..8).contains(&port) || wrapper.is_null() || out.is_null(){return;}
    let base=crate::native_ui::offset_to_addr(0) as *const u8;
    let inputs=read::<*const u8>(base,crate::v1304::o(0x52c50f0));
    let manager=read::<*const u8>(base,crate::v1304::o(0x53398b0));
    if inputs.is_null() || manager.is_null() || read::<u8>(manager,8)==0
        || read::<u8>(inputs,0x580+port as usize)!=0{return;}
    let index=read::<i32>(inputs,0x298+port as usize*4);
    if !(0..10).contains(&index) || read::<*mut u8>(base,crate::v1304::o(0x5339860+index as usize*8))!=wrapper{return;}
    let raw=read::<*mut u8>(wrapper,0x10);
    if raw.is_null() || read::<u8>(raw,0xb8)==0{return;}
    let style=read::<u32>(raw,0x9c);let device=read::<u32>(raw,0xa0);
    let Some(slot)=device_slot(style,device) else{return;};
    let current=read::<u32>(raw,8);
    let playing=crate::gameplay::in_match();
    if !playing{PAUSED.store(false,Ordering::Release);}
    let eligible=playing && !PAUSED.load(Ordering::Acquire)
        && !smash::app::Fighter::is_final_status_or_stage_transition();
    let time=now();let mut gate=INPUT.lock().unwrap();
    let source=(raw as usize)^(style as usize).rotate_left(48);
    let fresh=gate.sample(slot,source,current&(1<<19)!=0,current&(1<<18)!=0,eligible,time);
    // Continue a held request for native hold-to-pause settings. No repeat
    // request after timeout; releasing Minus is required to rearm.
    if eligible && (fresh || gate.holding(slot,time)) && style!=3 {
        std::ptr::write_unaligned(raw.add(8).cast::<u32>(),current|(1<<18));
        if fresh {
            let down=read::<u32>(raw,0x88);
            std::ptr::write_unaligned(raw.add(0x88).cast::<u32>(),down|(1<<18));
        }
    }
}
pub unsafe fn verify()->bool{
    use crate::shortcut_compat::{self,Entry};
    let base=skyline::hooks::getRegionAddress(skyline::hooks::Region::Text) as usize;
    let end=skyline::hooks::getRegionAddress(skyline::hooks::Region::Rodata) as usize;
    let Some(length)=end.checked_sub(base).filter(|_|base!=0) else {
        skyline::println!("[UMM] Minus shortcut skipped: invalid executable bounds.");return false;
    };
    for &(at,words) in SIGNATURES {
        if crate::v1304::o(at)+words.len()*4>length || !crate::v1304::same(at,words) {
            skyline::println!("[UMM] Minus shortcut skipped: native body mismatch at {:#x}; pause/R retained.",at);
            return false;
        }
    }
    if crate::v1304::o(shortcut_compat::MAPPER)+16>length {return false;}
    let address=base+crate::v1304::o(shortcut_compat::MAPPER);
    let words=std::ptr::read_unaligned(address as *const [u32;4]);
    match shortcut_compat::classify(words,address as u64,true) {
        Some(Entry::Stock)=>true,
        Some(Entry::Chained(target))=>{
            skyline::println!("[UMM] Chaining existing controller mapper hook at {:#x} -> {:#x}; native body verified.",shortcut_compat::MAPPER,target);
            true
        },
        None=>{
            skyline::println!("[UMM] Minus shortcut skipped: unrecognized mapper patch; pause/R retained.");false
        }
    }
}
const SIGNATURES:&[(usize,&[u32])]=&[
    // Validate the native body immediately AFTER Skyline's aligned 16-byte jump.
    (0x1750de0, &[0xa9077bfd,0x9101c3fd,0x3100043f,0x540077e0]),
    (0x1750df0, &[0x93407c37,0xf10022ff,0x54009f62,0xaa0203f3]),
    (0x1750e00, &[0xf900005f,0xb4007723,0xf9400874,0xb9409e82]),
    (0x1750e08, &[0xf9400874, 0xb9409e82, 0x51000448, 0xaa0003f5]),
    (0x1754690, &[0x8b140a68, 0xb9829908, 0x7100251f, 0x54000408]),
    (0x17546ac, &[0xf8687b43, 0xb5000063, 0x1400001a, 0xaa1803e3]),
    (0x17546bc, &[0xf9400869, 0x3942e129, 0x8b140268, 0x340001a9]),
    (0x17546e4, &[0x8b1602e2, 0xaa1503e0, 0xaa1403e1, 0x0a080124]),
    (0x1755238, &[0x91006009, 0xaa0903e0, 0x1a9f17eb, 0x92407c41]),
    (0x3742740, &[0xf901abe8, 0xf9400008, 0xf9401908, 0x91004021]),
    (0x36688ac, &[0x321b03e8, 0xd10093a0, 0xb81dc3a8, 0x940d799e]),
];
pub fn install(){skyline::install_hooks!(umm160_minus_mapper);}
