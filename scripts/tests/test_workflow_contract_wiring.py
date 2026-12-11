"""Verify the contract runners are invoked once in the impact-conditioned lint job."""
from __future__ import annotations

import re
import unittest
from pathlib import Path


REPO_ROOT = Path(__file__).resolve().parents[2]
TESTS_DIR = REPO_ROOT / "scripts/tests"
CI_WORKFLOW = REPO_ROOT / ".github/workflows/ci.yml"

# workflow YAML 을 읽어 계약을 단언하는 테스트의 파일명 패턴.
CONTRACT_TEST_PATTERN = re.compile(r"^test_.*workflow.*\.py$")


def contract_test_files() -> list[str]:
    return sorted(
        path.name
        for path in TESTS_DIR.glob("test_*.py")
        if CONTRACT_TEST_PATTERN.match(path.name)
    )


def node_contract_test_files() -> list[str]:
    return sorted(path.name for path in TESTS_DIR.glob("*.test.cjs"))


class WorkflowContractWiringTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls) -> None:
        cls.ci = CI_WORKFLOW.read_text(encoding="utf-8")

    def test_lint_invokes_each_contract_runner_once(self):
        body = re.search(r"(?ms)^  lint:\n.*?(?=^  [A-Za-z0-9_-]+:\n|\Z)", self.ci).group()
        commands = [line.strip() for line in body.splitlines()]
        for command in ("python3 scripts/run-workflow-contracts.py",
                        "node scripts/run-workflow-contracts.mjs"):
            self.assertEqual(commands.count(command), 1, command)
        for name in [*contract_test_files(), *node_contract_test_files()]:
            self.assertFalse(any(f"scripts/tests/{name}" in line for line in commands
                                 if line.startswith(("python3 ", "node "))), name)

    def test_crates_io_archive_and_source_preflight_contracts_are_invoked(self):
        for name in ["test_crates_io_source_preflight.py", "test_crates_io_publish_preflight.py"]:
            self.assertIn(f"scripts/tests/{name}", self.ci)

    def test_visual_sweep_png_contracts_are_discovered_by_lint(self):
        lint_job = re.search(
            r"(?ms)^  lint:\n.*?(?=^  [A-Za-z0-9_-]+:\n|\Z)", self.ci
        )
        self.assertIsNotNone(lint_job)
        body = lint_job.group(0)
        self.assertIn(
            "-m unittest discover -s scripts/tests -p 'test_visual_sweep*.py'", body
        )
        discovered = {path.name for path in TESTS_DIR.glob("test_visual_sweep*.py")}
        self.assertIn("test_visual_sweep_alpha.py", discovered)
        self.assertIn("test_visual_sweep_workers.py", discovered)

    def test_font_trace_contracts_reuse_the_existing_fresh_wasm_job(self):
        frontend_job = re.search(
            r"(?ms)^  frontend-package-gates:\n.*?(?=^  [A-Za-z0-9_-]+:\n|\Z)",
            self.ci,
        )
        self.assertIsNotNone(frontend_job)
        body = frontend_job.group(0)
        build_position = body.index("wasm-pack build --target web --dev")
        for name in ["font_decision_trace_contract.test.mjs", "font_decision_trace_e2e.test.mjs"]:
            invocation = f"scripts/tests/{name}"
            self.assertEqual(body.count(invocation), 1, "동일 검사를 중복 실행하지 않는다")
            self.assertGreater(body.index(invocation), build_position, "fresh WASM 이후 실행한다")
        self.assertIn("contents: read", body)
        self.assertNotIn("contents: write", body)


if __name__ == "__main__":
    unittest.main()
