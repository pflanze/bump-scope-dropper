use std::mem::{ManuallyDrop, transmute};

use bump_scope::Bump;
use bump_scope_dropper::Dropper;

struct Hi(String);

impl Hi {
    fn say(&self) {
        eprintln!("Hi {}!", self.0)
    }
}

impl Drop for Hi {
    fn drop(&mut self) {
        eprintln!("Hi {} dropped", self.0)
    }
}

struct World<'t>(&'t Hi);

impl<'t> Drop for World<'t> {
    fn drop(&mut self) {
        eprintln!("World {} dropped", self.0.0)
    }
}

struct MultiDropper<'b> {
    hi: Dropper<'b, Hi>,
    world: ManuallyDrop<Dropper<'b, World<'static>>>,
}

impl<'b> MultiDropper<'b> {
    fn new_in(bump: &'b Bump<'b>) -> Self {
        let hi = Dropper::new_in(&bump);
        let world = ManuallyDrop::new(Dropper::new_in(&bump));
        Self { hi, world }
    }

    fn alloc_hi(&self, val: Hi) -> &mut Hi {
        self.hi.alloc(val)
    }

    fn alloc_world<'s>(&'s self, val: World<'s>) -> &'s mut World<'s> {
        let val_static = unsafe { transmute::<World<'s>, World<'static>>(val) };
        let r = self.world.alloc(val_static);
        unsafe { transmute::<&mut World<'static>, &mut World<'s>>(r) }
    }
}

impl<'t> Drop for MultiDropper<'t> {
    fn drop(&mut self) {
        let world = unsafe { ManuallyDrop::take(&mut self.world) };
        drop(world);
    }
}

fn main() {
    let mut bump = Bump::new();

    for _ in 0..2 {
        let bump = bump.begin_scope();
        let dropper = MultiDropper::new_in(&bump);

        let r = dropper.alloc_hi(Hi("1".into()));
        dropper.alloc_world(World(r));
        r.say();
        let r2 = dropper.alloc_hi(Hi("2".into()));
        dropper.alloc_world(World(r2));
    }

    bump.reset();
}
