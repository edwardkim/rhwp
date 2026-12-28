"""Local contracts for immutable source candidates, not registry publication."""

from __future__ import annotations

import hashlib
import json
import os
import subprocess
import sys
import tarfile
import tempfile
import tomllib
import unittest
from pathlib import Path

from scripts.crates_io_source_preflight import PreflightError, build_report, select_files


class CliDistributionTests(unittest.TestCase):
    def test_offline_reference_sources_follow_the_cli(self):
        from tools.cli_source_inventory import SOURCE, cli_commands, stateless_tools

        self.assertTrue((SOURCE / "agent_profiles.rs").is_file())
        self.assertIn("info", {cmd["name"] for cmd in cli_commands()})
        self.assertIn("hwp_info", {tool["name"] for tool in stateless_tools()})

    def test_cli_resources_must_match_at_the_packaged_ref(self):
        from scripts.crates_io_source_preflight import check_cli_resources

        files = {p: f"crates/rhwp-cli/{p}" for p in ("LICENSE", "THIRD_PARTY_LICENSES.md", "llms.txt")}
        runtime = {"files": [{"consumer": "crates/rhwp-cli/src/mcp_serve.rs", "path": files["llms.txt"]}]}
        tree = {path: ("100644", source) for source, copy in files.items() for path in (source, copy)}
        check_cli_resources(tree, files, runtime)
        for source in files:
            with self.subTest(source=source):
                with self.assertRaisesRegex(PreflightError, "stale CLI resource"):
                    check_cli_resources({**tree, source: ("100644", "updated")}, files, runtime)
                with self.assertRaisesRegex(PreflightError, "CLI resource omitted"):
                    check_cli_resources(tree, {k: v for k, v in files.items() if k != source}, runtime)

    def test_standalone_cli_matches_root_and_embedded_resources(self):
        from scripts.sync_cli_resources import PACKAGE, ROOT, resources, sync
        sync(ROOT)
        policy_dir = ROOT / "packaging/crates-io"
        runtime = json.loads((policy_dir / "runtime-files.json").read_text())
        copies = list(resources(runtime))
        self.assertEqual(len(set(copies)), 13)  # Eleven MCP resources and two notices.
        specs = json.loads((policy_dir / "source-policy.json").read_text())["packages"]
        target, = [s for s in specs if s["source"] == PACKAGE.as_posix()]
        manifest = tomllib.loads((ROOT / PACKAGE / "Cargo.toml").read_text())
        core = tomllib.loads((ROOT / "Cargo.toml").read_text())
        self.assertFalse(core.get("bin"))
        self.assertNotIn("rhwp-cli", core["dependencies"])
        self.assertEqual(manifest["dependencies"]["rhwp"]["version"], "=" + core["package"]["version"])
        self.assertFalse(manifest["dependencies"]["rhwp"]["default-features"])
        self.assertEqual(manifest["package"]["version"], core["package"]["version"])
        self.assertEqual(manifest["features"]["default"], core["features"]["default"])
        for name in core["features"].keys() - {"default", "subsecond-dev"}:
            self.assertIn("rhwp/" + name, manifest["features"][name])
        self.assertEqual(target["include"], [p.removeprefix("/") for p in manifest["package"]["include"]])
        for path in copies:
            self.assertIn(path.as_posix(), target["include"])
            if path.name not in {"LICENSE", "THIRD_PARTY_LICENSES.md"}:
                self.assertNotIn("/" + path.as_posix(), core["package"]["include"])


class PackageExclusionTests(unittest.TestCase):
    def test_remove_only_the_named_file_and_exact_subtree(self):
        tree = dict.fromkeys(["Cargo.toml", "src/lib.rs", "src/tests.rs",
                              "src/other/tests.rs", "src/check/x/y", "src/checked/x"],
                             ("100644", "oid"))
        spec = {"source": ".", "include": [
            "Cargo.toml", "src/**", "!/src/tests.rs", "!/src/check/**",
        ]}
        self.assertEqual(set(select_files(spec, tree)),
                         {"Cargo.toml", "src/lib.rs", "src/other/tests.rs", "src/checked/x"})

    def test_exclusions_are_package_relative_and_allow_later_includes(self):
        tree = dict.fromkeys(["leaf/Cargo.toml", "leaf/src/tests.rs", "leaf/src/lib.rs",
                              "src/tests.rs"], ("100644", "oid"))
        spec = {"source": "leaf", "include": [
            "Cargo.toml", "src/**", "!/src/**", "src/lib.rs",
        ]}
        self.assertEqual(select_files(spec, tree),
                         {"Cargo.toml": "leaf/Cargo.toml", "src/lib.rs": "leaf/src/lib.rs"})

    def test_missing_unsafe_or_ambiguous_exclusions_fail(self):
        tree = dict.fromkeys(["Cargo.toml", "src/lib.rs"], ("100644", "oid"))
        for error, patterns in (
            ("unmatched exclusion", ["!/src/missing.rs", "!/src/missing/**"]),
            ("unsafe", ["!/../src/lib.rs", "!//src/lib.rs", "!/src/./lib.rs"]),
            ("unsupported exclusion", ["!src/lib.rs", "!/src/*.rs", "!/src/**/tests.rs"]),
            ("manifest omitted", ["!/Cargo.toml"]),
        ):
            for pattern in patterns:
                with self.subTest(pattern=pattern), self.assertRaisesRegex(PreflightError, error):
                    select_files({"source": ".", "include": ["Cargo.toml", "src/**", pattern]}, tree)


class CargoReservedFileTests(unittest.TestCase):
    def test_cargo_generated_root_names_cannot_be_selected_as_source(self):
        for name in ("Cargo.toml.orig", ".cargo_vcs_info.json"):
            for pattern in (name, "*"):
                with self.subTest(name=name, pattern=pattern):
                    tree = {p: ("100644", "blob") for p in ("Cargo.toml", name)}
                    spec = {"source": ".", "include": ["Cargo.toml", pattern]}
                    with self.assertRaisesRegex(PreflightError, "Cargo-reserved"):
                        select_files(spec, tree)

    def test_extra_source_mapping_cannot_override_generated_manifest(self):
        tree = {p: ("100644", "blob") for p in ("Cargo.toml", "upstream/Cargo.toml.orig")}
        spec = {"source": ".", "include": ["Cargo.toml"],
                "extra_repository_files": {"Cargo.toml.orig": "upstream/Cargo.toml.orig"}}
        with self.assertRaisesRegex(PreflightError, "Cargo-reserved"):
            select_files(spec, tree)

    def test_original_manifest_can_be_preserved_under_upstream(self):
        tree = {p: ("100644", "blob") for p in ("Cargo.toml", "upstream/Cargo.toml.orig")}
        selected = select_files({"source": ".", "include": ["Cargo.toml", "upstream/**"]}, tree)
        self.assertEqual(selected["upstream/Cargo.toml.orig"], "upstream/Cargo.toml.orig")


class SourcePreflightTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.repo = Path(self.temp.name)
        self.git("init", "-q")
        self.git("config", "user.name", "Source Contract")
        self.git("config", "user.email", "source@example.invalid")
        self.write(".gitignore", "output/\n")
        self.write("LICENSE", "fixture license text\n")
        self.write("Cargo.toml", '[package]\nname="root-fixture"\nversion="0.1.0"\nlicense="MIT"\n[dependencies]\nleaf={path="leaf"}\n')
        self.write("src/lib.rs", 'pub const INPUT: &[u8] = include_bytes!("../assets/runtime.bin");\n')
        self.write("assets/runtime.bin", "fixture runtime data\n")
        self.write("leaf/Cargo.toml", '[package]\nname="leaf"\nversion="0.1.0"\nlicense="MIT"\npublish=false\n')
        self.write("leaf/src/lib.rs", "pub fn leaf() {}\n")
        self.commit()
        self.policy = {
            "schema_version": 1, "status": "proposal", "packages": [
                {"source": "leaf", "published_name": "leaf", "version": "0.1.0",
                 "include": ["Cargo.toml", "src/**"], "extra_repository_files": {"LICENSE": "LICENSE"}, "local_dependencies": []},
                {"source": ".", "published_name": "root-fixture", "version": "0.9.0",
                 "include": ["Cargo.toml", "LICENSE", "src/**", "assets/runtime.bin"], "local_dependencies": ["leaf"]},
            ],
        }
        self.runtime = {"schema_version": 1, "files": [{"consumer": "src/lib.rs", "path": "assets/runtime.bin"}]}

    def git(self, *args):
        return subprocess.check_output(["git", *args], cwd=self.repo).decode().strip()

    def write(self, name, content):
        path = self.repo / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(content)

    def commit(self):
        self.git("add", "-A")
        self.git("commit", "-qm", "fixture")

    def run_check(self, destination="output/run"):
        return build_report(self.repo, self.policy, self.runtime, self.repo / destination)

    def test_reuse_compares_only_packaged_inputs_at_the_requested_ref(self):
        origin = self.git("rev-parse", "HEAD")
        leaf = self.policy["packages"][0]
        leaf["published_origin"] = {"source_sha": origin, "archive_sha256": "1" * 64}
        self.write("leaf/tests/local.rs", "// not packaged\n")
        self.commit()
        clean = self.git("rev-parse", "HEAD")
        self.write("leaf/src/lib.rs", "pub fn new_api() {}\n")
        self.commit()
        build_report(self.repo, self.policy, self.runtime, self.repo / "output/clean", clean)
        with self.assertRaisesRegex(PreflightError, "published source differs: leaf.*src/lib.rs"):
            self.run_check()
        del leaf["published_origin"]
        self.run_check()

    def test_reuse_detects_removed_source_and_changed_extra_file(self):
        self.write("leaf/src/old.rs", "pub fn old_api() {}\n")
        self.commit()
        self.policy["packages"][0]["published_origin"] = {
            "source_sha": self.git("rev-parse", "HEAD"), "archive_sha256": "1" * 64,
        }
        (self.repo / "leaf/src/old.rs").unlink()
        self.commit()
        with self.assertRaisesRegex(PreflightError, "published source differs: leaf.*src/old.rs"):
            self.run_check()
        self.write("leaf/src/old.rs", "pub fn old_api() {}\n")
        self.write("LICENSE", "updated license\n")
        self.commit()
        with self.assertRaisesRegex(PreflightError, "published source differs: leaf.*LICENSE"):
            self.run_check()

    def test_reuse_requires_readable_origin(self):
        leaf = self.policy["packages"][0]
        for sha, message in (("HEAD", "invalid published source SHA"),
                             ("0" * 40, "published source unavailable")):
            with self.subTest(sha=sha):
                leaf["published_origin"] = {"source_sha": sha, "archive_sha256": "1" * 64}
                with self.assertRaisesRegex(PreflightError, message):
                    self.run_check()

    def test_reproducible_archive_retains_original_manifest_and_never_claims_publish_ready(self):
        first = self.run_check("output/first")
        second = self.run_check("output/second")
        self.assertEqual(first["packages"], second["packages"])
        self.assertFalse(first["publish_ready"])
        self.assertFalse(first["cargo_verified"])
        self.assertEqual(first["dependency_order"], ["leaf", "root-fixture"])
        self.assertEqual({x["kind"] for x in first["manifest_blockers"]}, {"publish_false", "path_version_missing"})
        with tarfile.open(self.repo / "output/first/root-fixture.source.tar.gz") as archive:
            manifest = archive.extractfile("root-fixture-source/Cargo.toml").read()
        self.assertIn(b'version="0.1.0"', manifest)
        self.assertEqual(self.git("status", "--porcelain"), "")

    def test_dirty_source_and_untracked_secrets_do_not_enter_commit_snapshot(self):
        first = self.run_check("output/first")
        self.write("src/lib.rs", "dirty workspace text\n")
        self.write("src/untracked.env", "SECRET=do-not-package\n")
        second = self.run_check("output/second")
        self.assertEqual(first["packages"], second["packages"])
        with tarfile.open(self.repo / "output/second/root-fixture.source.tar.gz") as archive:
            self.assertNotIn("root-fixture-source/src/untracked.env", archive.getnames())
            self.assertIn(b"include_bytes!", archive.extractfile("root-fixture-source/src/lib.rs").read())

    def test_missing_runtime_input_is_rejected(self):
        self.policy["packages"][1]["include"].remove("assets/runtime.bin")
        with self.assertRaisesRegex(PreflightError, "runtime source omitted"):
            self.run_check()

    def test_new_notice_cannot_be_silently_dropped(self):
        self.write("leaf/NOTICE", "required notice\n")
        self.commit()
        with self.assertRaisesRegex(PreflightError, "provenance source omitted"):
            self.run_check()

    def test_license_copy_is_required(self):
        self.policy["packages"][0]["extra_repository_files"] = {}
        with self.assertRaisesRegex(PreflightError, "license text missing"):
            self.run_check()

    def test_parent_archive_path_is_rejected(self):
        self.policy["packages"][0]["extra_repository_files"] = {"../LICENSE": "LICENSE"}
        with self.assertRaisesRegex(PreflightError, "unsafe"):
            self.run_check()

    def test_tracked_private_source_is_rejected(self):
        self.write("mydocs/privacy/secret", "private fixture\n")
        self.commit()
        self.policy["packages"][1]["include"].append("mydocs/privacy/**")
        with self.assertRaisesRegex(PreflightError, "private/generated/corpus"):
            self.run_check()

    def test_symlink_input_is_rejected(self):
        os.symlink("../LICENSE", self.repo / "src/link.rs")
        self.commit()
        with self.assertRaisesRegex(PreflightError, "non-regular Git entry"):
            self.run_check()

    def test_output_outside_ignored_directory_is_rejected_without_mutation(self):
        original = (self.repo / "Cargo.toml").read_bytes()
        with self.assertRaisesRegex(PreflightError, "below repository output"):
            self.run_check("Cargo.toml")
        self.assertEqual((self.repo / "Cargo.toml").read_bytes(), original)

    def test_output_symlink_cannot_overwrite_repository_source(self):
        out = self.repo / "output/run"
        out.mkdir(parents=True)
        os.symlink(self.repo / "Cargo.toml", out / "leaf.source.tar.gz")
        original = (self.repo / "Cargo.toml").read_bytes()
        with self.assertRaisesRegex(PreflightError, "unsafe output file"):
            self.run_check()
        self.assertEqual((self.repo / "Cargo.toml").read_bytes(), original)

    def test_cycle_in_actual_source_dependencies_is_rejected(self):
        with (self.repo / "leaf/Cargo.toml").open("a") as manifest:
            manifest.write('[dependencies]\nroot-fixture={path="..",version="0.1"}\n')
        self.commit()
        self.policy["packages"][0]["local_dependencies"] = ["root-fixture"]
        with self.assertRaisesRegex(PreflightError, "cycle"):
            self.run_check()

    def test_declared_graph_cannot_hide_a_real_path_dependency(self):
        self.policy["packages"][1]["local_dependencies"] = []
        with self.assertRaisesRegex(PreflightError, "graph mismatch"):
            self.run_check()

    def test_unknown_schema_is_rejected(self):
        self.policy["schema_version"] = 2
        with self.assertRaisesRegex(PreflightError, "unsupported source policy"):
            self.run_check()

    def test_workspace_inherited_path_dependency_is_not_hidden(self):
        self.write("Cargo.toml", '[package]\nname="root-fixture"\nversion="0.1.0"\nlicense="MIT"\n[workspace.dependencies]\nleaf={path="leaf",version="0.1"}\n[dependencies]\nleaf={workspace=true}\n')
        self.commit()
        result = self.run_check()
        self.assertEqual(result["dependency_order"], ["leaf", "root-fixture"])
        self.assertNotIn("path_version_missing", {r["kind"] for r in result["manifest_blockers"]})

    def test_root_patch_is_reported_without_being_applied(self):
        with (self.repo / "Cargo.toml").open("a") as manifest:
            manifest.write('[patch.crates-io]\nleaf={path="leaf"}\n')
        self.commit()
        result = self.run_check()
        self.assertIn("root_patch_not_propagated", {r["kind"] for r in result["manifest_blockers"]})

    def test_relocated_runtime_input_is_rejected(self):
        self.policy["packages"][1]["include"].remove("assets/runtime.bin")
        self.policy["packages"][1]["extra_repository_files"] = {"relocated.bin": "assets/runtime.bin"}
        with self.assertRaisesRegex(PreflightError, "not preserved within one package"):
            self.run_check()

    def test_font_provenance_must_travel_with_the_asset(self):
        payload = b"synthetic font bytes"
        (self.repo / "assets/font.otf").write_bytes(payload)
        self.write("assets/font-source.txt", "fixture provenance\n")
        self.write("assets/fonts/licenses/font-notices.json", json.dumps({
            "repositoryOnlyFonts": [{"repositoryPath": "assets/font.otf",
                "sha256": hashlib.sha256(payload).hexdigest(), "licenseFiles": ["LICENSE"],
                "provenance": "assets/font-source.txt"}],
        }))
        self.commit()
        self.policy["packages"][1]["include"].append("assets/font.otf")
        with self.assertRaisesRegex(PreflightError, "font license/provenance omitted"):
            self.run_check()
        self.policy["packages"][1]["include"].append("assets/font-source.txt")
        result = self.run_check()
        self.assertEqual(len(result["font_assets_checked"]), 1)

    def test_cli_failure_replaces_a_previous_pass_report(self):
        self.write("policy.json", json.dumps(self.policy))
        self.write("runtime.json", json.dumps(self.runtime))
        tool = Path(__file__).resolve().parents[1] / "crates_io_source_preflight.py"
        command = [sys.executable, str(tool), "--repo", str(self.repo),
                   "--policy", "policy.json", "--runtime-files", "runtime.json"]
        result = subprocess.run(command, capture_output=True)
        self.assertEqual(result.returncode, 0, result.stderr)
        report = self.repo / "output/pr-review/issue8174/source-preflight/source-preflight.json"
        self.assertEqual(json.loads(report.read_text())["source_check"], "pass")
        self.policy["packages"][1]["include"].remove("assets/runtime.bin")
        self.write("policy.json", json.dumps(self.policy))
        result = subprocess.run(command, capture_output=True)
        self.assertEqual(result.returncode, 2)
        self.assertEqual(json.loads(report.read_text())["source_check"], "failed")
        self.assertFalse(json.loads(report.read_text())["publish_ready"])


if __name__ == "__main__":
    unittest.main()
