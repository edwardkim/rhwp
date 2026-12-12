"""Measure a Korean IME commit through the native ABI in two repository documents."""

import argparse
from concurrent.futures import ProcessPoolExecutor, ThreadPoolExecutor
from hashlib import sha256
import json
from multiprocessing import get_context
from pathlib import Path
from statistics import median
from tempfile import TemporaryDirectory
from time import perf_counter_ns, thread_time_ns

from native_host import NativeCallError, NativeHost
from native_worker import NativeWorker
from native_worker_file_store import NativeWorkerFileStore


SAMPLES = Path(__file__).resolve().parents[3] / "samples"
# Body paragraph, then (control, cell, paragraph) at each level of the cell path.
CASES = {
    "basic/issue2007_nested_cell_pagination_42065.hwp": (0, [(4, 0, 0)]),
    "issue5599_oracle/3191107_leave_request_form.hwpx": (1, [(0, 1, 1), (0, 4, 0)]),
}
TEXT = "한글입력확인"


def cell_start(fixture):
    paragraph, path = CASES[fixture]
    return {
        "section": 0,
        "paragraph": paragraph,
        "scalarOffset": 0,
        "cellPath": [
            {"control": control, "cell": cell, "paragraph": index}
            for control, cell, index in path
        ],
    }


def measure_worker_operations(library, data, point):
    """Time complete requests on a fresh worker after the direct IME measurements."""
    with NativeWorker(library) as worker, TemporaryDirectory(prefix="rhwp-recovery-") as directory:
        def wait(request):
            result = worker.wait(request, timeout=120)
            if not result["ok"]:
                raise NativeCallError(result)
            return result

        def execute(command):
            return wait(worker.submit(command))

        info = wait(worker.open_bytes(data))["info"]
        target = {key: info[key] for key in ("documentId", "revision")}
        execute({"op": "beginEdit", "target": target, "selection": {"anchor": point, "focus": point}})
        outcome = execute({"op": "replace", "target": target, "text": TEXT})["outcome"]
        target["revision"] = outcome["revision"]
        edited = execute({"op": "info"})["info"]
        if not edited["isDirty"] or not edited["canUndo"]:
            raise RuntimeError("worker insertion did not create a dirty, undoable revision")

        search = {"op": "searchText", "target": target,
                  "request": {"query": TEXT, "caseSensitive": True, "maxMatches": 2}}
        started = perf_counter_ns()
        found = execute(search)["result"]
        search_ms = (perf_counter_ns() - started) / 1_000_000
        if not any(match["selection"]["anchor"] == point for match in found["matches"]):
            raise RuntimeError("search missed the inserted cell text")

        caret = execute({"op": "caretRect", "target": target,
                         "position": outcome["selection"]["focus"]})["caret"]
        hit_test = {"op": "hitTest", "target": target, "page": caret["page"],
                    "x": caret["x"], "y": caret["y"] + caret["height"] / 2}
        started = perf_counter_ns()
        hit = execute(hit_test)["hit"]
        hit_ms = (perf_counter_ns() - started) / 1_000_000
        if hit["caret"]["page"] != caret["page"]:
            raise RuntimeError("hit test returned a different page")

        store = NativeWorkerFileStore(target["documentId"])
        with ThreadPoolExecutor(max_workers=1) as io:
            started = perf_counter_ns()
            recovery = store.begin_recovery(target, directory, is_dirty=edited["isDirty"])
            if recovery is None:
                raise RuntimeError("dirty revision was skipped for recovery")
            try:
                recovery.receive_prepared(execute(recovery.prepare_command), worker.copy_buffer)
                io.submit(recovery.publish).result()
            except Exception:
                if recovery.cancel_command is not None:
                    execute(recovery.cancel_command)
                recovery.cancelled()
                raise
            recovery.recovery_completed(execute(recovery.cancel_command))
            recovery_ms = (perf_counter_ns() - started) / 1_000_000
        if store.busy or execute({"op": "info"})["info"] != edited:
            raise RuntimeError("recovery save changed the document or left a pending token")
        return {"search_text": search_ms, "hit_test": hit_ms, "recovery_autosave": recovery_ms}


def measure(library, fixture, render_patch, worker_operations=False):
    host = NativeHost(library)
    data = (SAMPLES / fixture).read_bytes()
    handle = host.open_bytes(data)
    try:
        info = host.request(handle, op="info")
        revision = info["revision"]
        point = cell_start(fixture)
        host.request(handle, op="beginEdit", expectedRevision=revision,
                     selection={"anchor": point, "focus": point})
        samples = []
        for ch in TEXT:
            expected = host.request(handle, op="imeEditContext", expectedRevision=revision)["context"]
            ctx = expected["context"]
            start = len(ctx["text"][:ctx["cursorScalar"]].encode("utf-16-le")) // 2
            edit = {"kind": "commit", "replacement": {"range": {"start": start, "end": start}, "text": ch},
                    "selection": {"anchor": start + 1, "focus": start + 1}}
            wall = perf_counter_ns()
            cpu = thread_time_ns()
            outcome = host.request(handle, op="applyImeEdit", expectedRevision=revision,
                                   expected=expected, edit=edit)["outcome"]
            cpu_ms = (thread_time_ns() - cpu) / 1_000_000
            wall_ms = (perf_counter_ns() - wall) / 1_000_000
            if outcome["revision"] != revision + 1 or not outcome["documentChanged"]:
                raise RuntimeError(f"IME commit failed for {fixture} at revision {revision}")
            sample = {"wall_ms": wall_ms, "thread_cpu_ms": cpu_ms}
            if render_patch:
                caret = host.request(handle, op="caret", position=outcome["selection"]["focus"])["caret"]
                patch = host.request(
                    handle, op="renderPatch", page=caret["page"], scale=1,
                    x=max(0, int(caret["x"]) - 192), y=max(0, int(caret["y"]) - 8),
                    width=256, height=max(32, int(caret["height"]) + 16),
                )
                pixels = host.copy_buffer(patch)
                sample["commit_to_pixels_ms"] = (perf_counter_ns() - wall) / 1_000_000
                if not pixels or len(pixels) != patch["stride"] * patch["height"]:
                    raise RuntimeError("incomplete caret patch")
                sample["patch_sha256"] = sha256(pixels).hexdigest()
            samples.append(sample)
            revision = outcome["revision"]

        final = host.request(handle, op="imeEditContext", expectedRevision=revision)["context"]["context"]
        cursor = final["cursorScalar"]
        if final["text"][cursor - len(TEXT):cursor] != TEXT:
            raise RuntimeError(f"IME context did not contain the committed text at the caret in {fixture}")
    finally:
        host.call("close", handle)

    result = {"pages_at_open": info["pageCount"], "commits": samples}
    if worker_operations:
        result["worker_ms"] = measure_worker_operations(library, data, point)
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--library", type=Path, required=True)
    parser.add_argument("--baseline-library", type=Path)
    parser.add_argument("--rounds", type=int, default=4, help="fresh processes per library and document")
    parser.add_argument("--render-patch", action="store_true",
                        help="also time caret lookup and copying a Native Skia RGBA patch around the caret")
    parser.add_argument("--worker-operations", action="store_true",
                        help="also time worker search, hit test and temporary recovery autosave")
    args = parser.parse_args()
    if args.rounds < 1:
        parser.error("--rounds must be positive")
    libraries = {"candidate": args.library.resolve(strict=True)}
    if args.baseline_library:
        libraries = {"baseline": args.baseline_library.resolve(strict=True), **libraries}

    report = {}
    for fixture in CASES:
        results = {label: [] for label in libraries}
        for i in range(args.rounds):
            order = list(libraries) if i % 4 in (0, 3) else list(reversed(libraries))
            for label in order:
                # Native font and layout caches have process-wide state. Give each arm a fresh process.
                with ProcessPoolExecutor(max_workers=1, mp_context=get_context("spawn")) as worker:
                    run = worker.submit(measure, libraries[label], fixture,
                                        args.render_patch, args.worker_operations)
                    results[label].append(run.result())

        report[fixture] = {}
        for label, runs in results.items():
            commits = [commit for run in runs for commit in run["commits"]]
            report[fixture][label] = {
                "commits": len(commits),
                "median_wall_ms": median(row["wall_ms"] for row in commits),
                "median_thread_cpu_ms": median(row["thread_cpu_ms"] for row in commits),
                "runs": runs,
            }
            if args.worker_operations:
                report[fixture][label]["median_worker_ms"] = {
                    key: median(run["worker_ms"][key] for run in runs) for key in runs[0]["worker_ms"]
                }
            if args.render_patch:
                report[fixture][label]["median_commit_to_pixels_ms"] = median(
                    row["commit_to_pixels_ms"] for row in commits
                )
    print(json.dumps(report, ensure_ascii=False, indent=2))


if __name__ == "__main__":
    main()
