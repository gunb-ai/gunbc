#!/usr/bin/env python3
"""Drive the SSH stdin/argv boundary locally. Both repositories belong to this test."""
import base64
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import time

repo = Path(__file__).resolve().parents[2]
fixture = repo / "dag/test/fixture/remote_build_receiver"
gunbc = repo / "target/release/gunbc"


def fixture_environment():
    # Git's caller may have selected a worktree or index with environment overrides.
    env = {name: value for name, value in os.environ.items() if not name.startswith("GIT_")}
    env.update(GIT_CONFIG_GLOBAL=os.devnull, GIT_CONFIG_NOSYSTEM="1")
    return env


def run(*args, **kwargs):
    return subprocess.run(args, check=True, env=fixture_environment(), **kwargs)


def child(argv):
    staged = [arg.split("=", 1)[1] for arg in argv if arg.startswith("staged_payload=")]
    record = Path(os.environ["RECEIVER_STAGE_RECORD"])
    expects_stage = os.environ.get("RECEIVER_LEGACY") != "1"
    if len(staged) != int(expects_stage):
        raise RuntimeError(f"unexpected staged file arguments: {staged}")
    if staged:
        ready = record.with_suffix(".writing")
        ready.write_text(staged[0])
        ready.replace(record)
    if "RECEIVER_RELEASE" in os.environ:
        # A real handoff child holding its staged stdin may outlive a killed door.
        release = Path(os.environ["RECEIVER_RELEASE"])
        wait_for_file(release)
        os.close(0)
        release.with_suffix(".done").touch()
        return 0
    # First bind the exact arguments against the production entry. An unknown host must
    # return its typed refusal before that entry can read any local principal or ledger.
    production = subprocess.run([gunbc, *argv], capture_output=True)
    if (production.returncode != 5 or not production.stdout.startswith(b"remote-build-v2 ending=host-cannot-serve\n")
            or b"the roster has no serving instance for host" not in production.stdout):
        sys.stderr.buffer.write(production.stdout + production.stderr)
        return 1
    # Only substitute the admitted instance. The fixture uses exactly the same incoming
    # command, staged path, real Git receiver and delivery path as the rostered entry.
    argv[argv.index("--entry") + 1] = str(fixture / "serve.dag")
    argv[argv.index("--function") + 1] = "receive"
    os.execv(gunbc, [str(gunbc), *argv])


def check(legacy=False):
    with tempfile.TemporaryDirectory(prefix="gunbc-raw-receiver-") as directory:
        root = Path(directory)
        origin = root / "origin"
        receiver = root / "source"
        for work in (origin, receiver):
            run("git", "init", "--quiet", work)
        run("git", "-C", origin, "-c", "user.name=Fixture", "-c", "user.email=fixture@example.invalid",
            "commit", "--quiet", "--allow-empty", "-m", "fixture")
        commit = run("git", "-C", origin, "rev-parse", "HEAD", capture_output=True, text=True).stdout.strip()
        source_ref = "refs/remote-build/fixture"
        run("git", "-C", origin, "update-ref", source_ref, commit)
        bundle = root / "input.bundle"
        run("git", "-C", origin, "bundle", "create", bundle, source_ref)
        request = f"remote-build-v2 {commit} fixture bundle shared-os compile dag/x.dag"
        payload = bundle.read_bytes()
        if legacy:
            payload = base64.b64encode(payload)
        else:
            request = f"remote-build-bytes-v1 {len(payload)} {request}"
        record = root / "stage-path"
        answer = subprocess.run([
            gunbc, "run", "--source-root", repo / "dag", "--source-root", repo / "src/v2",
            "--entry", fixture / "door.dag", "--function", "receive",
            "--arg", f"command={request}", "--arg", f"repo={repo}", "--arg", f"program={__file__}",
            "--arg", f"host={root}",
        ], input=payload, capture_output=True, env={**fixture_environment(), "SSH_ORIGINAL_COMMAND": request,
                                                   "RECEIVER_LEGACY": "1" if legacy else "0",
                                                   "RECEIVER_STAGE_RECORD": str(record)})
        if (answer.returncode != 3 or not answer.stdout.startswith(b"remote-build-v2 ending=host-full\n")
                or b"no seat is taken" not in answer.stdout):
            sys.stderr.buffer.write(answer.stdout + answer.stderr)
            return 1
        retained = run("git", "-C", receiver, "rev-parse", f"refs/remote-build/snapshots/{commit}",
                       capture_output=True, text=True).stdout.strip()
        return int(retained != commit or (record.exists() if legacy else Path(record.read_text()).parent.exists()))


def spawn_refused():
    with tempfile.TemporaryDirectory(prefix="gunbc-spawn-refusal-") as directory:
        root = Path(directory)
        # An isolated TMPDIR owns this process's entire payload pool. Supply date for
        # the host clock, while omitting the child launcher (env) from PATH.
        (root / "date").symlink_to(shutil.which("date"))
        command = "remote-build-bytes-v1 1 remote-build-v2"
        answer = subprocess.run([
            gunbc, "run", "--source-root", repo / "dag", "--source-root", repo / "src/v2",
            "--entry", fixture / "door.dag", "--function", "receive", "--arg", f"command={command}",
            "--arg", f"repo={repo}", "--arg", f"program={gunbc}", "--arg", "host=unused",
        ], input=b"x", capture_output=True, env={**os.environ, "PATH": str(root), "TMPDIR": str(root)})
        [pool] = root.glob("gunbc-remote-build-payload-*")
        if answer.returncode == 5 and b"could not start env" in answer.stdout and not any(pool.iterdir()):
            return 0
        sys.stderr.buffer.write(answer.stdout + answer.stderr)
        return 1


def wait_for_file(path, process=None):
    deadline = time.monotonic() + 180
    while not path.exists():
        if process is not None and process.poll() is not None:
            raise RuntimeError(f"receiver exited before publishing {path.name}")
        if time.monotonic() >= deadline:
            raise TimeoutError(f"waiting for {path.name}")
        time.sleep(0.05)


def incomplete():
    with tempfile.TemporaryDirectory(prefix="gunbc-incomplete-transfer-") as directory:
        root = Path(directory)
        command = "remote-build-bytes-v1 2 remote-build-v2"
        argv = [
            gunbc, "run", "--source-root", repo / "dag", "--source-root", repo / "src/v2",
            "--entry", fixture / "door.dag", "--function", "receive", "--arg", f"command={command}",
            "--arg", f"repo={repo}", "--arg", f"program={__file__}", "--arg", "host=unused",
        ]
        env = {**fixture_environment(), "TMPDIR": directory}
        # A disconnect with too few bytes refuses the request immediately. A peer
        # holding the channel open after exactly two bytes expires during lookahead.
        record = root / "stage-path"
        release = root / "release"
        with subprocess.Popen(argv, env={**env, "RECEIVER_STAGE_RECORD": str(record),
                              "RECEIVER_RELEASE": str(release)}, stdin=subprocess.PIPE,
                              stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL) as owner:
            try:
                owner.stdin.write(b"xy")
                owner.stdin.close()
                wait_for_file(record, owner)
                borrowed = Path(record.read_text())
                owner.kill()
                owner.wait(timeout=10)
                early = subprocess.run(argv, env=env, input=b"x", capture_output=True, timeout=180)
                if b"payload ended before its declared byte count" not in early.stdout:
                    sys.stderr.buffer.write(early.stdout + early.stderr)
                    return 1
                if borrowed.read_bytes() != b"xy":
                    raise RuntimeError("another allocation removed the orphan child's live stage")
            finally:
                if owner.poll() is None:
                    owner.kill()
                release.touch()
        wait_for_file(release.with_suffix(".done"))
        # Keep the peer open while waiting for its reply. Spool both output
        # channels so slow/full diagnostic pipes cannot masquerade as a stalled read.
        with tempfile.TemporaryFile() as stdout, tempfile.TemporaryFile() as stderr:
            with subprocess.Popen([*argv, "--arg", "budget_seconds=2"], env=env,
                                  stdin=subprocess.PIPE, stdout=stdout, stderr=stderr) as stalled:
                stalled.stdin.write(b"xy")
                stalled.stdin.flush()
                try:
                    stalled.wait(timeout=180)
                except subprocess.TimeoutExpired:
                    stalled.kill()
                    raise
            stdout.seek(0)
            stderr.seek(0)
            out, err = stdout.read(), stderr.read()
        [pool] = root.glob("gunbc-remote-build-payload-*")
        if stalled.returncode == 3 and b"pre-seat deadline expired while receiving" in out and not any(pool.iterdir()):
            return 0
        sys.stderr.buffer.write(out + err)
        return 1


if __name__ == "__main__":
    if sys.argv[1:] == ["legacy"]:
        sys.exit(check(legacy=True))
    if sys.argv[1:] == ["incomplete"]:
        sys.exit(incomplete())
    if sys.argv[1:] == ["spawn-refused"]:
        sys.exit(spawn_refused())
    sys.exit(child(sys.argv[1:]) if sys.argv[1:] else check())
