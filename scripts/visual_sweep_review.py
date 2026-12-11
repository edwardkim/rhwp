"""Compare fixed devel and candidate Visual Sweep evidence for protected pages."""
from __future__ import annotations

import argparse
import csv
import json
import re
from collections import defaultdict
from decimal import Decimal, InvalidOperation
from pathlib import Path

from scripts import review_font_preflight
from scripts import visual_sweep_handbook as handbook

ROOT = Path(__file__).resolve().parents[1]
BACKENDS = {"native-skia": "native", "wasm-canvas2d": "wasm"}
METRIC = handbook.METRIC


def score(value, *, displayed=False):
    if displayed and not re.fullmatch(r"\d{1,3}\.\d{2}", str(value)):
        raise ValueError("expected the two decimal places recorded in the TSV")
    result = Decimal(str(value))
    if not result.is_finite() or not 0 <= result <= 100:
        raise ValueError("invalid percentage")
    return result


def pages(rows, value):
    result = {}
    for row in rows:
        page = int(row["page"])
        if page < 1 or page in result:
            raise ValueError(f"invalid or duplicate page {page}")
        result[page] = value(row)
    return result


def catalog(root):
    table = root / handbook.BASELINE
    manifest = json.loads(table.with_name("manifest.json").read_text())
    if not (handbook.sha(table) == manifest["table_sha256"] == handbook.BASELINE_SHA):
        raise ValueError("protected TSV hash mismatch")
    with table.open(encoding="utf-8", newline="") as stream:
        rows = list(csv.DictReader(stream, delimiter="\t"))
    groups = defaultdict(list)
    for row in rows:
        key = row["input_sha256"], row["reference_pdf_sha256"], row["compat"], row["backend"]
        groups[key].append(row)
    result = {}
    for key, items in groups.items():
        floors = pages(items, lambda row: score(row[METRIC], displayed=True))
        ids = {row["document_id"] for row in items}
        if len(ids) != 1 or {row["dpi"] for row in items} != {"96"} or set(floors) != set(range(1, len(items) + 1)):
            raise ValueError("inconsistent protected dataset")
        result[key] = (ids.pop(), floors)
    if (len(rows), len(result), len({doc for doc, _ in result.values()})) != (
            manifest["row_count"], manifest["dataset_count"], manifest["document_count"]):
        raise ValueError("incomplete protected inventory")
    return result


def read_dataset(path, manifest, revision, floors):
    p = manifest["provenance"]
    expected = set(floors)
    if (p["git_head"] != revision or manifest["run_state"] != "complete" or
            manifest["missing_pages"] or manifest.get("excluded_regions") or
            set(manifest["completed_pages"]) != expected or
            set(manifest["requested_pages"]) != expected or
            manifest["pr_review_gate"]["document_page_counts"] != {"rhwp": len(floors), "pdf": len(floors)}):
        raise ValueError(f"incomplete dataset or different source revision: {path}")
    if (manifest["dpi"], manifest["radius_px"], manifest["silhouette_method"],
            p["comparison_profile"], p["pdf_rasterizer"]["policy"]) != (
            96, 2, handbook.METHOD, "print", handbook.POLICY):
        raise ValueError(f"unqualified measurement conditions: {path}")
    tsv = path.with_name("silhouette.tsv")
    if handbook.sha(tsv) != manifest["tsv_sha256"]:
        raise ValueError(f"candidate TSV hash mismatch: {tsv}")
    with tsv.open(encoding="utf-8", newline="") as stream:
        display = pages(csv.DictReader(stream, delimiter="\t"), lambda row: score(row[METRIC], displayed=True))
    raw = pages(manifest["metrics"], lambda row: score(row[METRIC]))
    images = pages(manifest["inputs"], lambda row: (row["rhwp_sha256"], row["pdf_sha256"]))
    if not (display.keys() == raw.keys() == images.keys() == expected):
        raise ValueError(f"missing or unexpected page in {path}")
    if any(not re.fullmatch("[0-9a-f]{64}", item) for pair in images.values() for item in pair):
        raise ValueError(f"invalid page image digest in {path}")
    # An official displayed score is compared as written. The precise score comes from
    # the same measurement and drives the separate 90% and devel delta checks.
    if any(display[i] != Decimal(f"{float(raw[i]):.2f}") for i in raw):
        raise ValueError(f"TSV and measurement disagree: {tsv}")
    producer = p["rhwp_binary"]["sha256"]
    if not re.fullmatch("[0-9a-f]{64}", producer):
        raise ValueError(f"unidentified native binary: {path}")
    if p["raster_backend"] == "wasm-canvas2d":
        files = p["wasm"]["files"]
        if ({Path(item["path"]).name for item in files} != {"rhwp.js", "rhwp_bg.wasm"} or
                len(files) != 2 or any(not re.fullmatch("[0-9a-f]{64}", item["sha256"]) for item in files)):
            raise ValueError(f"unidentified WASM package: {path}")
    # Preserve font search order while allowing the same files at a different root.
    supply = p["font_supply"]
    font_hashes = [f["sha256"] for f in supply["files"]]
    if any(not isinstance(h, str) or not re.fullmatch("[0-9a-f]{64}", h) for h in font_hashes):
        raise ValueError(f"supplied font lacks a digest: {path}")
    environment = p.get("font_environment") or {}
    if environment and not re.fullmatch("[0-9a-f]{64}", str(environment.get("sha256"))):
        raise ValueError(f"declared font environment lacks a digest: {path}")
    conditions = {
        "font_supply": (supply["mode"], supply["source"], font_hashes),
        "pdf_rasterizer": {k: v for k, v in p["pdf_rasterizer"].items() if k not in ("executable", "library")},
        "image_decoding": p["image_decoding"],
    }
    conditions["font_environment"] = (p.get("font_environment") or {}).get("sha256")
    conditions["color_tolerance"] = manifest["color_tolerance"]
    conditions["print_png_rgb555"] = p.get("print_png_rgb555", False)
    return raw, display, images, conditions, path


def inventory(directory, registry, revision):
    datasets = {}
    for path in directory.rglob("silhouette_manifest.json"):
        # The resume writer also emits partial manifests for each checkpoint batch.
        if "silhouette-parts" in path.relative_to(directory).parts:
            continue
        m = json.loads(path.read_text())
        p = m["provenance"]
        key = p["hwp"]["sha256"], p["pdf"]["sha256"], p["layout_generation"], BACKENDS.get(p["raster_backend"])
        if key not in registry:
            continue
        if key in datasets:
            raise ValueError(f"duplicate dataset for {registry[key][0]} / {key[-1]}")
        datasets[key] = read_dataset(path, m, revision, registry[key][1])
    missing = sorted((registry[key][0], key[-1]) for key in registry.keys() - datasets.keys())
    if missing:
        raise ValueError(f"missing protected datasets: {missing}")
    return datasets


def page_failures(raw, display, reference_raw, floor, completed):
    reasons = []
    if raw < 90:
        reasons.append("raw_below_90")
    if reference_raw - raw > 2:
        reasons.append("devel_drop_over_2pp")
    if display < floor:
        reasons.append("below_protected_display")
    if completed and display < 98:
        reasons.append("completed_page_below_98")
    return reasons


def verify_file(root, entry):
    path = root / entry["path"]
    if not path.is_file() or handbook.sha(path) != entry["sha256"]:
        raise ValueError(f"missing or changed evidence: {path}")


def reviewed_observation(root, dataset, probe, row):
    full = json.loads(dataset.read_text())
    sample = json.loads((probe / "silhouette_manifest.json").read_text())
    _, backend, page = row
    measured, observed = full["provenance"], sample["provenance"]
    for name in ("git_head", "rhwp_binary", "layout_generation", "raster_backend", "comparison_profile",
                 "image_decoding", "pdf_rasterizer", "font_supply", "font_environment", "wasm"):
        if measured.get(name) != observed.get(name):
            raise ValueError(f"font probe uses different {name}: {row}")
    for name in ("hwp", "pdf"):
        if measured[name]["sha256"] != observed[name]["sha256"]:
            raise ValueError(f"font probe uses a different {name}: {row}")
        verify_file(root, measured[name])
        verify_file(root, observed[name])
    for name in ("dpi", "radius_px", "silhouette_method", "color_tolerance"):
        if full[name] != sample[name]:
            raise ValueError(f"font probe uses different {name}: {row}")
    if measured.get("font_environment"):
        verify_file(root, measured["font_environment"])
    # The one-page probe must reproduce the exact measured output, including the PDF raster.
    output = pages(full["inputs"], lambda item: item)[page]
    selected = pages(sample["inputs"], lambda item: item)
    if set(selected) != {page}:
        raise ValueError(f"font probe covers different pages: {row}")
    for name in ("rhwp", "pdf"):
        digest = output[name + "_sha256"]
        if selected[page][name + "_sha256"] != digest:
            raise ValueError(f"font probe page image mismatch: {row}")
        for item in (output, selected[page]):
            verify_file(root, {"path": item[name + "_png"], "sha256": digest})
    manifest = json.loads((root / "mydocs/verification/protected-font-supply/manifest.json").read_text())
    matches = [doc["key"] for doc in manifest["documents"]
               if doc["input"]["sha256"] == measured["hwp"]["sha256"]
               and doc["reference_pdf"]["sha256"] == measured["pdf"]["sha256"]
               and str(doc["compat"]) == str(measured["layout_generation"])]
    if len(matches) != 1:
        raise ValueError(f"missing or ambiguous protected font registration: {row}")
    observation = review_font_preflight.observe(probe, matches[0])
    if (observation["page"] != page or observation["backend"] != backend or not observation["supply"]
            or not observation["selections"] or backend == "wasm" and not observation["registrations"]):
        raise ValueError(f"missing effective supply or font selection evidence: {row}")
    return observation


def review(root, base, candidate, base_sha, candidate_sha, record, record_dir=None):
    registry = catalog(root)
    if not all(re.fullmatch("[0-9a-f]{40}", sha) for sha in (base_sha, candidate_sha)):
        raise ValueError("pin the complete devel and candidate SHAs")
    if (record["devel_sha"], record["candidate_sha"]) != (base_sha, candidate_sha):
        raise ValueError("review record revision mismatch")
    if not isinstance(record.get("reviewer"), str) or not record["reviewer"].strip():
        raise ValueError("missing accountable reviewer")
    record_dir = root if record_dir is None else record_dir
    def key(row):
        return row["document_id"], row["backend"], int(row["page"])
    completed = {key(row) for row in record["completed_pages"]}
    exceptions = {key(row): row for row in record["approved_font_floors"]}
    if len(completed) != len(record["completed_pages"]) or len(exceptions) != len(record["approved_font_floors"]):
        raise ValueError("duplicate review record")
    registered = {(doc, bundle[-1], i) for bundle, (doc, scores) in registry.items() for i in scores}
    if not (completed | exceptions.keys()) <= registered:
        raise ValueError("unknown page in review record")
    old = inventory(base, registry, base_sha)
    new = inventory(candidate, registry, candidate_sha)
    failures = []
    for bundle, (doc, scores) in registry.items():
        old_raw, old_display, old_png, old_env, old_path = old[bundle]
        raw, display, png, env, path = new[bundle]
        if env != old_env:
            raise ValueError(f"measurement environment mismatch: {doc}/{bundle[-1]}")
        for page, official in scores.items():
            row = doc, bundle[-1], page
            if png[page][1] != old_png[page][1]:
                raise ValueError(f"independent PDF raster mismatch: {row}")
            floor = official
            if row in exceptions:
                approval = exceptions[row]
                if (old_display[page] >= official or
                        approval["devel_png_sha256"] != old_png[page][0] or
                        approval["candidate_png_sha256"] != png[page][0]):
                    raise ValueError(f"unbound font review or invalid adjusted floor: {row}")
                verify_file(record_dir, {"path": approval["evidence"], "sha256": approval["evidence_sha256"]})
                baseline_probe = reviewed_observation(root, old_path, record_dir / approval["devel_probe"], row)
                candidate_probe = reviewed_observation(root, path, record_dir / approval["candidate_probe"], row)
                if baseline_probe != candidate_probe:
                    raise ValueError(f"effective font supply or page selection differs: {row}")
                floor = old_display[page]
            reasons = page_failures(raw[page], display[page], old_raw[page], floor, row in completed)
            if reasons:
                failures.append(dict(document_id=doc, backend=bundle[-1], page=page, reasons=reasons,
                                     devel=str(old_raw[page]), candidate=str(raw[page]),
                                     official=str(official), floor=str(floor), displayed=str(display[page])))
    return dict(status="re_review_required" if failures else "numeric_checks_passed",
                devel_sha=base_sha, candidate_sha=candidate_sha, datasets=len(registry),
                pages=len(registered), completed_pages=len(completed),
                approved_font_floors=len(exceptions), failures=failures)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--devel", type=Path, required=True)
    parser.add_argument("--candidate", type=Path, required=True)
    parser.add_argument("--devel-sha", required=True)
    parser.add_argument("--candidate-sha", required=True)
    parser.add_argument("--review-record", type=Path, required=True)
    args = parser.parse_args()
    try:
        record = json.loads(args.review_record.read_text())
        report = review(ROOT, args.devel, args.candidate, args.devel_sha, args.candidate_sha, record, args.review_record.parent)
    except (ValueError, KeyError, TypeError, InvalidOperation, OSError) as error:
        report = {"status": "unverified", "error": str(error)}
    print(json.dumps(report, ensure_ascii=False, indent=2))
    return int(report["status"] != "numeric_checks_passed")


if __name__ == "__main__":
    raise SystemExit(main())
