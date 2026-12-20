#!/usr/bin/env python3
"""Print reported review facts from existing artifacts without assigning a verdict."""
import argparse
import json
import re
from pathlib import Path


def read_json(path):
    with path.open(encoding="utf-8") as stream:
        return json.load(stream)


def nextest_summary(path):
    # A combined log can contain several workers or attempts. Report every summary.
    summaries = []
    for line in path.read_text(encoding="utf-8").splitlines():
        clean = re.sub(r"\x1b\[[0-9;]*m", "", line)
        match = re.search(r"\bSummary\s+\[[^\]]+\]\s+(\d+) tests? run:\s*(.*)", clean)
        if match:
            skipped = re.search(r"\b(\d+) skipped\b", match[2])
            summaries.append({"run": int(match[1]), "skipped": int(skipped[1]) if skipped else None,
                              "summary": clean.strip()})
    return {"file": str(path), "summaries": summaries or None}


def sweep_summary(path):
    data = read_json(path)
    completed = data.get("completed_pages")
    return {"file": str(path), "backend": data.get("provenance", {}).get("raster_backend"),
            "document_page_counts": data.get("pr_review_gate", {}).get("document_page_counts"),
            "completed_page_count": len(completed) if isinstance(completed, list) else None,
            "missing_requested_pages": data.get("missing_pages"), "run_state": data.get("run_state")}


def review_facts(snapshot, logs, manifests):
    checks = snapshot.get("statusCheckRollup")
    return {"base": snapshot.get("baseRefOid"), "head": snapshot.get("headRefOid"),
            "checks": [{"name": c.get("name") or c.get("context"),
                        "state": c.get("conclusion") or c.get("state") or c.get("status"),
                        "url": c.get("detailsUrl") or c.get("targetUrl")} for c in checks] if checks else None,
            "nextest": [nextest_summary(p) for p in logs] or None,
            "visual_sweep": [sweep_summary(p) for p in manifests] or None}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("snapshot", type=Path, help="gh pr view JSON")
    parser.add_argument("--nextest-log", type=Path, action="append", default=[])
    parser.add_argument("--sweep-manifest", type=Path, action="append", default=[])
    args = parser.parse_args()
    try:
        facts = review_facts(read_json(args.snapshot), args.nextest_log, args.sweep_manifest)
    except (OSError, ValueError) as exc:
        parser.exit(1, f"{exc}\n")
    print(json.dumps(facts, indent=2, ensure_ascii=False))


if __name__ == "__main__":
    main()
