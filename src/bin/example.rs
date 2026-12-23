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

struct World2<'t> {
    prev: Option<&'t World2<'t>>,
    name: String,
    world: &'t World<'t>,
}

impl<'t> Drop for World2<'t> {
    fn drop(&mut self) {
        eprintln!(
            "World2 {} dropped, with world {} and prev {:?}",
            self.name,
            self.world.0.0,
            self.prev.map(|s| &s.name)
        )
    }
}

struct MultiDropper<'b> {
    hi: Dropper<'b, Hi>,
    world: ManuallyDrop<Dropper<'b, World<'static>>>,
    world2: ManuallyDrop<Dropper<'b, World2<'static>>>,
}

impl<'b> MultiDropper<'b> {
    fn new_in(bump: &'b Bump<'b>) -> Self {
        let hi = Dropper::new_in(&bump);
        let world = ManuallyDrop::new(Dropper::new_in(&bump));
        let world2 = ManuallyDrop::new(Dropper::new_in(&bump));
        Self { hi, world, world2 }
    }

    fn alloc_hi(&self, val: Hi) -> &mut Hi {
        self.hi.alloc(val)
    }

    fn alloc_world<'s>(&'s self, val: World<'s>) -> &'s mut World<'s> {
        let val_static = unsafe { transmute::<World<'s>, World<'static>>(val) };
        let r = self.world.alloc(val_static);
        unsafe { transmute::<&mut World<'static>, &mut World<'s>>(r) }
    }

    fn alloc_world2<'s>(&'s self, val: World2<'s>) -> &'s mut World2<'s> {
        let val_static = unsafe { transmute::<World2<'s>, World2<'static>>(val) };
        let r = self.world2.alloc(val_static);
        unsafe { transmute::<&mut World2<'static>, &mut World2<'s>>(r) }
    }
}

impl<'t> Drop for MultiDropper<'t> {
    fn drop(&mut self) {
        let world2 = unsafe { ManuallyDrop::take(&mut self.world2) };
        drop(world2);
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
        let w = dropper.alloc_world(World(r2));
        let w2_0 = dropper.alloc_world2(World2 {
            prev: None,
            name: "first".into(),
            world: w,
        });
        let _w2_1 = dropper.alloc_world2(World2 {
            prev: None,
            name: "second".into(),
            world: w,
        });
        let _w2_2 = dropper.alloc_world2(World2 {
            prev: Some(w2_0),
            name: "third".into(),
            world: w,
        });
        // Ah, now UB here
        _w2_1.prev = Some(_w2_2);
    }

    bump.reset();
}
