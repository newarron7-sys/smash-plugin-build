//! Geometry and controller policy for the single-screen native dashboard.
pub const OPTIONS: [usize; 20] = [1,2,3,15,16,5,6,8,10,11,12,13,17,14,18,7,9,19,20,30];
pub const PLAYER: usize = 16;
pub const CPU: usize = 18;
pub const ROW_Y: [f32; 10] = [265.0,203.0,141.0,79.0,17.0,-72.0,-120.0,-168.0,-216.0,-264.0];
pub fn position(index: usize) -> (f32,f32) {
    if index == PLAYER {(0.0,375.0)}
    else if index==19 {(420.0,ROW_Y[9])}
    else if index>=17 {(if index==17 {-420.0}else{420.0},ROW_Y[8])}
    else {(if index<8 {-420.0} else {420.0}, ROW_Y[index%8])}
}
pub fn visible(index:usize,cpu:bool)->bool {index!=CPU || cpu}
pub fn normalize(index:usize,cpu:bool)->usize {if visible(index,cpu){index}else{15}}
pub fn navigate(index:usize, dx:i32, dy:i32,cpu:bool)->usize {
    let index=normalize(index,cpu);
    if index==PLAYER {return if dy>0 {0}else if dy<0 {17}else{PLAYER};}
    let column=if index==17 || index<8 {0}else{1};
    let left = &[0,1,2,3,4,5,6,7,17][..];
    let right = if cpu { & [8,9,10,11,12,13,14,15,18,19][..] }
                else { & [8,9,10,11,12,13,14,15,19][..] };
    let rows = if column == 0 {left} else {right};
    let row = rows.iter().position(|&id| id == index).unwrap();
    if dx != 0 {
        let other = if column == 0 {right} else {left};
        let y = position(index).1;
        return *other.iter().min_by_key(|&&id| (position(id).1-y).abs() as i32).unwrap();
    }
    if dy < 0 {row.checked_sub(1).map_or(PLAYER, |r| rows[r])}
    else if dy > 0 {rows.get(row+1).copied().unwrap_or(PLAYER)}
    else {index}
}
pub fn edit_mode(id:usize)->bool {matches!(id,1|2|3|8|9|13|15|16|20|30)}
/// Explicit word wrapping avoids native one-line text clipping, including
/// when the modpack replaces the menu font. Each line has its own text pane.
pub fn wrap(text:&str,limit:usize)->Vec<String> {
    let mut lines=vec![String::new()];
    for word in text.split_whitespace() {
        let line=lines.last_mut().unwrap();
        if !line.is_empty() && line.len()+1+word.len()>limit {lines.push(word.into());}
        else {if !line.is_empty(){line.push(' ');}line.push_str(word);}
    }
    lines
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn visible_options_reachable_and_cpu_row_never_reachable_for_humans() {
        for cpu in [false,true] {
            let mut reached=[false;20];reached[PLAYER]=true;
            loop {
                let before=reached;
                for i in 0..20 {if before[i] {for (x,y) in [(0,1),(0,-1),(1,0),(-1,0)] {
                    reached[navigate(i,x,y,cpu)]=true;
                }}}
                if reached==before {break;}
            }
            for i in 0..20 {assert_eq!(reached[i],visible(i,cpu));}
        }
        assert_eq!(normalize(CPU,false),15);
        assert_eq!(navigate(17,1,0,false),15);
        assert_eq!(navigate(17,1,0,true),CPU);
        let mut ids=OPTIONS.to_vec();ids.sort();ids.dedup();assert_eq!(ids.len(),20);
    }
    #[test] fn wrapped_help_preserves_words_and_fits() {
        let text="Heal on resume. Also sets an active damage lock to 0%.";
        let lines=wrap(text,40);assert!(lines.len()<=2);
        assert!(lines.iter().all(|s|s.len()<=40));assert_eq!(lines.join(" "),text);
    }
}
