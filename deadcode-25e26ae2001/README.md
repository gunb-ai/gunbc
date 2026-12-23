Use prod.json.gz and libtest.json.gz only.

all.json.gz overstates the binaries: --all-targets also builds each binary as a test, where main is unused, so everything it calls is reported dead. Its exit code is 101 because src/v1/stage0/tests/materialization_shadow.rs does not compile at this commit (fixed by #18614).

The production build does not see #[cfg(test)] items or pub items that lib.rs exposes. Read those by hand.
