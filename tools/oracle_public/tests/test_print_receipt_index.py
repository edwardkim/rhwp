"""공개 영수증 색인에서 원문과 그 출처를 찾는 계약."""

import hashlib
import json
import subprocess
import tempfile
import unittest
from pathlib import Path

from tools.oracle_public.plan_print_sources import classify, commit_reader
from tools.oracle_public.print_source_changes import plan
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

    def test_terminal_result_locations_preserve_input_preprocessing(self):
        from tools.oracle_public.terminal_print_pairs import terminal_pairs

        job = "01234567-89ab-cdef-0123-456789abcdef"
        result = {"job_id": job, "status": "success", "format": "pdf", "input_preprocess": "scripts_disabled"}
        direct = dict(self.row, print_job_id=job, print_result=result)
        aliases = {"input_path": self.row["input"], "pdf_path": self.row["pdf"],
                   "input_sha256": self.row["input_sha256"], "pdf_sha256": self.row["pdf_sha256"],
                   "job_id": job, "result": result}
        self.entry["format"] = "mcp-print-terminal-pairs-v1"
        for body in (direct, {"outputs": [aliases]}, {"records": [direct]}):
            with self.subTest(body=body):
                self.store(body)
                self.assertEqual(self.verify(self.entry), [{**self.entry, "records": 1}])
                self.assertEqual(terminal_pairs(body), [dict(self.row, job_id=job, print_result=result)])

    def test_terminal_result_requires_unambiguous_paths_and_matching_unique_jobs(self):
        self.entry["format"] = "mcp-print-terminal-pairs-v1"
        job = "01234567-89ab-cdef-0123-456789abcdef"
        result = {"job_id": job, "status": "success", "format": "pdf"}
        row = dict(self.row, job_id=job, result=result)
        second_job = "11111111-89ab-cdef-0123-456789abcdef"
        for invalid in (
            [], {"records": []}, {"records": [None]}, {"records": [row], "outputs": [row]},
            dict(row, outputs=[row]), {"outputs": [dict(row, records=[row])]},
            dict(row, print_job_id=job), dict(row, print_result=result), dict(row, input_path="a.hwp"),
            {k: v for k, v in row.items() if k != "pdf"}, dict(row, input="../a.hwp"),
            dict(row, input="C:/a.hwp"), dict(row, pdf_sha256=""), dict(row, job_id=second_job),
            dict(row, status="failed"), dict(row, result=dict(result, status="failed")),
            dict(row, result=dict(result, format="hwpx")), dict(row, result=None),
            {"records": [row, dict(row, input="other.hwp")]},
            {"records": [row, dict(row, job_id=second_job, result=dict(result, job_id=second_job))]},
        ):
            with self.subTest(invalid=invalid), self.assertRaises(ValueError):
                self.store(invalid)
                self.verify(self.entry)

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


    def test_changed_sources_are_classified_from_the_tested_commits(self):
        def git(*args):
            return subprocess.check_output(["git", "-C", str(self.root), *args], stderr=subprocess.PIPE)

        def commit(message):
            git("add", ".")
            git("-c", "user.name=Test", "-c", "user.email=test@example.org", "commit", "-qm", message)
            return git("rev-parse", "HEAD").decode().strip()

        git("init", "-q")
        for name in ("samples", "pdf"):
            (self.root / name).mkdir()
        (self.root / "samples/stale.hwp").write_bytes(b"before")
        (self.root / "samples/remove.hwp").write_bytes(b"removed")
        base = commit("base")
        contents = b"printed input"
        input_sha = hashlib.sha256(contents).hexdigest()
        pdf = b"%PDF-evidence-fixture"
        pdf_sha = hashlib.sha256(pdf).hexdigest()
        origin = {"kind": "MCP Print", "engine": "2020", "job_id": "print-job",
                  "print_result": {"engine": "2020", "hancom_version": "11.0.0.9136",
                                   "pdf_print_method": 0, "preprocess": None,
                                   "pdf_output_mode": "hancom2020_pdf_driver_one_up"}}
        rows = []
        for name in ("reuse", "missing", "ambiguous", "unverified", "new", "stale"):
            path = f"samples/{name}.hwp"
            (self.root / path).write_bytes(contents)
            if name == "new":
                continue
            pdf_path = f"pdf/{name}.pdf"
            if name != "missing":
                (self.root / pdf_path).write_bytes(pdf)
            old_sha = hashlib.sha256(b"before").hexdigest()
            rows.append({"input": path, "input_sha256": old_sha if name == "stale" else input_sha,
                         "pdf": pdf_path, "pdf_sha256": pdf_sha,
                         "origin": None if name == "unverified" else origin})
            if name == "ambiguous":
                other = f"pdf/{name}-other.pdf"
                (self.root / other).write_bytes(pdf)
                rows.append(dict(rows[-1], pdf=other))
        (self.root / "samples/remove.hwp").unlink()
        (self.root / "samples/link.hwp").symlink_to("reuse.hwp")
        self.store({"cases": rows})
        self.verify(self.entry)
        head = commit("head")
        (self.root / "pdf/reuse.pdf").write_bytes(b"uncommitted replacement")
        self.receipt.write_text("dirty worktree")
        read = commit_reader(self.root, head)
        changes = plan(self.root, base, head)
        result = classify(changes, read)
        self.assertEqual(result, classify(changes, read))
        same = {row['path']: row for row in classify(changes, read, '2020')['changes']}
        other = {row['path']: row for row in classify(changes, read, '2024')['changes']}
        self.assertEqual(same['samples/reuse.hwp']['decision'], 'reuse')
        self.assertEqual(other['samples/reuse.hwp']['requested_profile'], {'target': 'pdf', 'engine': '2024'})
        self.assertEqual(other['samples/reuse.hwp']['reason'], 'requested_profile_changed')
        self.assertEqual(other['samples/unverified.hwp']['decision'], 'hold')
        self.assertEqual(other['samples/missing.hwp']['reason'], 'indexed_reference_unverified')
        review = other['samples/new.hwp']
        self.assertEqual(review['source_sha256'], input_sha)
        self.assertEqual(review['scope_review'], {'transfer': 'source_and_worker_approval_required',
                                                'publication': 'source_publication_rights_required'})
        self.assertNotIn('scope_review', same['samples/reuse.hwp'])
        def inspect(source):
            if source == 'samples/reuse.hwp':
                raise RuntimeError('rhwp info failed')
            return 'hancom-office-2024', '2024'
        guarded = {row['path']: row for row in classify(changes, read, '2020', inspect)['changes']}
        self.assertEqual(guarded['samples/reuse.hwp']['reason'], 'saved_version_unreadable')
        self.assertEqual(guarded['samples/new.hwp']['reason'], 'saved_profile_mismatch')
        self.assertEqual(classify(plan(self.root, head, head), read)["changes"], [])
        self.assertEqual(result["decisions"], {"reuse": 1, "needs_print": 2, "hold": 5})
        by_path = {row["path"]: row for row in result["changes"]}
        self.assertEqual(by_path["samples/reuse.hwp"]["pdf_sha256"], pdf_sha)
        self.assertEqual(by_path["samples/stale.hwp"]["reason"], "source_hash_changed")
        self.assertEqual(by_path["samples/missing.hwp"]["reason"], "indexed_reference_unverified")
        self.assertEqual(by_path["samples/ambiguous.hwp"]["reason"], "conflicting_verified_references")
        self.assertEqual(by_path["samples/remove.hwp"]["reason"], "removed")
        self.assertEqual(by_path["samples/link.hwp"]["reason"], "not_regular_file")
