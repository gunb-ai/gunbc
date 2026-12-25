# #18251 side-chat repair — one-page design (entry identity, not paths)

Rule: the undo acts on an entry only if its identity still is the carried one.
Identity = `stat -c "%d:%i %F" -- <path>` output read WITHOUT following links (coreutils
stat defaults to lstat; `-L` appears nowhere in these commands), parsed as
`device_inode: std.types.NonEmptyStr` (validated dev:inode shape) + `kind` (the `%F` text),
with `regular ⇔ kind ∈ {"regular file", "regular empty file"}`.

## The two functions (one read, one comparison, used at every site)

- `dashboard_target_entry_identity(instance, path) -> DashboardEntryIdentityAdmission`
  `= EntryIdentity { device_inode: NonEmptyStr, kind: NonEmptyStr, regular: Bool }`
  `| EntryIdentityUnreadable { detail: String }` — a failed stat, or stdout outside the
  dev:inode shape, is Unreadable; never guessed.
- `dashboard_identity_is_carried(carried: DashboardEntryIdentity, now: DashboardEntryIdentity) -> Bool`
  — the only comparison: device_inode equal AND kind equal.

From `deployment_execution_lease.dag`: the command SHAPE is reused (argv stat via
`uncataloged_program("stat")`, `["-c", "<fmt>", path]`), not the function: it returns
identity only and belongs to the lease's lockfile vocabulary; these sites also need the kind,
so the apply module defines its sibling command with `"%d:%i %F"`.

## Type fields (all in roadmap_dashboard_instance_apply.dag)

- `WroteReceiptAtLocus { body, written: DashboardEntryIdentity }` — identity read right after the exclusive create-new.
- `ReceiptMovedAside { slot, displaced_slot_entry, held: DashboardHeldEntry }` with
  `DashboardHeldEntry { identity: DashboardEntryIdentity, declared_revision: String, artifact_digest: String }` —
  all three read together BEFORE the hold move.
- `BinaryBackupMade / BinaryMovedAside { previous, backup: DashboardEntryIdentity, installed: std.optional.Optional<DashboardEntryIdentity> }` —
  `backup` read at the previous path right after the backup is made; `installed` is the staged
  file's identity read at the digest check (Present exactly in the rename arm; rename keeps identity).

## Site table: site → identity captured → identity compared

| # | site | capture | compare before acting |
|---|------|---------|----------------------|
| 1 | prepare: digest check on staged | staged identity | feeds row 3's `installed` |
| 2 | keep_previous: backup `ln` | backup identity after creation | row 4 source |
| 3 | install rename staged→install | (from 1) carried as `installed` | row 4 target |
| 4 | undo: `mv -T backup install` | — | source: backup path identity == carried backup; target: install path ABSENT or identity == carried installed; else LEAVE it, say so, restore NO receipt |
| 5 | hold: `mv destination slot` | destination identity + revision + digest before the move; slot identity carried | rows 7, 8 |
| 6 | undo: `rm destination` | — | destination identity == carried published identity AND bytes (cmp) — both |
| 7 | undo: `ln slot destination` | — | slot identity == carried slot identity AND entry names the same revision+digest as carried |
| 8 | undo: `rm slot` | — | same identity and bytes as 7 |
| 9 | publish: create-new at locus | identity right after the create | row 6 |
| 10 | `staging_residue_listing` | — | failed listing ≠ empty listing (own report arms) |

Digest fault after the rename: the identity decides — ours: undo as today; not ours: leave it.

## Reports, three-valued

Slot/locus reads report: "read and names X" / "read, is not a valid receipt" / "could not be
read". "the refused binary is live" only if its digest was read. The combined case (link ok,
slot removal failed) gets its own sentence: the link stands and the slot entry was NOT removed.

## New rows (8), each with one exact-revert red; existing rows stay

1. foreign binary at the install path → not restored over; stated; no receipt restore.
2. foreign backup at the previous path → the backup is not moved over the install path.
3. link to equal bytes at the locus → not credited, not removed (lstat shows kind "symbolic link").
4. equal-content foreign regular file at the locus → not removed (identity differs).
5. swapped slot entry (other revision, same digest) → never restored as "the pair".
6. link in the slot → not admitted as ours.
7. malformed foreign receipt at the locus → report says "read, is not a valid receipt".
8. link ok, slot removal failed → its own sentence; slot entry reported kept.

Route count does not grow: same apply route, same undo; the identity gates replace the ad-hoc
`-f` observes plus string comparisons with the one function pair, so the undo shortens.
No lock: between the identity check and the command that follows, another installer running at
the same moment can still swap an entry; only a lock around the whole apply closes that, and
this route has none (goes under Limits, verbatim, no follow-up promise).

Estimate: 3 days (types + two functions + sites: 1 d; 8 rows + 8 reds + vectors: 1 d;
re-cut/red runs/remote evidence/handback: 1 d).
