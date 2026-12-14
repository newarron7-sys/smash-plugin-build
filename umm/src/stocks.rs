// 13.0.5 owner_stock (34cf114) includes the global Stamina flag at +c3.
// Do not expand the stock editor to other rulesets.
fn has_lives(rule:u8, stamina:u8)->bool {rule==1 || stamina!=0}
#[test] fn stock_and_stamina_have_lives_but_time_does_not(){
 assert!(has_lives(1,0)); assert!(has_lives(2,1)); assert!(has_lives(1,1)); assert!(!has_lives(0,0));
}
/// An edit is one step from the live balance, never a persistent override.
pub fn adjusted(count: u32, step: i32) -> Option<u32> {
    if !(1..=99).contains(&count) { return None; }
    let next = (count as i32 + step.signum()).clamp(1, 99) as u32;
    (next != count).then_some(next)
}

#[cfg(not(test))]
mod native {
    use smash::app::{self, lua_bind::FighterInformation};
    use crate::native_ui::offset_to_addr;
    use std::sync::OnceLock;

    const SETTER: usize = 0x6600f0;
    const VTABLE: usize = 0x4f81728;
    static COMPATIBLE: OnceLock<bool> = OnceLock::new();
    unsafe fn compatible() -> bool {
        *COMPATIBLE.get_or_init(|| {
            let guards: &[(usize, &[u32])] = &[
                (0x6600f0, &[0xf9400408, 0x52880509, 0x38696908, 0x340000a8, 0x71018c3f, 0x52800c68, 0x1a88b028, 0xb900f808, 0xd65f03c0]),
                (0x679228, &[0xf94002c8, 0xf9401508, 0xaa1603e0, 0x2a1703e1, 0xd63f0100, 0x35002077]),
                (0x20c9e80, &[0xf9400408, 0xb940d900, 0xd65f03c0]),
                (0x34cf114, &[0xf9400268, 0x39430509, 0x7100053f, 0x54000060, 0x39430d08, 0x34000248]),
            ];
            guards.iter().all(|(offset, words)| {
                crate::v1304::same(*offset, words)
            })
        })
    }

    pub fn available() -> bool { unsafe { compatible() } }

    pub unsafe fn current(manager: *mut app::FighterManager, info: *mut app::FighterInformation) -> Option<u32> {
        if manager.is_null() || info.is_null() || !compatible() {return None;}
        let rules = manager.cast::<*const u8>().read();
        if rules.is_null() || !super::has_lives(rules.add(0xc1).read(),rules.add(0xc3).read()) {return None;}
        let table = info.cast::<*const u8>().read();
        if table != offset_to_addr(VTABLE).cast()
            || table.add(0x28).cast::<*const ()>().read() != offset_to_addr(SETTER) {return None;}
        let data = info.cast::<*const u8>().add(1).read();
        if data.is_null() || data.add(0x4028).read() == 0 {return None;}
        let count = FighterInformation::stock_count(info);
        (1..=99).contains(&count).then_some(count as u32)
    }

    pub unsafe fn set(info: *mut app::FighterInformation, count: u32) {
        // Same receiver and setter used by the native KO and stock gain paths.
        let set_stocks: unsafe extern "C" fn(*mut app::FighterInformation, i32) =
            std::mem::transmute(offset_to_addr(SETTER));
        set_stocks(info, count as i32);
    }
}
#[cfg(not(test))]
pub use native::*;

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn cannot_resurrect_eliminate_or_exceed_native_limit() {
        for (count,step) in [(0,1),(1,-1),(99,1),(u32::MAX,-1)] {
            assert_eq!(adjusted(count,step),None);
        }
    }
    #[test] fn edits_start_from_the_current_life_count() {
        assert_eq!(adjusted(3,1),Some(4));
        assert_eq!(adjusted(2,-1),Some(1));
    }
}
