#![allow(non_snake_case)]
mod settings;
mod costumes;
mod movesets;
mod costume_scan;
mod portrait;
mod stage;
mod stage_scan;
mod stage_art;
mod stage_policy;
mod album_nav;
mod discovery;
mod library;
mod music_keys;
mod albums;
mod tracks;
mod switch;
mod switch_policy;
mod stocks;
mod lab_policy;
mod coatings;
mod native_powerups;
mod power_policy;
mod coating_policy;
mod resource_index;
mod menu_text;
mod extra_policy;
mod extra_save;
mod extras;
mod extra_powers;
mod extra_wing;
mod cpu;
mod vitals;
mod parameter_scope;
mod dashboard;
mod gameplay;
mod ability_trace;
mod native_ui;
mod pause;
mod shortcut;
mod shortcut_policy;
mod shortcut_compat;
mod modifiers;
mod v1304;

#[skyline::main(name = "ultimate_mod_menu")]
pub fn main() {
    // Fail closed on a different executable, before installing any callbacks.
    // 13.0.4 port: every check runs (no short-circuit) so the boot report lists every difference.
    let checks = unsafe { [
        ("native_ui", native_ui::verify()), ("modifiers", modifiers::verify()), ("cpu", cpu::verify()),
        ("extra_powers", extra_powers::verify()), ("coatings", coatings::verify()), ("native_powerups", native_powerups::verify()),
    ] };
    for (name, ok) in checks { v1304::note(&format!("{} : {}", name, if ok { "ok" } else { "DIFFERENT" })); }
    if !checks.iter().all(|c| c.1) { v1304::write_report(false); return; }
    // The optional Minus shortcut must not take down the independently guarded
    // pause/R overlay when another plugin changes controller mapping.
    let shortcut_ready = unsafe { shortcut::verify() };
    v1304::note(&format!("raccourci Moins : {}", if shortcut_ready { "ok" } else { "indisponible" }));
    v1304::note(&format!("changement de perso : {}", if switch::compatible() { "ok" } else { "indisponible" }));
    v1304::note(&format!("stocks : {}", if stocks::available() { "ok" } else { "indisponible" }));
    skyline::println!("[UMM] Fighter switch guards: {}",switch::compatible());
    extras::load();
    library::start();
    extra_powers::install();
    modifiers::install();
    gameplay::install();
    ability_trace::init();
    ability_trace::install();
    switch::install();
    stage::install_music();
    pause::install();
    if shortcut_ready {
        shortcut::install();
        skyline::println!("[UMM] 2.3.3 / 13.0.4 ready. Minus shortcut, or pause then R.");
    } else {
        skyline::println!("[UMM] 2.3.3 / 13.0.4 ready. Minus shortcut unavailable; pause then R remains enabled.");
    }
    v1304::write_report(true);
}
