from __future__ import annotations

import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch
import zipfile

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import ci_render_build_cache as cache


class BuildCacheTests(unittest.TestCase):
    def setUp(self):
        self.directory = tempfile.TemporaryDirectory()
        self.addCleanup(self.directory.cleanup)
        self.root = Path(self.directory.name).resolve()
        previous = Path.cwd()
        os.chdir(self.root)
        self.addCleanup(os.chdir, previous)
        subprocess.run(["git", "init", "-q"], check=True)
        self.git("config", "user.email", "test@example.invalid")
        self.git("config", "user.name", "Test")
        self.write("src/lib.rs", "pub fn f() {}\n")
        self.write("rhwp-studio/src/main.ts", "console.log('hello');\n")
        self.write("mydocs/manual/agent_knowledge_map.md", "compiled documentation\n")
        self.write("mydocs/pr/review.md", "review\n")
        self.commit()
        self.producer_sha = cache.head()
        self.ident = {"kind": "wasm", "schema": 1, "tree": cache.tracked_inputs()}
        self.event = self.root / "event.json"
        self.event.write_text(json.dumps({"pull_request": {"number": 123}}))
        self.env = patch.dict(os.environ, {"GITHUB_RUN_ID": "11", "GITHUB_RUN_ATTEMPT": "2",
                                           "GITHUB_EVENT_PATH": str(self.event), "GITHUB_EVENT_NAME": "workflow_dispatch",
                                           "GITHUB_REF": "refs/heads/devel"}, clear=False)
        self.env.start()
        self.addCleanup(self.env.stop)

    def git(self, *args):
        subprocess.run(["git", *args], check=True, stdout=subprocess.DEVNULL)

    def write(self, name, data):
        path = self.root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(data)
        return path

    def commit(self):
        self.git("add", "src", "mydocs", "rhwp-studio")
        self.git("commit", "-qm", "test")

    def prepare_wasm(self, shared=False):
        for name in cache.PACKAGE_FILES:
            self.write(f"pkg/{name}", f"content of {name}")
        manifest = self.root / "build.json"
        cache.write_json(manifest, {
            "success": True, "source_dirty": False, "profile": "release", "source_sha": self.producer_sha,
            "build_configuration": {"profile": "release", "build_mode": "standard", "cdylib_only": "0",
                                    "crate_types": "rlib+cdylib", "lto_policy": "manifest"},
            "tool_commands": {"wasm-opt": ["wasm-opt", "-O"]},
            "artifacts": {name: cache.digest(Path("pkg") / name) for name in ("rhwp.js", "rhwp_bg.wasm")},
        })
        bundle = self.root / "bundle"
        overrides = {"GITHUB_EVENT_NAME": "pull_request", "GITHUB_REF": "refs/pull/123/merge"} if shared else {}
        with patch.object(cache, "identity", return_value=self.ident), patch.object(cache, "deps_eligible", return_value=True), patch.dict(os.environ, overrides):
            cache.record("wasm", bundle, manifest)
        return bundle

    def test_input_key_changes_for_rust_and_embedded_docs_not_studio_or_review(self):
        initial = cache.tracked_inputs()
        self.write("rhwp-studio/src/main.ts", "updated UI\n")
        self.write("mydocs/pr/review.md", "updated review\n")
        self.commit()
        self.assertEqual(initial, cache.tracked_inputs())
        self.write("mydocs/manual/agent_knowledge_map.md", "updated compiled text\n")
        self.commit()
        self.assertNotEqual(initial, cache.tracked_inputs())
        previous = cache.tracked_inputs()
        self.write("src/lib.rs", "pub fn g() {}\n")
        self.commit()
        self.assertNotEqual(previous, cache.tracked_inputs())

    def test_wasm_codegen_is_bound_to_the_product_and_manifest(self):
        with patch.object(cache, "run", return_value=""), patch.object(cache.shutil, "which", return_value=str(self.event)), \
                patch.dict(os.environ, {"ImageVersion": "runner", "RHWP_CI_WASM_CODEGEN_UNITS": ""}):
            standard = cache.identity("wasm")
            native = cache.identity("native")
            os.environ["RHWP_CI_WASM_CODEGEN_UNITS"] = "16"
            parallel = cache.identity("wasm")
            self.assertNotEqual(cache.key_for(standard), cache.key_for(parallel))
            self.assertEqual(native, cache.identity("native"))
        bundle = self.prepare_wasm()
        manifest = bundle / "build.json"
        data = cache.read_json(manifest)
        data["build_configuration"]["rhwp_codegen_units"] = "16"
        cache.write_json(manifest, data)
        receipt = cache.read_json(bundle / "receipt.json")
        receipt["files"] = cache.files_in(bundle)
        cache.write_json(bundle / "receipt.json", receipt)
        with patch.object(cache, "identity", return_value=self.ident), patch.object(cache, "deps_eligible", return_value=True):
            with self.assertRaisesRegex(ValueError, "codegen"):
                cache.validate_bundle("wasm", bundle)
            with self.assertRaisesRegex(ValueError, "codegen"):
                cache.record("wasm", self.root / "other", manifest)

    def test_dep_info_rejects_compilation_of_excluded_input(self):
        with patch.dict(os.environ, {"CARGO_TARGET_DIR": str(self.root / "target")}):
            dep = self.write("target/wasm32-unknown-unknown/release/rhwp.d", "pkg: src/lib.rs assets/fonts/a.ttf")
            self.assertTrue(cache.deps_eligible("wasm"))
            dep.write_text("pkg: src/lib.rs rhwp-studio/src/main.ts")
            self.assertFalse(cache.deps_eligible("wasm"))
            dep.unlink()
            with self.assertRaises(OSError):
                cache.deps_eligible("wasm")

    def test_trusted_cache_preserves_original_source_and_records_consumer(self):
        bundle = self.prepare_wasm()
        self.write("rhwp-studio/src/main.ts", "new UI\n")
        self.git("add", "rhwp-studio")
        self.git("commit", "-qm", "frontend")
        consumer = cache.head()
        self.assertNotEqual(self.producer_sha, consumer)
        self.assertEqual(self.ident["tree"], cache.tracked_inputs())
        with patch.object(cache, "identity", return_value=self.ident):
            cache.restore("wasm", bundle, self.root / "consumer/build.json", origin="trusted-branch-cache")
            with self.assertRaisesRegex(ValueError, "different tested merge SHA"):
                cache.validate_bundle("wasm", bundle, exact_source=True, producer=("11", "2"))
        result = cache.read_json(self.root / "consumer/build.json")
        self.assertEqual(result["source_sha"], self.producer_sha)
        self.assertEqual(result["reuse"]["consumer_source_sha"], consumer)
        self.assertEqual(cache.digest(Path("pkg/rhwp_bg.wasm")), result["artifacts"]["rhwp_bg.wasm"])

    def test_shared_producer_rejects_wrong_run_attempt_pr_and_modified_bytes(self):
        bundle = self.prepare_wasm(shared=True)
        with patch.object(cache, "identity", return_value=self.ident):
            cache.validate_bundle("wasm", bundle, exact_source=True, producer=("11", "2"))
            for attempt in (("11", "3"), ("12", "2")):
                with self.assertRaisesRegex(ValueError, "different producer"):
                    cache.validate_bundle("wasm", bundle, exact_source=True, producer=attempt)
            self.event.write_text(json.dumps({"pull_request": {"number": 124}}))
            with self.assertRaisesRegex(ValueError, "different producer"):
                cache.validate_bundle("wasm", bundle, exact_source=True, producer=("11", "2"))
            self.event.write_text(json.dumps({"pull_request": {"number": 123}}))
            (bundle / "pkg/rhwp.js").write_text("tampered")
            with self.assertRaisesRegex(ValueError, "changed bundle file"):
                cache.validate_bundle("wasm", bundle, exact_source=True, producer=("11", "2"))
            (bundle / "pkg/rhwp.js").unlink()
            with self.assertRaisesRegex(ValueError, "changed bundle file"):
                cache.validate_bundle("wasm", bundle, exact_source=True, producer=("11", "2"))

    def test_changed_build_identity_and_missing_file_fail(self):
        bundle = self.prepare_wasm()
        with patch.object(cache, "identity", return_value={**self.ident, "rustc": "new"}):
            with self.assertRaisesRegex(ValueError, "inputs or runner environment differ"):
                cache.validate_bundle("wasm", bundle)
        with patch.object(cache, "identity", return_value=self.ident):
            (bundle / "extra").write_text("unexpected")
            with self.assertRaisesRegex(ValueError, "changed bundle file"):
                cache.validate_bundle("wasm", bundle)

    def test_native_reuse_records_source_and_checks_bytes(self):
        native = {**self.ident, "kind": "native"}
        self.write("target/debug/rhwp", "native executable")
        with patch.object(cache, "identity", return_value=native), patch.object(cache, "deps_eligible", return_value=True):
            cache.record("native", Path("native-bundle"), Path("unused"))
            Path("target/debug/rhwp").unlink()
            cache.restore("native", Path("native-bundle"), Path("evidence/build.json"), origin="trusted-branch-cache")
            self.assertEqual(Path("target/debug/rhwp").read_text(), "native executable")
            self.assertEqual(cache.read_json(Path("evidence/native-reuse.json"))["producer_source_sha"], self.producer_sha)
            (Path("native-bundle") / "rhwp").write_text("wrong")
            with self.assertRaisesRegex(ValueError, "changed bundle file"):
                cache.validate_bundle("native", Path("native-bundle"))

    def test_artifact_archive_does_not_extract_unexpected_paths(self):
        bundle = self.prepare_wasm()
        archive = self.root / "artifact.zip"
        with zipfile.ZipFile(archive, "w") as zipped:
            for path in bundle.rglob("*"):
                if path.is_file():
                    zipped.write(path, path.relative_to(bundle))
        cache.unpack_archive(archive, self.root / "unpacked")
        with patch.object(cache, "identity", return_value=self.ident):
            cache.validate_bundle("wasm", self.root / "unpacked")
        with zipfile.ZipFile(archive, "a") as zipped:
            zipped.writestr("../outside", "no")
        with self.assertRaisesRegex(ValueError, "unexpected artifact"):
            cache.unpack_archive(archive, self.root / "rejected")
        self.assertFalse((self.root / "outside").exists())

    def test_run_filter_checks_candidate_even_with_missing_pr_link(self):
        pr = {"number": 123, "base": {"ref": "devel"}, "head": {"sha": "a" * 40, "ref": "topic", "repo": {"id": 5}}}
        run = {"event": "pull_request", "head_sha": "a" * 40, "head_branch": "topic", "head_repository": {"id": 5}, "pull_requests": []}
        self.assertTrue(cache.matched_run(run, pr))
        self.assertFalse(cache.matched_run({**run, "event": "workflow_dispatch"}, pr))
        self.assertFalse(cache.matched_run({**run, "head_repository": {"id": 6}}, pr))
        self.assertFalse(cache.matched_run({**run, "pull_requests": [{"number": 124, "base": {"ref": "devel"}}]}, pr))

    def test_shared_artifact_download_uses_exact_attempt_and_preserves_bytes(self):
        bundle = self.prepare_wasm(shared=True)
        archive = self.root / "producer.zip"
        with zipfile.ZipFile(archive, "w") as zipped:
            for path in bundle.rglob("*"):
                if path.is_file():
                    zipped.write(path, path.relative_to(bundle))
        pr = {"number": 123, "base": {"ref": "devel"}, "head": {"sha": "a" * 40, "ref": "topic", "repo": {"id": 5}}}
        self.event.write_text(json.dumps({"pull_request": pr}))
        run = {"id": 11, "run_attempt": 2, "event": "pull_request", "head_sha": "a" * 40, "head_branch": "topic",
               "head_repository": {"id": 5}, "pull_requests": [], "status": "in_progress"}
        responses = [{"workflow_runs": [run]}, {"jobs": [{"name": "Frontend package gates", "status": "in_progress",
                        "steps": [{"name": "Upload shared standard WASM", "conclusion": "success"}]}]},
                     {"artifacts": [{"id": 99, "name": "rhwp-standard-wasm-11-2", "expired": False,
                                     "size_in_bytes": archive.stat().st_size, "digest": "sha256:" + cache.digest(archive)["sha256"]}]}]
        real_run = subprocess.run
        def download(args, **kwargs):
            if args[:2] == ["gh", "api"]:
                self.assertTrue(args[-1].endswith("/artifacts/99/zip"))
                kwargs["stdout"].write(archive.read_bytes())
                return subprocess.CompletedProcess(args, 0)
            return real_run(args, **kwargs)
        # PR #11319 uploaded after 936 s. Poll across the old 720 s cut-off,
        # then exercise the real digest, exact-attempt and package checks.
        clock = 0

        def advance(seconds):
            nonlocal clock
            clock += seconds

        def producer(endpoint):
            if "/jobs?" in endpoint:
                self.assertIn("/attempts/2/jobs", endpoint)
                if clock >= 936:
                    return responses[1]
                return {"jobs": [{"name": "Frontend package gates", "status": "in_progress",
                                  "steps": [{"name": "Build optimized WASM for frontend Canvas gates",
                                             "status": "in_progress"},
                                            {"name": "Upload shared standard WASM", "status": "pending"}]}]}
            return responses[2] if "/artifacts?" in endpoint else responses[0]

        with patch.dict(os.environ, {"GITHUB_REPOSITORY": "owner/repo"}), patch.object(cache, "identity", return_value=self.ident), \
                patch.object(cache, "api", producer), patch.object(subprocess, "run", side_effect=download), \
                patch.object(cache.time, "monotonic", lambda: clock), patch.object(cache.time, "sleep", advance):
            cache.shared_wasm(Path("consumer/build.json"), 1064)
            self.assertGreaterEqual(clock, 936)
            self.assertLess(clock, 1064)
        manifest = cache.read_json(Path("consumer/build.json"))
        self.assertEqual(manifest["reuse"]["origin"], "same-pr-ci-artifact")
        self.assertEqual(manifest["reuse"]["producer_run_id"], "11")
        self.assertEqual(manifest["source_sha"], self.producer_sha)
        self.assertEqual(cache.digest(Path("pkg/rhwp.js")), manifest["artifacts"]["rhwp.js"])

    def test_wait_tracks_producer_progress_and_reserves_fallback(self):
        pr = {"number": 123, "base": {"ref": "devel"}, "head": {"sha": "a" * 40, "ref": "topic", "repo": {"id": 5}}}
        self.event.write_text(json.dumps({"pull_request": pr}))
        run = {"id": 11, "run_attempt": 2, "event": "pull_request", "head_sha": "a" * 40, "head_branch": "topic",
               "head_repository": {"id": 5}, "pull_requests": [], "status": "in_progress"}
        build = {"name": "Build optimized WASM for frontend Canvas gates", "status": "in_progress"}
        upload = {"name": "Upload shared standard WASM", "status": "pending"}
        for phase, budget, expected in [
            ("queued", 1050, 720), ("building", 1050, 1050), ("uploading", 1050, 1050),
            ("building", 85, 85), ("failure", 1050, 0), ("cancelled", 1050, 0),
            ("skipped", 1050, 0), ("upload-failed", 1050, 0),
        ]:
            with self.subTest(phase=phase, budget=budget):
                steps = [build, upload]
                if phase == "queued":
                    steps = []
                elif phase == "uploading":
                    steps = [dict(build, status="completed", conclusion="success"), dict(upload, status="in_progress")]
                elif phase == "upload-failed":
                    steps = [build, dict(upload, status="completed", conclusion="failure")]
                elif phase != "building":
                    steps = [dict(build, status="completed", conclusion=phase), upload]
                job = {"name": "Frontend package gates", "status": "in_progress", "steps": steps}
                clock = 0

                def advance(seconds):
                    nonlocal clock
                    clock += seconds

                def api(endpoint):
                    return {"jobs": [job]} if "/jobs?" in endpoint else {"workflow_runs": [run]}

                with patch.dict(os.environ, {"GITHUB_REPOSITORY": "owner/repo"}), patch.object(cache, "api", api), \
                        patch.object(cache.time, "monotonic", lambda: clock), patch.object(cache.time, "sleep", advance):
                    with self.assertRaises(ValueError):
                        cache.shared_wasm(Path("build.json"), budget)
                self.assertEqual(clock, expected)

    def test_missing_producer_falls_back_without_hanging(self):
        event = {"pull_request": {"number": 123, "base": {"ref": "devel"}, "head": {"sha": "a" * 40}}}
        self.event.write_text(json.dumps(event))
        with patch.dict(os.environ, {"GITHUB_REPOSITORY": "owner/repo"}), patch.object(cache, "api", return_value={"workflow_runs": []}):
            with self.assertRaisesRegex(ValueError, "bounded wait"):
                cache.shared_wasm(Path("build.json"), 0)


if __name__ == "__main__":
    unittest.main()
