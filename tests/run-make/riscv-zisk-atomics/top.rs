#![feature(no_core)]
#![crate_type = "staticlib"]
#![no_core]

extern crate dep;
use dep::*;

#[unsafe(no_mangle)]
pub unsafe extern "C" fn top_fetch_add(p: *mut u64, v: u64) -> u64 {
    atomic_xadd::<_, _, { AtomicOrdering::SeqCst }>(p, v)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn top_calls_dep(p: *mut u64, v: u64) -> u64 {
    dep_fetch_add(p, v)
}
