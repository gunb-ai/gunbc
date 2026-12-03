# Receiver transport rollout preview

**The proposed canary is srv4.** It already serves v2 requests and advertises no raw capability. The release candidate backports receiver-side raw transport and staging recovery onto its installed checkout. The canary keeps the existing unprefixed v2 protocol for held sources and base64 delivery. Fleet activation requires approval of the candidate, write set and drain described here. [Session pin](https://github.com/gunb-ai/ctrl/blob/a87230b4644b4059928c7358f866b4f353a8955f/scripts/session-dashboard/container/remote-build-gunbc.ref)

## Host manifest

The recorded old identities are comparison values. Capture the actual bytes and file metadata again before any change. A discrepancy invalidates that host's preview.

| Host | Observed old checkout and installed binary SHA-256 | Response to v2 probe | Disposition |
|---|---|---|---|
| srv4 | aarch64, checkout `a8c9ae79d62a71b363a7215404472e333ff96454`, binary `9cb2829c1970a63a994255825e75e02ec78d4d0c4216e2bdf2190c229089bc30`. Installed sidecar matches both. | v2 ready, exit 6, no raw capability | First candidate. An upgrade here preserves the existing v1 endpoints. [Inventory](https://github.com/gunb-ai/gunbc/actions/runs/47038576250) |
| srv3 | aarch64, checkout `a8034c12663d1975a7412a942a7e26ba2530ce7d`, binary `160f8a56a4fd16e2e2dc1224e9651035af4f470953483ec9d7853a01931d0e03`. Recorded sidecar matches both. | v1 request-refused, exit 2, no raw capability | Preserve this receiver. The actual pinned session received v1 ready here, and it has no other ready receiver. Inventory also reports divergent forced-command content. Verify every admitted key's actual restricted command, including binary, checkout, source roots, principal and host. A change to access policy requires a separate decision. [Inventory](https://github.com/gunb-ai/gunbc/actions/runs/47033967128) |
| butch (srv14) | aarch64, checkout `b5c1a735c2a51a7b850908f633e7e6858931f66e`, binary `0930b1812573b0472b1dc5cda45943f6741db499c089aca975fc5478f1ec7c68`. Recorded sidecar matches both. | v1 host-cannot-serve, exit 5, no raw capability | Hold. The recorded forced-command content matches the model. Its v2 probe supplies no evidence that a v1 session currently has a usable route. [Inventory](https://github.com/gunb-ai/gunbc/actions/runs/47033198935) |
| ken (host-e2d4b7) | Await reachable inventory and independent identities. | No verified capability | Exclude until its own manifest is complete. |

At 05:19 UTC the running session used its provisioned key, pinned interpreter and v1 response parser to probe its own roster without requesting work. Srv3 returned v1 ready (exit 6). Srv4 refused the v1 probe (exit 2). Srv3 is the pinned session's sole observed usable receiver. Butch and ken are outside that client’s two-host roster. This preview proposes zero changes to srv3, butch, ken and ctrl.

## Exact release and write set

The receiver changes come from mainline PRs [#17349](https://github.com/gunb-ai/gunbc/pull/17349), [#17350](https://github.com/gunb-ai/gunbc/pull/17350) and [#17367](https://github.com/gunb-ai/gunbc/pull/17367). The candidate uses the existing srv4 baseline. The candidate confines file staging, the transfer deadline and abandoned-file recovery to explicitly negotiated raw requests. Held requests and base64 deliveries continue through the baseline receiver. Its checkout keeps the host’s existing compute selection, user isolation and access policy.

| srv4 candidate | Value |
|---|---|
| Installed base | `a8c9ae79d62a71b363a7215404472e333ff96454` |
| Proposed checkout and executable’s embedded revision | `5950d42033bc633396bf4de1d90dd5062e17b7ec` |
| Proposed Git tree | `059feded4f7474bae8308e1bd423ae73d2934d40` |
| Proposed AArch64 executable | 41,744,408 bytes, SHA-256 `b72f368b01e5c6511e82116bbb0aabfbd4c6bf0c5a8d08023f93756c09b51840` |
| Review | [Complete receiver backport against the installed revision](https://github.com/gunb-ai/gunbc/compare/a8c9ae79d62a71b363a7215404472e333ff96454...5950d42033bc633396bf4de1d90dd5062e17b7ec) |

The candidate binary was built on AArch64 with glibc 2.39. Check the target loader and required symbol versions before activation and verify the SHA-256 again after copying. An independent rebuild with different bytes requires a new digest and review. The proposed `gunbc.identity` contents are this JSON object followed by a newline.

```json
{"revision":"5950d42033bc633396bf4de1d90dd5062e17b7ec","sha256":"b72f368b01e5c6511e82116bbb0aabfbd4c6bf0c5a8d08023f93756c09b51840"}
```

The read-only memory observation reported 498,552,942,592 bytes available on srv4 at 05:09:44 UTC. The top-level user-work slice reported an unlimited memory maximum. Its current usage and event counters were unreadable. The receipt provides host context. The deployed receiving process’s effective ancestor cgroup limits, staging mount and free bytes must be read before a cold payload canary. [Host memory observation](https://github.com/gunb-ai/gunbc/actions/runs/47039359078) · [Local cold-bundle measurements](RESULTS.md)

Only these active paths are proposed for a host:

| Active path | Change | Rollback readback |
|---|---|---|
| `/home/gunbc-build/gunbc` | Move the clean serving checkout to the exact target commit, detached. Both door and child read `dag` and `src/v2` here. | Restore original checkout HEAD, original attached/detached state, and clean tree. |
| `/home/gunbc-build/.local/share/gunbc-remote-build/bin/gunbc` | Replace with the verified architecture-matched candidate using a same-filesystem atomic rename. | Restore and hash the captured old executable bytes and compare original ownership, mode and relevant extended attributes. |
| `/home/gunbc-build/.local/share/gunbc-remote-build/bin/gunbc.identity` | Publish the target `revision` and `sha256` using the same identity format as serving convergence. | Restore the exact captured sidecar bytes and metadata; parse both fields and compare to the restored checkout and measured binary. |

Stage the candidate and rollback bytes in `/var/tmp/gunbc-transport-srv4-5950d42033bc633396bf4de1d90dd5062e17b7ec` (new, root-owned, mode 0700). Use a same-filesystem temporary for each final rename. Include fetched Git objects and refs in the checkout changes. Capture old checkout state, executable, identity file, modes, ownership and extended attributes. Verify a restore in a disposable location before touching the live files. Check free space and reject unexpected mounts, symlinks, submodules or dirty, ignored or untracked checkout files. The standard full-fleet converge also repairs host policy and VM assets, which have their own operational impact. [Serving convergence](https://github.com/gunb-ai/gunbc/blob/51092fb7374a99f38b1442184fbdb6d8ed06f1b8/dag/gunbc/compute/remote_build_serving_converge.dag#L1660)

## Temporary interruption on srv4

The door and its child each start the interpreter against the active checkout. A connection can be between those starts before it holds a seat. The existing 600-second admission hold also allows probes to enter the old interpreter. The proposed interruption therefore blocks new SSH logins for `gunbc-build` and lets every existing connection finish. [Admission hold](https://github.com/gunb-ai/gunbc/blob/51092fb7374a99f38b1442184fbdb6d8ed06f1b8/dag/gunbc/compute/remote_build_admission_hold.dag)

1. **Preflight.** Re-read the identities in the table and the effective restricted command. Identify all SSH listeners and every local way to launch the serving account. Keep an independent management connection open. Validate that each listener includes the proposed drop-in in global scope. An unverified entry point or a conflicting maintenance transaction blocks cutover.
2. **Close new serving admissions.** The proposed temporary change creates `/etc/ssh/sshd_config.d/00-gunbc-transport-maintenance.conf` (previously absent, root:root, 0644). Its entire content is `DenyUsers gunbc-build` followed by a newline. Validate the effective config with `sshd -t` and `sshd -T -C` for serving and management principals at their client addresses. Reload the verified listener. Confirm a fresh serving SSH connection refuses before the interpreter starts and a fresh independent management connection succeeds. This admission change is part of the requested approval. A local OpenSSH 9.6 config test verified the added directive and byte-identical effective configuration after its removal. Target validation remains a preflight requirement.
3. **Drain.** Under continuous admission closure, wait for existing connections and multiplex masters, door and pre-seat processes, serving children, live work units, and active ledger admissions to reach zero. Recheck immediately before installation. On active or unreadable state, keep the installed release intact. A named operator must be able to restore service after loss of the applying process or a reboot.
4. **Install and verify.** Activate the three paths in the table. Re-read the detached commit and tree, executable digest and embedded version, file metadata, identity fields and effective forced-command paths. From inside the maintenance boundary, invoke only the no-work probe. Require `remote-build-v2 ending=ready`, exit 6 and exactly one `capability remote-build-bytes-v1` line.
5. **Reopen.** Remove only this transaction’s matching drop-in, validate the restored SSH config, and reload the listener. This admits all eligible senders to srv4. Repeat the no-work probe over pinned SSH and retain the before/after receipts. A payload-bearing build requires its own approved canary.

## Rollback

A failed write or readback keeps the temporary admission closure in place. Restore the captured checkout, executable and sidecar. Verify their original identities, bytes and metadata, and confirm the old door returns v2 ready without the raw capability. Reopen only when all three paths agree. A failure discovered after reopening requires a fresh closure and drain before restoration. Keep the rollback bytes and receipts through the operator’s rollback window. Fleet activation and subsequent host changes each require separate approval.
