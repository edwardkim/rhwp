"""Print 등록 패치가 독립 Git 커밋의 검증 결과만 추가하는지 확인한다."""

import copy
import hashlib
import json
from pathlib import Path
import subprocess
import tempfile
import unittest
from unittest.mock import patch

from tools.oracle_public import register_print_receipt as register
from tools.oracle_public.print_source_changes import git
from tools.oracle_public.verify_print_receipt_index import INDEX


class RegisterPrintTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root = Path(self.tmp.name)
        git(self.root, "init", "-q")
        git(self.root, "config", "user.name", "Fixture")
        git(self.root, "config", "user.email", "fixture@example.invalid")
        self.index = self.root / INDEX
        self.index.parent.mkdir(parents=True)
        self.index.write_text('{"schema_version":1,"receipts":[]}\n')
        self.source = self.root / "sample.hwpx"
        self.source.write_bytes(b"recorded input")
        pdf = self.root / "sample.pdf"
        pdf.write_bytes(b"recorded PDF bytes")
        sha = hashlib.sha256(pdf.read_bytes()).hexdigest()
        fields = {"job_id": "job", "engine": "2020", "hancom_version": "11.0.0.9172",
                  "pdf_print_method": 0, "pdf_output_mode": "hancom2020_pdf_driver_one_up",
                  "input_preprocess": "none", "pdf_page_count": 2}
        origin = {"kind": "MCP Print", "job_id": "job", "engine": "2020", "request_options": {},
                  "print_result": dict(fields, bytes=pdf.stat().st_size),
                  "download_result": dict(fields, size=pdf.stat().st_size, sha256=sha)}
        self.row = {"input": self.source.name, "input_sha256": hashlib.sha256(self.source.read_bytes()).hexdigest(),
                    "pdf": pdf.name, "pdf_sha256": sha, "origin": origin}
        self.receipt = self.root / "receipt.json"
        self.store(self.row)
        self.commit = self.save()

    def store(self, *rows):
        self.receipt.write_text(json.dumps({"cases": rows}))

    def save(self):
        git(self.root, "add", "-A")
        git(self.root, "commit", "-qm", "input")
        return git(self.root, "rev-parse", "HEAD").decode().strip()

    def propose(self, commit):
        return register.registration_patch(self.root, commit, self.receipt.name)

    def test_verified_patch_applies_once_and_uses_stored_bytes(self):
        with patch.object(register, "pdf_pages", return_value=2):
            self.source.write_bytes(b"uncommitted")
            change = self.propose(self.commit)
            self.assertEqual(change, self.propose(self.commit))
            self.assertFalse(json.loads(self.index.read_bytes())["receipts"])
            subprocess.run(["git", "apply", "-"], cwd=self.root, input=change.encode(), check=True)
            self.source.write_bytes(b"recorded input")
            self.assertEqual(self.propose(self.save()), "")
            entry, = json.loads(self.index.read_bytes())["receipts"]
            self.assertEqual(entry["sha256"], hashlib.sha256(self.receipt.read_bytes()).hexdigest())

    def test_mismatch_or_unproven_print_yields_no_index_changes(self):
        original = self.index.read_bytes()
        cases = [dict(self.row, pdf_sha256="0" * 64), dict(self.row, input_sha256="0" * 64)]
        other = copy.deepcopy(self.row)
        other["origin"]["download_result"]["job_id"] = "other"
        cases.append(other)
        for changed in cases:
            self.store(changed)
            with self.subTest(row=changed), self.assertRaises(ValueError):
                self.propose(self.save())
        with patch.object(register, "pdf_pages", return_value=1), self.assertRaises(ValueError):
            self.propose(self.commit)
        self.assertEqual(self.index.read_bytes(), original)
