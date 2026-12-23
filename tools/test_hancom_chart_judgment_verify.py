"""관계형 검사. #5447 원장과 한컴 편집창 판독의 누락·오연결을 검출한다.

기록 2026-12-24 03:02 KST. 조판 출력의 픽셀 기준을 추가하지 않는다.
실측 근거는 mydocs/working/assets/issue5447/screens.json과 두 표본 원장이다.
"""
import json
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

if __package__:
    from . import hancom_chart_editor_verify as editor
    from . import hancom_chart_judgment_verify as judgment
else:
    import hancom_chart_editor_verify as editor
    import hancom_chart_judgment_verify as judgment

ROOT = Path(__file__).resolve().parents[1]


def ledger(issue=5652):
    return json.loads((ROOT / f"samples/issue{issue}/MANIFEST.json").read_text(encoding="utf-8"))


class PrintLedgerTests(unittest.TestCase):
    def test_both_editions_have_matching_files_and_verdicts(self):
        for issue in (5447, 5652):
            for edition in ("current", "2022"):
                with self.subTest(issue=issue, edition=edition):
                    book = judgment.select_edition(ledger(issue), edition)
                    report = judgment.Report()
                    judgment.verify_files(book["entries"], ROOT, report)
                    judgment.verify_verdicts(book, {}, report)
                    judgment.verify_invariants(book, {}, report)
                    self.assertEqual(report.failures, [])

    def test_matching_spike_and_engine_charts_in_both_editions(self):
        for edition in ("current", "2022"):
            spike = judgment.select_edition(ledger(5447), edition)
            engine = judgment.select_edition(ledger(), edition)
            originals = {e["name"]: e for e in spike["entries"]}
            for entry in engine["entries"]:
                with self.subTest(edition=edition, name=entry["name"]):
                    original = originals[entry["name"]]
                    self.assertEqual(entry["raster"], original["raster"])
                    self.assertEqual(entry["verdict"], original["verdict"])

    def test_archived_raster_cannot_fall_back_to_current(self):
        book = ledger()
        del book["entries"][0]["archive_2022"]["raster"]
        with self.assertRaises(KeyError):
            judgment.select_edition(book, "2022")

    def test_replacing_pdf_and_digest_together_is_detected(self):
        book = ledger()
        entry = book["entries"][0]
        entry.update(entry["archive_2022"])
        with self.assertRaisesRegex(ValueError, "경로"):
            judgment.select_edition(book, "current")

    def test_wrong_raster_fails_even_with_the_right_geometry(self):
        entry = ledger()["entries"][0]
        key = "pymupdf_144dpi_rgb_sha256"
        old = entry["archive_2022"]["raster"]

        def archived_pixels(pdf, dpi):
            return old[key], old["width"], old["height"], old["pages"]

        report = judgment.Report()
        with patch.dict(judgment.RASTERIZERS, {"pymupdf": (key, archived_pixels)}):
            judgment.verify_raster([entry], ROOT, report, "pymupdf", 144)
        self.assertEqual(len(report.failures), 1)
        self.assertIn("래스터", report.failures[0])

    def test_duplicate_and_missing_records(self):
        book = ledger()
        entries = book["entries"]
        entries[1] = entries[0]
        with self.assertRaises(ValueError):
            judgment.select_edition(book, "current")
        entries.pop()
        with self.assertRaises(ValueError):
            judgment.select_edition(book, "current")


class EditorEvidenceTests(unittest.TestCase):
    def test_engine_and_studio_records(self):
        self.assertEqual(editor.verify_editor(ledger(), ROOT), (32, 25))

    def test_fifth_row_is_not_limited_by_the_formula(self):
        entry = next(e for e in ledger()["entries"] if e["name"] == "묶은세로막대형-행추가.hwpx")
        xml = editor.chart_xml(ROOT / entry["original_path"])
        self.assertIn(b"$A$2:$A$5", xml)
        grid = editor.data_grid(xml)
        self.assertEqual(len(grid) - 1, 5)
        self.assertEqual(grid[-1], ["추가항목", "45", "44", "43"])

    def test_missing_point_and_duplicate_index(self):
        entry = next(e for e in ledger()["entries"] if e["name"] == "묶은세로막대형-행추가.hwp")
        xml = editor.chart_xml(ROOT / entry["original_path"])
        with self.assertRaisesRegex(ValueError, "점 개수"):
            editor.data_grid(xml.replace(b'ptCount val="5"', b'ptCount val="4"', 1))
        with self.assertRaisesRegex(ValueError, "점 번호"):
            editor.data_grid(xml.replace(b'pt idx="4"', b'pt idx="3"', 1))

    def test_truncated_grid(self):
        book = ledger()
        target = next(e for e in book["entries"] if e["variant"] == "행추가")
        target["editor_observation"]["screen"] = "standard.png"
        with self.assertRaisesRegex(ValueError, "표제·데이터"):
            editor.verify_editor(book, ROOT)

    def test_corrupt_screenshot(self):
        book = ledger()
        observations = json.loads((ROOT / book["editor_evidence"]["path"]).read_text(encoding="utf-8"))
        observations["screens"]["standard.png"]["sha256"] = "0" * 64
        with patch.object(editor.json, "loads", return_value=observations):
            with self.assertRaisesRegex(ValueError, "standard.png.*SHA-256"):
                editor.verify_editor(book, ROOT)

    def test_studio_saved_once_only(self):
        book = ledger()
        del book["entries"][1]["editor_observation"]["studio"]["resaved_chart_sha256"]
        with self.assertRaisesRegex(ValueError, "resaved_chart_sha256"):
            editor.verify_editor(book, ROOT)

    def test_missing_local_files_are_not_replaced_by_recorded_hashes(self):
        with tempfile.TemporaryDirectory() as directory, self.assertRaisesRegex(ValueError, "saved"):
            editor.verify_editor(ledger(), ROOT, Path(directory))


if __name__ == "__main__":
    unittest.main()
