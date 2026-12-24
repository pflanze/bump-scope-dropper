test: miri-run release-run

release-run:
	cargo run --release

miri-test:
	MIRIFLAGS='-Zmiri-ignore-leaks -Zmiri-tree-borrows -Zmiri-disable-isolation' \
		cargo +nightly miri test --target powerpc-unknown-linux-gnu

miri-run:
	MIRIFLAGS='-Zmiri-ignore-leaks -Zmiri-tree-borrows -Zmiri-disable-isolation' \
		cargo +nightly miri run --target powerpc-unknown-linux-gnu
