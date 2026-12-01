#!/usr/bin/env python3
"""Classify changed validation sources using the receipt index at the selected commit."""

import argparse
from collections import Counter, defaultdict
import hashlib
import json
from pathlib import Path
import subprocess
import sys
import tempfile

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


def saved_profile(read_file, rhwp, source):
    # Import here so index-only plans keep working independently of the worker.
    if str(Path(__file__).resolve().parents[1]) not in sys.path:
        sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
    from refresh_oracle_pdfs import source_metadata

    with tempfile.TemporaryDirectory(prefix="print-metadata-") as temporary:
        snapshot = Path(temporary) / Path(source).name
        snapshot.write_bytes(read_file(Path(source)))
        return source_metadata(rhwp, str(snapshot))


def classify(report, read_file, engine=None, inspect_source=None):
    changed = {row["path"] for row in report["changes"] if row["state"] in {"added", "modified"}}
    indexed = defaultdict(list)
    for entry, receipt_rows in read_index(read_file):
        for record in receipt_rows:
            if record["input"] in changed:
                indexed[record["input"]].append((entry["path"], record))

    results = []
    pdf_objects = {}
    for row in report["changes"]:
        if engine is not None:
            row = {**row, "requested_profile": {"engine": engine, "target": "pdf"}}
        if row["path"] not in changed:
            results.append({**row, "decision": "hold", "reason": row["state"]})
            continue
        if inspect_source is not None:
            try:
                product, inspected_engine = inspect_source(row["path"])
            except (RuntimeError, OSError):
                results.append({**row, "decision": "hold", "reason": "saved_version_unreadable"})
                continue
            row = {**row, "saved_product": product}
            if engine is not None and engine != inspected_engine:
                results.append({**row, "decision": "hold", "reason": "saved_profile_mismatch"})
                continue
            row["requested_profile"] = {"engine": inspected_engine, "target": "pdf"}
        requested = row.get("requested_profile", {}).get("engine")
        current = [(receipt, record) for receipt, record in indexed[row["path"]]
                   if record["input_sha256"] == row["source_sha256"]]
        if not current:
            reason = "source_hash_changed" if indexed[row["path"]] else "no_indexed_receipt"
            results.append({**row, "decision": "needs_print", "reason": reason})
            continue

        if requested is not None:
            compatible = [(path, record) for path, record in current
                          if (record.get("origin") or {}).get("engine") == requested]
            if not compatible and all((record.get("origin") or {}).get("engine") in {"2020", "2024"}
                                      for _, record in current):
                results.append({**row, "decision": "needs_print", "reason": "requested_profile_changed"})
                continue
            current = compatible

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

    for row in results:
        if row["decision"] != "reuse" and "source_sha256" in row:
            row["scope_review"] = {"transfer": "source_and_worker_approval_required",
                                   "publication": "source_publication_rights_required"}
    decisions = dict(Counter(row["decision"] for row in results))
    return {**report, "changes": results, "decisions": decisions}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--repo-root", type=Path, default=Path.cwd())
    parser.add_argument("--base", required=True)
    parser.add_argument("--head", required=True)
    parser.add_argument("--engine", choices=("2020", "2024"), help="이 계획에서 요청하는 한컴 Print 엔진")
    parser.add_argument("--rhwp", help="고정 커밋의 원본 바이트에서 저장 제품을 판독할 rhwp 실행 파일")
    args = parser.parse_args()
    try:
        report = plan(args.repo_root, args.base, args.head)
        read_file = commit_reader(args.repo_root, args.head)
        inspect_source = None if args.rhwp is None else lambda source: saved_profile(read_file, args.rhwp, source)
        result = classify(report, read_file, args.engine, inspect_source)
    except subprocess.CalledProcessError as error:
        parser.exit(2, error.stderr.decode("utf-8", errors="replace"))
    except (ValueError, OSError) as error:
        parser.exit(2, f"{error}\n")
    json.dump(result, sys.stdout, ensure_ascii=False, indent=2)
    print()


if __name__ == "__main__":
    main()
