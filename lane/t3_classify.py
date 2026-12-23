#!/usr/bin/env python3
"""Classify one remote claim attempt. Used by t3_remote.sh; runnable by hand on any log+receipt.

    t3_classify.py [--rc N] <verdict_log> [<receipt_json>]

Two fleet rules decide the shape of this file.

ORDERING (sweep, 23:0xZ): the answer is read FIRST. The banner
"user_work_scope: observed-bound arm did not admit (chain-unbounded)" prints on ORDINARY attempts -- srv4 printed
it and then ran the job and answered -- so it, or its absence, never decides anything. A classifier that tests the
banner or a missing line before consulting verdict rows / result.answer files a leg with a real answer as blocked.

REMOTE CAP (21:4xZ, replacing the 4200 s one-attempt rule): the client waits for a seat by design (up to 7200 s
plus a pre-seat allowance), so the outer timeout is a safety stop only. Re-sending is allowed ONLY when the receipt
proves nothing ran. This tool prints the verdict AND the re-send decision:

    CLASSIFICATION=ANSWERED | ANSWERED-WORK-FAILED | ANSWERED-FROM-STDOUT | UNKNOWN | NOTHING_SENT
    RESEND=allowed-first-extra | allowed-no-cost | forbidden
"""
import json
import os
import re
import sys

BANNER = "user_work_scope: observed-bound arm did not admit (chain-unbounded)"
SERVE_READY = ("exit 6", "ServeReady")
LAST_LINE_WAIT = "waiting for a local client slot"
NOT_SENT_WINDOWS = ("not-sent-within-caller-bound", "walk-stopped-within-caller-bound")
STOP_WINDOWS = ("spent", "refused")
CAPACITY_WORDS = ("capacity-full", "capacity full", "host full", "no seat")
VERDICT_ROW = re.compile(
    r"(?im)^\s*(test result:|verdict|PASS\b|FAIL\b|passed;|failed;|"
    r"declared [a-z_ ]*verdict|requests?:|request list|witness .* (passed|failed))"
)


def dig(obj, *keys):
    for k in keys:
        if isinstance(obj, dict) and k in obj:
            obj = obj[k]
        else:
            return None
    return obj


def flatten(obj):
    """Every string reachable in the receipt, for keyword inspection without printing values blindly."""
    out = []
    if isinstance(obj, str):
        out.append(obj)
    elif isinstance(obj, dict):
        for k, v in obj.items():
            out.append(str(k))
            out.extend(flatten(v))
    elif isinstance(obj, list):
        for v in obj:
            out.extend(flatten(v))
    return out


def read_receipt(path):
    if not path or not os.path.exists(path):
        return None, None, "no receipt at %r" % path
    try:
        data = json.load(open(path))
    except Exception as exc:
        return None, None, "receipt is not JSON: %s" % exc
    answer = dig(data, "result", "answer")
    if answer is None:
        answer = dig(data, "answer")
    if answer is None:
        answer = dig(data, "result", "text")
    if isinstance(answer, (dict, list)):
        answer = json.dumps(answer)
    meta = {
        "outcome": dig(data, "outcome") or dig(data, "state") or dig(data, "status"),
        "source_ref": dig(data, "source_ref") or dig(data, "result", "source_ref"),
        "snapshot": dig(data, "snapshot") or dig(data, "result", "snapshot") or dig(data, "tree"),
        "strings": flatten(data),
    }
    return answer, meta, None


def main(argv):
    rc = None
    args = list(argv)
    if args and args[0] == "--rc":
        rc = int(args[1])
        args = args[2:]
    if not args:
        print(__doc__)
        return 2
    log_path = args[0]
    receipt_path = args[1] if len(args) > 1 else ""

    log_text = ""
    if log_path and os.path.exists(log_path):
        log_text = open(log_path, errors="replace").read()
    last_line = log_text.rstrip().split("\n")[-1].strip() if log_text.strip() else ""

    answer, meta, receipt_error = read_receipt(receipt_path)

    # The banner is reported and then ignored for every decision.
    print("banner seen in log: %s   (ignored for classification -- it prints on ordinary attempts)"
          % (BANNER in log_text))
    print("ServeReady/exit-6 seen in log: %s   (ignored for classification)"
          % any(t in log_text for t in SERVE_READY))
    print("log last line: %r" % last_line[:90])
    print("client rc=%s" % rc)
    if receipt_error:
        print("receipt: %s" % receipt_error)
    if meta:
        print("receipt outcome=%r source_ref=%r snapshot=%r"
              % (meta["outcome"], meta["source_ref"], meta["snapshot"]))

    # 1. an answer is a verdict, decided before anything else.
    if answer and answer.strip():
        kind = "ANSWERED"
        if "work-failed" in answer:
            kind = "ANSWERED-WORK-FAILED (a host RAN this job; the reason is in the answer, not a transport failure)"
        print("CLASSIFICATION=%s" % kind)
        print("RESEND=forbidden (a verdict exists)")
        print("--- answer follows (first 4000 chars) ---")
        print(answer[:4000])
        return 0

    # 2. no answer: maybe the verdict came on stdout.
    if log_text.strip() and VERDICT_ROW.search(log_text):
        print("CLASSIFICATION=ANSWERED-FROM-STDOUT (no receipt answer, but the log carries verdict rows)")
        print("RESEND=forbidden (a verdict exists)")
        print("--- log follows (first 4000 chars) ---")
        print(log_text[:4000])
        return 0

    strings = meta["strings"] if meta else []
    joined = " ".join(strings).lower()
    windows = [w for w in NOT_SENT_WINDOWS if w in joined]
    stop = [w for w in STOP_WINDOWS if ("window \"%s\"" % w in joined or 'window "%s"' % w in joined
                                        or re.search(r"\b%s\b" % re.escape(w), joined))]
    capacity = any(c in joined for c in CAPACITY_WORDS)
    unobserved = bool(meta) and str(meta.get("outcome") or "").upper() == "UNOBSERVED"

    # 3. nothing answered. Was anything even sent?
    if last_line == LAST_LINE_WAIT:
        print("CLASSIFICATION=NOTHING_SENT (the client was cut while waiting for a LOCAL slot: nothing was sent)")
        print("RESEND=allowed-no-cost (does not use up the one further run)")
        return 1

    if not meta:
        print("CLASSIFICATION=UNKNOWN (no receipt at all). STOP: no re-send. Send the log and the receipt path to "
              "keen-otter-775.")
        print("RESEND=forbidden")
        return 1

    if unobserved and (windows or capacity):
        print("CLASSIFICATION=UNKNOWN (outcome UNOBSERVED; windows=%s, capacity-full answers=%s) -- the receipt "
              "proves nothing ran" % (windows or "none", capacity))
        print("RESEND=allowed-first-extra (ONE further run at most; send the first receipt to keen-otter-775 "
              "verbatim, argv redacted, BEFORE starting it)")
        return 1

    if stop or str(meta.get("outcome") or "").upper() == "UNKNOWN":
        print("CLASSIFICATION=UNKNOWN (outcome UNKNOWN or a window says spent/refused: %s). STOP: no re-send. "
              "Send the log and the receipt to keen-otter-775." % (stop or meta.get("outcome")))
        print("RESEND=forbidden")
        return 1

    print("CLASSIFICATION=UNKNOWN (no answer, no verdict rows, receipt does not prove nothing ran). STOP: no "
          "re-send. Send the log and the receipt to keen-otter-775.")
    print("RESEND=forbidden")
    if log_text.strip():
        print("--- log follows (first 2000 chars) ---")
        print(log_text[:2000])
    return 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
