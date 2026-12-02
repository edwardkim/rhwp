#!/usr/bin/env python3
"""고정 Git 커밋의 한컴 Print 결과를 검증하고 공통 영수증 색인의 패치를 출력한다."""

import argparse
import difflib
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys

if __package__:
    from .audit_print_pairs import index_receipts, print_details
    from .plan_print_sources import commit_reader
    from .print_source_changes import git
    from .verify_print_receipt_index import INDEX, read_index
else:
    from audit_print_pairs import index_receipts, print_details
    from plan_print_sources import commit_reader
    from print_source_changes import git
    from verify_print_receipt_index import INDEX, read_index


def pdf_pages(data):
    result = subprocess.run(["pdfinfo", "-"], input=data, capture_output=True, timeout=60,
                            env={**os.environ, "LC_ALL": "C"})
    pages = re.search(rb"^Pages:\s+([0-9]+)\s*$", result.stdout, re.MULTILINE)
    if result.returncode or not pages:
        raise ValueError("pdfinfo로 실제 PDF 쪽수를 확인할 수 없습니다.")
    return int(pages[1])


def verify_cases(document, read_file):
    pairs = index_receipts(document)
    if not pairs:
        raise ValueError("등록할 Print 기록이 없습니다.")
    jobs = set()
    for (source, pdf), row in pairs.items():
        actual_source = hashlib.sha256(read_file(Path(source))).hexdigest()
        data = read_file(Path(pdf))
        actual_pdf = hashlib.sha256(data).hexdigest()
        if (actual_source, actual_pdf) != (row.get("input_sha256"), row.get("pdf_sha256")):
            raise ValueError(f"{source}: 원본 또는 PDF의 SHA-256이 일치하지 않습니다.")
        origin = row.get("origin")
        details = print_details(origin, actual_pdf, len(data))
        if not details or details["kind"] != "MCP Print" or not isinstance(origin.get("download_result"), dict):
            raise ValueError(f"{source}: 같은 작업의 인쇄·다운로드 증거가 필요합니다.")
        job = details["jobId"]
        if not isinstance(job, str) or not job.strip() or job in jobs:
            raise ValueError(f"{source}: 유효하고 고유한 인쇄 작업 ID가 필요합니다.")
        jobs.add(job)
        if pdf_pages(data) != details["result"]["pdf_page_count"]:
            raise ValueError(f"{pdf}: 실제 PDF와 Print 영수증의 쪽수가 일치하지 않습니다.")


def registration_patch(repo, revision, receipt):
    if not re.fullmatch(r"[0-9a-f]{40}", revision) or git(repo, "cat-file", "-t", revision).strip() != b"commit":
        raise ValueError("등록할 원본과 PDF를 담은 전체 Git 커밋 SHA가 필요합니다.")
    read_file = commit_reader(repo, revision)
    before = read_file(INDEX)
    index = json.loads(before)
    entries = index["receipts"]
    document = read_file(Path(receipt))
    sha = hashlib.sha256(document).hexdigest()
    entry = {"path": receipt, "sha256": sha, "format": "cases-v1"}
    existing = next((item for item in entries if item["path"] == receipt), None)
    if existing and existing != entry:
        raise ValueError(f"{receipt}: 이미 등록한 영수증의 내용이나 형식이 변경됐습니다.")
    if not existing:
        if any(item["sha256"] == sha for item in entries):
            raise ValueError(f"{receipt}: 같은 영수증이 다른 경로에 등록돼 있습니다.")
        entries.append(entry)
    after = (json.dumps(index, indent=2, ensure_ascii=False) + "\n").encode()
    # Validate all index entries with the same reader used for committed snapshots.
    list(read_index(lambda path: after if path == INDEX else read_file(path)))
    verify_cases(json.loads(document), read_file)
    if existing:
        return ""
    return "".join(difflib.unified_diff(before.decode().splitlines(keepends=True),
                                        after.decode().splitlines(keepends=True),
                                        f"a/{INDEX.as_posix()}", f"b/{INDEX.as_posix()}"))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--repo-root", type=Path, default=Path.cwd())
    parser.add_argument("--commit", required=True)
    parser.add_argument("--receipt", required=True, help="등록할 cases-v1 영수증의 저장소 상대 경로")
    args = parser.parse_args()
    try:
        patch = registration_patch(args.repo_root, args.commit, args.receipt)
    except (ValueError, OSError, KeyError, subprocess.SubprocessError) as error:
        parser.exit(2, f"Print 등록 실패: {error}\n")
    sys.stdout.buffer.write(patch.encode())


if __name__ == "__main__":
    main()
