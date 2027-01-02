"""Local review workflow contracts. Only disposable Git refs and files are used."""
from argparse import Namespace
from contextlib import nullcontext
from io import BytesIO
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import Mock, patch

SCRIPTS = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(SCRIPTS))
import review_base_tools as base
import review_font_preflight as font
import review_guard as guard
import review_nextest as timing


class ReviewGuardTests(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name).resolve()
        self.repo = self.root / "working copy"
        self.repo.mkdir()
        self.target = self.root / "shared target"
        self.mark = self.root / "ran"
        self.command = [sys.executable, "-c", "from pathlib import Path; import sys; Path(sys.argv[1]).touch()",
                        str(self.mark)]
        self.git("init", "--quiet", "-b", "topic")
        self.git("commit", "--quiet", "--allow-empty", "-m", "base")
        self.base = self.git("rev-parse", "HEAD")
        self.git("update-ref", "refs/heads/devel", self.base)
        self.git("commit", "--quiet", "--allow-empty", "-m", "head")
        self.head = self.git("rev-parse", "HEAD")
        self.git("update-ref", "refs/pull/7/head", self.head)
        self.git("update-ref", "refs/pull/8/head", self.base)
        self.pins = ["--remote", str(self.repo), "--expect-head", self.head, "--expect-base", self.base,
                     "--pr", "7=" + self.head, "--pr", "8=" + self.base]
        self.launch = [sys.executable, str(SCRIPTS / "review_guard.py"), "--target-dir", str(self.target)]

    def git(self, *args):
        return subprocess.check_output(
            ["git", "-c", "user.name=Test", "-c", "user.email=test@example.org",
             "-c", "commit.gpgsign=false", *args], cwd=self.repo, text=True).strip()

    def execute(self, *args):
        return subprocess.run([*self.launch, *args], cwd=self.repo, timeout=20, text=True, capture_output=True)

    def test_clean_pins_and_command_status(self):
        result = self.execute(*self.pins, "--", *self.command)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertTrue(self.mark.exists())
        failure = self.execute(*self.pins, "--", sys.executable, "-c", "raise SystemExit(7)")
        self.assertEqual(failure.returncode, 7)
        self.assertEqual(self.execute(*self.pins, "--check-only").returncode, 0)

    def test_bad_or_missing_pins_never_run_command(self):
        for flags in (["--pr", "7=" + self.head], [*self.pins, "--pr", "7=" + self.head],
                      [*self.pins, "--pr", "9=" + self.head], [*self.pins, "--pr", "1=abc"],
                      [*self.pins, "--remote", str(self.root / "not-a-repository")],
                      [*self.pins, "--expect-head", self.base], [*self.pins, "--expect-base", self.head]):
            with self.subTest(flags=flags):
                self.assertNotEqual(self.execute(*flags, "--", *self.command).returncode, 0)
                self.assertFalse(self.mark.exists())
        (self.repo / "unexpected").touch()
        self.assertNotEqual(self.execute(*self.pins, "--", *self.command).returncode, 0)
        self.assertFalse(self.mark.exists())

    def test_change_during_successful_command_invalidates_result(self):
        result = self.execute(*self.pins, "--", "git", "update-ref", "refs/pull/8/head", self.head)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("refs/pull/8/head", result.stderr)
        self.assertEqual(self.git("rev-parse", "refs/pull/8/head"), self.head)

    def test_waiter_across_checkouts_rechecks_pins_after_lock(self):
        linked = self.root / "linked"
        self.git("worktree", "add", "--quiet", "--detach", str(linked))
        with guard.review_slot(self.target, self.repo):
            waiter = subprocess.Popen([*self.launch, *self.pins, "--", *self.command],
                                      cwd=linked, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
            with self.assertRaises(subprocess.TimeoutExpired):
                waiter.wait(timeout=0.5)
            self.assertFalse(self.mark.exists())
            self.git("update-ref", "refs/pull/7/head", self.base)
        with waiter:
            _, errors = waiter.communicate(timeout=15)
        self.assertNotEqual(waiter.returncode, 0)
        self.assertIn("refs/pull/7/head", errors)
        self.assertFalse(self.mark.exists())

    def test_timed_integration_uses_copies_of_the_requested_cli(self):
        execution = Mock(stderr=BytesIO())
        execution.wait.return_value = 0
        with patch.object(subprocess, "Popen", return_value=execution) as popen:
            self.assertEqual(timing.run(["--tests", "--locked"], self.root / "run.json"), 0)
        self.assertEqual(popen.call_args.args[0][2:], ["cargo", "nextest", "run", "--tests", "--locked"])
        self.assertEqual(popen.call_args.kwargs["env"]["RHWP_REVIEW_GUARD_ACTIVE"], "1")

    def test_stale_result_cannot_leave_successful_timing(self):
        report = self.root / "events.json"
        args = ["nextest", "--timing", str(report), *self.pins, "--", "--lib", "--locked"]

        def complete(command, output, *, pending):
            self.assertTrue(pending)
            timing.save(output, command, {"exit": 1.2}, "checking", 0)
            self.git("update-ref", "refs/pull/7/head", self.base)
            return 0

        with patch.object(sys, "argv", args), patch.object(Path, "cwd", return_value=self.repo), \
                patch.dict(os.environ, {"CARGO_TARGET_DIR": str(self.target)}), \
                patch.object(timing, "run", side_effect=complete), self.assertRaises(SystemExit):
            timing.main()
        record = json.loads(report.read_text())
        self.assertEqual(record["state"], "blocked")
        self.assertEqual(record["exit_code"], 1)
        self.assertEqual(record["seconds_since_launch"]["exit"], 1.2)

    def test_mismatched_target_and_nested_queue_do_not_run(self):
        mismatch = self.execute("--", *self.command, "--target-dir=" + str(self.root / "other"))
        self.assertNotEqual(mismatch.returncode, 0)
        nested = self.execute("--", *self.launch, "--", *self.command)
        self.assertNotEqual(nested.returncode, 0)
        self.assertFalse(self.mark.exists())


class ReviewAccessTests(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        for file in font.FIXTURES:
            path = self.root / file
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(b"fixture")
        self.scratch = self.root / "temp"
        self.scratch.mkdir()
        environment = patch.dict(os.environ, {"TMPDIR": str(self.scratch), "TMP": str(self.scratch)})
        environment.start()
        self.addCleanup(environment.stop)

    def test_reads_fixtures_and_cleans_both_directories(self):
        font.check_access(self.root)
        for directory in (self.scratch, self.root / "output/pr-review/regression-temp"):
            self.assertEqual(list(directory.iterdir()), [])

    def test_denied_nested_font_stops_before_libtest(self):
        read = Path.read_bytes
        for parent in (self.scratch, self.root / "output/pr-review/regression-temp"):
            def restricted(path):
                if parent in path.parents and path.suffix == ".otf":
                    raise PermissionError("blocked fixture")
                return read(path)

            with self.subTest(parent=parent), patch.object(font, "ROOT", self.root), \
                    patch.object(Path, "read_bytes", restricted), patch.object(subprocess, "run") as launch:
                with self.assertRaises(PermissionError):
                    font.isolated(Namespace(binary=Path("test"), blocked_font=[]))
                launch.assert_not_called()

    def test_skia_and_happiness_are_read_before_cargo(self):
        for relative in ("assets/native-skia/RHWPParagraphMark-Regular.ttf",
                         "ttfs/redistributable/happiness-sans/HappinessSansVF.ttf"):
            path = self.root / relative
            path.unlink()
            with self.subTest(path=path), patch.object(font, "ROOT", self.root), \
                    patch.object(subprocess, "run") as launch, self.assertRaises(FileNotFoundError):
                font.isolated(Namespace(binary=None, target_dir=self.root, blocked_font=[]))
            launch.assert_not_called()
            path.write_bytes(b"fixture")

    def test_missing_explicit_temp_does_not_fall_back(self):
        self.scratch.rmdir()
        with self.assertRaises(FileNotFoundError):
            font.check_access(self.root)


class ReviewBuildReuseTests(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name).resolve()
        self.key = {"source_sha": "a" * 40, "cli_package": "crates/rhwp-cli", "native_features": "native-skia"}
        self.canonical = self.root / "output/pr-review" / self.key["source_sha"] / "base-tools"
        self.package = self.canonical / "pkg"
        self.package.mkdir(parents=True)
        self.native = "rhwp.exe" if os.name == "nt" else "rhwp"
        (self.canonical / self.native).write_bytes(b"native")
        for name in ("rhwp.js", "rhwp_bg.wasm"):
            (self.package / name).write_bytes(name.encode())
        wasm = self.canonical / "wasm"
        (wasm / "consumption").mkdir(parents=True)
        (wasm / "consumption/old.json").write_text("{}")
        tool = self.root / "wasm-opt"
        tool.write_bytes(b"optimizer")
        (wasm / "build.json").write_text(json.dumps({
            "source_sha": self.key["source_sha"], "success": True, "source_dirty": False,
            "profile": "release",
            "build_configuration": {"profile": "release", "build_mode": "standard", "cdylib_only": "0",
                                    "crate_types": "rlib+cdylib", "lto_policy": "manifest"},
            "tool_commands": {"wasm-opt": [str(tool)]}, "tools": {"wasm-opt": {"sha256": base.digest(tool)}},
            "artifacts": {p.name: {"sha256": base.digest(p), "bytes": p.stat().st_size}
                          for p in self.package.iterdir()},
        }))
        (self.canonical / "base.json").write_text(json.dumps({
            "build": self.key, "files": base.artifacts(self.canonical),
            "compiled_sources": {"native": {"sources": base.native_sources(self.key), "depfile_sha256": "1"*64},
                                 "wasm": {"sources": ["src/lib.rs"], "depfile_sha256": "2"*64}},
        }))
        self.dest = self.root / "named"
        self.args = Namespace(out=self.dest, source=self.root, target_dir=self.root / "target", probe=None)
        for name, value in (("build_key", self.key), ("primary_worktree", self.root)):
            patcher = patch.object(base, name, return_value=value)
            patcher.start()
            self.addCleanup(patcher.stop)

    def test_reuse_is_independent_and_does_not_copy_browser_evidence(self):
        with patch.object(base, "build") as build, \
                patch.object(guard, "review_slot", side_effect=AssertionError("read-only reuse cannot wait")):
            self.assertEqual(base.prepare(self.args), "reused verified build")
            self.assertEqual(base.prepare(self.args), "reused")
            build.assert_not_called()
        self.assertFalse((self.dest / "wasm/consumption").exists())
        self.assertEqual(base.artifacts(self.dest), base.artifacts(self.canonical))
        (self.dest / self.native).write_bytes(b"changed")
        self.assertEqual((self.canonical / self.native).read_bytes(), b"native")
        with self.assertRaises(ValueError):
            base.prepare(self.args)

    def test_mac_copy_fallback_never_overwrites_a_partial_file(self):
        source = self.canonical / self.native
        with patch.object(sys, "platform", "darwin"), \
                patch.object(subprocess, "run", side_effect=FileNotFoundError()):
            base.copy_build_file(source, self.dest)
            self.assertFalse(self.dest.samefile(source))
            self.assertEqual(self.dest.read_bytes(), b"native")
            with self.assertRaises(FileExistsError):
                base.copy_build_file(source, self.dest)

        def interrupted(*args, **kwargs):
            partial.write_bytes(b"partial")
            raise subprocess.CalledProcessError(1, "cp")

        partial = self.root / "partial"
        with patch.object(sys, "platform", "darwin"), patch.object(subprocess, "run", side_effect=interrupted), \
                self.assertRaises(subprocess.CalledProcessError):
            base.copy_build_file(source, partial)
        self.assertEqual(partial.read_bytes(), b"partial")

    def test_mac_copy_rejects_a_hard_link_even_with_matching_bytes(self):
        source = self.canonical / self.native
        with patch.object(sys, "platform", "darwin"), \
                patch.object(subprocess, "run", side_effect=lambda *args, **kwargs: os.link(source, self.dest)), \
                self.assertRaisesRegex(ValueError, "independent"):
            base.copy_build_file(source, self.dest)

    def test_queue_rechecks_conditions_and_uses_build_arriving_while_waiting(self):
        other = self.root / "pending"
        self.canonical.rename(other)

        def arrive(*_):
            other.rename(self.canonical)
            return nullcontext()

        with patch.object(guard, "review_slot", side_effect=arrive), patch.object(base, "build") as build:
            self.assertEqual(base.prepare(self.args), "reused verified build")
            build.assert_not_called()
        self.canonical.rename(other)
        self.args.out = self.root / "different"
        with patch.object(base, "build_key", side_effect=[self.key, {**self.key, "native_profile": "changed"}]), \
                self.assertRaisesRegex(ValueError, "review queue"):
            base.prepare(self.args)

    def test_explicit_donor_must_match_key_and_files(self):
        self.args.reuse_from = self.canonical
        with patch.object(base, "build_key", return_value={**self.key, "native_features": "other"}), \
                self.assertRaises(ValueError):
            base.prepare(self.args)
        (self.package / "rhwp_bg.wasm").write_bytes(b"wrong")
        with self.assertRaises(ValueError):
            base.prepare(self.args)
        self.assertFalse(self.dest.exists())

    def test_stale_base_cannot_publish_a_copy(self):
        self.args.expect_base = self.key["source_sha"]
        self.args.expect_head = "a" * 40
        self.args.remote = "upstream"
        with patch.object(guard, "check_revisions", side_effect=[None, ValueError("stale")]), \
                self.assertRaisesRegex(ValueError, "stale"):
            base.prepare(self.args)
        self.assertFalse(self.dest.exists())
        self.args.expect_base = "b" * 40
        with patch.object(guard, "check_revisions"), self.assertRaisesRegex(ValueError, "devel SHA"):
            base.prepare(self.args)
        self.assertFalse(self.dest.exists())

    def test_probe_failure_does_not_publish_copy(self):
        self.args.probe = self.root / "probe.json"
        with patch.object(base, "check_probe", side_effect=ValueError("probe failed")), \
                self.assertRaisesRegex(ValueError, "probe failed"):
            base.prepare(self.args)
        self.assertFalse(self.dest.exists())


if __name__ == "__main__":
    unittest.main()
