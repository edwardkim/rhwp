"""Durably reserve one independently approved Print request before contacting the service."""

from contextlib import closing
import hashlib
import json
from pathlib import Path
import sqlite3


class PrintJob:
    def __init__(self, directory, source, source_sha, engine, destination, server, timeout):
        directory.mkdir(parents=True, exist_ok=True)
        self.database = directory / 'print-jobs.sqlite3'
        self.identity = json.dumps([source, source_sha, engine, destination], ensure_ascii=False)
        self.server = hashlib.sha256(server.encode()).hexdigest()
        self.timeout = timeout

    def reserve(self):
        # Autocommit is deliberately separate from network I/O: a crashed submitter
        # leaves a visible reservation, including when its start response was lost.
        with closing(sqlite3.connect(self.database, isolation_level=None)) as db:
            db.execute('PRAGMA synchronous=FULL')
            db.execute('''CREATE TABLE IF NOT EXISTS jobs (
                identity TEXT PRIMARY KEY, server TEXT NOT NULL, timeout INTEGER NOT NULL,
                job_id TEXT, terminal_error TEXT, receipt_sha TEXT, pdf_sha TEXT)''')
            inserted = db.execute('INSERT OR IGNORE INTO jobs(identity, server, timeout) VALUES (?, ?, ?)',
                                  (self.identity, self.server, self.timeout)).rowcount
            server, self.timeout, job_id, error, receipt_sha, pdf_sha = db.execute(
                'SELECT server, timeout, job_id, terminal_error, receipt_sha, pdf_sha FROM jobs WHERE identity = ?',
                (self.identity,)).fetchone()
        if server != self.server:
            raise RuntimeError('기존 작업을 제출한 endpoint에서 재개해야 합니다.')
        if not inserted and not job_id:
            raise RuntimeError('작업 제출 여부가 불확실합니다. 재전송을 보류하고 운영자에게 원래 job ID를 확인하세요.')
        if error:
            raise RuntimeError(f'기존 인쇄 작업 실패: {job_id} ({error})')
        return job_id, receipt_sha, pdf_sha

    def submitted(self, job_id):
        with closing(sqlite3.connect(self.database)) as db, db:
            db.execute('UPDATE jobs SET job_id = ? WHERE identity = ? AND job_id IS NULL', (job_id, self.identity))

    def failed(self, message):
        with closing(sqlite3.connect(self.database)) as db, db:
            db.execute('UPDATE jobs SET terminal_error = ? WHERE identity = ?', (message, self.identity))

    def completed(self, receipt_sha, pdf_sha):
        with closing(sqlite3.connect(self.database)) as db, db:
            db.execute('UPDATE jobs SET receipt_sha = ?, pdf_sha = ? WHERE identity = ?',
                       (receipt_sha, pdf_sha, self.identity))
