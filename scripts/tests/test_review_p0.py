"""Offline review-tool contracts. No installed fonts, browser or Cargo build required."""
from argparse import Namespace
from io import BytesIO
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import Mock, patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import review_base_tools as base
import review_font_preflight as font
import review_nextest as timing
from measure_render_diff_wasm import observe


class ReviewP0Tests(unittest.TestCase):
    def test_old_or_filtered_libtest_does_not_pass(self):
        args = Mock(binary=Path("libtest"), blocked_font=[])
        with patch.object(font, "check_access"), \
                patch.object(subprocess, "run", return_value=Mock(returncode=0, stdout=b"0 tests run")), \
                patch.object(sys, "stdout", Mock(buffer=BytesIO())), self.assertRaises(ValueError):
            font.isolated(args)

    def test_file_isolation_rejects_exposed_private_font(self):
        with tempfile.TemporaryDirectory() as tmp:
            private = Path(tmp) / "private.ttf"
            private.write_bytes(b"font fixture")
            with patch.object(subprocess, "run") as runner, self.assertRaisesRegex(ValueError, "readable"):
                font.isolated(Mock(binary=Path("libtest"), blocked_font=[private]))
            runner.assert_not_called()

    def test_base_rejects_replaced_native_and_extra_package_file(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            native = root / ("rhwp.exe" if base.os.name == "nt" else "rhwp")
            native.write_bytes(b"base")
            (root / "pkg").mkdir()
            (root / "base.json").write_text(json.dumps({"build": {}, "files": base.artifacts(root)}))
            native.write_bytes(b"head")
            with self.assertRaises(ValueError):
                base.check(root, {})
            native.write_bytes(b"base")
            (root / "pkg/extra").write_bytes(b"x")
            with self.assertRaises(ValueError):
                base.check(root, {})
            with self.assertRaises(ValueError):
                base.check(root, {"native_profile": "other"})

    def test_default_target_respects_existing_cargo_settings(self):
        with tempfile.TemporaryDirectory() as tmp:
            primary = Path(tmp) / "main checkout"
            source = Path(tmp) / "linked checkout"
            common = primary / "target/pr-review"
            with patch.dict(os.environ, {"CARGO_TARGET_DIR": "already configured"}), \
                    patch.object(base, "output") as metadata:
                self.assertEqual(base.default_target(source, primary), source / "already configured")
                metadata.assert_not_called()
            for cargo_target, expected in [(source / "target", common), (common, common),
                                           (primary / "custom cargo cache", primary / "custom cargo cache")]:
                metadata = {"workspace_root": str(source), "target_directory": str(cargo_target)}
                with self.subTest(cargo_target=cargo_target), patch.dict(os.environ, {"CARGO_TARGET_DIR": ""}), \
                        patch.object(base, "output", return_value=json.dumps(metadata)):
                    self.assertEqual(base.default_target(source, primary), expected)

    def test_linked_checkout_reuses_named_base_from_primary_even_when_detached(self):
        with tempfile.TemporaryDirectory() as tmp:
            primary = Path(tmp).resolve() / "primary checkout"
            linked = primary.parent / "linked checkout"
            subprocess.run(["git", "init", "--quiet", str(primary)], check=True)
            subprocess.run(["git", "-c", "user.name=Test", "-c", "user.email=test@example.org",
                            "-c", "commit.gpgsign=false", "commit", "--quiet", "--allow-empty", "-m", "base"],
                           cwd=primary, check=True)
            subprocess.run(["git", "worktree", "add", "--quiet", "--detach", str(linked)],
                           cwd=primary, check=True)
            sha = base.output(primary, "git", "rev-parse", "HEAD")
            target = primary / "target/pr-review"
            root = primary / "output/pr-review" / sha / "base-tools"
            named = primary / "output/pr-review/pr-123/base-tools"
            for directory in (root, named):
                directory.mkdir(parents=True)
            other_target = primary.parent / "explicit cache"
            key = {"source_sha": sha}
            cases = [(primary, None, None, target, root), (linked, None, None, target, root),
                     (linked, other_target, None, other_target, root), (linked, None, named, target, named)]
            for source, selected_target, selected_out, expected_target, expected_out in cases:
                args = Namespace(source=source, target_dir=selected_target, out=selected_out, probe=None)
                with self.subTest(args=args), patch.dict(os.environ, {"CARGO_TARGET_DIR": str(target)}), \
                        patch.object(base, "build_key", return_value=key), patch.object(base, "check") as check:
                    self.assertEqual(base.prepare(args), "reused")
                    self.assertEqual(args.target_dir, expected_target)
                    check.assert_called_once_with(expected_out, key)

    def test_shared_depfile_rejects_another_checkout(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            checkout = root / "base checkout"
            self.assertEqual(base.native_sources({"cli_package": "."}), ["src/main.rs", "src/lib.rs"])
            expected = base.native_sources({"cli_package": "crates/rhwp-cli"})
            self.assertEqual(expected, ["crates/rhwp-cli/src/main.rs", "src/lib.rs"])
            deps = " ".join(str(checkout / item).replace(" ", "\\ ") for item in expected)
            depfile = root / "rhwp.d"
            depfile.write_text("rhwp: " + deps + "\n")
            base.check_compiled_sources(depfile, checkout, expected)
            with self.assertRaises(ValueError):
                base.check_compiled_sources(depfile, root / "candidate", expected)

    def test_windows_optimizer_path_with_spaces(self):
        commands = {}
        with patch("measure_render_diff_wasm.os.name", "nt"), \
                patch("measure_render_diff_wasm.Path", __import__("pathlib").PureWindowsPath):
            observe(r'wasm_pack::child Running "C:\Program Files\wasm-opt.exe" -O2 pkg.wasm',
                    0, {}, commands)
        self.assertEqual(commands["wasm-opt"][0], r"C:\Program Files\wasm-opt.exe")

    def test_timing_preserves_args_bytes_and_nonzero_exit(self):
        data = (b"    Finished `release-test` profile [optimized] target(s) in 1s\n"
                b"    Starting 1 test across 1 binary\n        FAIL [   0.002s] test\n"
                b"     Summary [0.003s] 1 test run: 1 failed\n")
        fake = Mock(stderr=BytesIO(data))
        fake.args = ["cargo", "nextest", "run", "--lib", "--no-fail-fast"]
        fake.wait.return_value = 100
        sink = BytesIO()
        with tempfile.TemporaryDirectory() as tmp, patch.object(subprocess, "Popen", return_value=fake) as popen, \
                patch.object(sys, "stderr", Mock(buffer=sink)):
            report = Path(tmp) / "run.json"
            self.assertEqual(timing.run(fake.args[3:], report), 100)
            self.assertEqual(popen.call_args.args[0], fake.args)
            self.assertNotIn("stdout", popen.call_args.kwargs)
            self.assertEqual(sink.getvalue(), data)
            self.assertIn("first_result", json.loads(report.read_text())["seconds_since_launch"])


if __name__ == "__main__":
    unittest.main()
