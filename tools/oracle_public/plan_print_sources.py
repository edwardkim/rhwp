#!/usr/bin/env python3
"""Classify changed validation sources using the receipt index at the selected commit."""

import argparse
from collections import Counter, defaultdict
import hashlib
import json
from pathlib import Path
import subprocess
import sys

if __package__:
    from .audit_print_pairs import print_details
    from .print_source_changes import git, plan
    from .verify_print_receipt_index import read_index
else:
    from audit_print_pairs import print_details
    from print_source_changes import git, plan
    from verify_print_receipt_index import read_index


def commit_reader(repo, revision):
    """Read regular files only, independently of the current checkout."""
    def read(path):
        name = path.as_posix()
        entry = git(repo, "ls-tree", "-z", revision, "--", ":(literal)" + name)
        metadata, _, filename = entry.rstrip(b"\0").partition(b"\t")
        if filename != name.encode() or not metadata.startswith((b"100644 blob ", b"100755 blob ")):
            raise FileNotFoundError(name)
        return git(repo, "cat-file", "blob", metadata.split()[2].decode("ascii"))
    return read


def classify(report, read_file):
    changed = {row["path"] for row in report["changes"] if row["state"] in {"added", "modified"}}
    indexed = defaultdict(list)
    for entry, receipt_rows in read_index(read_file):
        for record in receipt_rows:
            if record["input"] in changed:
                indexed[record["input"]].append((entry["path"], record))

    results = []
    pdf_objects = {}
    for row in report["changes"]:
        if row["path"] not in changed:
            results.append({**row, "decision": "hold", "reason": row["state"]})
            continue
        current = [(receipt, record) for receipt, record in indexed[row["path"]]
                   if record["input_sha256"] == row["source_sha256"]]
        if not current:
            reason = "source_hash_changed" if indexed[row["path"]] else "no_indexed_receipt"
            results.append({**row, "decision": "needs_print", "reason": reason})
            continue

        verified = defaultdict(set)
        for receipt, record in current:
            pdf = record["pdf"]
            if pdf not in pdf_objects:
                try:
                    raw = read_file(Path(pdf))
                except FileNotFoundError:
                    pdf_objects[pdf] = None
                else:
                    pdf_objects[pdf] = hashlib.sha256(raw).hexdigest(), len(raw)
            info = pdf_objects[pdf]
            if info is None:
                continue
            sha, size = info
            if sha == record["pdf_sha256"] and print_details(record.get("origin"), sha, size):
                verified[pdf, sha].add(receipt)
        if len(verified) != 1:
            reason = "conflicting_verified_references" if verified else "indexed_reference_unverified"
            results.append({**row, "decision": "hold", "reason": reason})
            continue
        (pdf, sha), = verified
        results.append({**row, "decision": "reuse", "pdf": pdf, "pdf_sha256": sha,
                        "receipts": sorted(verified[pdf, sha])})

    decisions = dict(Counter(row["decision"] for row in results))
    return {**report, "changes": results, "decisions": decisions}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--repo-root", type=Path, default=Path.cwd())
    parser.add_argument("--base", required=True)
    parser.add_argument("--head", required=True)
    args = parser.parse_args()
    try:
        report = plan(args.repo_root, args.base, args.head)
        result = classify(report, commit_reader(args.repo_root, args.head))
    except subprocess.CalledProcessError as error:
        parser.exit(2, error.stderr.decode("utf-8", errors="replace"))
    except (ValueError, OSError) as error:
        parser.exit(2, f"{error}\n")
    json.dump(result, sys.stdout, ensure_ascii=False, indent=2)
    print()


if __name__ == "__main__":
    main()
