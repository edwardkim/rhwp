#!/usr/bin/env python3
"""Time one ordinary nextest run without changing test selection or concurrency."""
import argparse
import json
from pathlib import Path
import re
import subprocess
import sys
import time

ANSI = re.compile(r"\x1b\[[0-9;]*m")
CASE = re.compile(r"^\s*(?:PASS|FAIL|LEAK|TIMEOUT)\s+\[\s*([\d.]+)s\]\s")


def run(args, report):
    start = time.monotonic()
    events = {}
    child = subprocess.Popen(["cargo", "nextest", "run", *args], stdout=subprocess.PIPE,
                             stderr=subprocess.STDOUT)
    try:
        for raw in child.stdout:
            now = time.monotonic() - start
            line = ANSI.sub("", raw.decode("utf-8", "replace"))
            sys.stdout.buffer.write(raw)
            sys.stdout.buffer.flush()
            if re.match(r"^\s*Finished .+ profile ", line) and "run_start" not in events:
                events["compile_finished"] = now
            if re.match(r"^\s*Starting \d+ tests? across ", line):
                events.setdefault("run_start", now)
            if "run_start" in events and (match := CASE.match(line)):
                # Human output reports completion. Subtract the duration libtest
                # reported, keeping the earliest estimate across parallel tests.
                estimate = max(events["run_start"], now - float(match[1]))
                events["first_test_start_estimate"] = min(estimate, events.get("first_test_start_estimate", now))
                events.setdefault("first_result", now)
            if re.match(r"^\s*Summary \[", line):
                events["summary"] = now
    except BaseException:
        child.terminate()
        child.wait()
        raise
    finally:
        child.stdout.close()
    code = child.wait()
    events["exit"] = time.monotonic() - start
    report.write_text(json.dumps({"command": child.args, "exit_code": code,
                                  "seconds_since_launch": {k: round(v, 4) for k, v in events.items()}},
                                 indent=2) + "\n", encoding="utf-8")
    return code if code >= 0 else 128 - code


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--timing", required=True, type=Path)
    parser.add_argument("args", nargs=argparse.REMAINDER)
    args = parser.parse_args()
    if not args.args or args.args[0] != "--":
        parser.error("pass the original cargo nextest run arguments after --")
    args.timing.parent.mkdir(parents=True, exist_ok=True)
    # Reserve a fresh report path, so a failed/interrupted run cannot expose stale timings.
    with args.timing.open("x", encoding="utf-8") as stream:
        stream.write('{"state":"incomplete"}\n')
    sys.exit(run(args.args[1:], args.timing))


if __name__ == "__main__":
    main()
