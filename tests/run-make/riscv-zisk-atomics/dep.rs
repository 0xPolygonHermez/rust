// Built without the A extension. Its atomic must be lowered to plain loads and
// stores even when it is merged, under fat LTO, into a crate built with +a.

#![feature(no_core, lang_items, intrinsics, adt_const_params)]
#![allow(internal_features, incomplete_features)]
#![crate_type = "rlib"]
#![no_core]

#[lang = "pointee_sized"]
pub trait PointeeSized {}
#[lang = "meta_sized"]
pub trait MetaSized: PointeeSized {}
#[lang = "sized"]
pub trait Sized: MetaSized {}
#[lang = "copy"]
pub trait Copy {}
#[lang = "freeze"]
pub trait Freeze {}
#[lang = "const_param_ty"]
pub trait ConstParamTy {}

impl Copy for u64 {}
impl<T: ?Sized> Copy for *mut T {}

pub enum AtomicOrdering {
    // These values must match the compiler's `AtomicOrdering` defined in
    // `rustc_middle/src/ty/consts/int.rs`!
    Relaxed = 0,
    Release = 1,
    Acquire = 2,
    AcqRel = 3,
    SeqCst = 4,
}
impl ConstParamTy for AtomicOrdering {}

#[rustc_intrinsic]
pub unsafe fn atomic_xadd<T: Copy, U: Copy, const ORD: AtomicOrdering>(dst: *mut T, src: U) -> T;

#[inline(never)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dep_fetch_add(p: *mut u64, v: u64) -> u64 {
    atomic_xadd::<_, _, { AtomicOrdering::SeqCst }>(p, v)
}
