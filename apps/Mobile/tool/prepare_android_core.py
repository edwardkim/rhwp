"""Materialize the Android engine pinned by the app, sharing the existing Git objects."""

import fcntl
from pathlib import Path
import re
import subprocess
import sys
import tempfile


def git(repo, *args, **kwargs):
    return subprocess.run(["git", "-C", repo, *args], check=True, **kwargs)


def prepare(repo, revision):
    if not re.fullmatch(r"[0-9a-f]{40}", revision):
        raise ValueError("Invalid commit in android-native-core.rev")
    git_dir = git(repo, "rev-parse", "--path-format=absolute", "--git-common-dir",
                  capture_output=True, text=True).stdout.strip()
    cache = Path(git_dir) / "rhwp-android-native"
    cache.mkdir(exist_ok=True)
    dest = cache / revision
    with (cache / "prepare.lock").open("a") as lock:
        fcntl.flock(lock, fcntl.LOCK_EX)
        if dest.is_dir():
            return dest
        if subprocess.run(["git", "-C", repo, "cat-file", "-e", f"{revision}^{{commit}}"],
                          stderr=subprocess.DEVNULL).returncode:
            git(repo, "fetch", "--no-tags", "--no-write-fetch-head", "origin", revision,
                stdout=sys.stderr)
        # Make the checkout visible only after the pinned native build inputs exist.
        with tempfile.TemporaryDirectory(dir=cache) as tmp:
            checkout = Path(tmp) / "core"
            git(repo, "worktree", "add", "--detach", "--no-checkout", checkout, revision,
                stdout=sys.stderr)
            try:
                git(checkout, "sparse-checkout", "set", "--cone", "src", "crates", "bindings/Native",
                    "tools/batch-convert", "tools/rhwp-subsecond", "tools/llm_verifier/claim_bind",
                    "tools/llm_verifier/criteria_decomp", "tools/llm_verifier/verdict_protocol",
                    "assets", "data", "licenses", "saved", "template", "ttfs/opensource", "vendor",
                    "mydocs/manual", "mydocs/tech/agent_roadmap", "mydocs/tech/agent_runtime",
                    stdout=sys.stderr)
                git(checkout, "checkout", "--detach", revision, stdout=sys.stderr)
                git(repo, "worktree", "move", checkout, dest, stdout=sys.stderr)
            finally:
                if checkout.exists():
                    git(repo, "worktree", "remove", checkout, stdout=sys.stderr)
    return dest


if __name__ == "__main__":
    try:
        print(prepare(Path(sys.argv[1]), sys.argv[2]))
    except (ValueError, OSError, subprocess.CalledProcessError) as error:
        sys.exit(f"Could not prepare Android core {sys.argv[2]}: {error}. "
                 "Set RHWP_ANDROID_CORE_SOURCE to a clean checkout of that revision.")
