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

fn main() {
    let mut bump = Bump::new();

    for _ in 0..2 {
        let bump = bump.begin_scope();
        // Can't change the order of these, or the program will not compile:
        let hi_dropper = Dropper::new_in(&bump);
        let world_dropper = Dropper::new_in(&bump);

        let r = hi_dropper.alloc(Hi("1".into()));
        world_dropper.alloc(World(r));
        r.say();
        let r2 = hi_dropper.alloc(Hi("2".into()));
        world_dropper.alloc(World(r2));
    }

    bump.reset();
}
