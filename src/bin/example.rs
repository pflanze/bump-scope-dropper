use bump_scope::Bump;
use bump_scope_dropper::{DynDropper, ProxyDrop};

struct Hi(String);

impl ProxyDrop for Hi {}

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

impl<'t> ProxyDrop for World<'t> {}

impl<'t> Drop for World<'t> {
    fn drop(&mut self) {
        eprintln!("World {} dropped", self.0.0)
    }
}

fn main() {
    let mut bump = Bump::new();

    for _ in 0..2 {
        let bump = bump.begin_scope();
        let dropper = DynDropper::new_in(&bump);

        let r = dropper.alloc_drop(Hi("1".into()));
        dropper.alloc_drop(World(r));
        r.say();
        let r2 = dropper.alloc_drop(Hi("2".into()));
        dropper.alloc_drop(World(r2));
    }

    bump.reset();
}
