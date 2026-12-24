//! Store objects with Drop implementations in a `bump_scope::Bump`
//!
//! A `Dropper` maintains a vector of references to stored instances
//! and calls `Drop` on them when the `Dropper` is dropped.
//!
//! XXX re-add copy of [example](bin/example.rs)
use std::{
    cell::UnsafeCell,
    mem::{ManuallyDrop, transmute},
};

use bump_scope::{Bump, NoDrop};

pub trait ProxyDrop: Sized {
    unsafe fn proxy_drop(this: *mut Self) {
        let this: &mut Self = unsafe { &mut *this };
        let this: &mut ManuallyDrop<Self> = unsafe { transmute(this) };
        let _this = unsafe { ManuallyDrop::take(this) };
    }
}

struct DropperRef {
    // Hmm, will it be OK with unknown length (or, more to the point,
    // no bytes actually in the cell)? Miri is happy so far.
    addr: *const UnsafeCell<ManuallyDrop<()>>,
    proxy_drop: fn(*mut ManuallyDrop<()>),
}

pub struct DynDropper<'b> {
    bump: &'b Bump<'b>,
    to_drop: UnsafeCell<Vec<DropperRef, &'b Bump<'b>>>,
}

impl<'b> DynDropper<'b> {
    pub fn new_in(bump: &'b Bump<'b>) -> Self {
        let to_drop = UnsafeCell::new(Vec::new_in(bump));
        Self { bump, to_drop }
    }

    // Note: *not* &'b T, since T is dropped when self, not Bump,
    // drops
    pub fn alloc_drop<'s, T: ProxyDrop>(&'s self, val: T) -> &'s mut T {
        let Self { bump, to_drop } = self;
        let val_cell = UnsafeCell::new(ManuallyDrop::new(val));
        let r: &UnsafeCell<_> = bump.alloc(val_cell).leak();
        let to_drop = unsafe {
            // Safe because Dropper is not sync and we let go on
            // return
            &mut *to_drop.get()
        };

        let addr: *const UnsafeCell<ManuallyDrop<T>> = r;
        let addr = addr as *const UnsafeCell<ManuallyDrop<()>>;
        let proxy_drop: unsafe fn(*mut T) = T::proxy_drop as unsafe fn(_);
        let proxy_drop = unsafe { transmute(proxy_drop) };
        to_drop.push(DropperRef { proxy_drop, addr });
        unsafe {
            // Safe because to_drop and hence r survives for 's
            &mut *r.get()
        }
    }

    pub fn alloc_no_drop<'s, T: NoDrop>(&'s self, val: T) -> &'s mut T {
        self.bump.alloc(val).into_mut()
    }
}

impl<'b> Drop for DynDropper<'b> {
    fn drop(&mut self) {
        let to_drop = self.to_drop.get_mut();
        for DropperRef { proxy_drop, addr } in to_drop.iter().rev() {
            unsafe {
                let cell = &**addr;
                proxy_drop(cell.get());
            }
        }
    }
}
