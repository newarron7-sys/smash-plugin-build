//! Shared StatePause entry/update used by native match modes in 13.0.5.
use crate::native_ui::game::layout::{LayoutRootHandle, SuspendedLayout};
use crate::native_ui::menu::Menu;
use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Mutex,
};
const IDS: [u32; 9] = [0, 1, 2, 3, 4, 5, 6, 7, 32];
struct Pause {
    pending_stage: Option<crate::stage::Plan>,
    menu: Option<Box<Menu>>,
    previous: [u64; 9],
    controller: usize,
    release: u8,
    stock: Vec<SuspendedLayout>,
    auto: Option<usize>,
    auto_wait: u16,
}
static STATE: Mutex<Pause> = Mutex::new(Pause {
    pending_stage: None,
    menu: None,
    previous: [0; 9],
    controller: 0,
    release: 0,
    stock: Vec::new(),
    auto: None,
    auto_wait: 0,
});
static STOCK_OWNER: AtomicUsize = AtomicUsize::new(0);

// This native function presents the ordinary pause UI, including mel_pause_player.
// Resolve handles afresh within this pause session, rather than keeping them across matches.
#[skyline::hook(offset = crate::v1304::o(0x13bea10))]
unsafe extern "C" fn umm161_show_stock_pause(owner: *mut u8) {
    original!()(owner);
    STOCK_OWNER.store(owner as usize, Ordering::Release);
}
unsafe fn stock_handles() -> Option<Vec<*mut LayoutRootHandle>> {
    let owner = STOCK_OWNER.load(Ordering::Acquire) as *mut u8;
    if owner.is_null() {
        return None;
    }
    let container = *(owner.add(0x1e8) as *const *mut u8);
    if container.is_null() {
        return None;
    }
    let pause = *(container.add(0x80) as *const *mut u8);
    if pause.is_null() {
        return None;
    }
    let mut handles = Vec::new();
    for field in [8, 0x10] {
        let cell = *(pause.add(field) as *const *mut *mut LayoutRootHandle);
        if !cell.is_null() && !(*cell).is_null() && !handles.contains(&*cell) {
            handles.push(*cell);
        }
    }
    if handles.is_empty() {
        None
    } else {
        Some(handles)
    }
}

unsafe fn main_pause_menu_open() -> bool {
    let owner = STOCK_OWNER.load(Ordering::Acquire) as *const u8;
    if owner.is_null() {
        return false;
    }
    // The native pause controller has a 19-entry state stack. Presentation
    // 13bea10 enters state2; 13bebe0 changes/pushes states before child menus.
    let depth = *(owner.add(0x1b4) as *const i32);
    if !(0..19).contains(&depth) {
        return false;
    }
    if *(owner.add(0x168 + depth as usize * 4) as *const i32) != 2 {
        return false;
    }
    let container = *(owner.add(0x1e8) as *const *const u8);
    if container.is_null() {
        return false;
    }
    let pause = *(container.add(0x80) as *const *const u8);
    if pause.is_null() {
        return false;
    }
    // Only the main pause list counts, not the separate camera-control layout.
    let cell = *(pause.add(8) as *const *const *const LayoutRootHandle);
    if cell.is_null() || !LayoutRootHandle::accepts_input(*cell) {
        return false;
    }
    let selector = *(pause.add(0x20) as *const *const u8);
    if selector.is_null() {
        return false;
    }
    // A choice/back already queued by the native UI must run before our hotkey.
    *(selector.add(0x25c) as *const i32) == -1 && *selector.add(0x280) == 0
}
#[repr(C)]
pub struct PauseResult {
    action: u64,
    scene: u64,
}
const WAIT: PauseResult = PauseResult {
    action: 0,
    scene: 0,
};
fn buttons(id: u32) -> Option<u64> {
    ninput::Controller::get_from_id(id)
        .filter(|c| c.attributes.contains(ninput::Attributes::IS_CONNECTED))
        .map(|c| c.buttons.bits())
}
#[skyline::hook(offset = crate::v1304::o(0x150f0c0))]
unsafe extern "C" fn umm161_pause_enter(manager: *mut u8) {
    {
        let mut state = STATE.lock().unwrap();
        state.menu = None;
        state.release = 0;
        state.pending_stage = None;
        state.auto = crate::shortcut::enter();
        state.auto_wait = 120;
        // Entering a new StatePause invalidates handles from any older session.
        // Native pause entry owns initializing/reactivating its own layouts.
        state.stock.clear();
        // Stock UI can be presented immediately BEFORE StatePause::enter.
        // Keep that fresh capture; normal StatePause exit clears it below.
        for (i, id) in IDS.iter().enumerate() {
            state.previous[i] = buttons(*id).unwrap_or(0);
        }
    }
    original!()(manager);
}
#[skyline::hook(offset = crate::v1304::o(0x150f300))]
unsafe extern "C" fn umm161_pause_update(manager: *mut u8) -> PauseResult {
    {
        let mut state = STATE.lock().unwrap();
        let current = IDS.map(buttons);
        if state.menu.is_some() {
            let bits = current[state.controller];
            // No player or body lookup during native teardown. Complete a
            // confirmed change even if its controller is unplugged.
            let menu = state.menu.as_mut().unwrap();
            if menu.stage_closing() {
                if let Some(plan) = menu.drain_stage() {
                    state.menu = None;
                    state.pending_stage = Some(plan);
                    state.release = 2;
                    crate::ability_trace::log("Stage | Menu and previews released".into());
                }
                state.previous = current.map(|v| v.unwrap_or(0));
                return WAIT;
            }
            let keep = if menu.loading_fighter() {
                menu.pump_switch(bits.unwrap_or(0))
            } else {
                bits.is_some() && crate::gameplay::player().is_some() && menu.tick(bits.unwrap())
            };
            if !keep && !menu.stage_closing() {
                state.menu = None;
                state.release = 2;
                skyline::println!("[UMM] Closed; returning to regular pause.");
            }
            state.previous = current.map(|v| v.unwrap_or(0));
            return WAIT;
        }
        if state.release > 0 {
            // All face buttons, stick clicks, shoulders, triggers and +/-.
            if current[state.controller].unwrap_or(0) & 0xfff == 0 {
                state.release -= 1;
            } else {
                state.release = 2;
            }
            state.previous = current.map(|v| v.unwrap_or(0));
            if state.release == 0 {
                for layout in state.stock.drain(..) {
                    layout.restore();
                }
                skyline::println!("[UMM] Stock pause display and input restored.");
            }
            return WAIT;
        }
        // Run once, a tick after stock pause restoration. Never request a
        // morph while destroying or uploading dashboard textures.
        if let Some(plan) = state.pending_stage.take() {
            state.previous = current.map(|v| v.unwrap_or(0));
            if current[state.controller].is_none() || !main_pause_menu_open() {
                crate::ability_trace::log("Stage | Cancelled, main pause lost".into());
            } else {
                crate::ability_trace::log("Stage | Stock pause restored, revalidating".into());
                if let Err(msg) = crate::stage::apply(plan) {
                    crate::ability_trace::log(format!("Stage | Cancelled: {msg}"));
                }
            }
            return WAIT;
        }
        // Wait for the ordinary main pause UI to finish entering. Child menus,
        // disconnects and canceled/expired requests must never auto-open later.
        if let Some(i) = state.auto {
            let edge = current[i].unwrap_or(0) & !state.previous[i];
            if current[i].is_none()
                || edge & ((1 << 0) | (1 << 1) | (1 << 10)) != 0
                || state.auto_wait == 0
            {
                state.auto = None;
            } else {
                state.auto_wait -= 1;
            }
        }
        let automatic = state.auto.filter(|_| main_pause_menu_open());
        let edges: [u64; 9] = std::array::from_fn(|i| current[i].unwrap_or(0) & !state.previous[i]);
        let pressed = (0..9).find(|&i| edges[i] & ((1 << 6) | (1 << 7) | (1 << 11)) != 0);
        state.previous = current.map(|v| v.unwrap_or(0));
        if let Some(i) = automatic.or_else(|| {
            pressed.filter(|&i| {
                main_pause_menu_open()
                    && current[i].unwrap_or(0) & ((1 << 0) | (1 << 1) | (1 << 10)) == 0
            })
        }) {
            if crate::gameplay::player().is_some() {
                let Some(handles) = stock_handles() else {
                    skyline::println!("[UMM] Stock pause UI not ready; ignoring R.");
                    return WAIT;
                };
                state.auto = None;
                state.menu = Menu::new();
                state.controller = i;
                if state.menu.is_some() {
                    let menu = state.menu.as_mut().unwrap();
                    menu.prime_input(current[i].unwrap_or(0));
                    if automatic.is_none() && edges[i] & 0xcc0 == 1 << 6 {
                        menu.open_music(true);
                    }
                    state.stock = handles
                        .into_iter()
                        .filter_map(|h| SuspendedLayout::suspend(h))
                        .collect();
                    skyline::println!("[UMM] Suspended {} stock pause layouts.", state.stock.len());
                    skyline::println!("[UMM] Opening menu, controller {}.", IDS[i]);
                    return WAIT;
                }
            }
        }
    }
    let result = original!()(manager);
    if result.action == 2 {
        STOCK_OWNER.store(0, Ordering::Release);
        crate::shortcut::exit();
        STATE.lock().unwrap().auto = None;
    }
    result
}
pub unsafe fn verify(base: *const u8) -> bool {
    for (at, words) in [
        (
            0x150f300usize,
            [0xd10143ff, 0xf9000bf7, 0xa90257f6, 0xa9034ff4],
        ),
        // Exact 13.0.5 StatePause enter entry; refuse to hook another build.
        (
            0x150f0c0usize,
            [0xf81d0ff5, 0xa9014ff4, 0xa9027bfd, 0x910083fd],
        ),
        (
            0x13bea10usize,
            [0xd10203ff, 0xf9002bf5, 0xa9064ff4, 0xa9077bfd],
        ),
        (
            0x3775fa0usize,
            [0x39406008, 0x340009e8, 0xd10143ff, 0xa9015ff8],
        ),
    ] {
        let _ = base;
        if !crate::v1304::same(at, &words) {
            skyline::println!("[UMM] Disabled: pause hook signature mismatch at {:#x}", at);
            return false;
        }
    }
    true
}
pub fn install() {
    skyline::install_hooks!(
        umm161_show_stock_pause,
        umm161_pause_enter,
        umm161_pause_update
    );
}
