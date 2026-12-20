"""Run the CI collectors against small suites with missing and duplicate cases."""
import shutil
import subprocess
import sys
import tempfile
import textwrap
import unittest
from pathlib import Path

SCRIPTS = Path(__file__).resolve().parents[1]


class WorkflowContractExecutionTests(unittest.TestCase):
    def run_fixture(self, command, runner, filename, source):
        with tempfile.TemporaryDirectory() as temp:
            scripts = Path(temp, "scripts")
            tests = scripts / "tests"
            tests.mkdir(parents=True)
            shutil.copyfile(SCRIPTS / runner, scripts / runner)
            (tests / filename).write_text(textwrap.dedent(source), encoding="utf-8")
            return subprocess.run([command, str(scripts / runner)], cwd=temp, text=True,
                                  stdout=subprocess.PIPE, stderr=subprocess.STDOUT)

    def test_python_detects_discovered_test_that_never_started(self):
        result = self.run_fixture(sys.executable, "run-workflow-contracts.py", "test_workflow_sample.py", """
            import unittest
            class Example(unittest.TestCase):
                def test_sample(self): pass
                def run(self, result=None): return result
        """)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("missing=['test_workflow_sample.Example.test_sample']", result.stdout)

    def test_python_rejects_start_without_terminal_result(self):
        result = self.run_fixture(sys.executable, "run-workflow-contracts.py", "test_workflow_sample.py", """
            import unittest
            class Example(unittest.TestCase):
                def test_sample(self): pass
                def run(self, result=None):
                    result.startTest(self)
                    result.stopTest(self)
                    return result
        """)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("unfinished=['test_workflow_sample.Example.test_sample']", result.stdout)

    def test_python_detects_duplicate_id(self):
        result = self.run_fixture(sys.executable, "run-workflow-contracts.py", "test_workflow_sample.py", """
            import unittest
            class Example(unittest.TestCase):
                def test_sample(self): pass
            def load_tests(loader, tests, pattern):
                return unittest.TestSuite([Example("test_sample"), Example("test_sample")])
        """)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("duplicate=['test_workflow_sample.Example.test_sample']", result.stdout)

    def test_node_detects_file_without_registered_tests(self):
        result = self.run_fixture("node", "run-workflow-contracts.mjs", "sample.test.cjs", "")
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("No completed tests in", result.stdout)

    def test_node_detects_duplicate_registered_id(self):
        result = self.run_fixture("node", "run-workflow-contracts.mjs", "sample.test.cjs", """
            const test = require('node:test');
            for (let i = 0; i < 2; i++) test('same', () => {});
        """)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("Duplicate test:enqueue", result.stdout)
