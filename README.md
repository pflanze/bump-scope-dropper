# Drop implementations for types stored in bump-scope

The `bump-scope` crate, while ensuring that nothing leaks accidentally
via its `NoDrop` trait, does not call `Drop` on objects stored in a
region. It would also not be safe to just have it do it, since objects
can have interdependencies and the region would not know about those.

This offers a separate `Dropper` proxy for each type to be stored, and
does the `Drop` calls when it is dropped itself.

