#!/usr/bin/env python3
"""Time one ordinary nextest run without changing test selection or concurrency."""
import argparse
import json
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import time

ANSI = re.compile(r"\x1b\[[0-9;]*m")
CASE = re.compile(r"^\s*(?:PASS|FAIL|LEAK|TIMEOUT)\s+\[\s*([\d.]+)s\]\s")


def save(report, command, events, state, code=None):
    payload = {"state": state, "command": command, "exit_code": code,
               "seconds_since_launch": {name: round(value, 4) for name, value in events.items()}}
    with tempfile.NamedTemporaryFile(mode="w", dir=report.parent, delete=False, encoding="utf-8") as tmp:
        json.dump(payload, tmp, indent=2)
        tmp.write("\n")
    Path(tmp.name).replace(report)


def run(args, report):
    start = time.monotonic()
    events = {}
    command = ["cargo", "nextest", "run", *args]
    if "--lib" not in args:
        command[:0] = ["node", str(Path(__file__).with_name("with-test-cli.mjs"))]
    save(report, command, events, "running")
    # nextest's human reporter writes to stderr. Leave stdout (including any
    # machine-readable test output) connected directly to the caller.
    child = subprocess.Popen(command, stderr=subprocess.PIPE)
    try:
        for raw in child.stderr:
            now = time.monotonic() - start
            line = ANSI.sub("", raw.decode("utf-8", "replace"))
            sys.stderr.buffer.write(raw)
            sys.stderr.buffer.flush()
            previous_count = len(events)
            if re.match(r"^\s*Finished .+ profile ", line) and "run_start" not in events:
                events["compile_finished"] = now
            if re.match(r"^\s*Starting \d+ tests? across ", line):
                events.setdefault("run_start", now)
            if "run_start" in events and (match := CASE.match(line)):
                # Human output reports completion. Subtract the reported duration.
                estimate = max(events["run_start"], now - float(match[1]))
                events["first_test_start_estimate"] = min(estimate, events.get("first_test_start_estimate", now))
                events.setdefault("first_result", now)
            if re.match(r"^\s*Summary \[", line):
                events["summary"] = now
            if len(events) != previous_count:
                save(report, command, events, "running")
    except BaseException:
        child.terminate()
        child.wait()
        save(report, command, events, "interrupted")
        raise
    finally:
        child.stderr.close()
    code = child.wait()
    events["exit"] = time.monotonic() - start
    save(report, command, events, "finished", code)
    return code if code >= 0 else 128 - code


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--timing", required=True, type=Path)
    parser.add_argument("args", nargs=argparse.REMAINDER)
    args = parser.parse_args()
    if not args.args or args.args[0] != "--":
        parser.error("pass the original cargo nextest run arguments after --")
    args.timing.parent.mkdir(parents=True, exist_ok=True)
    with args.timing.open("x", encoding="utf-8") as stream:
        stream.write('{"state":"incomplete"}\n')
    sys.exit(run(args.args[1:], args.timing))


if __name__ == "__main__":
    main()
