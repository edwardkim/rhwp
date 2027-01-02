#!/usr/bin/env python3
"""Run the isolated SVG regression, or compare a one-page font observation before a full sweep."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

if __package__:
    from . import review_guard
    from .check_protected_font import accepted_hashes, excluded_font_path
else:
    import review_guard
    from check_protected_font import accepted_hashes, excluded_font_path

ROOT = Path(__file__).resolve().parents[1]
TEST = "renderer::svg::tests::full_font_embed_uses_real_bold_face_when_document_uses_bold"


def read(path):
    return json.loads(path.read_text(encoding="utf-8"))


# The SVG libtest uses regression-temp. Integration tests also use
# std::env::temp_dir() and fonts nested below it.
FIXTURES = (
    "ttfs/redistributable/happiness-sans/HappinessSansVF.ttf",
    "assets/native-skia/RHWPParagraphMark-Regular.ttf",
    "tests/fixtures/fonts/RHWPHostFixture-Regular.ttf",
    "tests/fixtures/fonts/RHWPHostFixture-Preferred.ttf",
    "tests/fixtures/fonts/RHWPHftOutline.otf",
    "tests/fixtures/fonts/source-sans-3/SourceSans3-3.028-Regular.otf",
    "tests/fixtures/fonts/source-sans-3/SourceSans3-3.052-Regular.otf",
    "tests/fixtures/fonts/RHWPBitmapSvgGlyphSmoke.ttf",
)


def temporary_fonts(directory):
    with tempfile.TemporaryDirectory(dir=directory, prefix="rhwp-review-") as temp:
        nested = Path(temp) / "fonts"
        nested.mkdir()
        for name in ("HANBatang.ttf", "HANBatangB.ttf", "fonts/first.otf"):
            path = Path(temp) / name
            data = name.encode("ascii")
            path.write_bytes(data)
            if path.read_bytes() != data:
                raise ValueError(f"Temporary font round trip failed: {path}")
            path.unlink()


def check_access(root):
    for relative in FIXTURES:
        path = root / relative
        if not path.read_bytes():
            raise ValueError(f"Empty test fixture: {path}")
    # tempfile.gettempdir() silently falls back if an explicit path is denied.
    keys = ("TMP", "TEMP") if os.name == "nt" else ("TMPDIR",)
    selected = next((os.environ[k] for k in keys if os.environ.get(k)), None)
    if not selected and sys.platform.startswith("linux"):
        # Rust ignores TMP and TEMP on Linux.
        selected = "/tmp"
    temporary_fonts(Path(selected or tempfile.gettempdir()))
    regression = root / "output/pr-review/regression-temp"
    regression.mkdir(parents=True, exist_ok=True)
    temporary_fonts(regression)


def isolated(args):
    # Run inside the same OS isolation, temp directory and Cargo profile as the full suite.
    for path in args.blocked_font:
        try:
            with path.open("rb") as stream:
                stream.read(1)
        except PermissionError:
            continue
        raise ValueError(f"Private font is readable inside the review isolation: {path}")
    check_access(ROOT)
    if args.binary:
        command = [str(args.binary.resolve()), TEST, "--exact"]
    else:
        command = ["cargo", "test", "--locked", "--profile", "release-test", "--target-dir",
                   str(args.target_dir), "-p", "rhwp", "--lib", TEST, "--", "--exact"]
    run = subprocess.run(command, stdout=subprocess.PIPE)
    sys.stdout.buffer.write(run.stdout)
    if (run.returncode or b"test result: ok. 1 passed; 0 failed;" not in run.stdout
            or f"test {TEST} ... ok".encode() not in run.stdout):
        raise ValueError(f"Isolated font regression did not run and pass exactly once (exit {run.returncode})")


def check_supply(provenance, manifest, doc, backend):
    spec = doc["backends"][backend]
    supplied = set()
    for entry in provenance["font_supply"]["files"]:
        path = Path(entry["path"])
        actual = hashlib.sha256(path.read_bytes()).hexdigest()
        if (actual != entry["sha256"] or actual in manifest.get("excluded_sha256", [])
                or excluded_font_path(path, manifest.get("excluded_filename_suffixes", []))):
            raise ValueError(f"Changed or excluded supplied font: {path}")
        supplied.add(actual)
    pairs = {**manifest.get("accepted_sha256_pairs", {}), **doc.get("accepted_sha256_pairs", {})}
    for required in manifest["font_sets"][spec["font_set"]]["files"]:
        if supplied.isdisjoint(accepted_hashes(required["sha256"], pairs)):
            raise ValueError(f"Missing approved program for {required['filename']}")
    environment = spec.get("font_environment") or {}
    if environment.get("sha256") != (provenance.get("font_environment") or {}).get("sha256"):
        raise ValueError("Declared font environment differs from the official condition")
    return sorted(supplied)


def observe(part, document):
    receipt = read(part / "silhouette_manifest.json")
    pages = receipt["completed_pages"]
    if receipt["run_state"] != "complete" or len(pages) != 1 or receipt["missing_pages"]:
        raise ValueError("Expected a completed single-page Visual Sweep part")
    p = receipt["provenance"]
    backend = {"native-skia": "native", "wasm-canvas2d": "wasm"}[p["raster_backend"]]
    manifest = read(ROOT / "mydocs/verification/protected-font-supply/manifest.json")
    doc = next((d for d in manifest["documents"] if d["key"] == document), None)
    if not doc or doc["input"]["sha256"] != p["hwp"]["sha256"] or doc["reference_pdf"]["sha256"] != p["pdf"]["sha256"]:
        raise ValueError("Input or independent PDF differs from the registered document")
    counts = receipt["pr_review_gate"]["document_page_counts"]
    if (receipt["dpi"] != doc["dpi"] or str(p["layout_generation"]) != str(doc["compat"])
            or counts != {"rhwp": doc["page_count"], "pdf": doc["page_count"]}):
        raise ValueError("Page counts, DPI or compatibility differ from the representative condition")
    result = {"document": doc["key"], "input": p["hwp"]["sha256"], "pdf": p["pdf"]["sha256"],
              "page": pages[0], "backend": backend, "dpi": receipt["dpi"], "compat": p["layout_generation"],
              "supply": check_supply(p, manifest, doc, backend)}
    if backend == "native":
        facts = read(part / "native-png/0/typeface-selection.json")
        fallbacks = facts["nativeFontSupply"]["localFallbacks"]
        if (facts["pages"] != [pages[0] - 1] or fallbacks["state"] != "complete"
                or fallbacks["droppedObservations"] or not fallbacks["records"]):
            raise ValueError("No complete Native fallback observation for the selected page")
        result["selections"] = sorted(fallbacks["records"], key=lambda item: json.dumps(item, sort_keys=True))
    else:
        worker, = read(part / "wasm-export-complete.json")["workers"]
        probe = worker["fontProbe"]
        if worker["pages"] != pages or not probe["requests"] or not all(r["faces"] for r in probe["requests"]):
            raise ValueError("The selected glyph had no observable Canvas text face on the requested page")
        result["selections"] = probe
        result["registrations"] = sorted({(f["registeredFamily"], f["weight"], f["style"],
                                           f["sourceSha256"], f["faceIndex"])
                                          for f in worker["fonts"]["loaded"]})
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    subs = parser.add_subparsers(dest="action", required=True)
    rust = subs.add_parser("isolated")
    rust.add_argument("--blocked-font", type=Path, action="append", default=[],
                      help="An existing private font that file-level isolation must deny (repeatable)")
    review_guard.add_revision_options(rust)
    build = rust.add_mutually_exclusive_group(required=True)
    build.add_argument("--binary", type=Path, help="Exact libtest executable from the review build")
    build.add_argument("--target-dir", type=Path)
    visual = subs.add_parser("visual")
    visual.add_argument("--document", required=True, help="Official font supply manifest document key")
    visual.add_argument("--part", required=True, type=Path)
    ref = visual.add_mutually_exclusive_group(required=True)
    ref.add_argument("--record", type=Path, help="Save an independently checked reference observation")
    ref.add_argument("--against", type=Path, help="Compare with a known-good observation")
    args = parser.parse_args()
    try:
        if args.action == "isolated":
            pins = review_guard.revisions(args)
            if args.target_dir:
                with review_guard.review_slot(args.target_dir, ROOT, pins):
                    isolated(args)
            else:
                review_guard.check_revisions(ROOT, pins)
                isolated(args)
                review_guard.check_revisions(ROOT, pins)
            return
        snapshot = json.dumps(observe(args.part, args.document), indent=2, sort_keys=True, ensure_ascii=False) + "\n"
        if args.record:
            with args.record.open("x", encoding="utf-8") as stream:
                stream.write(snapshot)
        elif read(args.against) != json.loads(snapshot):
            raise ValueError("Representative page observations differ; inspect supply, faces and page output")
        print("Representative page font observations checked.")
    except (OSError, ValueError, KeyError, TypeError, subprocess.SubprocessError) as exc:
        parser.exit(1, f"{exc}\n")


if __name__ == "__main__":
    main()
