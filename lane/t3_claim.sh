#!/usr/bin/env bash
# SUPERSEDED: a remote claim client must NOT run inside a heavy-fifo turn (fleet rule 21:4xZ): the 88-minute wall
# kills the client mid-wait and leaves an UNKNOWN that cannot be re-sent, and it holds a heavy slot while the client is
# only queueing. Use t3_remote.sh, which runs OUTSIDE the turn under its own 14400 s timeout and classifies with
# t3_classify.py. This file is kept only as history; running it is a rule violation.
echo "t3_claim.sh is superseded -- run t3_remote.sh instead" >&2
exit 64
