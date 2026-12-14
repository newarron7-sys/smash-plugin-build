//! Menu values are remaining HP in stamina and accumulated damage otherwise.
pub fn clamp_target(value: i32, hp_max: Option<f32>) -> i32 {
    match hp_max {
        Some(max) => value.clamp(1, (max.floor() as i32).max(1)),
        None => value.clamp(0, 999),
    }
}
pub fn target_damage(value: i32, hp_max: Option<f32>) -> f32 {
    let target = clamp_target(value, hp_max) as f32;
    hp_max.map_or(target, |max| (max - target).max(0.0))
}
pub fn healed_target(hp_max: Option<f32>) -> i32 {
    hp_max.map_or(0, |max| (max.floor() as i32).max(1))
}
// Keep the unrounded native damage accumulator throughout a swap. Stamina
// subtracts this from the player-specific base HP plus bonus HP.
pub fn live(damage: f32, max: Option<f32>) -> bool {
    damage.is_finite()
        && damage >= 0.
        && max.map_or(true, |hp| hp.is_finite() && hp >= 1. && damage < hp)
}
pub fn swap_damage(damage: f32, keep: bool, lock: Option<i32>, max: Option<f32>) -> f32 {
    match lock {
        Some(v) => target_damage(v, max),
        None if keep => damage,
        None => 0.,
    }
}
pub fn summary(stocks: u32, damage: f32, max: Option<f32>) -> String {
    let unit = if stocks == 1 { "stock" } else { "stocks" };
    match max {
        Some(hp) => format!("{} {}   /   {:.1} HP", stocks, unit, hp - damage),
        None => format!("{} {}   /   {:.1}% damage", stocks, unit, damage),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preserve_fractional_hp_through_repeated_swaps() {
        let mut d = 27.625;
        for _ in 0..80 {
            d = swap_damage(d, true, None, Some(150.));
        }
        assert_eq!(150. - d, 122.375);
        assert_eq!(swap_damage(d, false, None, Some(150.)), 0.);
    }
    #[test]
    fn retained_lock_uses_remaining_hp_even_on_reset() {
        for keep in [true, false] {
            assert_eq!(swap_damage(12., keep, Some(30), Some(200.)), 170.);
            assert_eq!(swap_damage(12., keep, Some(30), None), 30.);
        }
    }
    #[test]
    fn live_stamina_rejects_ko_and_bad_values() {
        assert!(live(149.95, Some(150.)));
        assert!(!live(150., Some(150.)));
        assert!(!live(0., Some(f32::NAN)));
        assert!(!live(0., Some(0.)));
        assert!(!live(f32::INFINITY, None));
        assert!(!live(-1., Some(150.)));
    }
    #[test]
    fn review_uses_player_hp_and_correct_stock_units() {
        assert_eq!(summary(1, 15.5, Some(100.)), "1 stock   /   84.5 HP");
        assert_eq!(summary(3, 15.5, None), "3 stocks   /   15.5% damage");
    }
    #[test]
    fn regular_stock_still_uses_percent() {
        assert!(live(500., None));
        assert_eq!(swap_damage(500., true, None, None), 500.);
        assert_eq!(swap_damage(500., false, None, None), 0.);
    }
    #[test]
    fn normal_damage_and_stamina_are_opposites() {
        assert_eq!(target_damage(25, None), 25.0);
        assert_eq!(target_damage(25, Some(150.0)), 125.0);
        assert_eq!(target_damage(150, Some(150.0)), 0.0);
    }
    #[test]
    fn stamina_bounds_follow_each_players_max() {
        assert_eq!(clamp_target(999, Some(150.0)), 150);
        assert_eq!(clamp_target(0, Some(150.0)), 1);
        assert_eq!(clamp_target(999, Some(300.0)), 300);
        assert_eq!(clamp_target(0, None), 0);
    }
    #[test]
    fn healing_updates_lock_in_the_correct_units() {
        assert_eq!(healed_target(None), 0);
        assert_eq!(healed_target(Some(150.0)), 150);
        assert_eq!(target_damage(healed_target(Some(150.0)), Some(150.0)), 0.0);
    }
}
