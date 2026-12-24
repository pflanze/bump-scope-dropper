//! Store objects with Drop implementations in a `bump_scope::Bump`
//!
//! A `Dropper` maintains a vector of references to stored instances
//! and calls `Drop` on them when the `Dropper` is dropped.
//!
//! XXX re-add copy of [example](bin/example.rs)
use std::{cell::UnsafeCell, mem::ManuallyDrop};

use bump_scope::Bump;

pub struct Dropper<'b, T> {
    bump: &'b Bump<'b>,
    to_drop: UnsafeCell<Vec<&'b UnsafeCell<ManuallyDrop<T>>, &'b Bump<'b>>>,
}

impl<'b, T> Dropper<'b, T> {
    pub fn new_in(bump: &'b Bump<'b>) -> Self {
        let to_drop = UnsafeCell::new(Vec::new_in(bump));
        Self { bump, to_drop }
    }

    // Note: *not* &'b T, since T is gonna be dropped when self drops,
    // not Bump
    pub fn alloc<'s>(&'s self, val: T) -> &'s mut T {
        let Self { bump, to_drop } = self;
        let val_cell = UnsafeCell::new(ManuallyDrop::new(val));
        let r: &UnsafeCell<_> = bump.alloc(val_cell).leak();
        let to_drop = unsafe {
            // Safe because Dropper is not sync and we let go on
            // return
            &mut *to_drop.get()
        };
        to_drop.push(r);
        unsafe {
            // Safe because to_drop and hence r survives for 's
            &mut *r.get()
        }
    }
}

impl<'b, T> Drop for Dropper<'b, T> {
    fn drop(&mut self) {
        let to_drop = self.to_drop.get_mut();
        for r in to_drop.iter().rev() {
            let r_mut: &mut ManuallyDrop<T> = unsafe {
                // Safe because we have exclusive access to r
                &mut *r.get()
            };
            let t = unsafe {
                // Safe because r will be gone with self after
                // returning
                ManuallyDrop::take(r_mut)
            };
            drop(t);
        }
    }
}
