"""관계형 검사. 서로 다른 호환 세대, 해시와 쪽 순서가 섞이지 않아야 한다.

근거는 #10461의 HWP와 2024 한컴 Print 대조 및 Direct PDF CLI의 pageResults다.
"""
import copy
import json
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

from scripts import visual_sweep_direct_pdf as direct


class PrintConditionsTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.datasets = json.loads(direct.MANIFEST.read_text(encoding="utf-8"))["datasets"]

    def test_handbook_has_a_verified_generation(self):
        source = "40d6d05eac4d55bdc4b0c62c42d93af104d5123b447581246f36fd15de7bd46f"
        reference = "3cdf329004cffad0ebacd122586e5e1702aff36b3015cbcb401d038857019593"
        identity, count = direct.print_conditions(self.datasets, source, reference)
        self.assertEqual((identity["compat"], count), ("2024", 383))
        with self.assertRaises(ValueError):
            direct.print_conditions(self.datasets, source, direct.handbook.PDF_SHA)

    def test_inconsistent_pair_is_rejected(self):
        row = self.datasets[0]
        source, reference = row["input"]["sha256"], row["reference_pdf"]["sha256"]
        pair = [r for r in self.datasets if r["input"]["sha256"] == source
                and r["reference_pdf"]["sha256"] == reference]
        for key, value in (("compat", "unknown"), ("dpi", 72), ("radius_px", 0),
                           ("profile", "screen"), ("input_sha256", reference)):
            with self.subTest(key=key):
                rows = copy.deepcopy(pair)
                rows[0]["identity"][key] = value
                with self.assertRaises(ValueError):
                    direct.print_conditions(rows, source, reference)
        with self.assertRaises(ValueError):
            direct.print_conditions([row, row], source, reference)

    def test_export_uses_verified_options_before_rasterizing(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            out = root / "output"
            binary, source, reference = (root / name for name in ("rhwp", "doc", "print"))
            for path in (binary, source, reference):
                path.write_bytes(path.name.encode())
            for generation in ("2022", "2024"):
                options = {"compat": generation, "profile": "print", "dpi": 96}
                with (patch.object(direct, "print_conditions", return_value=(options, 2)),
                      patch.object(direct.subprocess, "run") as run):
                    run.return_value.stdout = b'{"backend":"svg","format":"pdf"}'
                    with self.assertRaises(ValueError):
                        direct.compare(binary, source, reference, out / generation)
                    run.assert_called_once()
                    command = run.call_args.args[0]
                    for flag, value in (("--compat", generation), ("--profile", "print"),
                                        ("--backend", "direct"), ("--raster-dpi", "144")):
                        self.assertEqual(command[command.index(flag) + 1], value)
                    with self.assertRaises(FileExistsError):
                        direct.compare(binary, source, reference, out / generation)
                    run.assert_called_once()


class ExportTest(unittest.TestCase):
    def test_complete_page_mapping_is_required(self):
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory) / "direct.pdf"
            output.write_bytes(b"PDF")
            source = Path(directory) / "document.hwp"
            report = dict(source=str(source), format="pdf", backend="direct", output=str(output), bytes=3,
                          exportStatus="complete", pageCount=2, renderedCount=2, requestedCount=2,
                          pageResults=[dict(sourcePage=i, outputPage=i, status="rendered") for i in range(2)])
            direct.verify_export(report, source, output, 2)
            pages = report["pageResults"]
            for change in (dict(exportStatus="partial"), dict(renderedCount=1),
                           dict(pageResults=pages[::-1]), dict(pageResults=[pages[0]] * 2),
                           dict(pageResults=pages[:1]), dict(source="other.hwp"), dict(bytes=0)):
                with self.subTest(change=change), self.assertRaises(ValueError):
                    direct.verify_export({**report, **change}, source, output, 2)
