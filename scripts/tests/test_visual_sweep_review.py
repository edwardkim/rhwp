"""수치 판정 계약. 공개 실물 측정과 역할별 보호 전쪽 검증은 따로 수행한다."""
import csv
import hashlib
import json
import tempfile
import unittest
from decimal import Decimal
from pathlib import Path
from unittest.mock import patch

from scripts import visual_sweep_review as review


class ReviewBoundaryTests(unittest.TestCase):
    def verdict(self, raw, shown, base, floor="90.00", completed=False):
        return review.page_failures(*map(Decimal, (raw, shown, base, floor)), completed)

    def test_precise_minimum_is_independent_of_the_displayed_score(self):
        self.assertEqual(self.verdict("89.99999", "90.00", "90"), ["raw_below_90"])
        self.assertEqual(self.verdict("90", "90.00", "90"), [])

    def test_devel_threshold_uses_precise_percentage_points(self):
        self.assertEqual(self.verdict("97", "97.00", "99"), [])
        self.assertEqual(self.verdict("96.99999", "97.00", "99"), ["devel_drop_over_2pp"])

    def test_completed_pages_use_displayed_98(self):
        self.assertEqual(self.verdict("97.99999", "98.00", "98", completed=True), [])
        self.assertEqual(self.verdict("97.99", "97.99", "98", completed=True), ["completed_page_below_98"])

    def test_displayed_protected_floor_is_independent_of_devel_allowance(self):
        self.assertEqual(self.verdict("99.98999", "99.99", "100", "100.00"), ["below_protected_display"])
        self.assertEqual(self.verdict("99.99999", "100.00", "100", "100.00"), [])

    def test_real_official_catalog_covers_all_registered_rows(self):
        data = review.catalog(review.ROOT)
        manifest = json.loads((review.ROOT / review.handbook.BASELINE_MANIFEST).read_text())
        self.assertEqual(sum(len(scores) for _, scores in data.values()), manifest["row_count"])
        self.assertEqual(set(k[-1] for k in data), {"native", "wasm"})


class ProtectedEvidenceTests(unittest.TestCase):
    base_sha = "a" * 40
    head_sha = "b" * 40
    doc = "example-document"

    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root = Path(self.tmp.name)
        self.base = self.root / "base"
        self.head = self.root / "head"
        def fixture(name):
            file = self.root / name
            file.write_text(name)
            return {"path": str(file), "sha256": review.handbook.sha(file)}
        self.input = fixture("input.hwp")
        self.pdf = fixture("independent.pdf")
        self.font = fixture("normal.ttf")
        self.output = fixture("output.png")
        self.reference = fixture("independent.png")
        note = fixture("signed-review.md")
        self.key = (self.input["sha256"], self.pdf["sha256"], "2022", "native")
        fonts = self.root / "mydocs/verification/protected-font-supply/manifest.json"
        fonts.parent.mkdir(parents=True)
        fonts.write_text(json.dumps({"font_sets": {"set": {"files": [dict(filename="normal.ttf", sha256=self.font["sha256"])]}},
                                     "documents": [{"key": "example", "input": self.input, "reference_pdf": self.pdf,
                                                    "dpi": 96, "page_count": 1, "compat": "2022",
                                                    "backends": {"native": {"font_set": "set"}}}]}))
        patcher = patch.object(review.review_font_preflight, "ROOT", self.root)
        patcher.start()
        self.addCleanup(patcher.stop)
        self.record = {"devel_sha": self.base_sha, "candidate_sha": self.head_sha,
                       "reviewer": "review-fixture", "completed_pages": [], "approved_font_floors": []}
        self.approval = {"document_id": self.doc, "backend": "native", "page": 1,
                         "devel_png_sha256": self.output["sha256"], "candidate_png_sha256": self.output["sha256"],
                         "devel_probe": str(self.base), "candidate_probe": str(self.head),
                         "evidence": note["path"], "evidence_sha256": note["sha256"]}
        for directory, revision in ((self.base, self.base_sha), (self.head, self.head_sha)):
            directory.mkdir()
            self.dataset(directory, revision)
            selection = directory / "native-png/0/typeface-selection.json"
            selection.parent.mkdir(parents=True)
            selection.write_text(json.dumps({"pages": [0], "nativeFontSupply": {"localFallbacks": {
                "state": "complete", "droppedObservations": 0, "records": [{"resolved": "fixture"}]}}}))

    def dataset(self, directory, revision, raw="99.99", digest=None):
        tsv = directory / "silhouette.tsv"
        with tsv.open("w", newline="") as stream:
            writer = csv.DictWriter(stream, fieldnames=["page", review.METRIC], delimiter="\t")
            writer.writeheader()
            writer.writerow({"page": 1, review.METRIC: f"{float(raw):.2f}"})
        evidence = {"run_state": "complete", "missing_pages": [], "completed_pages": [1], "requested_pages": [1],
                    "dpi": 96, "radius_px": 2, "silhouette_method": review.handbook.METHOD, "color_tolerance": 32,
                    "pr_review_gate": {"document_page_counts": {"rhwp": 1, "pdf": 1}},
                    "provenance": {"git_head": revision, "hwp": self.input, "pdf": self.pdf,
                                   "layout_generation": "2022", "raster_backend": "native-skia", "comparison_profile": "print",
                                   "pdf_rasterizer": {"policy": review.handbook.POLICY}, "image_decoding": {},
                                   "font_supply": {"mode": "direct", "source": "fixture", "files": [self.font]},
                                   "rhwp_binary": {"sha256": "1"*64}, "print_png_rgb555": False},
                    "tsv_sha256": hashlib.sha256(tsv.read_bytes()).hexdigest(),
                    "metrics": [{"page": 1, review.METRIC: raw}],
                    "inputs": [{"page": 1, "rhwp_png": self.output["path"], "pdf_png": self.reference["path"],
                                "rhwp_sha256": digest or self.output["sha256"], "pdf_sha256": self.reference["sha256"]}]}
        (directory / "silhouette_manifest.json").write_text(json.dumps(evidence))

    def report(self):
        with patch.object(review, "catalog", return_value={self.key: (self.doc, {1: Decimal("100.00")})}):
            return review.review(self.root, self.base, self.head, self.base_sha, self.head_sha, self.record)

    def test_environment_floor_requires_approval_bound_to_page_and_both_shas(self):
        self.assertEqual(self.report()["status"], "re_review_required")
        self.record["approved_font_floors"] = [self.approval]
        self.assertEqual(self.report()["status"], "numeric_checks_passed")
        self.dataset(self.head, self.head_sha, digest="9"*64)
        with self.assertRaisesRegex(ValueError, "unbound"):
            self.report()

    def test_environment_floor_cannot_override_decline_or_lower_raw_gate(self):
        self.record["approved_font_floors"] = [self.approval]
        self.dataset(self.head, self.head_sha, raw="89.999")
        self.assertEqual(set(self.report()["failures"][0]["reasons"]),
                         {"below_protected_display", "raw_below_90", "devel_drop_over_2pp"})

    def test_resume_partial_manifests_do_not_count_as_a_second_document(self):
        part = self.head / "silhouette-parts" / "p0001-0001"
        part.mkdir(parents=True)
        self.dataset(part, self.head_sha)
        self.assertEqual(self.report()["pages"], 1)

    def test_missing_dataset_and_replaced_tsv_are_blocked(self):
        file = self.head / "silhouette.tsv"
        file.write_text(file.read_text() + "\n")
        with self.assertRaisesRegex(ValueError, "TSV hash"):
            self.report()
        (self.head / "silhouette_manifest.json").unlink()
        with self.assertRaisesRegex(ValueError, "missing protected"):
            self.report()

    def test_incompatible_environment_is_unverified_before_any_exception(self):
        self.record["approved_font_floors"] = [self.approval]
        file = self.head / "silhouette_manifest.json"
        evidence = json.loads(file.read_text())
        evidence["color_tolerance"] = 8
        file.write_text(json.dumps(evidence))
        with self.assertRaisesRegex(ValueError, "environment mismatch"):
            self.report()

    def test_missing_page_selection_blocks_identically_absent_environments(self):
        self.record["approved_font_floors"] = [self.approval]
        (self.base / "native-png/0/typeface-selection.json").unlink()
        with self.assertRaises(FileNotFoundError):
            self.report()

    def test_missing_or_replaced_evidence_bytes_block_an_exception(self):
        self.record["approved_font_floors"] = [self.approval]
        for path in (self.pdf["path"], self.reference["path"], self.font["path"], self.approval["evidence"]):
            file = Path(path)
            original = file.read_bytes()
            with self.subTest(path=path):
                file.write_bytes(b"changed")
                with self.assertRaises(ValueError):
                    self.report()
                file.write_bytes(original)

    def test_missing_supplied_font_digest_is_invalid_even_on_both_sides(self):
        self.font["sha256"] = None
        for directory, rev in ((self.base, self.base_sha), (self.head, self.head_sha)):
            self.dataset(directory, rev)
        with self.assertRaisesRegex(ValueError, "lacks a digest"):
            self.report()
