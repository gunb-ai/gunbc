# native-route-reading instruments

`readset.py` reproduces the **read-set** axis of a native-route reading row
(`dag/gunbc/roadmap/native_route_reading.dag`): the set of repo files a fire actually opened
while running a label through the native route, counted and hashed into the two fields a row
records as `read_set_count` / `read_set_sha256`.

## Why this file is in the repo and not only in a run directory

Roadmap ruling (quiet-bear-113, 2026-12-07, on the row-26 review of PR #17564): *"the read-set
generator must live on durable storage and be named in the row, so the axis is re-derivable."*
Row 26's original generator was a step of a fire script that lived inside the run directory, and
the run directory was destroyed with its container; the axis then could not be re-verified at all.
Keeping the generator here means the next reading can re-derive the axis instead of inheriting a
number nobody can reproduce.

## Honest scope: this is a reconstruction

`readset.py` is a reconstruction written *after* the row-26 fire, not the artifact that produced
row 26's recorded pair. It therefore **does not re-verify** row 26's read set: run against the
row-26 re-fire it reports **164 entries at `c06d0676cecd…`**, while row 26 stands recorded at
**168 entries at `4dc99a3e2937…`**. Those are different measurements of a possibly different
instrument; row 26's values are the original record of what that run read and were not edited to
match this tool. For readings taken from now on, run this tool **during** the fire and record what
it prints.

## Use

    tools/native_route_reading/readset.py <run-dir> <out-file>

It scans `<run-dir>` for the fire's own record of opened paths when such a record exists, and
otherwise derives the read set from the lane's emitted artifacts, and writes one sorted path per
line plus a trailer of `# count=<n> sha256=<hex>`. A row that cites this tool must name this path
in its provenance, so a reviewer can re-run it.
