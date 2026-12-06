"""Print 갱신의 다운로드 검증과 독립 감사 사이의 파일 계약."""

import copy
import hashlib
import json
import os
from pathlib import Path
from types import SimpleNamespace
import sys
import tempfile
from threading import Event, Thread
import unittest
from unittest.mock import Mock, patch

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))
import refresh_oracle_pdfs as refresh
from oracle_public.audit_print_pairs import DRIVER_2020, DRIVER_2024, audit, print_details


class PrintReceipts(unittest.TestCase):
    def setUp(self):
        work = tempfile.TemporaryDirectory()
        self.addCleanup(work.cleanup)
        self.addCleanup(os.chdir, os.getcwd())
        os.chdir(work.name)
        self.source = Path('samples/doc.hwp')
        self.pdf = Path('pdf/doc-hwp-2020.pdf')
        self.source.parent.mkdir()
        self.source.write_bytes(b'input')
        self.pdf.parent.mkdir()
        self.pdf.write_bytes(b'previous')
        self.out = Path('receipts')
        self.args = SimpleNamespace(receipt_dir=self.out, timeout_seconds=5, status_interval_seconds=1,
                                    status_retry_count=1, npx='npx', package='test')
        self.result = {'engine': '2020', 'hancom_version': '11.0.0.9136', 'pdf_print_method': 0,
                       'pdf_output_mode': 'hancom2020_pdf_driver_one_up', 'preprocess': None,
                       'pdf_page_count': 1}
        self.status = {'status': 'succeeded', 'job_id': 'job', 'result': self.result}
        self.download = {'status': 'success', 'job_id': 'job', 'size': 6,
                         'sha256': hashlib.sha256(b'output').hexdigest()}

    def convert(self, change_source=False, engine='2020'):
        def client(argv, label, logger):
            action = argv[argv.index('hwp2024-mcp-convert') + 1]
            if action == 'start':
                submitted = Path(argv[argv.index('--input') + 1])
                self.assertEqual(submitted.read_bytes(), b'input')
                if change_source:
                    self.source.write_bytes(b'changed')
                    self.assertEqual(submitted.read_bytes(), b'input')
                return {'job_id': 'job'}
            if action == 'status':
                return self.status
            directory = Path(argv[argv.index('--output-dir') + 1])
            (directory / self.pdf.name).write_bytes(b'output')
            return self.download
        with patch.object(refresh, 'run_mcp', side_effect=client):
            refresh.convert_one(self.args, str(self.source), engine, self.pdf, Mock(), 'env', 0)

    def durable(self, client):
        self.args.job_state_dir = Path('state')
        self.args.server_url = ['https://worker.invalid/mcp']
        self.args.rhwp = 'rhwp'
        self.args.print_engine = '2020'
        with patch.object(refresh, 'source_metadata', return_value=(None, '2020')), \
                patch.object(refresh, 'run_mcp', side_effect=client):
            refresh.convert_one(self.args, str(self.source), '2020', self.pdf, Mock(), 'env', 0)

    def test_lost_start_and_concurrent_reservation_never_repeat_start(self):
        self.args.approved_source_sha256 = refresh.digest(self.source)
        entered, release = Event(), Event()
        errors = []

        def lost_start(*_):
            entered.set()
            release.wait(10)
            raise RuntimeError('lost response')

        def first():
            try:
                self.durable(lost_start)
            except RuntimeError as error:
                errors.append(str(error))

        thread = Thread(target=first)
        thread.start()
        try:
            self.assertTrue(entered.wait(10))
            with self.assertRaisesRegex(RuntimeError, '재전송을 보류'):
                self.durable(Mock(side_effect=AssertionError('duplicate submission')))
        finally:
            release.set()
            thread.join(10)
        self.assertEqual(errors, ['lost response'])
        with self.assertRaisesRegex(RuntimeError, '재전송을 보류'):
            self.durable(Mock(side_effect=AssertionError('duplicate submission')))

    def test_known_job_resumes_and_repairs_existing_pdf_without_receipt(self):
        calls = []
        self.args.approved_source_sha256 = refresh.digest(self.source)

        def client(argv, *_):
            action = argv[argv.index('hwp2024-mcp-convert') + 1]
            calls.append(action)
            if action == 'start':
                return {'job_id': 'job'}
            self.assertEqual(argv[argv.index('--job-id') + 1], 'job')
            if calls == ['start', 'status']:
                raise RuntimeError('interrupted')
            if action == 'status':
                return self.status
            (Path(argv[argv.index('--output-dir') + 1]) / self.pdf.name).write_bytes(b'output')
            return self.download

        with self.assertRaisesRegex(RuntimeError, 'interrupted'):
            self.durable(client)
        self.durable(client)
        self.durable(client)
        receipt, = self.out.glob('*.json')
        receipt.unlink()
        self.durable(client)
        self.assertEqual(calls, ['start', 'status', 'status', 'download', 'status', 'download'])
        self.assertTrue(receipt.exists())
        self.source.write_bytes(b'replacement')
        with self.assertRaisesRegex(RuntimeError, 'SHA-256'):
            self.durable(Mock(side_effect=AssertionError('unapproved bytes')))
        self.args.approved_source_sha256 = refresh.digest(self.source)
        self.durable(client)
        self.assertEqual(calls.count('start'), 2)

    def test_terminal_failure_survives_restart(self):
        self.args.approved_source_sha256 = refresh.digest(self.source)
        client = Mock(side_effect=[{'job_id': 'job'}, {'job_id': 'job', 'status': 'failed', 'terminal': True}])
        with self.assertRaisesRegex(RuntimeError, '비성공 종료'):
            self.durable(client)
        with self.assertRaisesRegex(RuntimeError, 'job .*failed'):
            self.durable(Mock(side_effect=AssertionError('failed job resubmitted')))

    def test_receipt_matches_installed_pair_and_detects_replacement(self):
        self.convert()
        receipt, = self.out.glob('*.json')
        self.assertEqual(receipt.stem, hashlib.sha256(receipt.read_bytes()).hexdigest())
        document = json.loads(receipt.read_bytes())
        manifest = {'pairs': [], 'unmatched': []}
        self.assertEqual(audit(Path.cwd(), manifest, document)['statusCounts'], {'verified': 1})
        self.source.write_bytes(b'new')
        self.assertEqual(audit(Path.cwd(), manifest, document)['statusCounts'], {'mismatch': 1})

    def test_invalid_evidence_preserves_previous_pdf(self):
        for field, value in [('sha256', 'wrong'), ('job_id', 'other'), ('size', 4)]:
            with self.subTest(field=field), patch.dict(self.download, {field: value}):
                with self.assertRaises(RuntimeError):
                    self.convert()
        with patch.dict(self.status, job_id='other'):
            with self.assertRaises(RuntimeError):
                self.convert()
        with patch.dict(self.status, status='failed', error='input preflight rejected the document: test'):
            with self.assertRaises(refresh.DocumentPreflightRejected):
                self.convert()
        with patch.dict(self.result, pdf_output_mode='export'):
            with self.assertRaises(RuntimeError):
                self.convert()
        with self.assertRaises(RuntimeError):
            self.convert(change_source=True)
        self.assertEqual(self.pdf.read_bytes(), b'previous')
        self.assertEqual(list(self.out.glob('*.json')), [])

    def set_driver_response(self):
        self.result.pop('preprocess')
        self.result.update(engine='2024', hancom_version='13.0.0.4225',
                           pdf_output_mode=DRIVER_2024, input_preprocess='none',
                           bytes=6, job_id='job', comment='글꼴 이름 문법 보정')
        self.download['server'] = dict(self.result, size=6, sha256=self.download['sha256'])

    def test_driver_receipt_keeps_actual_profile_and_audits_current_files(self):
        self.set_driver_response()
        self.convert(engine='2024')
        receipt, = self.out.glob('*.json')
        document = json.loads(receipt.read_bytes())
        case, = document['cases']
        origin = case['origin']
        self.assertEqual(origin['request_options'], {'timeout_seconds': self.args.timeout_seconds})
        self.assertNotIn('preprocess', origin['print_result'])
        row, = audit(Path.cwd(), {'pairs': [], 'unmatched': []}, document)['pairs']
        self.assertEqual(row['status'], 'verified')
        self.assertEqual(row['print']['result']['pdf_output_mode'], DRIVER_2024)
        self.assertEqual(row['print']['result']['comment'], self.result['comment'])
        for options in (None, {'clear_distribution': True}, {'table_patch_last_row_count': True},
                        {'unknown_preprocessing': False}, {'clear_distribution': 0}):
            with self.subTest(options=options):
                changed = dict(origin, request_options=options)
                self.assertIsNone(print_details(changed, case['pdf_sha256'], self.pdf.stat().st_size))
        changed = copy.deepcopy(document)
        changed['cases'][0]['origin']['download_result']['sha256'] = 'f' * 64
        row, = audit(Path.cwd(), {'pairs': [], 'unmatched': []}, changed)['pairs']
        self.assertEqual(row['status'], 'candidate')

    def test_driver_rejects_missing_changed_and_non_print_evidence(self):
        self.set_driver_response()
        server = self.download['server']
        for data, key, value in (
            (self.result, 'input_preprocess', None), (server, 'input_preprocess', 'scripts_disabled'),
            (server, 'pdf_print_method', False), (server, 'size', 5), (server, 'sha256', 'other'),
            (server, 'job_id', 'other'), (self.result, 'job_id', 'other'),
            (server, 'hancom_version', 'other'), (self.result, 'pdf_print_method', None),
            (self.result, 'pdf_output_mode', 'hancom2024_pdf_save_as'),
            (self.result, 'preprocess', None), (server, 'pdf_page_count', True),
        ):
            with self.subTest(key=key, value=value), patch.dict(data, {key: value}):
                with self.assertRaises(RuntimeError):
                    self.convert(engine='2024')
        with patch.dict(self.result, bytes=7), patch.dict(server, size=7):
            with self.assertRaises(RuntimeError):
                self.convert(engine='2024')
        for data, field in ((self.result, 'input_preprocess'), (server, 'input_preprocess'),
                            (self.download, 'server')):
            with patch.dict(data):
                del data[field]
                with self.assertRaises(RuntimeError):
                    self.convert(engine='2024')
        self.assertEqual(self.pdf.read_bytes(), b'previous')
        self.assertFalse(self.out.exists())

    def test_current_2020_driver_requires_matching_evidence_on_both_sides(self):
        self.set_driver_response()
        self.result.update(engine="2020", hancom_version="11.0.0.9172", pdf_output_mode=DRIVER_2020)
        server = self.download["server"]
        server.update(self.result)
        self.convert()
        receipt, = self.out.glob("*.json")
        case, = json.loads(receipt.read_bytes())["cases"]
        origin = case["origin"]
        self.assertNotIn("preprocess", origin["print_result"])
        self.assertEqual(origin["download_result"]["sha256"], self.download["sha256"])
        self.assertIsNotNone(print_details(origin, case["pdf_sha256"], 6))
        for missing in ("request_options", "download_result"):
            incomplete = copy.deepcopy(origin)
            del incomplete[missing]
            incomplete["print_result"]["preprocess"] = None
            self.assertIsNone(print_details(incomplete, case["pdf_sha256"], 6))
        downgraded = copy.deepcopy(origin)
        del downgraded["request_options"], downgraded["download_result"]
        downgraded["print_result"]["preprocess"] = None
        self.assertIsNone(print_details(downgraded, case["pdf_sha256"], 6))
        for data, field, invalid in (
            (server, "size", 5), (server, "pdf_print_method", False),
            (server, "job_id", "different"), (self.result, "job_id", "different"),
            (server, "sha256", "0" * 64), (server, "input_preprocess", "scripts_disabled"),
            (self.result, "pdf_output_mode", "hancom2020_pdf_save_as"),
            (self.result, "pdf_output_mode", DRIVER_2024),
            (self.result, "preprocess", None), (server, "preprocess", None),
        ):
            with self.subTest(field=field, invalid=invalid), patch.dict(data, {field: invalid}):
                with self.assertRaises(RuntimeError):
                    self.convert()
        with patch.dict(self.download):
            del self.download["server"]
            with self.assertRaises(RuntimeError):
                self.convert()
        self.assertEqual(sorted(self.out.glob("*.json")), [receipt])

    def test_legacy_2020_receipt_retains_original_fields_and_scope(self):
        self.convert()
        receipt, = self.out.glob("*.json")
        case, = json.loads(receipt.read_bytes())["cases"]
        self.assertEqual(case["origin"], {"kind": "MCP Print", "engine": "2020", "job_id": "job",
                                         "print_result": self.result})
        with patch.dict(self.result):
            del self.result["preprocess"]
            self.result["input_preprocess"] = "none"
            with self.assertRaises(RuntimeError):
                self.convert()

    def test_existing_download_without_receipt_option(self):
        self.args.receipt_dir = None
        self.result.clear()
        self.download.clear()
        self.convert()
        self.assertEqual(self.pdf.read_bytes(), b'output')
        self.assertFalse(self.out.exists())
