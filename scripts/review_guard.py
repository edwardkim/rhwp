#!/usr/bin/env python3
"""Serialize local review builds and check pinned revisions at execution boundaries."""
from __future__ import annotations

import argparse
from contextlib import contextmanager
import errno
import os
from pathlib import Path
import re
import subprocess
import sys
import time

if os.name == "nt":
    import msvcrt
else:
    import fcntl


def add_revision_options(parser):
    parser.add_argument("--expect-head", help="Full SHA of the clean local checkout")
    parser.add_argument("--expect-base", help="Pinned SHA of refs/heads/devel")
    parser.add_argument("--pr", action="append", default=[], metavar="N=SHA",
                        help="Pinned original PR number and full head SHA (repeatable)")
    parser.add_argument("--remote", default="upstream", help="Git remote for devel and all original PRs")


def revisions(args):
    head = getattr(args, "expect_head", None)
    base = getattr(args, "expect_base", None)
    prs = getattr(args, "pr", [])
    if head is None and base is None and not prs:
        return None
    refs = {"refs/heads/devel": base}
    for entry in prs:
        number, _, sha = entry.partition("=")
        ref = f"refs/pull/{number}/head"
        if not re.fullmatch("[1-9][0-9]*", number) or ref in refs:
            raise ValueError(f"Invalid or repeated --pr {entry}")
        refs[ref] = sha
    for name, value in [("--expect-head", head), *refs.items()]:
        if not re.fullmatch("[0-9a-f]{40}", value or ""):
            raise ValueError(f"Expected a full commit SHA for {name}")
    return head, args.remote, refs


def check_revisions(source, pins):
    if pins is None:
        return
    head, remote, expected = pins

    def git(*args):
        return subprocess.check_output(["git", *args], cwd=source, text=True, timeout=90,
                                       env={**os.environ, "GIT_TERMINAL_PROMPT": "0"}).strip()

    # One advertisement for devel and all original heads, without moving local refs.
    rows = git("ls-remote", "--refs", "--", remote, *expected)
    actual = {}
    for row in rows.splitlines():
        sha, ref = row.split("\t")
        if ref in actual or ref not in expected:
            raise ValueError(f"Unexpected or repeated remote ref: {ref}")
        actual[ref] = sha
    changed = [f"{ref}: expected {sha}, found {actual.get(ref, 'missing')}"
               for ref, sha in expected.items() if actual.get(ref) != sha]
    current = git("rev-parse", "--verify", "HEAD")
    if current != head:
        changed.append(f"HEAD: expected {head}, found {current}")
    if changed:
        raise ValueError("Review revisions changed: " + ", ".join(changed))
    if git("status", "--porcelain", "--untracked-files=normal"):
        raise ValueError("Review checkout has local changes")


def lock(stream):
    # Keep the lock file in place. Removing it would split old and new waiters
    # between two inodes. Closing the handle releases the lock even after a crash.
    if os.name != "nt":
        fcntl.flock(stream, fcntl.LOCK_EX)
        return
    stream.seek(0)
    while True:
        try:
            msvcrt.locking(stream.fileno(), msvcrt.LK_NBLCK, 1)
            return
        except OSError as error:
            if error.errno not in (errno.EACCES, errno.EAGAIN, errno.EDEADLK):
                raise
            time.sleep(0.1)


@contextmanager
def review_slot(target, source, pins=None):
    if os.environ.get("RHWP_REVIEW_GUARD_ACTIVE"):
        raise ValueError("Nested review queue: pass revision options directly to the review helper")
    target = Path(target).resolve()
    target.mkdir(parents=True, exist_ok=True)
    started = time.monotonic()
    with (target / ".rhwp-review.lock").open("a+b") as stream:
        lock(stream)
        acquired = time.monotonic()
        print(f"Review queue: waited {acquired - started:.3f}s for {target}", file=sys.stderr, flush=True)
        check_revisions(source, pins)
        yield stream
        check_revisions(source, pins)


def command_target(command, selected=None):
    """Do not serialize against one target while building in a different one."""
    targets = []
    for index, arg in enumerate(command):
        if arg == "--target-dir":
            if index + 1 == len(command):
                raise ValueError("Missing --target-dir value")
            targets.append(command[index + 1])
        elif arg.startswith("--target-dir="):
            targets.append(arg.split("=", 1)[1])
    target = selected or os.environ.get("CARGO_TARGET_DIR") or (targets[0] if targets else None)
    if not target:
        raise ValueError("Set CARGO_TARGET_DIR or specify the shared --target-dir")
    target = Path(target).resolve()
    if any(not value or Path(value).resolve() != target for value in targets):
        raise ValueError("Command uses a different --target-dir from the review queue")
    return target


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    add_revision_options(parser)
    parser.add_argument("--target-dir", type=Path)
    parser.add_argument("--check-only", action="store_true", help="Check pins without running a command")
    parser.add_argument("command", nargs=argparse.REMAINDER)
    args = parser.parse_args()
    try:
        pins = revisions(args)
        if args.check_only:
            if args.command or not pins:
                parser.error("--check-only requires pinned revisions and no command")
            check_revisions(Path.cwd(), pins)
            return 0
        if len(args.command) < 2 or args.command[0] != "--":
            parser.error("pass the original command after --")
        command = args.command[1:]
        target = command_target(command, args.target_dir)
        with review_slot(target, Path.cwd(), pins) as stream:
            # A direct child should keep the POSIX lock if its launcher disappears.
            options = {} if os.name == "nt" else {"pass_fds": (stream.fileno(),)}
            env = {**os.environ, "CARGO_TARGET_DIR": str(target), "RHWP_REVIEW_GUARD_ACTIVE": "1"}
            code = subprocess.run(command, env=env, **options).returncode
            if code:
                raise SystemExit(code if code > 0 else 128 - code)
        return 0
    except (OSError, ValueError, subprocess.SubprocessError) as exc:
        parser.exit(1, f"Review blocked: {exc}\n")


if __name__ == "__main__":
    sys.exit(main())
