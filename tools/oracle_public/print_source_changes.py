#!/usr/bin/env python3
"""Report validation source changes between two immutable Git commits."""

import argparse
from collections import Counter
import hashlib
import json
from pathlib import Path, PurePosixPath
import re
import subprocess
import sys

SOURCE_ROOTS = ("samples", "tests/fixtures", "mydocs/pr/assets", "pdf")
SOURCE_SUFFIXES = {".hwp", ".hwpx"}
FILE_MODES = {b"100644", b"100755"}


def git(repo, *args):
    return subprocess.check_output(
        ["git", "--no-replace-objects", "-C", str(repo), *args],
        stderr=subprocess.PIPE,
    )


def source_tree(repo, revision):
    if not re.fullmatch(r"[0-9a-f]{40}", revision):
        raise ValueError("원본 변경 조사에는 전체 Git 커밋 SHA가 필요합니다.")
    if git(repo, "cat-file", "-t", revision).strip() != b"commit":
        raise ValueError("원본 변경 조사에는 Git 커밋 객체가 필요합니다.")
    tree = {}
    for entry in git(repo, "ls-tree", "-rz", revision, "--", *SOURCE_ROOTS).split(b"\0"):
        if not entry:
            continue
        metadata, filename = entry.split(b"\t", 1)
        path = filename.decode("utf-8")
        if PurePosixPath(path).suffix.lower() in SOURCE_SUFFIXES:
            mode, kind, blob = metadata.split()
            tree[path] = (mode, kind, blob.decode("ascii"))
    return tree


def plan(repo, base, head):
    before, after = source_tree(repo, base), source_tree(repo, head)
    changes = []
    hashes = {}
    for path in sorted(before.keys() | after.keys()):
        old, new = before.get(path), after.get(path)
        if old == new:
            continue
        row = {"path": path}
        if new is None:
            row["state"] = "removed"
        elif new[0] not in FILE_MODES or new[1] != b"blob":
            row["state"] = "not_regular_file"
        else:
            blob = new[2]
            was_file = old is not None and old[0] in FILE_MODES and old[1] == b"blob"
            if was_file and old[2] == blob:
                continue
            if blob not in hashes:
                hashes[blob] = hashlib.sha256(git(repo, "cat-file", "blob", blob)).hexdigest()
            row.update(state="modified" if was_file else "added", source_blob=blob,
                       source_sha256=hashes[blob])
        changes.append(row)
    return {"schema_version": 1, "base": base, "head": head,
            "counts": dict(Counter(row["state"] for row in changes)), "changes": changes}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--repo-root", type=Path, default=Path.cwd())
    parser.add_argument("--base", required=True, help="변경 전 전체 Git 커밋 SHA")
    parser.add_argument("--head", required=True, help="변경 후 전체 Git 커밋 SHA")
    args = parser.parse_args()
    try:
        report = plan(args.repo_root, args.base, args.head)
    except subprocess.CalledProcessError as error:
        parser.exit(2, error.stderr.decode("utf-8", errors="replace"))
    except (ValueError, OSError) as error:
        parser.exit(2, f"{error}\n")
    json.dump(report, sys.stdout, ensure_ascii=False, indent=2)
    print()


if __name__ == "__main__":
    main()
