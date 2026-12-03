"""raw 미달을 색상 경계 보정값으로 통과시키지 않는 검토 계약."""

import csv
import hashlib
import io
import json
import tempfile
import unittest
from contextlib import redirect_stdout
from pathlib import Path
from unittest.mock import patch

from PIL import Image, ImageDraw
from test_visual_sweep import SWEEP


class RawGateTests(unittest.TestCase):
    def test_summary_rounds_display_but_counts_exact_pixels(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            reference = Image.new("RGB", (600, 600), "white")
            for x in range(400):
                for y in range(300):
                    reference.putpixel((x, y), (0, 0, 0))
            reference.putpixel((500, 500), (0, 0, 0))
            different = reference.copy()
            different.putpixel((500, 500), (255, 255, 255))
            a, b, c = root / "a.png", root / "b.png", root / "c.png"
            reference.save(a)
            reference.save(b)
            different.save(c)
            output = io.StringIO()
            with redirect_stdout(output):
                result = SWEEP.write_silhouette_tsv([(1, a, b), (2, c, b)], root, "sample")
            summary = json.loads(output.getvalue().splitlines()[-1])
            self.assertEqual(summary["minimum"], "100.00")
            self.assertEqual(summary["exact100"], 1)
            self.assertEqual(result["metrics"][1]["silhouette_raw_unmatched_pixels"], 1)
            self.assertLess(result["metrics"][1]["silhouette_raw_match_percent"], 100.0)

    def test_explicit_linked_image_region_is_excluded_on_both_rasters(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            source, pdf_source = root / "source.hwp", root / "source.pdf"
            source.write_bytes(b"source document")
            pdf_source.write_bytes(b"independent print")
            sha = lambda path: hashlib.sha256(path.read_bytes()).hexdigest()
            evidence = {"kind": "linked-image-exclusions-v1", "dpi": 96,
                        "source": {"path": str(source), "sha256": sha(source)},
                        "pdf": {"path": str(pdf_source), "sha256": sha(pdf_source)},
                        "regions": [{"page": 1, "rect_px": [0, 0, 6, 6],
                                     "external_path": "external.gif", "control": "section0/para1/control0"}]}
            path = root / "evidence.json"
            path.write_text(json.dumps(evidence), encoding="utf-8")
            regions, record = SWEEP.load_linked_image_exclusions(path)
            rhwp, pdf = Image.new("RGB", (20, 20), "white"), Image.new("RGB", (20, 20), "white")
            rhwp.putpixel((2, 2), (0, 0, 0))
            rhwp.putpixel((10, 10), (0, 0, 0))
            pdf.putpixel((10, 10), (0, 0, 0))
            rhwp_path, pdf_path = root / "rhwp_001.png", root / "pdf-001.png"
            rhwp.save(rhwp_path)
            pdf.save(pdf_path)
            result = SWEEP.write_silhouette_tsv([(1, rhwp_path, pdf_path)], root, "linked",
                excluded_regions=regions, exclusion_evidence=record)
            self.assertEqual(result["metrics"][0]["silhouette_raw_match_percent"], 100.0)
            self.assertEqual(result["metrics"][0]["silhouette_content_union_pixels"], 1)
            self.assertEqual(result["metrics"][0]["excluded_rectangles_px"], [[0, 0, 6, 6]])
            self.assertEqual(result["pr_review_gate"]["status"], "not_evaluated")
            self.assertEqual(result["excluded_regions"]["sha256"], sha(path))
            with (root / "silhouette.tsv").open(encoding="utf-8") as stream:
                self.assertEqual(next(csv.DictReader(stream, delimiter="\t"))["excluded_linked_image_regions"], "1")
            tree = root / "render_tree_001.json"
            tree.write_text(json.dumps({"type": "Page", "children": [{"type": "Image", "pi": 1, "ci": 0,
                "bbox": {"x": 0, "y": 0, "w": 6, "h": 6}}]}), encoding="utf-8")
            SWEEP.validate_linked_image_regions([tree], evidence["regions"])

    def test_adjusted_score_cannot_rescue_raw_failure(self):
        gate = SWEEP.pr_review_gate([{
            "page": 130, "silhouette_raw_match_percent": 79.94718,
            "tolerant_content_match_percent": 99.10104,
        }])
        self.assertEqual(gate["status"], "re_review_required")
        self.assertEqual(gate["metric"], "silhouette_raw_match_percent")
        self.assertIn("79.94718", SWEEP.review_gate_reason(gate))

    def test_exactly_ninety_raw_passes(self):
        gate = SWEEP.pr_review_gate([{
            "page": 1, "silhouette_raw_match_percent": 90.0,
            "tolerant_content_match_percent": 99.0,
        }])
        self.assertEqual(gate["status"], "passed")

    def test_adjusted_only_is_unmeasured(self):
        gate = SWEEP.pr_review_gate([{
            "page": 1, "tolerant_content_match_percent": 100.0,
        }])
        self.assertEqual(gate["status"], "re_review_required")
        self.assertEqual(gate["unavailable_metric_pages"], [1])

    def test_threshold_boundary_is_diagnostic_in_tsv_and_labels(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            native, pdf = root / "rhwp_001.png", root / "pdf-001.png"
            Image.new("RGB", (8, 8), (231, 231, 231)).save(native)
            Image.new("RGB", (8, 8), (233, 233, 233)).save(pdf)
            result = SWEEP.write_silhouette_tsv([(1, native, pdf)], root, "boundary")
            with (root / "silhouette.tsv").open(encoding="utf-8") as stream:
                row = next(csv.DictReader(stream, delimiter="\t"))
            self.assertEqual(float(row["tolerant_content_match_percent"]), 100.0)
            self.assertEqual(float(row["silhouette_raw_match_percent"]), 0.0)
            self.assertEqual(row["below_90"], "1")
            self.assertEqual(result["pr_review_gate"]["status"], "re_review_required")
            labels = SWEEP.review_comment_lines(result["metrics"][0])
            self.assertEqual(labels, [
                "판정값 raw 실루엣(2px 이웃) = 0.00%.",
                "진단용 색상 경계 보정 = 100.00% · 보정 64픽셀 · 남은 불일치 0픽셀",
            ])

    def test_overlay_footer_reports_boundary_and_missing_content_separately(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            native, pdf = root / "rhwp_001.png", root / "pdf-001.png"
            native_image = Image.new("RGB", (400, 40), "white")
            pdf_image = native_image.copy()
            ImageDraw.Draw(native_image).rectangle((10, 10, 17, 17), fill=(239, 239, 239))
            ImageDraw.Draw(pdf_image).rectangle((10, 10, 17, 17), fill=(231, 231, 231))
            ImageDraw.Draw(pdf_image).rectangle((40, 10, 47, 17), fill=(231, 231, 231))
            native_image.save(native)
            pdf_image.save(pdf)
            with patch.object(SWEEP, "draw_label_block", wraps=SWEEP.draw_label_block) as draw_label:
                overlay = SWEEP.make_overlay_page(
                    native, pdf, root / "overlay_001.png", "boundary", 0, pixel_diff_threshold=32
                )
            footer = " ".join(draw_label.call_args.args[2])
            result = SWEEP.write_silhouette_tsv([(1, native, pdf)], root, "boundary")
            with (root / "silhouette.tsv").open(encoding="utf-8") as stream:
                row = next(csv.DictReader(stream, delimiter="\t"))
            self.assertIn("회색=RGB 허용 범위", footer)
            self.assertIn(f"판정값 raw 실루엣(2px 이웃) = {row['silhouette_raw_match_percent']}%", footer)
            self.assertIn("진단용 색상 경계 보정 = 50.00% · 보정 64픽셀 · 남은 불일치 64픽셀", footer)
            self.assertEqual(result["metrics"][0]["silhouette_raw_match_percent"],
                             overlay["silhouette_raw_match_percent"])

    def test_rounded_tsv_does_not_change_precise_metrics_or_gate(self):
        cases = [
            (1, {"silhouette_raw_match_percent": 89.99911,
                 "tolerant_content_match_percent": 99.99911,
                 "silhouette_boundary_reconciled_pixels": 1}, {"page": 1}),
            (2, {"silhouette_raw_match_percent": 99.99911,
                 "tolerant_content_match_percent": 100.0,
                 "silhouette_boundary_reconciled_pixels": 1}, {"page": 2}),
        ]
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            pairs = [(1, root / "a", root / "b"), (2, root / "c", root / "d")]
            for _, rhwp, pdf in pairs:
                rhwp.write_bytes(b"rhwp")
                pdf.write_bytes(b"pdf")
            for (page, details, _), (_, rhwp, pdf) in zip(cases, pairs):
                cases[page - 1] = (page, details, {
                    "page": page,
                    "rhwp_sha256": SWEEP.sha256_file(rhwp),
                    "pdf_sha256": SWEEP.sha256_file(pdf),
                })
            with patch.object(SWEEP, "ordered_page_map", return_value=iter(cases)):
                manifest = SWEEP.write_silhouette_tsv(pairs, root, "rounding")
            with (root / "silhouette.tsv").open(encoding="utf-8") as stream:
                rows = list(csv.DictReader(stream, delimiter="\t"))
            self.assertEqual(rows[0]["silhouette_raw_match_percent"], "90.00")
            self.assertEqual(rows[0]["below_90"], "1")
            self.assertEqual(rows[1]["silhouette_raw_match_percent"], "100.00")
            self.assertEqual(manifest["metrics"][0]["silhouette_raw_match_percent"], 89.99911)
            self.assertEqual(manifest["metrics"][1]["silhouette_raw_match_percent"], 99.99911)
            self.assertEqual(manifest["pr_review_gate"]["status"], "re_review_required")


if __name__ == "__main__":
    unittest.main()
