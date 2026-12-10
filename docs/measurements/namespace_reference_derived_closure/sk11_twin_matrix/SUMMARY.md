# sk11 twin matrix adjudication (PR #17701, sharp-koi-11, per msg_d58e99f4)

Host e4cade53fc21, ulimit -v 23068672, per-row binary sha256 + head + dirty + entry sha256 in rows.tsv.
BEFORE arm: own release build of origin/main 4961e282c93 + fixtures/sk11_regression checked out from
origin/session/sharp-koi-11-bare-import-identity (local commit; dirty 0 at leg time);
binary sha256 d5d90cf440324fc82695357a15fbada4858b12b63be84423c3c8753d39a4aeb8.
AFTER arm: own release build of origin/session/sharp-koi-11-bare-import-identity @ 8c161e4b215 (fixtures committed
in-tree); binary sha256 96dd739ae656a876f9a8d9e028ee567824b4bf39a2f5935b3e3ebd783630e3ab (sk11's own rows were at
c57b6cd4f74 / af66a3baf5c3; main merged in at 8c161e4b215, so this is sk11's requested drift watch).

43 fixtures x 2 arms (compile --source-root dag --source-root src/v2 --source-root fixtures/sk11_regression
--entry fixtures/sk11_regression/<fx>.dag --target rust).

FLIPS before->after: exactly 4, all refuse-on-main -> accept-on-branch, exactly the PR's own fix class:
fx_r1c_noimp, fx_r1c_noimp_late, fx_r1e_pipe_noimp, fx_redctl_rightkind. No verdict flips anywhere else -
no drift from the merged main.

BEFORE-shot adjudicated (sk11's assertion, now executed here): main-built REFUSES fx_r1c_noimp -
2 blocking: variant 'std.optional.Present' not found in type 'Optional' (fx_r1c_noimp.dag:12:5) and the Absent
twin at 13:5. On the AFTER binary both accept.

AFTER verdicts vs sk11's af66a3baf5c3 ledger: ALL named rows match.
accept: fx_r1c_noimp, fx_r1c_import, fx_arrow_result, fx_redctl_rightkind, fx_redctl_probe_caller,
fx_dotted_local, fx_dotted_local2 (all rc=0).
refuse (rc=1): fx_r1_probe_b, fx_gen_tv_use, fx_gen_hom_use, fx_gen_field_hom_use, fx_gen_fn_use
(10:5/11:5 'variant ...Rejected/Accepted not found in type fn'), fx_redctl_missing
(7:24 unresolved qualified reference 'std.nonexistent.list_head'), fx_redctl_wrongkind, fx_redctl_dup,
fx_redctl_invalidpos (7:14 value does not inhabit its declared type at the declared return: declared
'Primitive(Int)', produced 'Node(Optional<Primitive(Int)>)'), fx_caret_local.
