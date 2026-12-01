"""Check the Print source worklist against actual committed Git objects."""

import hashlib
from pathlib import Path
import tempfile
import unittest

from tools.oracle_public.print_source_changes import git, plan


class PrintSourceChangesTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.repo = Path(self.tmp.name)
        git(self.repo, "init", "-q")
        git(self.repo, "config", "user.name", "Fixture")
        git(self.repo, "config", "user.email", "fixture@example.invalid")

    def put(self, name, data):
        path = self.repo / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)
        return path

    def commit(self):
        git(self.repo, "add", "-A")
        git(self.repo, "commit", "-qm", "fixture")
        return git(self.repo, "rev-parse", "HEAD").decode().strip()

    def test_plan_uses_committed_bytes_and_preserves_input_states(self):
        self.put("samples/same.hwpx", b"unchanged")
        self.put("samples/replace.hwpx", b"old")
        deleted = self.put("pdf/remove.hwp", b"remove")
        symlink = self.put("samples/symlink.hwp", b"old")
        base = self.commit()
        replaced = self.put("samples/replace.hwpx", b"new")
        self.put("tests/fixtures/한글 새 원본.HWP", b"new")
        self.put("mydocs/generated/elsewhere.hwp", b"ignored")
        self.put("samples/no.pdf", b"ignored")
        deleted.unlink()
        symlink.unlink()
        symlink.symlink_to("replace.hwpx")
        head = self.commit()
        replaced.write_bytes(b"only in worktree")
        result = plan(self.repo, base, head)
        self.assertEqual(result["counts"], dict(added=1, modified=1, removed=1, not_regular_file=1))
        expected = hashlib.sha256(b"new").hexdigest()
        verified = [row for row in result["changes"] if "source_sha256" in row]
        self.assertEqual(len(verified), 2)
        self.assertEqual({row["source_sha256"] for row in verified}, {expected})
        self.assertEqual(plan(self.repo, base, head), result)
        self.assertEqual(plan(self.repo, head, head)["changes"], [])

    def test_moving_refs_are_not_evaluation_inputs(self):
        self.put("samples/test.hwpx", b"data")
        head = self.commit()
        with self.assertRaises(ValueError):
            plan(self.repo, "HEAD", head)
