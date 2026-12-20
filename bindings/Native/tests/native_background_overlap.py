#!/usr/bin/env python3
"""Linux diagnostic for an unstripped Native FFI build with native-skia.

Stop only the helper thread, allow the owner to process a tile and IME update,
then release the helper. Timeouts detect hangs and do not grade latency.
"""

import argparse
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import time

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "examples"))
from native_worker import NativeWorker


def client(library, folder, operation):
    with NativeWorker(library) as worker:
        def call(op, **kw):
            response = worker.wait(worker.submit(dict(op=op, **kw)))
            assert response["ok"], response
            return response

        info = call("new")["info"]
        target = {key: info[key] for key in ("documentId", "revision")}
        pos = dict(section=0, paragraph=0, scalarOffset=0, cellPath=[])
        call("beginEdit", target=target, selection=dict(anchor=pos, focus=pos))
        save = operation.startswith("save")
        command = (dict(op="prepareSaveBackground", format="hwp") if save else
                   dict(op="exportPdfBackground", fontGeneration=0, firstPage=0, pageCount=1))
        job = worker.submit(dict(command, target=target, maxOutputBytes=4 << 20))
        deadline = time.monotonic() + 60
        while not (folder / "stopped").exists():
            assert time.monotonic() < deadline, "export breakpoint not reached"
            time.sleep(0.02)
        frame = call("renderTiledRegion", target=target, fontGeneration=0, page=0, scale=1,
                     region=dict(x=0, y=0, width=64, height=64))
        assert frame["kind"] == "frame" and len(worker.copy_buffer(frame)) == 64 * 64 * 4
        before = call("imeEditContext", target=target)["context"]

        def replacement(text):
            return {"text": text, "range": {"start": 0, "end": 0}}

        edit = {"kind": "commit", "replacement": replacement(""),
                "preedit": {"replacement": replacement("ㅎ")}}
        outcome = call("applyImeEdit", target=target, expected=before, edit=edit)["outcome"]
        assert outcome["compositionId"] is not None and not outcome["historyChanged"]
        if operation.endswith("-cancel"):
            assert worker.cancel(job) == "cancelled"
        (folder / "finish").touch()
        receipt = worker.wait(job)
        assert receipt["ok"], receipt
        if operation.endswith("-cancel"):
            assert receipt["kind"] == "cancelled" and "buffer" not in receipt
        else:
            assert receipt["kind"] == ("preparedSave" if save else "exportedPdf")
            if save:
                assert receipt["revision"] == target["revision"]
            else:
                assert receipt["target"] == target
            assert worker.copy_buffer(receipt)
        (folder / "verified").touch()


# Non-stop mode leaves the host and the document owner running. Resolve local
# symbols by their actual name before dlopen. Both PDF monomorphizations may exist.
SETUP = """set pagination off
set confirm off
set print thread-events off
set non-stop on
set disable-randomization off
set breakpoint pending on
set debuginfod enabled off
"""
CHECK = """run
python
import os, time
stopped = [t for t in gdb.selected_inferior().threads() if t.is_stopped()]
assert len(stopped) == 1 and stopped[0].name.startswith("rhwp-native-exp")
base = os.environ["RHWP_OVERLAP_TEST_DIR"]
open(base + "/stopped", "w").close()
deadline = time.monotonic() + 50
while not os.path.exists(base + "/finish"):
    assert time.monotonic() < deadline
    time.sleep(0.02)
end
disable breakpoints
continue -a
"""


def verify(library, operation):
    symbol = ("SaveSnapshot9serialize" if operation.startswith("save") else "PdfSnapshot6export")
    lines = subprocess.check_output(["nm", library], text=True).splitlines()
    names = [line.split()[-1] for line in lines if re.search(symbol + r"17h[0-9a-f]+E$", line)]
    if not names or not all(re.fullmatch(r"_ZN[A-Za-z0-9_]+", name) for name in names):
        raise RuntimeError("use the unstripped Rust 1.93.1 debug FFI build with native-skia")
    with tempfile.TemporaryDirectory() as directory:
        folder = Path(directory)
        script = folder / "overlap.gdb"
        script.write_text(SETUP + "".join(f"break {name}\n" for name in names) + CHECK)
        command = ["gdb", "-q", "-nx", "-batch", "-x", script, "--args", sys.executable,
                   "-B", Path(__file__).resolve(), "--library", library, "--client", operation]
        subprocess.run(command, env=dict(os.environ, RHWP_OVERLAP_TEST_DIR=directory),
                       timeout=150, check=True)
        assert (folder / "verified").is_file(), operation
    print(operation, "tile and IME update verified")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--library", required=True, type=Path)
    parser.add_argument("--client", help=argparse.SUPPRESS)
    args = parser.parse_args()
    if args.client:
        client(args.library, Path(os.environ["RHWP_OVERLAP_TEST_DIR"]), args.client)
    else:
        for mode in ("save", "save-cancel", "pdf", "pdf-cancel"):
            verify(args.library.resolve(), mode)
