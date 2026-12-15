#!/usr/bin/env python3
"""Background save, paged search and PDF progress across the ABI v1 worker."""

import argparse
from pathlib import Path
import sys
import time

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "examples"))
from native_worker import NativeWorker


def accepted(worker, op, **fields):
    result = worker.wait(worker.submit(dict(op=op, **fields)))
    assert result["ok"], result
    return result


def receive_export(worker, request_id, *, pdf=False):
    end = time.monotonic() + 60
    completed = 0
    done_key, total_key = (("completedPages", "totalPages") if pdf
                           else ("completedSteps", "totalSteps"))
    while time.monotonic() < end:
        poll = worker.host.host_request(op="workerPoll", worker=worker.worker,
                                       progressRequestId=request_id, waitMs=10)
        progress = poll["progress"]
        if progress is not None:
            assert progress["requestId"] == request_id
            assert completed <= progress[done_key] <= progress[total_key], progress
            completed = progress[done_key]
        result = poll["completion"]
        if result is not None:
            assert result["ok"] and result["requestId"] == request_id, result
            assert progress and completed == progress[total_key] == (1 if pdf else 2)
            return result, worker.copy_buffer(result)
    raise TimeoutError("no worker completion")


def run(library):
    with NativeWorker(library) as worker:
        capabilities = worker.host.call("capabilities")
        assert capabilities["workerBackgroundSave"]
        assert capabilities["exportRecoverySnapshot"]
        assert capabilities["workerSearchTextPage"]
        assert capabilities["workerBackgroundPdf"] == capabilities["nativeSkia"]
        blank = accepted(worker, "new")["info"]
        target = {"documentId": blank["documentId"], "revision": blank["revision"]}
        position = {"section": 0, "paragraph": 0, "scalarOffset": 0, "cellPath": []}
        accepted(worker, "beginEdit", target=target,
                 selection={"anchor": position, "focus": position})
        accepted(worker, "replace", target=target, text="한글 한글")
        info = accepted(worker, "info")["info"]
        target["revision"] = info["revision"]
        query = {"query": "한글", "caseSensitive": True, "maxMatches": 1}
        first = accepted(worker, "searchText", target=target, request=query)["result"]
        second = accepted(worker, "searchTextPage", target=target, request=query,
                          offset=1)["result"]
        assert first["truncated"] and not second["truncated"]
        assert len(first["matches"]) == len(second["matches"]) == 1
        assert first["matches"] != second["matches"]
        for fmt in ("hwp", "hwpx"):
            saved = accepted(worker, "prepareSave", target=target, format=fmt)
            reference = worker.copy_buffer(saved)
            job = worker.submit({"op": "prepareSaveBackground", "target": target,
                                 "format": fmt, "maxOutputBytes": 4 << 20})
            result, data = receive_export(worker, job)
            assert result["kind"] == "preparedSave" and result["report"] == saved["report"]
            assert data == reference, fmt

            copy = accepted(worker, "exportRecoverySnapshot", target=target, format=fmt)
            recovery = worker.copy_buffer(copy)
            assert copy["kind"] == "recoverySnapshot" and copy["target"] == target
            assert copy["format"] == fmt and copy["report"] == result["report"]
            assert "token" not in copy and "saveCleanup" not in copy
            with NativeWorker(library) as restored:
                opened = restored.wait(restored.open_recovery_bytes(recovery))
                assert opened["ok"] and opened["info"]["isDirty"], opened
                current = {key: opened["info"][key] for key in ("documentId", "revision")}
                accepted(restored, "beginEdit", target=current,
                         selection={"anchor": position, "focus": position})
                context = accepted(restored, "imeEditContext", target=current)["context"]
                assert context["context"]["text"] == "한글 한글"
            assert accepted(worker, "info")["info"] == info
            accepted(worker, "cancelSave", documentId=target["documentId"],
                     token=result["token"])
        if capabilities["workerBackgroundPdf"]:
            job = worker.submit({"op": "exportPdfBackground", "target": target,
                                 "firstPage": 0, "pageCount": 1,
                                 "fontGeneration": info["fontGeneration"],
                                 "maxOutputBytes": 4 << 20})
            result, data = receive_export(worker, job, pdf=True)
            assert result["kind"] == "exportedPdf"
            assert data.startswith(b"%PDF-") and b"%%EOF" in data
        assert accepted(worker, "info")["info"] == info
        legacy = worker.host.host_request(op="workerPoll", worker=worker.worker)
        assert legacy == {"ok": True, "completion": None}
        assert worker.host.host_request(op="workerPoll", worker=worker.worker,
                                        progressRequestId=job)["progress"] is None


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--library", required=True, type=Path)
    run(parser.parse_args().library)
    print("Native background export contract passed")
