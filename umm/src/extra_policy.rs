//! Saved global options, deliberately separate from per-match player settings.
pub const COUNT: usize = 14;
pub const KEYS: [&str; COUNT] = ["sephiroth_wing", "cloud_limit", "kazuya_rage", "hero_mp", "joker_arsene", "terry_go", "little_mac_ko", "lucario_aura", "wario_waft", "robin_durability", "banjo_wonderwing", "inkling_ink", "rob_fuel", "rob_laser"];
pub const LABELS: [&str; COUNT] = ["Sephiroth: One Wing", "Cloud: Limit", "Kazuya: Rage Drive", "Hero: Infinite MP", "Joker: Arsene", "Terry: GO", "Little Mac: KO Punch", "Lucario: Max Aura", "Wario: Full Waft", "Robin: Durability", "Banjo: Wonderwing", "Inkling: Infinite ink", "R.O.B.: Fuel", "R.O.B.: Laser"];
pub const HELP: [&str; COUNT] = [
    "Keep One-Winged mode active. Turn off to remove the wing.",
    "Keep Limit charged and refill it after each Limit move.",
    "Keep Rage active and restore Rage Drive after use.",
    "Refill MP to maximum after casting a spell.",
    "Keep Arsene active. Turn off to let his meter drain normally.",
    "Use GO specials at any damage or HP.",
    "Recharge KO Punch as soon as the punch finishes.",
    "Keep Aura at maximum power at any damage.",
    "Start with a fully charged Waft and recharge it after use.",
    "Restore Levin Sword and tome durability. Thunder still needs to charge.",
    "Restore spent Wonderwing uses.",
    "Keep the ink tank full.",
    "Keep Robo Burner fuel full.",
    "Recharge Robo Beam immediately after firing.",
];
pub fn navigate(index:usize,dx:i32,dy:i32)->usize {
    let index=index.min(COUNT-1);
    if dx!=0 {return (index+7)%COUNT;}
    (index/7)*7+(index%7) .saturating_add_signed(dy as isize).min(6)
}
pub fn position(index:usize)->(f32,f32) {
    (if index<7 {-420.0}else{420.0},300.0-(index%7) as f32*82.0)
}
pub fn encode(bits:u32)->String {
    let mut text=String::from("# Ultimate Mod Menu - Extra options\n# Applies to every matching fighter, human or CPU. Saved between matches.\n");
    for (i,key) in KEYS.iter().enumerate(){text.push_str(&format!("{key} = {}\n",bits&(1<<i)!=0));}
    text
}
pub fn decode(text:&str)->Result<u32,String> {
    let mut bits=0;let mut seen=0;
    for (line_no,line) in text.lines().enumerate(){
        let line=line.split('#').next().unwrap_or("").trim();
        if line.is_empty(){continue;}
        let Some((key,value))=line.split_once('=')else{return Err(format!("Invalid line {}",line_no+1));};
        let Some(i)=KEYS.iter().position(|k|*k==key.trim())else{continue;};
        if seen&(1<<i)!=0{return Err(format!("Duplicate {}",key.trim()));}
        seen|=1<<i;
        match value.trim(){"true"=>bits|=1<<i,"false"=>{},_=>return Err(format!("Invalid boolean: {}",key.trim()))}
    }
    Ok(bits)
}

#[cfg(test)] mod tests {
    use super::*;
    #[test] fn saved_options_round_trip_every_combination(){for bits in 0..(1<<COUNT){assert_eq!(decode(&encode(bits)),Ok(bits));}}
    #[test] fn absent_options_default_off_and_corruption_is_rejected(){
        assert_eq!(decode("# new config\n"),Ok(0));
        assert_eq!(decode("hero_mp = true # saved\nfuture_option = 42"),Ok(1<<3));
        assert!(decode("cloud_limit = YES").is_err());
        assert!(decode("hero_mp = true\nhero_mp = false").is_err());
        assert!(decode("broken").is_err());
    }
    #[test] fn all_fighters_visible_reachable_and_inside_help_boundary(){
        let mut seen=std::collections::HashSet::new();let mut todo=vec![0];
        while let Some(i)=todo.pop(){if !seen.insert(i){continue;}for(dx,dy)in[(1,0),(-1,0),(0,1),(0,-1)]{todo.push(navigate(i,dx,dy));}}
        assert_eq!(seen.len(),COUNT);
        for i in 0..COUNT {let(x,y)=position(i);assert!(x.abs()<500.0 && y-30.0> -280.0 && y+30.0<360.0);}
    }
}
