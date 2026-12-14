//! 13.0.5 FighterEntry reload. The only driver is StatePause::update.
//! Never destroy a fighter from its own Smashline callback, never retain a
//! module accessor across a load, and never poll current_fighter_id while the
//! entry's old object vector is being drained by the native worker.
use crate::{
    gameplay as game,
    native_ui::offset_to_addr as addr,
    switch_policy::{self as policy, Choice, Descriptor, Progress, PARAM_SIZE},
};
use smash::{
    app::{self, lua_bind::*},
    lib::lua_const::*,
};
use std::sync::{
    atomic::{AtomicUsize, Ordering},
    OnceLock,
};
type ErrMsg = &'static str;
type Entry = *mut u8;
static MASK: AtomicUsize = AtomicUsize::new(0);
pub fn blocked(slot: usize) -> bool {
    MASK.load(Ordering::Acquire) & (1 << slot) != 0
}
static PANELS: [AtomicUsize; 8] = [const { AtomicUsize::new(0) }; 8];
pub fn reset_match() {
    clear();
    for panel in &PANELS {
        panel.store(0, Ordering::Release);
    }
}
// The HUD owns its pending and displayed resources. Only update the incoming
// request before it compares, streams and binds chara_4 and chara_2.
#[skyline::hook(offset = crate::v1304::o(0x141b49c), inline)]
unsafe fn umm203_swap_panel(ctx: &mut skyline::hooks::InlineCtx) {
    let panel = ctx.registers[21].x() as Entry;
    if panel.is_null() || get::<u8>(panel, 0x1a8) == 0 {
        return;
    }
    let c = panel.add(0x10);
    let index = get::<u32>(c, 0xd8) as usize;
    let snapshot = get::<Entry>(c, 0xc8);
    if index >= 8 || snapshot.is_null() {
        return;
    }
    let slot = get::<u32>(snapshot, index * 0x1d8 + 0x50) as usize;
    let Some(cell) = PANELS.get(slot) else { return };
    let packed = cell.load(Ordering::Acquire) as u64;
    if packed == 0 {
        return;
    }
    let tag = get::<u64>(record(slot), 0);
    let color = get::<u8>(record(slot), 0x19) as u32;
    if tag >> 56 != 0xc1 || policy::panel_key(tag, color) != Some(packed) {
        return;
    }
    let matches = |off| get::<u64>(c, off) == tag && get::<u32>(c, off + 8) == color;
    let requested = get::<u64>(c, 0x110);
    if !matches(0x110) && (requested & 0xffffffffff != 0 || (!matches(0x160) && !matches(0x138))) {
        put(c, 0x110, tag);
        put(c, 0x118, color);
        put(c, 0x11c, 0u8);
        put(c, 0x130, 1u8);
    }
}
pub fn install() {
    if compatible() {
        skyline::install_hooks!(umm203_swap_panel);
    }
}
pub fn clear() {
    MASK.store(0, Ordering::Release);
}
const GUARDS: &[(usize, &[u32])] = &[
    (0x653440, &[0x528b26e8, 0x38296a76, 0x39400a89, 0x38286a69]),
    (0x650080, &[0x528b26e8, 0x38686a68, 0x350000c8, 0xb00263a8]),
    (0x650628, &[0x528b26e8, 0x38686a68, 0x350000e8, 0xb00263a8]),
    (0x65571c, &[0x528b26e8, 0x38686a68, 0x35000488, 0x528b26c8]),
    (0x6557c8, &[0x528b26e8, 0x38686a68, 0x350000c8, 0x90026388]),
    (0x650378, &[0x36008774, 0x36008740, 0x528b26a8, 0x38686a68]),
    (0x65038c, &[0x528b26e8, 0x38686a68, 0x350000e8, 0xb00263a8]),
    (0x6557f8, &[0x528b26e9, 0x38696a69, 0x350005c9, 0x528b26c9]),
    (0x655898, &[0x528b26e8, 0x38686a68, 0x350000c8, 0x90026388]),
    (0x6503d4, &[0x528b26e8, 0x38686a68, 0x350000e8, 0xb00263a8]),
    (0x655988, &[0x528b26e9, 0x38696a69, 0x350005c9, 0x528b26c9]),
    (0x655a28, &[0x528b26e8, 0x38686a68, 0x350000c8, 0x90026388]),
    (0x650eb0, &[0x528b26e8, 0x38686a68, 0x350000e8, 0xb00263a8]),
    (0x655b94, &[0x528b26e9, 0x38696a69, 0x350004c9, 0x528b26c9]),
    (0x655c34, &[0x528b2628, 0x38686a68, 0x34001388, 0x528001a8]),
    (0x655c6c, &[0x39406728, 0x34000708, 0x3900673f, 0x528b2628]),
    (0x655c84, &[0x528000a8, 0xaa1303e0, 0x390002a8, 0x940000b4]),
    (0x655ccc, &[0xf9400114, 0xf9421e80, 0xf9400008, 0xf9414108]),
    (0x655cf0, &[0xf9406108, 0x320003e2, 0xaa1403e1, 0xd63f0100]),
    (0x141b498, &[0x8b130295, 0x3946a2a8, 0x34000748, 0xb980b6a8]),
    (0x141b6a0, &[0x8b150308, 0xf9403509, 0xf846e10a, 0xf817e2ea]),
    (0x141b6b8, &[0x39422108, 0x381902e8, 0xf81882e9, 0x381982f9]),
    (0x141a9dc, &[0xf9406668, 0xb980da74, 0x52803b09, 0x9b092288]),
    (0x1b7d014, &[0x321e03e3, 0xaa1603e1, 0x2a1703e2, 0x93407f1a]),
    (0x1b7d0f8, &[0x321f03e3, 0xaa1503e1, 0x2a1603e2, 0x945b088b]),
    (0x653240, &[0xd101c3ff, 0xf90013f9, 0xa9035ff8, 0xa90457f6]),
    (0x6533a8, &[0xa94026a8, 0x320003e1, 0xa9072668, 0xaa1303e0]),
    (0x6533ec, &[0x94000029, 0x390086f6, 0x39410ea8, 0x528b2329]),
    (0x65341c, &[0x528b2408, 0x320007e9, 0x38286a69, 0x39400289]),
    (0x650010, &[0xd103c3ff, 0xa9096ffc, 0xa90a67fa, 0xa90b5ff8]),
    (0x650540, &[0xa9472668, 0xa9002668, 0xa9492668, 0xa9022668]),
    (0x6508e0, &[0xb940e27a, 0x7100235f, 0x540066e2, 0x900266a8]),
    (0x6556b0, &[0xd10283ff, 0xa9046ffc, 0xa90567fa, 0xa9065ff8]),
    (0x6556c0, &[0xa90757f6, 0xa9084ff4, 0xa9097bfd, 0x910243fd]),
    (0x655eac, &[0x321f0be8, 0x39000328, 0x320003e8, 0x3900673f]),
    (0x655f60, &[0xd10283ff, 0x6d0523e9, 0xa9065ff8, 0xa90757f6]),
    (0x656130, &[0x2a1f03e1, 0x9400036b, 0x528b2688, 0x38686a68]),
    (0x656f54, &[0xf9407e88, 0x3dc27d00, 0x1e2703e1, 0x6e004002]),
    (0x654ed4, &[0x39410669, 0xf9407e6b, 0x39014569, 0x39410a69]),
    (0x3263e20, &[0xf81b0ff9, 0xa9015ff8, 0xa90257f6, 0xa9034ff4]),
    (0x1653054, &[0x9001e6e8, 0xf9439908, 0x3916e2b4, 0xf9400508]),
    (0x165306c, &[0x9470436d, 0x394107e8, 0x3940d3e9, 0xf902daa0]),
    (0x1504440, &[0x39030bff, 0x390303e8, 0x390307fb, 0x97c53b7d]),
    (0x32ca6a8, &[0xa9402688, 0xf000ffd7, 0x910602f7, 0xa90027e8]),
    (0x1501ffc, &[0x528000a8, 0xaa1303e0, 0x39000ec8, 0x97c54fd6]),
];
pub fn compatible() -> bool {
    static OK: OnceLock<bool> = OnceLock::new();
    *OK.get_or_init(|| unsafe {
        GUARDS.iter().all(|(at, words)| {
            let live = std::slice::from_raw_parts(addr(*at).cast::<u32>(), words.len());
            if crate::v1304::same(*at, words) {
                return true;
            }
            // Jin hooks the transition tick. Call through the existing detour,
            // never around it. The next 16 bytes and the standby branch are
            // independently verified even on a hooked build.
            if *at == 0x6556b0
                && crate::shortcut_compat::is_detour(
                    [live[0], live[1], live[2], live[3]],
                    addr(*at) as u64,
                )
            {
                return true;
            }
            skyline::println!("[UMM] Switch unavailable: native mismatch {:#x}", at);
            false
        })
    })
}
unsafe fn get<T: Copy>(p: *const u8, off: usize) -> T {
    p.add(off).cast::<T>().read_unaligned()
}
unsafe fn put<T: Copy>(p: Entry, off: usize, v: T) {
    p.add(off).cast::<T>().write_unaligned(v);
}
unsafe fn global(off: usize) -> Entry {
    addr(off).cast::<Entry>().read()
}
unsafe fn entry(slot: usize) -> Result<Entry, ErrMsg> {
    if slot >= 8 || !game::in_match() {
        return Err("The battle ended.");
    }
    let e =
        FighterManager::get_fighter_entry(game::FIGHTER_MANAGER, app::FighterEntryID(slot as i32))
            as Entry;
    if e.is_null() || get::<i32>(e, 4) != slot as i32 || get::<i32>(e, 0xe0) != slot as i32 {
        return Err("This player has a special entry layout.");
    }
    Ok(e)
}
unsafe fn record(slot: usize) -> Entry {
    addr(0x52c5730 + slot * 0x260) as Entry
}
unsafe fn identity(kind: i32) -> Result<u64, ErrMsg> {
    // Same character database and conversion as 1653054..1653078.
    let db = global(0x532f730);
    if !db.is_null() {
        let table = get::<Entry>(db, 8);
        if !table.is_null() && !get::<Entry>(table, 0x168).is_null() {
            let lookup: unsafe extern "C" fn(Entry, i32) -> u64 =
                std::mem::transmute(addr(0x3263e20));
            let hash = lookup(table.add(0x160), kind);
            if hash != 0 && hash != 0xc1ffff0000000000 && hash & 0xffffffffff != 0 {
                return Ok(hash);
            }
        }
    }
    Err("Fighter missing from the battle database.")
}

// CSK's two exported color translators both read the same CharacterInfo.
// Resolve only this known ABI. An unknown build keeps ordinary swaps enabled.
type Resolve = unsafe extern "C" fn(*mut [u64; 2], u64);
unsafe fn csk_read() -> Option<Resolve> {
    static API: OnceLock<Option<Resolve>> = OnceLock::new();
    *API.get_or_init(|| {
        let find = |s: &[u8]| {
            let mut at = 0usize;
            skyline::nn::ro::LookupSymbol(&mut at, s.as_ptr());
            at
        };
        let a = find(b"update_selected_fighter\0");
        let c = find(b"set_chara_cxx_index\0");
        if a == 0 || c == 0 || a.checked_sub(c) != Some(0x3908) {
            return None;
        }
        let words = |p: usize| std::ptr::read_unaligned(p as *const [u32; 4]);
        if words(a) != [0xd10083ff, 0xf9400c41, 0x910003e0, 0xa9014ffe]
            || words(c) != [0xd10103ff, 0xa9034ff4, 0xaa0103f3, 0xaa0003f4]
            || words(c + 0x20) != [0xf90007e2, 0x940003de, 0x394063e9, 0xeb0902a8]
            || *((a + 20) as *const u32) != 0x97fff5a0
        {
            return None;
        }
        let read = c + 0xf9c;
        if words(read) != [0xa9bd5ffe, 0xa90157f6, 0xb0000376, 0x910102d6]
            || words(read + 0x160) != [0x3cdf01c0, 0x3d800260, 0xa9424ff4, 0xa94157f6]
            || words(read + 0x190) != [0x7900127f, 0xf900027f, 0xa9424ff4, 0xa94157f6]
        {
            return None;
        }
        Some(std::mem::transmute::<usize, Resolve>(read))
    })
}
pub(crate) unsafe fn registration(key: u64) -> Option<crate::movesets::Mapping> {
    use crate::movesets::{Mapping, MASK, TAG};
    if !compatible()
        || !game::in_match()
        || get::<u32>(addr(0x53050f0).cast(), 0) & 0x7f000000 == 0x03000000
        || key & MASK == 0
        || key >> 56 != 0xc1
    {
        return None;
    }
    // Plugins can register the CSS entry without filling CSK CharacterInfo.
    // Slot ownership then comes from model files. Confirm the fighter kind
    // using the loaded game's database, both here and at switch confirmation.
    let markers = crate::movesets::INVENTORY
        .get()
        .and_then(|inv| crate::movesets::marked(inv, key, crate::discovery::hash));
    let mut data = [0u64; 2];
    let mut declared = None;
    if let Some(row) = markers {
        data[1] = u64::from(row.start) | (u64::from(row.count) << 8);
        declared = Some(row);
    } else if let Some(lookup) = csk_read() {
        lookup(&mut data, key & MASK);
    } else {
        // No calls to private functions on unfamiliar CSK builds. Accept
        // explicit registration only when the active game DB agrees below.
        let mut active = 0usize;
        skyline::nn::ro::LookupSymbol(&mut active, b"add_chara_db_entry_info\0".as_ptr());
        if active == 0 {
            return None;
        }
        let row = crate::movesets::declared(
            crate::movesets::INVENTORY.get()?,
            key,
            crate::discovery::hash,
        )?;
        data[1] = u64::from(row.start) | (u64::from(row.count) << 8);
        declared = Some(row);
    }
    let start = data[1] as u8;
    let count = (data[1] >> 8) as u8;
    if start < 8 || count == 0 || u16::from(start) + u16::from(count) > 255 {
        return None;
    }
    let db = global(0x532f730);
    if db.is_null() {
        return None;
    }
    let table = get::<Entry>(db, 8);
    if table.is_null() {
        return None;
    }
    let view = get::<Entry>(table, 0x168);
    if view.is_null() || get::<Entry>(view, 8).is_null() {
        return None;
    }
    let at = addr(0x32626e0);
    if at.cast::<[u32; 4]>().read_unaligned() != [0xd10143ff, 0xa9015ff8, 0xa90257f6, 0xa9034ff4] {
        return None;
    }
    // Same get_fighter_kind query used by the game's reverse lookup at 3263f38.
    let kind: unsafe extern "C" fn(Entry, u64) -> i32 = std::mem::transmute(at);
    let k = kind(view, key);
    let base = policy::ROSTER.iter().position(|r| r.0 == k)?;
    if declared.is_some_and(|row| row.base != base) {
        return None;
    }
    if markers.is_some() {
        return markers;
    }
    let original = data[0] & MASK;
    let parent = identity(k).ok()? & MASK;
    if original != 0 && original != parent && kind(view, TAG | original) != k {
        return None;
    }
    Some(Mapping { base, start, count })
}
unsafe fn target_key(index: usize, color: u8) -> Result<u64, ErrMsg> {
    use crate::movesets as m;
    let (kind, _) = m::target(index).ok_or("Unknown fighter.")?;
    if let Some(f) = m::get(index) {
        if let Some(err) = f.reason {
            return Err(err);
        }
        if registration(f.key) != Some(f.route) || m::owner(kind, color) != Some(index) {
            return Err("Moveset mapping changed. Restart Smash.");
        }
        Ok(f.key)
    } else {
        if m::owner(kind, color).is_some() {
            return Err("Choose this moveset in Custom.");
        }
        identity(kind)
    }
}
unsafe fn source_key(s: Snapshot) -> bool {
    use crate::movesets as m;
    let k = get::<u64>(record(s.slot), 0);
    if k >> 56 != 0xc1 {
        return false;
    }
    let same_base = identity(s.old).is_ok_and(|id| id & m::MASK == k & m::MASK);
    if let Some(i) = m::owner(s.old, s.color) {
        return target_key(i, s.color).is_ok_and(|id| same_base || id & m::MASK == k & m::MASK);
    }
    same_base && s.color <= 99
}

#[derive(Clone, Copy)]
pub struct Snapshot {
    pub slot: usize,
    pub old: i32,
    pub color: u8,
    pub stocks: u32,
    pub damage: f32,
    pub hp_max: Option<f32>,
    object: u32,
    position: [f32; 3],
    lr: f32,
}
pub unsafe fn inspect(slot: usize) -> Result<Snapshot, ErrMsg> {
    if !compatible() {
        return Err("Fighter loader differs from 13.0.4. Switch disabled.");
    }
    if slot >= 8 || MASK.load(Ordering::Acquire) != 0 {
        return Err("Another change is pending.");
    }
    let b = game::resolve(slot).ok_or("No active fighter.")?;
    let e = entry(slot)?;
    let old = app::utility::get_kind(&mut *b);
    if policy::name(old).is_none()
        || get::<i32>(e, 0x14) != 1
        || get::<u64>(e, 0x4150) != 1
        || get::<u8>(e, 0x5918) != 0
        || get::<i32>(e, 0x18) != old
        || get::<i32>(e, 0x28) != 1
        || get::<u8>(e, 0x591f) != 0
    {
        return Err("Choose a standard single-body fighter.");
    }
    if old == *FIGHTER_KIND_ZELDA
        && (ArticleModule::is_exist(b, *FIGHTER_ZELDA_GENERATE_ARTICLE_DEIN)
            || ArticleModule::is_exist(b, *FIGHTER_ZELDA_GENERATE_ARTICLE_DEIN_S))
    {
        return Err("Wait until Din's Fire finishes.");
    }
    let color = get::<u8>(e, 0x41);
    let r = record(slot);
    if get::<u8>(r, 8) as i32 != old || get::<u8>(r, 0x19) != color || get::<u64>(r, 0) == 0 {
        return Err("This costume uses a separate roster mapping.");
    }
    if get::<u8>(e, 0x5920) != 6
        || get::<u8>(e, 0x5935) != 0
        || get::<u8>(e, 0x5934) != 0
        || game::native_fighter(slot, b).is_none()
    {
        return Err("Wait for this fighter to finish loading.");
    }
    let res = global(0x5324680);
    if res.is_null()
        || get::<Entry>(res, 0xe8 + 8 * slot).is_null()
        || global(0x52c50f8).is_null()
        || global(0x52b8550).is_null()
    {
        return Err("Native fighter resources are unavailable.");
    }
    let (info, stocks) =
        game::stocks_for(slot).ok_or("Switch during a live Stock or Stamina battle.")?;
    let hp_max = if app::FighterUtil::is_hp_mode(b) {
        Some(FighterInformation::hit_point_max(info, false))
    } else {
        None
    };
    if StatusModule::situation_kind(b) != *SITUATION_KIND_GROUND
        || StatusModule::is_changing(b)
        || ![
            *FIGHTER_STATUS_KIND_WAIT,
            *FIGHTER_STATUS_KIND_WALK,
            *FIGHTER_STATUS_KIND_SQUAT_WAIT,
            *FIGHTER_STATUS_KIND_RUN,
            *FIGHTER_STATUS_KIND_GUARD,
        ]
        .contains(&StatusModule::status_kind(b))
        || StopModule::is_stop(b)
        || ItemModule::is_have_item(b, 0)
        || WorkModule::is_flag(b, *FIGHTER_INSTANCE_WORK_ID_FLAG_ON_SCALING)
    {
        return Err("Pause on the ground in neutral, empty-handed.");
    }
    let slow = global(0x52b8550);
    if get::<u8>(slow, 8) != 0 && get::<i32>(slow, 0) != 2 {
        return Err("Wait until slow motion ends.");
    }
    let damage = DamageModule::damage(b, 0);
    let position = [
        PostureModule::pos_x(b),
        PostureModule::pos_y(b),
        PostureModule::pos_z(b),
    ];
    let lr = PostureModule::lr(b);
    if !crate::vitals::live(damage, hp_max)
        || !position.iter().all(|v| v.is_finite())
        || lr.abs() != 1.0
    {
        return Err("Wait for the fighter to settle.");
    }
    Ok(Snapshot {
        slot,
        old,
        color,
        stocks,
        hp_max,
        damage,
        position,
        lr,
        object: (*b).battle_object_id,
    })
}
pub struct Job {
    pub before: Snapshot,
    pub choice: Choice,
    transfer_damage: f32,
    cookie: usize,
    info: usize,
    pub ticks: u32,
    pub step: u8,
}
impl Job {
    pub unsafe fn start(review: Snapshot, c: Choice) -> Result<Self, ErrMsg> {
        let s = inspect(review.slot)?;
        if s.object != review.object
            || s.old != review.old
            || s.color != review.color
            || s.stocks != review.stocks
            || s.hp_max != review.hp_max
            || s.damage != review.damage
        {
            return Err("Player changed. Review again.");
        }
        if get::<u32>(addr(0x53050f0).cast(), 0) & 0x7f000000 == 0x03000000 {
            return Err("Local battles only.");
        }
        if !crate::costumes::available(c.index, c.color) {
            return Err("This costume is not installed.");
        }
        let (kind, _) = crate::movesets::target(c.index).ok_or("Unknown fighter.")?;
        if kind == s.old && c.color == s.color {
            return Err("Already using that fighter and costume.");
        }
        let key = target_key(c.index, c.color)?;
        if game::FIGHTER_MANAGER.is_null() || !source_key(s) {
            return Err("Unable to verify the current fighter.");
        }
        if policy::panel_key(key, c.color as u32).is_none() {
            return Err("Missing fighter portrait.");
        }
        let e = entry(s.slot)?;
        let data = get::<Entry>(e, 0xf8);
        if data != e.add(0x110) {
            return Err("Unexpected player data layout.");
        }
        let mut d = Descriptor(get::<[u8; PARAM_SIZE]>(e, 0));
        if !d.registered(kind, c.color) {
            return Err("Unsupported fighter or costume.");
        }
        // Automatic activation plus the entry's local reload path. Byte 2 becomes +5937
        // (653448). During pause the normal frame queue cannot retire tickets
        // at steps 5/8/10/12. Suppress both ticket issuance and waiting from
        // the start. The body workers and both resource checks still run.
        let flags = [1u8, 1, 1, 0];
        let lock = if c.keep_mods && s.hp_max.is_some() {
            game::swap_lock(s.slot)
        } else {
            None
        };
        let transfer_damage = crate::vitals::swap_damage(s.damage, c.keep_damage, lock, s.hp_max);
        let queue: unsafe extern "C" fn(Entry, *const Descriptor, *const u8) =
            std::mem::transmute(addr(0x653240));
        crate::extra_powers::reset(s.slot);
        crate::modifiers::forget(s.slot);
        MASK.store(1 << s.slot, Ordering::Release);
        queue(e, &d, flags.as_ptr());
        if get::<u8>(e, 0x5937) != 1
            || get::<u8>(e, 0x5935) != 1
            || get::<u8>(e, 0x5920) != 3
            || get::<i32>(e, 0x88) != kind
        {
            if get::<u8>(e, 0x5920) == 6 && get::<u8>(e, 0x5935) == 0 {
                clear();
            }
            return Err("Request refused. End the match if the fighter disappears.");
        }
        let r = record(s.slot);
        put(r, 0, key);
        put(r, 8, kind as u8);
        put(r, 0x19, c.color);
        crate::ability_trace::log(format!(
            "Swap P{} {} c{:02} -> {} c{:02} stocks={} damage={} keep={}/{}",
            s.slot + 1,
            s.old,
            s.color,
            kind,
            c.color,
            s.stocks,
            s.damage,
            c.keep_damage,
            c.keep_mods
        ));
        Ok(Self {
            before: s,
            choice: c,
            transfer_damage,
            cookie: e as usize,
            info: data as usize,
            ticks: 0,
            step: 0,
        })
    }
    pub unsafe fn pump(&mut self) -> Result<bool, ErrMsg> {
        let s = self.before;
        let e = entry(s.slot)?;
        if e as usize != self.cookie || get::<usize>(e, 0xf8) != self.info || !blocked(s.slot) {
            return Err("The match or player entry changed.");
        }
        self.ticks = self.ticks.saturating_add(1);
        // Native two-phase drive as at 1501fcc..1501fd8. Never busy-wait on
        // the audio, filesystem or fighter construction workers.
        let poll: unsafe extern "C" fn(Entry) = std::mem::transmute(addr(0x650010));
        let update: unsafe extern "C" fn(Entry, i32) = std::mem::transmute(addr(0x6556b0));
        if get::<u8>(e, 0x5920) == 3 && get::<u8>(e, 0x5935) == 1 {
            poll(e);
            if get::<u8>(e, 0x591c) == 13 {
                if get::<i32>(e, 0x18)
                    != crate::movesets::target(self.choice.index)
                        .ok_or("Invalid fighter.")?
                        .0
                    || get::<u8>(e, 0x41) != self.choice.color
                    || get::<u8>(e, 0x591b) != 2
                    || get::<u8>(e, 0x5931) != 1
                    || get::<u64>(e, 0x4150) != 1
                    || get::<u8>(e, 0x5918) != 0
                    || get::<Entry>(e, 0x4160).is_null()
                    || get::<Entry>(e, 0x4178).is_null()
                {
                    return Err("The replacement was incomplete. End this match.");
                }
                // The spawn event reads these fields (656f54). Restore the
                // normal respawn coordinates as soon as that event returns.
                let data = get::<Entry>(e, 0xf8);
                let spawn = get::<[f32; 3]>(data, 0x9f0);
                let facing = get::<f32>(data, 0x9e0);
                put(data, 0x9f0, s.position);
                put(data, 0x9e0, s.lr);
                put(data, 0xc8, self.transfer_damage);
                // Phase 13 activates AND completes the native fighter callbacks
                // at 655c94..655d10. Standby activation missed both callbacks.
                update(e, 0);
                put(data, 0x9f0, spawn);
                put(data, 0x9e0, facing);
            } else {
                update(e, 0);
            }
        }
        let step = get::<u8>(e, 0x591c);
        let state = get::<u8>(e, 0x5920);
        let pending = get::<u8>(e, 0x5935);
        if step != self.step || self.ticks % 300 == 0 {
            self.step = step;
            crate::ability_trace::log(format!(
                "Swap P{} tick={} step={} state={} pending={} local={} kind={}",
                s.slot + 1,
                self.ticks,
                step,
                state,
                pending,
                get::<u8>(e, 0x5937),
                get::<i32>(e, 0x18)
            ));
        }
        match policy::progress(state, step, pending) {
            Progress::Loading => return Ok(false),
            Progress::Unexpected => return Err("Unexpected loader state. End this match."),
            Progress::Ready => {}
        }
        clear();
        let b = game::resolve(s.slot).ok_or("New fighter is inactive. End this match.")?;
        if app::utility::get_kind(&mut *b)
            != crate::movesets::target(self.choice.index)
                .ok_or("Invalid fighter.")?
                .0
            || game::native_fighter(s.slot, b).is_none()
            || get::<u8>(get::<Entry>(e, 0xf8), 0x51) != self.choice.color
        {
            return Err("Unexpected fighter. End this match.");
        }
        let controller = get::<Entry>(e, 0x4178);
        if controller.is_null() {
            return Err("Player controller missing. End this match.");
        }
        let agent = get::<Entry>(controller, 0x58);
        crate::ability_trace::log(format!(
            "P{} control active={} pad={} mapped={} cpu={}",
            s.slot + 1,
            get::<u8>(controller, 0x68),
            get::<i32>(e, 0x2c),
            if agent.is_null() {
                -99
            } else {
                get::<i32>(agent, 0x160)
            },
            get::<u8>(get::<Entry>(e, 0xf8), 0x92)
        ));
        let key = get::<u64>(record(s.slot), 0);
        if let Some(f) = crate::movesets::get(self.choice.index) {
            if key & crate::movesets::MASK != f.key & crate::movesets::MASK
                || get::<u8>(record(s.slot), 0x19) != self.choice.color
            {
                return Err("Moveset identity changed during loading. End this match.");
            }
        }
        if let Some(key) = policy::panel_key(key, self.choice.color as u32) {
            PANELS[s.slot].store(key as usize, Ordering::Release);
        }
        game::finish_switch(
            s.slot,
            b,
            s.stocks,
            self.transfer_damage,
            s.hp_max,
            self.choice.keep_mods,
        )?;
        crate::ability_trace::log(format!(
            "Swap position P{} requested={:?}/{} active={:?}/{}",
            s.slot + 1,
            s.position,
            s.lr,
            [
                PostureModule::pos_x(b),
                PostureModule::pos_y(b),
                PostureModule::pos_z(b)
            ],
            PostureModule::lr(b)
        ));
        crate::ability_trace::log(format!(
            "Swap complete P{} kind={} object={:#x} ticks={}",
            s.slot + 1,
            crate::movesets::target(self.choice.index)
                .ok_or("Invalid fighter.")?
                .0,
            (*b).battle_object_id,
            self.ticks
        ));
        Ok(true)
    }
}
