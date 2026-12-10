"""Collect Python workflow contracts and verify that each discovered ID ran once."""
import sys
import unittest
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
TESTS = ROOT / "scripts/tests"
sys.path.insert(0, str(ROOT))


def cases(suite):
    for item in suite:
        if isinstance(item, unittest.TestSuite):
            yield from cases(item)
        else:
            yield item


class ContractResult(unittest.TextTestResult):
    def __init__(self, *args, **kwargs):
        super().__init__(*args, **kwargs)
        self.started = Counter()
        self.succeeded = Counter()

    def startTest(self, test):
        self.started[test.id()] += 1
        super().startTest(test)

    def addSuccess(self, test):
        self.succeeded[test.id()] += 1
        super().addSuccess(test)


def main():
    suite = unittest.defaultTestLoader.discover(str(TESTS), pattern="test_*workflow*.py")
    expected = Counter(case.id() for case in cases(suite))
    files = {path.stem for path in TESTS.glob("test_*workflow*.py")}
    empty = files - {name.split(".")[0] for name in expected}
    result = unittest.TextTestRunner(resultclass=ContractResult, verbosity=2).run(suite)
    missing = sorted(expected.keys() - result.started.keys())
    repeated = sorted(name for name, count in (expected | result.started).items() if count > 1)
    unexpected = sorted(result.started.keys() - expected.keys())
    reported = result.succeeded.copy()
    for outcomes in (result.skipped, result.expectedFailures, result.failures, result.errors):
        reported.update(test.id() for test, _ in outcomes)
    reported.update(test.id() for test in result.unexpectedSuccesses)
    unfinished = sorted(result.started.keys() - reported.keys())
    print(f"Workflow contracts: {len(files)} files, {len(expected)} IDs, {result.testsRun} run, "
          f"{len(result.skipped)} skipped")
    if empty or missing or repeated or unexpected or unfinished:
        print(f"Empty files={sorted(empty)}, missing={missing}, duplicate={repeated}, unexpected={unexpected}, "
              f"unfinished={unfinished}",
              file=sys.stderr)
        return 1
    return int(not expected or not result.wasSuccessful())


if __name__ == "__main__":
    sys.exit(main())
