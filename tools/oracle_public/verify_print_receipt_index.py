#!/usr/bin/env python3
"""저장소에 등록된 Print 영수증 원문의 위치·형식·SHA-256을 확인한다."""

import argparse
import hashlib
import json
import re
from pathlib import Path

if __package__:
    from .audit_print_pairs import index_receipts
    from .terminal_print_pairs import terminal_pairs
else:
    from audit_print_pairs import index_receipts
    from terminal_print_pairs import terminal_pairs


INDEX = Path("tools/oracle_public/print_receipt_index.json")
FORMATS = {"cases-v1": "cases", "mcp-print-references-v1": "records",
           "mcp-print-execution-list-v1": None, "mcp-print-terminal-pairs-v1": None}


def read_index(read_file):
    data = json.loads(read_file(INDEX))
    if (not isinstance(data, dict) or type(data.get("schema_version")) is not int
            or data["schema_version"] != 1 or not isinstance(data.get("receipts"), list)):
        raise ValueError("지원하지 않는 Print 영수증 색인 형식")
    seen = set()
    for entry in data["receipts"]:
        if not isinstance(entry, dict):
            raise ValueError("영수증 항목은 객체여야 한다")
        name = entry.get("path")
        fmt = entry.get("format")
        sha = entry.get("sha256")
        if (not isinstance(name, str) or not name or Path(name).is_absolute()
                or Path(name).as_posix() != name or ".." in Path(name).parts
                or "\\" in name or Path(name).suffix != ".json" or name in seen):
            raise ValueError(f"잘못되거나 중복된 영수증 경로: {name!r}")
        if not isinstance(fmt, str) or fmt not in FORMATS:
            raise ValueError(f"{name}: 지원하지 않는 기록 형식")
        if not isinstance(sha, str) or not re.fullmatch("[0-9a-f]{64}", sha):
            raise ValueError(f"{name}: 잘못된 SHA-256")
        raw = read_file(Path(name))
        if hashlib.sha256(raw).hexdigest() != sha:
            raise ValueError(f"{name}: SHA-256 불일치")
        document = json.loads(raw)
        array_key = FORMATS[fmt]
        if fmt == "mcp-print-terminal-pairs-v1":
            rows = terminal_pairs(document)
        elif array_key is None:
            rows = document
        else:
            rows = document.get(array_key) if isinstance(document, dict) else None
        if not isinstance(rows, list) or not rows:
            raise ValueError(f"{name}: {array_key or '최상위'} 배열이 없거나 비어 있음")
        if fmt == "mcp-print-references-v1" and (
            type(document.get("count")) is not int or document["count"] != len(rows)
        ):
            raise ValueError(f"{name}: 기록 수 불일치")
        # This checks locators only; print_details and file verification are separate.
        index_receipts({"cases": rows})
        for row in rows:
            if fmt == "mcp-print-execution-list-v1":
                for field in ("pdf_page_count", "bytes"):
                    if type(row.get(field)) is not int or row[field] <= 0:
                        raise ValueError(f"{name}: {field} 누락 또는 형식 오류")
            for field in ("input_sha256", "pdf_sha256"):
                value = row.get(field)
                if not isinstance(value, str) or not re.fullmatch("[0-9a-f]{64}", value):
                    raise ValueError(f"{name}: {field} 누락 또는 형식 오류")
        seen.add(name)
        yield entry, rows


def verify_index(root):
    root = root.resolve()

    def read_file(name):
        path = (root / name).resolve()
        if not path.is_relative_to(root):
            raise ValueError(f"저장소 밖의 영수증: {name}")
        return path.read_bytes()

    return [{**entry, "records": len(rows)} for entry, rows in read_index(read_file)]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--repo-root", type=Path, default=Path("."))
    args = parser.parse_args()
    try:
        summary = verify_index(args.repo_root)
    except (OSError, ValueError) as exc:
        parser.exit(2, f"영수증 색인 오류: {exc}\n")
    print(json.dumps(summary, ensure_ascii=False, indent=2))


if __name__ == "__main__":
    main()
