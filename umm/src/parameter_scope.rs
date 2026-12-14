//! A query can enter through raw or native WorkModule access. Only its
//! outermost occurrence gets the multiplier; unrelated nested queries work.
use std::cell::RefCell;
type Query=(usize,u64,u64);
thread_local! {static QUERIES:RefCell<Vec<Query>>=const {RefCell::new(Vec::new())};}
pub struct Scope {pub outer:bool}
impl Scope {
    pub fn enter(module:usize,table:u64,key:u64)->Self {
        QUERIES.with(|queries|{let mut q=queries.borrow_mut();let query=(module,table,key);
            let outer=!q.contains(&query);q.push(query);Self{outer}})
    }
}
impl Drop for Scope {fn drop(&mut self){QUERIES.with(|q|{q.borrow_mut().pop();});}}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn nested_access_scales_once_and_next_query_can_scale() {
        {let a=Scope::enter(1,20,0);assert!(a.outer);
         {let b=Scope::enter(1,20,0);assert!(!b.outer);}
         {let c=Scope::enter(2,20,0);assert!(c.outer);}
         {let c=Scope::enter(1,21,0);assert!(c.outer);}}
        assert!(Scope::enter(1,20,0).outer);
    }
}
