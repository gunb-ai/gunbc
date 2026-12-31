Piece: one-bringup-run-serves-disk-and-image

## What was wrong

`gunbc.fleet.site_pxe_edge_live_staging` put a built live image onto the serving edge, but it did it where the servers could already see it: the copy landed in the content directory under a name every run reused, the size and digest were read from that public file, and the record and receipt were written next to it. A second run of the same image could replace the bytes between one run's measurement and its link, half an image could be published, and a reply lost in the middle was reported as a refusal, which is a claim about the edge that the run is not entitled to make. The receipt standing at the path was accepted after two of its lines matched, so a receipt from another build, or one with a line changed, read as ours. The byte count was asked with a format string the fleet transport refuses, so the size was never actually measured.

## What it does now, in order

The directory chain is checked, then the live directory, then the content directory — each must be a real root-owned directory closed to group and other writes, and nothing is written before that. A run lists what is in the content directory before it writes anything, so a refusal names what an earlier run left behind. The source is asked about on the edge; a "no" answers only what was asked. The run then asks the edge for one private directory of its own, copies the image into it, measures it there, writes the record and the receipt into the same directory, reads all three back and compares them whole against what this run meant to write, and only then opens the three files to the servers. The files are flushed, the record is linked, the receipt is linked, the content directory is flushed, and the image is linked last: a name that stands therefore always names bytes this run measured and read back. A hard link is never forced: if a name already stands, it is read whole and equal means the work is done, different means nothing is overwritten. The private directory is removed by exactly its own path; if that fails the image is placed and the leftover is named in the same breath.

A stopped run leaves a private directory that the next run names but never reuses or removes, and never a half-published image. Refusals are refusals only when the edge answered; a lost reply is reported as unobservable, and for the image link it says the image may be published.

## Serving side

The three files stay `0600` inside the `0700` private directory until size, digest and both read-backs agree, then they get `0644` before the first link. dnsmasq is normally started as root but drops privileges after startup, and its manual says "Normally this user is `nobody`"; our unit gives neither `--user` nor a `user=` line, so that documented default applies, and the same manual (`--tftp-secure`) says that when it does run as root it serves only files with the world-readable bit. HTTP: `nobody`, from its unit row. So the files are unreachable by the servers until the run has finished checking them, and reachable afterwards.

The flush uses `sync` with file operands. GNU coreutils documents that with file operands `sync` flushes the data and the super-blocks of the named files; a directory operand flushes that directory's own data and its super-block. That is the whole claim: the three files, then — after the two sidecar links and before the image link — the content directory, so a link that reaches the disk is a link whose target is there. Nothing is claimed about journalling beyond that.

## Why other files changed

- `extdeps/tools/gnu_coreutils`, `extdeps/exec/command`, `extdeps/exec/program`: `sync` with file operands, the link, mode and byte-count commands the run needs, on the same command roster the rest of the fleet uses.
- `gunbc/provisioning/seeded_install_media_publish`: the byte count asks `wc --bytes` and parses `N PATH`; anything else is an unreadable size, and a publication whose bytes were never measured does not hold, so a publish cannot switch its link and report success.
- `gunbc/machine_intake/boot_image_fetch`: the measured-digest helper names its admitted caller, the way its sibling does; the probe claim is in the claim tree.
- `gunbc/host/host_image_manifest`, `gunbc/host/host_effect_realize`, `gunbc/runner/runner_host_medium_publish`: the receipt the staging program consumes, and the consumers reached from the same command.

## Not proven here

The arms that handle a lost reply to this program's own steps are covered by a pure classification claim; no production caller runs them yet. The piece that gives this program its caller owes those as executed claims. The record this program writes has another place and format than the one `site_pxe_edge_live_build_relation` reads, so an edge holding only these files reads `BuildRelationUnread`; the piece that introduces that caller owns the reconciliation.
