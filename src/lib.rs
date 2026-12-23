/// Store objects with Drop implementations in a `bump_scope::Bump`
///
/// A `Dropper` maintains a vector of references to stored instances
/// and calls `Drop` on them when the `Dropper` is dropped.
///
/// ```
/// use bump_scope::Bump;
/// use bump_scope_dropper::Dropper;
///
/// struct Hi(String);
///
/// impl Hi {
///     fn say(&self) {
///         eprintln!("Hi {}!", self.0)
///     }
/// }
///
/// impl Drop for Hi {
///     fn drop(&mut self) {
///         eprintln!("Hi {} dropped", self.0)
///     }
/// }
///
/// struct World<'t>(&'t Hi);
///
/// impl<'t> Drop for World<'t> {
///     fn drop(&mut self) {
///         eprintln!("World {} dropped", self.0.0)
///     }
/// }
///
/// fn main() {
///     let mut bump = Bump::new();
///
///     for _ in 0..2 {
///         let bump = bump.begin_scope();
///         // Can't change the order of these, or the program will not compile:
///         let hi_dropper = Dropper::new_in(&bump);
///         let world_dropper = Dropper::new_in(&bump);
///
///         let r = hi_dropper.alloc(Hi("1".into()));
///         world_dropper.alloc(World(r));
///         r.say();
///         let r2 = hi_dropper.alloc(Hi("2".into()));
///         world_dropper.alloc(World(r2));
///     }
///
///     bump.reset();
/// }
/// ```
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
