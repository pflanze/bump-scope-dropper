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

struct World<'t> {
    prev: Option<&'t World<'t>>,
    hi: &'t Hi,
}

impl<'t> ProxyDrop for World<'t> {}

impl<'t> Drop for World<'t> {
    fn drop(&mut self) {
        eprintln!(
            "World {} dropped, with prev {:?}",
            self.hi.0,
            self.prev.map(|s| &s.hi.0)
        )
    }
}

fn main() {
    let mut bump = Bump::new();

    for _ in 0..2 {
        let bump = bump.begin_scope();
        let dropper = DynDropper::new_in(&bump);

        let hi = dropper.alloc_drop(Hi("1".into()));
        let w1 = dropper.alloc_drop(World { prev: None, hi });
        hi.say();
        let hi = dropper.alloc_drop(Hi("2".into()));
        let w2 = dropper.alloc_drop(World { prev: None, hi });
        // Causes UB again
        // w1.prev = Some(w2);
    }

    bump.reset();
}
