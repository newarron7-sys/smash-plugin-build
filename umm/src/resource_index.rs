//! Verified 13.0.5 loading-list file tree: key at +20, resource index +28.
//! Only called on the list that this plugin allocated and queued itself.
pub unsafe fn contains(mut node:*const u8,key:u64)->bool {
    let key=key&0xffffffffff;
    for _ in 0..64 {
        if node.is_null(){return false;}
        let found=*(node.add(0x20) as *const u64)&0xffffffffff;
        if found==key{return *(node.add(0x28) as *const u32)!=0xffffff;}
        node=*(node.add(if key<found {0}else{8}) as *const *const u8);
    }
    false
}
#[cfg(test)] mod tests {
 use super::*;
 #[repr(C)] struct Node {links:[*const u8;3],pad:u64,key:u64,index:u32,tail:u32}
 impl Node {fn new(key:u64,index:u32)->Self{Self{links:[std::ptr::null();3],pad:0,key,index,tail:0}} fn ptr(&self)->*const u8{(self as *const Self).cast()}}
 #[test] fn empty_queue_never_counts_as_loaded(){unsafe{assert!(!contains(std::ptr::null(),123));}}
 #[test] fn requested_file_not_just_any_queued_file(){let n=Node::new(123,4);unsafe{assert!(contains(n.ptr(),123));assert!(!contains(n.ptr(),124));}}
 #[test] fn native_invalid_file_index_is_rejected(){let n=Node::new(123,0xffffff);unsafe{assert!(!contains(n.ptr(),123));}}
 #[test] fn both_branches_and_hash_mask(){let a=Node::new(1,3);let b=Node::new(3,4);let mut n=Node::new(2,5);n.links[0]=a.ptr();n.links[1]=b.ptr();unsafe{assert!(contains(n.ptr(),1));assert!(contains(n.ptr(),3));assert!(contains(n.ptr(),(42<<40)|2));assert!(!contains(n.ptr(),9));}}
 #[test] fn corrupt_cycle_is_bounded(){let mut n=Node::new(1,2);n.links[1]=n.ptr();unsafe{assert!(!contains(n.ptr(),2));}}
}
