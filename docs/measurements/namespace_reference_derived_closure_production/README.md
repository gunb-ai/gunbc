Binary 1cce77b5b2c4f4597ae4a77924684b7f8d4d55c128df41f82b8263d55aa6e8a3 (own build of 62e4cfb34c2 + 88bf8ffb197 tree).
Claim route: gunbc test //test/claim/namespace_reference_derived_closure_acceptance:<fn> --source-root dag --source-root src/v2.
BEFORE rows (main 62e4cfb34c2, same binary): closing DID-NOT-HOLD rc=1 eval_steps=38926933 wall=205s; refuses_on_a_d HELD 38927095; discriminator HELD 82825830 wall=318s; e HELD 21183520; f HELD 21221968.
AFTER rows: all HELD rc=0; closing HELD eval_steps=38934680 wall=205s; inhabitance HELD 268059 wall=120s; RED control: inhabitance DID-NOT-HOLD with producer call removed (wit2_inhabit_RED row).
