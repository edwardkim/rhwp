"""공개 영수증 색인에서 원문과 그 출처를 찾는 계약."""

import hashlib
import json
import tempfile
import unittest
from pathlib import Path

from tools.oracle_public.verify_print_receipt_index import INDEX, verify_index


class ReceiptIndexTests(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name)
        (self.root / INDEX).parent.mkdir(parents=True)
        self.receipt = self.root / "receipt.json"
        self.row = {"input": "samples/a.hwp", "pdf": "pdf/a.pdf",
                    "input_sha256": "a" * 64, "pdf_sha256": "b" * 64}
        self.entry = {"path": "receipt.json", "format": "cases-v1"}
        self.store({"cases": [self.row]})

    def store(self, body):
        raw = json.dumps(body).encode()
        self.receipt.write_bytes(raw)
        self.entry["sha256"] = hashlib.sha256(raw).hexdigest()

    def verify(self, *entries):
        (self.root / INDEX).write_text(json.dumps({"schema_version": 1, "receipts": list(entries)}))
        return verify_index(self.root)

    def test_registered_files(self):
        root = Path(__file__).resolve().parents[3]
        self.assertTrue(verify_index(root))

    def test_discovery_does_not_require_original_or_assert_print_verification(self):
        self.assertEqual(self.verify(self.entry), [{**self.entry, "records": 1}])
        self.entry["format"] = "mcp-print-references-v1"
        self.store({"records": [dict(self.row, input_preprocess="scripts_disabled")], "count": 1})
        self.assertEqual(self.verify(self.entry), [{**self.entry, "records": 1}])

    def test_execution_list_keeps_the_original_rows_and_field_names(self):
        self.entry["format"] = "mcp-print-execution-list-v1"
        row = dict(self.row, pdf_page_count=1, bytes=1024, input_preprocess="scripts_disabled")
        self.store([row])
        self.assertEqual(self.verify(self.entry), [{**self.entry, "records": 1}])
        for invalid in ({"records": [row]}, [], [row, row], [dict(row, pdf_sha256="")],
                        [dict(row, bytes=False)], [dict(row, pdf_page_count=0)]):
            with self.subTest(invalid=invalid), self.assertRaises(ValueError):
                self.store(invalid)
                self.verify(self.entry)
        self.store([row])
        for fmt in ("cases-v1", "mcp-print-references-v1"):
            with self.subTest(fmt=fmt), self.assertRaises(ValueError):
                self.verify(dict(self.entry, format=fmt))

    def test_rejects_wrong_digest_schema_paths_and_duplicates(self):
        for changes in ({"path": "../receipt.json"}, {"path": "/receipt.json"},
                        {"sha256": "c" * 64}, {"sha256": None}, {"format": "unknown"},
                        {"format": "mcp-print-references-v1"}):
            with self.subTest(changes=changes), self.assertRaises(ValueError):
                self.verify(dict(self.entry, **changes))
        with self.assertRaises(ValueError):
            self.verify(self.entry, self.entry)
        self.store({"cases": [self.row, self.row]})
        with self.assertRaises(ValueError):
            self.verify(self.entry)

    def test_rejects_missing_pair_identity_or_inconsistent_count(self):
        self.entry["format"] = "mcp-print-references-v1"
        for row, count in ((self.row, 2), (dict(self.row, input_sha256=""), 1),
                           (dict(self.row, pdf="../file.pdf"), 1)):
            self.store({"records": [row], "count": count})
            with self.assertRaises(ValueError):
                self.verify(self.entry)
