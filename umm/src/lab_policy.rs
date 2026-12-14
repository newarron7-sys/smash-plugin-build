//! Power-up page navigation. The item browser was removed in 1.5.
pub const POWER_ROWS:&[usize]=&[21,22,23,24,25,26,27,28,29];
pub fn next(index:usize,step:i32,count:usize)->usize {
    if count==0 {0}else{(index as i32+step).rem_euclid(count as i32) as usize}
}
pub fn power_position(index:usize)->(f32,f32) {(if index<5 {-420.}else{420.},265.-(index%5) as f32*82.)}
pub fn power_navigate(index:usize,dx:i32,dy:i32)->usize {
    if dx!=0 {if index<5 {(index+5).min(8)}else{index-5}}else{next(index,dy,POWER_ROWS.len())}
}

#[cfg(test)] mod tests {
 use super::*;
 #[test] fn every_power_reachable(){let mut at=0;let mut seen=0u16;for _ in 0..9 {seen|=1<<at;at=power_navigate(at,0,1);}assert_eq!(seen,511);assert_eq!(at,0);}
 #[test] fn sparse_column_navigation_stays_in_bounds(){for i in 0..9 {for dx in [-1,1] {assert!(power_navigate(i,dx,0)<9);}assert_eq!(power_navigate(power_navigate(i,0,1),0,-1),i);assert!(i%5<8);}assert_eq!(power_navigate(4,1,0),8);assert_eq!(power_navigate(8,-1,0),3);}
}
