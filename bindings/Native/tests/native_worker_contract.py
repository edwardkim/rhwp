#!/usr/bin/env python3
"""Actual-library worker queue, ownership and delayed-save contracts."""

import argparse
from contextlib import ExitStack
from pathlib import Path
import sys
import threading
import time

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "examples"))
import benchmark_cell_typing
import native_long_document_probe
from native_host import NativeCallError
from native_worker import NativeWorker


SAMPLES = Path(__file__).resolve().parents[3] / "samples"
BASIC_TABLE = SAMPLES / "hwpx/basic-table-01.hwpx"
APPLICATION_FORM = SAMPLES / "issue5599_oracle/3191107_leave_request_form.hwpx"


def accepted(worker, command):
    result = worker.wait(worker.submit(command))
    assert result["ok"], result
    return result


def position(offset=0):
    return {"section": 0, "paragraph": 0, "scalarOffset": offset, "cellPath": []}


def cell_edit_contract(library):
    with NativeWorker(library) as worker:
        opened = worker.wait(worker.open_bytes(BASIC_TABLE.read_bytes()))
        assert opened["ok"], opened
        info = opened["info"]
        target = {"documentId": info["documentId"], "revision": info["revision"]}

        def snapshot():
            return accepted(worker, {"op": "accessibility", "target": target, "request": {}})[
                "snapshot"
            ]

        before = snapshot()
        cell, = (node for node in before["nodes"]
                 if node["role"] == "tableCellParagraph" and node["text"] == "10")
        assert len(cell["start"]["cellPath"]) == 1, cell
        selection = {"anchor": cell["start"], "focus": cell["end"]}
        rect, = accepted(worker, {"op": "selectionRects", "target": target,
                                  "selection": selection})["rects"]
        bounds = rect["bounds"]
        assert bounds["width"] > 0 and bounds["height"] > 0, rect
        hit = accepted(worker, {
            "op": "hitTest", "target": target, "page": rect["page"],
            "x": bounds["x"] + bounds["width"] / 2,
            "y": bounds["y"] + bounds["height"] / 2,
        })["hit"]
        hit_position = hit["position"]
        assert {**hit_position, "scalarOffset": 0} == cell["start"], hit
        assert 0 <= hit_position["scalarOffset"] <= cell["end"]["scalarOffset"], hit
        caret = accepted(worker, {"op": "caretRect", "target": target,
                                  "position": hit_position})["caret"]
        assert caret["page"] == rect["page"] and caret["height"] > 0, caret

        def select_cell(start, end):
            return {
                "anchor": {**cell["start"], "scalarOffset": start},
                "focus": {**cell["start"], "scalarOffset": end},
            }

        def edit(operation, **arguments):
            outcome = accepted(worker, {"op": operation, "target": target, **arguments})["outcome"]
            target["revision"] = outcome["revision"]
            return outcome

        def contents(receipt):
            return [(node["role"], node["start"], node["end"], node["text"])
                    for node in receipt["nodes"]]

        def assert_cell_text(text):
            expected = contents(before)
            index = before["nodes"].index(cell)
            expected[index] = (cell["role"], cell["start"],
                               {**cell["end"], "scalarOffset": len(text)}, text)
            assert contents(snapshot()) == expected

        beginning = select_cell(1, 1)
        begun = accepted(worker, {"op": "beginEdit", "target": target, "selection": beginning})
        assert begun["info"]["selection"] == beginning, begun
        original_target = target.copy()
        inserted = edit("replace", text="가")
        assert inserted["documentChanged"] and inserted["selection"] == select_cell(2, 2), inserted
        assert_cell_text("1가0")

        stale = worker.wait(worker.submit({"op": "replace", "target": original_target, "text": "X"}))
        assert stale["ok"] is False and stale["code"] == "staleRevision", stale
        neighbor = next(node for node in before["nodes"]
                        if node["role"] == "tableCellParagraph" and node["text"] == "11")
        selected_info = accepted(worker, {"op": "info"})["info"]
        selected_snapshot = snapshot()
        mixed = {"anchor": cell["start"], "focus": neighbor["end"]}
        rejected = worker.wait(worker.submit({"op": "setSelection", "target": target,
                                              "selection": mixed}))
        assert rejected["ok"] is False and rejected["code"] == "unsupported", rejected
        assert accepted(worker, {"op": "info"})["info"] == selected_info
        assert snapshot() == selected_snapshot

        edit("setSelection", selection=select_cell(1, 2))
        replaced = edit("replace", text="한글")
        assert replaced["documentChanged"] and replaced["selection"] == select_cell(3, 3), replaced
        assert_cell_text("1한글0")
        delete_range = select_cell(1, 3)
        edit("setSelection", selection=delete_range)
        deleted = edit("replace", text="")
        assert deleted["documentChanged"] and deleted["selection"] == beginning, deleted
        assert_cell_text("10")

        for text, expected_selection in (("1한글0", delete_range), ("1가0", select_cell(1, 2)),
                                         ("10", beginning)):
            undone = edit("undo")
            assert undone["documentChanged"] and undone["selection"] == expected_selection, undone
            assert_cell_text(text)
        for text, expected_selection in (("1가0", select_cell(2, 2)), ("1한글0", select_cell(3, 3)),
                                         ("10", beginning)):
            redone = edit("redo")
            assert redone["documentChanged"] and redone["selection"] == expected_selection, redone
            assert_cell_text(text)

        edit("undo")
        assert_cell_text("1한글0")
        cell_caret = select_cell(3, 3)
        edit("setSelection", selection=cell_caret)
        expected = contents(snapshot())

        hwp_signature = bytes.fromhex("d0cf11e0a1b11ae1")

        def verify_save(file_format, signature, caret_policy, caret_saved, selection):
            def prepare_and_acknowledge(save_worker, save_target):
                before_save = accepted(save_worker, {"op": "info"})["info"]
                assert before_save["selection"] == selection, before_save
                saved = accepted(save_worker, {"op": "prepareSave", "target": save_target,
                                               "format": file_format})
                data = save_worker.copy_buffer(saved)
                assert data.startswith(signature) and saved["report"]["count"] == 0, saved
                assert saved["revision"] == save_target["revision"], saved
                assert saved["caretPolicy"] == caret_policy, saved
                assert saved["caretSaved"] is caret_saved, saved
                assert accepted(save_worker, {"op": "info"})["info"] == before_save

                status = accepted(save_worker, {"op": "acknowledgeSave",
                                                  "documentId": save_target["documentId"],
                                                  "token": saved["token"]})
                assert status["status"] == {
                    "revision": save_target["revision"], "savedRevision": save_target["revision"],
                    "dirty": False,
                }, status
                assert accepted(save_worker, {"op": "info"})["info"] == {
                    **before_save, "isDirty": False,
                }
                return data

            data = prepare_and_acknowledge(worker, target)
            with NativeWorker(library) as verifier:
                for pass_number in range(2):
                    reopened = verifier.wait(verifier.open_bytes(data))
                    assert reopened["ok"] and not reopened["info"]["isDirty"], reopened
                    reopened_target = {key: reopened["info"][key] for key in target}
                    receipt = accepted(verifier, {"op": "accessibility", "target": reopened_target,
                                                  "request": {}})["snapshot"]
                    assert contents(receipt) == expected
                    if pass_number == 0:
                        accepted(verifier, {"op": "beginEdit", "target": reopened_target,
                                            "selection": selection})
                        data = prepare_and_acknowledge(verifier, reopened_target)
                        accepted(verifier, {"op": "closeDocument", "target": reopened_target})

        verify_save("hwp", hwp_signature, "storedCore", False, cell_caret)
        verify_save("hwpx", b"PK", "hwpxSourceSettings", False, cell_caret)

        body = before["nodes"][-1]
        assert body["role"] == "bodyParagraph" and body["text"] == "", body
        body_caret = {"anchor": body["start"], "focus": body["end"]}
        edit("setSelection", selection=body_caret)
        verify_save("hwp", hwp_signature, "currentFocus", True, body_caret)


def cell_ime_contract(library):
    with NativeWorker(library) as worker:
        opened = worker.wait(worker.open_bytes(BASIC_TABLE.read_bytes()))
        assert opened["ok"], opened
        target = {key: opened["info"][key] for key in ("documentId", "revision")}

        def call(operation, **arguments):
            return accepted(worker, {"op": operation, "target": target, **arguments})

        def apply(operation, **arguments):
            outcome = call(operation, **arguments)["outcome"]
            target["revision"] = outcome["revision"]
            return outcome

        def cell_contents():
            snapshot = call("accessibility", request={})["snapshot"]
            return [(node["start"], node["text"]) for node in snapshot["nodes"]
                    if node["role"] == "tableCellParagraph"]

        def span(point, start, end):
            return {"anchor": {**point, "scalarOffset": start},
                    "focus": {**point, "scalarOffset": end}}

        def context():
            return call("imeEditContext")["context"]

        def replacement(text, start, end):
            return {"range": {"start": start, "end": end}, "text": text}

        before = cell_contents()
        selected, = (point for point, text in before if text == "10")
        sibling, = (point for point, text in before if text == "11")
        call("beginEdit", selection=span(sibling, 0, 2))
        apply("replace", text="10")
        apply("setSelection", selection=span(selected, 1, 1))
        old_context = context()
        assert old_context["context"]["position"] == span(selected, 1, 1)["focus"], old_context

        # Context text, scalar offsets and revision are identical in the two
        # cells. The worker must check the full paragraph address as well.
        apply("setSelection", selection=span(sibling, 1, 1))
        sibling_context = context()
        assert sibling_context["revision"] == old_context["revision"]
        assert sibling_context["context"]["text"] == old_context["context"]["text"] == "10"
        stale = worker.wait(worker.submit({
            "op": "applyImeEdit", "target": target, "expected": old_context,
            "edit": {"kind": "commit", "replacement": replacement("한", 1, 1)},
        }))
        assert stale["ok"] is False and stale["code"] == "invalidArgument", stale
        assert context() == sibling_context

        apply("setSelection", selection=span(selected, 1, 1))
        seeded = cell_contents()
        assert seeded == [(point, "10" if point == sibling else text) for point, text in before]
        before_preview = context()
        preview = apply("applyImeEdit", expected=before_preview, edit={
            "kind": "commit", "replacement": replacement("", 1, 1),
            "preedit": {"replacement": replacement("ㅎ", 1, 1)},
        })
        assert preview["compositionId"] is not None and not preview["historyChanged"], preview
        preedit = context()
        assert preedit["context"]["text"] == "1ㅎ0", preedit
        assert preedit["preedit"] == {"start": 1, "end": 2}, preedit

        # Saving is possible after a composition has been explicitly settled.
        refused_save = worker.wait(worker.submit({
            "op": "prepareSave", "target": target, "format": "hwpx",
        }))
        assert refused_save["ok"] is False and refused_save["code"] == "invalidArgument", refused_save
        assert context() == preedit

        continued = apply("applyImeEdit", expected=preedit, edit={
            "kind": "continue", "replacement": replacement("하", 1, 2),
        })
        assert continued["compositionId"] == preview["compositionId"], continued
        assert not continued["historyChanged"], continued
        current = context()
        assert current["context"]["text"] == "1하0", current
        committed = apply("applyImeEdit", expected=current, edit={
            "kind": "commit", "replacement": replacement("한", 1, 2),
        })
        assert committed["compositionId"] is None and committed["historyChanged"], committed
        assert committed["selection"] == span(selected, 2, 2), committed
        expected = [(point, "1한0" if point == selected else text) for point, text in seeded]
        assert cell_contents() == expected

        undone = apply("undo")
        assert undone["selection"] == span(selected, 1, 1), undone
        assert cell_contents() == seeded
        redone = apply("redo")
        assert redone["selection"] == span(selected, 2, 2), redone
        assert cell_contents() == expected


def nested_cell_contract(library):
    # This one-page public form has two different blank birth-date fields and an
    # applicant name field. Accessibility identifies each inner table separately.
    with NativeWorker(library) as worker:
        opened = worker.wait(worker.open_bytes(APPLICATION_FORM.read_bytes()))
        assert opened["ok"] and opened["info"]["pageCount"] == 1, opened
        target = {key: opened["info"][key] for key in ("documentId", "revision")}

        def call(operation, **arguments):
            return accepted(worker, {"op": operation, "target": target, **arguments})

        def edit(operation, **arguments):
            outcome = call(operation, **arguments)["outcome"]
            target["revision"] = outcome["revision"]
            return outcome

        def contents(host, current):
            receipt = accepted(host, {
                "op": "accessibility", "target": current, "request": {"maxNodes": 128},
            })["snapshot"]
            assert not receipt["truncated"], receipt["limitations"]
            assert all(node["textComplete"] for node in receipt["nodes"])
            return [(node["role"], node["start"], node["end"], node["text"])
                    for node in receipt["nodes"]]

        def selection_at(point):
            return {"anchor": point, "focus": point}

        before = contents(worker, target)
        name_label, = (i for i, (_, _, _, text) in enumerate(before) if text.replace(" ", "") == "성명")
        applicant_birth_label, child_birth_label = (
            i for i, (_, _, _, text) in enumerate(before) if text == "생년월일"
        )

        def field(label_index):
            _, label, _, _ = before[label_index]
            role, start, end, text = before[label_index + 1]
            label_path = label["cellPath"]
            value_path = start["cellPath"]
            assert role == "tableCellParagraph" and len(value_path) == 2, (role, start)
            assert start["paragraph"] == label["paragraph"] and value_path[:-1] == label_path[:-1]
            assert value_path[-1] == {**label_path[-1], "cell": label_path[-1]["cell"] + 1}
            assert not text.strip(), (start, text)
            return start, end

        name, name_end = field(name_label)
        applicant_birth, _ = field(applicant_birth_label)
        child_birth, _ = field(child_birth_label)
        assert name["cellPath"][0] == applicant_birth["cellPath"][0]
        assert applicant_birth["cellPath"][0] != child_birth["cellPath"][0]
        for point in (name, applicant_birth, child_birth):
            caret = call("caretRect", position=point)["caret"]
            assert caret["page"] == 0 and caret["cellBounds"]["width"] > 0, caret

        call("beginEdit", selection={"anchor": name, "focus": name_end})
        edit("replace", text="홍길동")
        edit("setSelection", selection=selection_at(applicant_birth))
        applicant_context = call("imeEditContext")["context"]
        edit("setSelection", selection=selection_at(child_birth))
        child_context = call("imeEditContext")["context"]
        assert applicant_context["context"]["text"] == child_context["context"]["text"] == ""
        assert applicant_context["revision"] == child_context["revision"]
        mixed = worker.wait(worker.submit({
            "op": "setSelection", "target": target,
            "selection": {"anchor": applicant_birth, "focus": child_birth},
        }))
        assert mixed["ok"] is False and mixed["code"] == "unsupported", mixed
        assert call("imeEditContext")["context"] == child_context

        birthdate = "1991.07.23"
        commit = {"kind": "commit", "replacement": {"text": birthdate, "range": {"start": 0, "end": 0}}}
        stale = worker.wait(worker.submit({
            "op": "applyImeEdit", "target": target, "expected": applicant_context, "edit": commit,
        }))
        assert stale["ok"] is False and stale["code"] == "invalidArgument", stale
        assert call("imeEditContext")["context"] == child_context

        edit("setSelection", selection=selection_at(applicant_birth))
        committed = edit("applyImeEdit", expected=call("imeEditContext")["context"], edit=commit)
        caret = selection_at({**applicant_birth, "scalarOffset": len(birthdate)})
        assert committed["selection"] == caret and committed["historyChanged"], committed

        def expected_contents(edits):
            return [(role, start, {**end, "scalarOffset": len(edits[start_index])}, edits[start_index])
                    if start_index in edits else (role, start, end, text)
                    for start_index, (role, start, end, text) in enumerate(before)]

        name_only = {name_label + 1: "홍길동"}
        expected = expected_contents({**name_only, applicant_birth_label + 1: birthdate})
        assert contents(worker, target) == expected
        assert call("clearCaches")["target"] == target
        assert contents(worker, target) == expected
        undone = edit("undo")
        assert undone["selection"] == selection_at(applicant_birth), undone
        assert contents(worker, target) == expected_contents(name_only)
        redone = edit("redo")
        assert redone["selection"] == caret, redone
        assert contents(worker, target) == expected

        for file_format, signature, policy in (
            ("hwp", bytes.fromhex("d0cf11e0a1b11ae1"), "storedCore"),
            ("hwpx", b"PK", "hwpxSourceSettings"),
        ):
            def save(host, current):
                prepared = accepted(host, {"op": "prepareSave", "target": current, "format": file_format})
                data = host.copy_buffer(prepared)
                assert data.startswith(signature) and prepared["report"]["count"] == 0, prepared
                assert prepared["caretPolicy"] == policy and prepared["caretSaved"] is False, prepared
                saved = accepted(host, {"op": "acknowledgeSave", "documentId": current["documentId"],
                                        "token": prepared["token"]})
                assert saved["isDirty"] is False, saved
                return data

            data = save(worker, target)
            assert accepted(worker, {"op": "info"})["info"]["selection"] == caret
            with NativeWorker(library) as verifier:
                for pass_number in range(2):
                    reopened = verifier.wait(verifier.open_bytes(data))
                    assert reopened["ok"] and reopened["info"]["pageCount"] == 1, reopened
                    reopened_target = {key: reopened["info"][key] for key in target}
                    assert contents(verifier, reopened_target) == expected
                    if pass_number == 0:
                        accepted(verifier, {"op": "beginEdit", "target": reopened_target,
                                            "selection": caret})
                        data = save(verifier, reopened_target)
                        accepted(verifier, {"op": "closeDocument", "target": reopened_target})


def buffer_quota_contract(library):
    # Exercise the handle-count limit using only 256 retained pixel bytes. Each
    # completion is received before another render, so coalescing cannot hide it.
    with NativeWorker(library, {"maxOutstanding": 1}) as worker:
        with ExitStack() as buffers:
            info = accepted(worker, {"op": "new", "replace": None})["info"]
            target = {"documentId": info["documentId"], "revision": info["revision"]}
            selection = {"anchor": position(), "focus": position()}
            accepted(worker, {"op": "beginEdit", "target": target, "selection": selection})
            outcome = accepted(worker, {"op": "replace", "target": target,
                                        "text": "버퍼 한도"})["outcome"]
            target["revision"] = outcome["revision"]
            pending = accepted(worker, {"op": "prepareSave", "target": target, "format": "hwpx"})
            worker.copy_buffer(pending)
            retained = set()
            for _ in range(64):
                frame = accepted(worker, {
                    "op": "renderRegion", "target": target, "fontGeneration": 0,
                    "page": 0, "region": {"x": 0, "y": 0, "width": 1, "height": 1},
                    "scale": 1,
                })
                buffers.callback(worker.host.call, "buffer_release", frame["buffer"])
                assert frame["kind"] == "frame", frame
                assert (frame["width"], frame["height"], frame["byteLength"]) == (1, 1, 4), frame
                assert frame["buffer"] not in retained, "retained buffer handles were reused"
                retained.add(frame["buffer"])

            # A recovery export cannot displace the user's token, even when
            # the ABI cannot retain its result for the host.
            recovery_id = worker.submit({"op": "exportRecoverySnapshot", "target": target, "format": "hwpx"})
            recovery = worker.wait(recovery_id)
            if "buffer" in recovery:
                buffers.callback(worker.host.call, "buffer_release", recovery["buffer"])
            assert recovery["requestId"] == recovery_id and not recovery["ok"], recovery
            assert recovery["code"] == "limitExceeded", recovery
            assert not {"token", "buffer", "saveCleanup"}.intersection(recovery), recovery
            accepted(worker, {"op": "cancelSave", "documentId": target["documentId"], "token": pending["token"]})

            request = worker.submit({"op": "prepareSave", "target": target, "format": "hwpx"})
            failed = worker.wait(request)
            if "buffer" in failed:
                buffers.callback(worker.host.call, "buffer_release", failed["buffer"])
            assert failed["requestId"] == request, "quota failure lost the accepted save request ID"
            assert not failed["ok"] and failed.get("code") == "limitExceeded", failed
            assert "buffer" not in failed and "token" not in failed, failed
            cleanup = failed.get("saveCleanup")
            assert isinstance(cleanup, dict) and cleanup.get("ok") is True, (
                "retaining save bytes failed without an accepted token cleanup", failed
            )
            cleanup_id = cleanup.get("requestId")
            assert type(cleanup_id) is int and cleanup_id > 0 and cleanup_id != request, cleanup
            cleaned = worker.wait(cleanup_id)
            assert cleaned["ok"] and cleaned.get("kind") == "saveStatus", (
                "automatic save-token cleanup did not complete successfully", cleaned
            )
            assert cleaned["requestId"] == cleanup_id, cleaned
            assert cleaned["documentId"] == target["documentId"], cleaned
            assert cleaned["isDirty"] and cleaned["status"] == {
                "revision": target["revision"], "savedRevision": None, "dirty": True,
            }, cleaned
            dirty = accepted(worker, {"op": "info"})["info"]
            assert dirty["isDirty"] and dirty["revision"] == target["revision"], dirty

            # Release after receiving cleanup, even if any assertion above fails.
            # ExitStack also runs every release if another release raises.
            buffers.close()
            prepared = accepted(worker, {"op": "prepareSave", "target": target,
                                         "format": "hwpx"})
            data = worker.copy_buffer(prepared)
            assert data.startswith(b"PK") and prepared["report"]["count"] == 0, prepared
            assert prepared["revision"] == target["revision"], prepared
            dirty = accepted(worker, {"op": "info"})["info"]
            assert dirty["isDirty"], "preparing/copying bytes falsely marked the document clean"
            outcome = accepted(worker, {"op": "replace", "target": target,
                                        "text": " 이후 변경"})["outcome"]
            target["revision"] = outcome["revision"]
            saved = accepted(worker, {"op": "acknowledgeSave",
                                      "documentId": target["documentId"],
                                      "token": prepared["token"]})
            assert saved["isDirty"] and saved["status"] == {
                "revision": target["revision"], "savedRevision": prepared["revision"],
                "dirty": True,
            }, saved

    assert worker.is_finished()
    try:
        worker.host.host_request(op="workerStatus", worker=worker.worker)
    except NativeCallError as error:
        assert error.code == "invalidArgument", error.response
    else:
        raise AssertionError("closed worker handle remained registered after release")


def wait_with_worker_poll(worker, request_id):
    deadline = time.monotonic() + 10
    while time.monotonic() < deadline:
        result = worker.host.host_request(op="workerPoll", worker=worker.worker,
                                          waitMs=10)["completion"]
        if result is not None:
            assert result["requestId"] == request_id, result
            return result
    raise TimeoutError("workerPoll wait did not return the accepted request")


def worker_open_timings_contract(library):
    data = BASIC_TABLE.read_bytes()
    with NativeWorker(library) as worker:
        opened = worker.open_bytes(data)
        # Receive the following Info first to exercise deferred completion ownership.
        status = accepted(worker, {"op": "info"})
        result = worker.wait(opened)
        assert result["ok"] and result["requestId"] == opened
        info = result["info"]
        assert status["info"] == info
        assert "openTimingsUs" not in status and "openTimingsUs" not in info
        timings = result["openTimingsUs"]
        assert set(timings) == {"parse", "styles", "recompose", "pagination", "fontPreparation"}
        assert all(type(value) is int and value >= 0 for value in timings.values())

        target = {key: info[key] for key in ("documentId", "revision")}
        failed = worker.wait(worker.open_bytes(b"not-a-document", replace=target))
        assert not failed["ok"] and "openTimingsUs" not in failed
        reopened = worker.wait(worker.open_bytes(data, replace=target))
        assert reopened["ok"] and reopened["info"]["documentId"] != target["documentId"]
        assert set(reopened["openTimingsUs"]) == set(timings)
        target["documentId"] = reopened["info"]["documentId"]
        recovered = worker.wait(worker.open_recovery_bytes(data, replace=target))
        assert recovered["ok"] and "openTimingsUs" not in recovered


def worker_viewport_open_contract(library):
    data = (SAMPLES / "hwp3-sample14-hwp5.hwpx").read_bytes()
    with NativeWorker(library) as worker:
        capabilities = worker.host.call("capabilities")
        assert capabilities["abiVersion"] == 1 and capabilities["workerOpenViewport"] is True
        sync = worker.wait(worker.open_bytes(data))
        assert sync["ok"] and sync["info"]["pageCountComplete"] is True, sync
        total = sync["info"]["pageCount"]
        previous = {key: sync["info"][key] for key in ("documentId", "revision")}
        request = worker.open_viewport_bytes(data, replace=previous)
        opened = worker.wait(request)
        assert opened["ok"] and opened["kind"] == "info", opened
        assert set(opened["openTimingsUs"]) == set(sync["openTimingsUs"])
        first = opened["info"]
        assert first["documentId"] != previous["documentId"]
        assert first["pageCountComplete"] is False and 0 < first["pageCount"] < total, first
        assert type(first["layoutGeneration"]) is int and first["layoutGeneration"] >= 0
        target = {key: first[key] for key in previous}

        # Leave the queue idle between progress queries. The deadline only guards a stuck worker.
        deadline = time.monotonic() + 30
        info = first
        while not info["pageCountComplete"]:
            if time.monotonic() >= deadline:
                raise TimeoutError(f"no final page count for {info}")
            time.sleep(0.05)
            status = accepted(worker, {"op": "info"})
            assert "openTimingsUs" not in status
            progress = status["info"]
            assert {key: progress[key] for key in target} == target
            assert type(progress["pageCountComplete"]) is bool
            assert 0 < progress["pageCount"] <= total, progress
            assert progress["layoutGeneration"] >= info["layoutGeneration"]
            info = progress
        assert info["pageCount"] == total and info["layoutGeneration"] > first["layoutGeneration"]
        assert accepted(worker, {"op": "info"})["info"] == info
        frame = accepted(worker, {"op": "renderRegion", "target": target, "page": total - 1,
                                  "fontGeneration": info["fontGeneration"], "scale": 1,
                                  "region": {"x": 0, "y": 0, "width": 8, "height": 8}})
        assert frame["layoutGeneration"] == info["layoutGeneration"]
        assert len(worker.copy_buffer(frame)) == 8 * 8 * 4

        stale = worker.wait(worker.open_viewport_bytes(data, replace=previous))
        assert not stale["ok"] and stale["code"] == "invalidArgument", stale
        assert accepted(worker, {"op": "info"})["info"] == info
        request = worker.open_viewport_bytes(data, replace=target)
        outcome = worker.cancel(request)
        result = worker.wait(request)
        assert result["ok"] and outcome in ("cancelled", "tooLate"), result
        if outcome == "cancelled":
            assert result["kind"] == "cancelled" and "openTimingsUs" not in result
            assert accepted(worker, {"op": "info"})["info"] == info
        else:
            assert result["kind"] == "info" and result["info"]["documentId"] != info["documentId"]


def worker_viewport_input_contract(library):
    data = BASIC_TABLE.read_bytes()
    with NativeWorker(library, {"maxPendingBytes": len(data)}) as worker:
        try:
            worker.submit({"op": "openViewport", "bytes": list(b"inline")})
        except NativeCallError as error:
            assert error.code == "invalidArgument", error.response
        else:
            raise AssertionError("inline JSON viewport bytes admitted")
        try:
            worker.host.host_request(op="workerOpenViewport", worker=worker.worker,
                                     data=data, password=[65])
        except NativeCallError as error:
            assert error.code == "byteCapacity", error.response
        else:
            raise AssertionError("viewport password exceeded the input byte budget")
        opened = worker.wait(worker.open_viewport_bytes(data))
        assert opened["ok"] and opened["info"]["pageCountComplete"] is True, opened

    encrypted = (SAMPLES / "HWP5-password-123456.hwpx").read_bytes()
    with NativeWorker(library) as worker:
        original = accepted(worker, {"op": "new"})["info"]
        target = {key: original[key] for key in ("documentId", "revision")}

        def replace(payload, password=None):
            request = worker.host.host_request(op="workerOpenViewport", worker=worker.worker,
                                               replace=target, data=payload, password=password)
            return worker.wait(request["requestId"])

        for payload, password, code in (
            (b"not-a-document", None, "documentError"),
            (encrypted, list(b"wrong"), "documentError"),
            (encrypted, [65] * 4097, "limitExceeded"),
        ):
            failed = replace(payload, password)
            assert not failed["ok"] and failed["code"] == code and "openTimingsUs" not in failed
            assert accepted(worker, {"op": "info"})["info"] == original
        opened = replace(encrypted, list(b"123456"))
        assert opened["ok"] and opened["info"]["documentId"] != target["documentId"], opened
        assert opened["info"]["pageCountComplete"] is True
        assert not opened["info"]["isDirty"] and opened["info"]["pageCount"] > 0


def worker_probe_contract(library):
    fixture = APPLICATION_FORM.relative_to(benchmark_cell_typing.SAMPLES).as_posix()
    timings = benchmark_cell_typing.measure_worker_operations(
        library, APPLICATION_FORM.read_bytes(), benchmark_cell_typing.cell_start(fixture))
    assert set(timings) == {"search_text", "hit_test", "recovery_autosave"}
    assert all(isinstance(value, float) and value >= 0 for value in timings.values())

    report = native_long_document_probe.probe(library, BASIC_TABLE)
    first, second = report["cacheAfterFirstVisit"], report["cacheBeforeTrim"]
    assert report["revisitTileHits"] == second["tileHits"] - first["tileHits"]
    assert report["revisitTileReplays"] == second["tileReplays"] - first["tileReplays"]


def worker_wait_contract(library):
    with NativeWorker(library, {"maxOutstanding": 1}) as worker:
        assert worker.host.call("capabilities").get("workerWait") is True
        assert worker.poll() is None
        assert worker.host.host_request(op="workerPoll", worker=worker.worker,
                                        waitMs=0)["completion"] is None
        started = time.monotonic()
        assert worker.host.host_request(op="workerPoll", worker=worker.worker,
                                        waitMs=5_000)["completion"] is None
        assert time.monotonic() - started < 2, "an oversized idle wait was not capped"

        request = worker.submit({"op": "new", "replace": None})
        opened = wait_with_worker_poll(worker, request)
        assert opened["ok"] and opened["info"]["pageCount"] > 0, opened
        request = worker.submit({"op": "info"})
        status = wait_with_worker_poll(worker, request)
        assert status["ok"] and status["info"] == opened["info"], status
        assert worker.poll() is None


def tiled_cancellation_contract(library):
    with NativeWorker(library, {"maxOutstanding": 1}) as worker:
        info = accepted(worker, {"op": "new", "replace": None})["info"]
        target = {"documentId": info["documentId"], "revision": info["revision"]}
        command = {"op": "renderTiledRegion", "target": target, "fontGeneration": 0,
                   "page": 0, "region": {"x": 0, "y": 0, "width": 1024, "height": 1024},
                   "scale": 1}
        request = worker.submit(command)
        outcome = worker.cancel(request)
        assert outcome in ("cancelled", "tooLate"), outcome
        completion = wait_with_worker_poll(worker, request)
        assert completion["ok"], completion
        if outcome == "cancelled":
            assert completion["kind"] == "cancelled" and "buffer" not in completion, completion
        else:
            assert completion["kind"] == "frame", completion
            worker.copy_buffer(completion)
        assert worker.cancel(request) == "unknown"
        assert accepted(worker, {"op": "info"})["info"]["revision"] == target["revision"]


def viewport_budget_contract(library):
    for operation in ("renderRegion", "renderPatch", "renderTiledRegion"):
        with NativeWorker(library, {"maxOutstanding": 4, "maxPendingBytes": 80}) as worker:
            info = accepted(worker, {"op": "new", "replace": None})["info"]
            target = {"documentId": info["documentId"], "revision": info["revision"]}
            command = {"op": operation, "target": target, "fontGeneration": 0, "page": 0,
                       "region": {"x": -0.3, "y": 0.2, "width": 3.4, "height": 2.9},
                       "scale": 1.25}
            if operation == "renderPatch":
                for width, height in ((4097, 1), (1025, 1024)):
                    try:
                        worker.submit(dict(command, scale=1,
                                           region=dict(x=0, y=0, width=width, height=height)))
                    except NativeCallError as error:
                        assert error.code == "invalidArgument", error.response
                    else:
                        raise AssertionError("oversized patch admitted")
            request = worker.submit(command)
            try:
                worker.submit(command)
            except NativeCallError as error:
                assert error.code == "byteCapacity", error.response
            else:
                raise AssertionError("unread frame did not reserve its 80-byte output")
            frame = worker.wait(request)
            assert frame["ok"] and frame["kind"] == "frame", frame
            assert (frame["width"], frame["height"], frame["byteLength"]) == (5, 4, 80), frame
            assert len(worker.copy_buffer(frame)) == 80
            assert len(worker.copy_buffer(accepted(worker, command))) == 80


def run(library):
    with NativeWorker(library, {"maxOutstanding": 1}) as worker:
        first = worker.submit({"op": "new", "replace": None})
        try:
            worker.submit({"op": "info"})
        except NativeCallError as error:
            assert error.code == "queueFull"
        else:
            raise AssertionError("unread completion did not reserve queue credit")
        info = worker.wait(first)["info"]
        target = {"documentId": info["documentId"], "revision": info["revision"]}
        original = target.copy()
        selection = {"anchor": position(), "focus": position()}
        accepted(worker, {"op": "beginEdit", "target": target, "selection": selection})
        outcome = accepted(worker, {"op": "replace", "target": target, "text": "가"})["outcome"]
        target["revision"] = outcome["revision"]
        stale = worker.wait(worker.submit({"op": "replace", "target": original, "text": "bad"}))
        assert not stale["ok"] and stale["code"] == "staleRevision"
        size = accepted(worker, {"op": "pageSize", "target": target, "page": 0})
        assert size["size"]["width"] > 0
        before_clear = accepted(worker, {"op": "info"})["info"]
        clear = {"op": "clearCaches", "target": target}
        rejected = worker.wait(worker.submit(dict(clear, target=original)))
        assert not rejected["ok"] and rejected["code"] == "staleRevision", rejected
        cleared = accepted(worker, clear)
        assert cleared["kind"] == "cachesCleared" and cleared["target"] == target, cleared
        assert accepted(worker, {"op": "info"})["info"] == before_clear
        assert worker.max_page_sizes == 256
        query = {"op": "pageSizes", "target": target, "firstPage": 0, "pageCount": 1}
        sizes = accepted(worker, query)
        assert sizes["kind"] == "pageSizes" and sizes["target"] == target, sizes
        assert sizes["firstPage"] == 0 and sizes["sizes"] == [size["size"]], sizes
        stale = worker.wait(worker.submit(dict(query, target=original)))
        assert not stale["ok"] and stale["code"] == "staleRevision", stale
        for invalid in (dict(query, pageCount=0), dict(query, pageCount=worker.max_page_sizes + 1),
                        dict(query, firstPage=2**32 - 1), dict(query, extra=True)):
            try:
                worker.submit(invalid)
            except NativeCallError as error:
                assert error.code == "invalidArgument", error.response
            else:
                raise AssertionError("invalid page range admitted")
        caret = accepted(worker, {"op": "caretRect", "target": target, "position": position(1)})
        assert caret["caret"]["height"] > 0

        foreign = []
        def other_thread():
            try:
                worker.host.host_request(op="workerPoll", worker=worker.worker)
            except NativeCallError as error:
                foreign.append(error.code)
        thread = threading.Thread(target=other_thread)
        thread.start()
        thread.join()
        assert foreign == ["invalidArgument"]

        prepared = accepted(worker, {"op": "prepareSave", "target": target, "format": "hwpx"})
        data = worker.copy_buffer(prepared)
        assert data.startswith(b"PK") and prepared["report"]["count"] == 0
        outcome = accepted(worker, {"op": "replace", "target": target, "text": "나"})["outcome"]
        target["revision"] = outcome["revision"]
        saved = accepted(worker, {"op": "acknowledgeSave", "documentId": target["documentId"],
                                  "token": prepared["token"]})
        assert saved["isDirty"]
        request = worker.open_bytes(data, replace=target)
        reopened = worker.wait(request)
        assert reopened["ok"] and reopened["info"]["documentId"] != target["documentId"]
        assert reopened["info"]["revision"] == 0 and not reopened["info"]["isDirty"]
        rejected = worker.wait(worker.submit({"op": "pageSize", "target": target, "page": 0}))
        assert not rejected["ok"] and rejected["code"] == "invalidArgument"

    assert worker.is_finished()
    with NativeWorker(library) as viewer:
        info = accepted(viewer, {"op": "new", "replace": None})["info"]
        target = {"documentId": info["documentId"], "revision": 0}
        frame = accepted(viewer, {"op": "renderRegion", "target": target, "fontGeneration": 0,
                                  "page": 0, "region": {"x": 0, "y": 0, "width": 8, "height": 8},
                                  "scale": 1})
        accepted(viewer, {"op": "setRasterCacheLimit", "target": target,
                          "maxBytes": 8 * 1024 * 1024})
        tiled = {"op": "renderTiledRegion", "target": target, "fontGeneration": 0,
                 "page": 0, "region": {"x": -0.1, "y": 1.25, "width": 1.2, "height": 2.5},
                 "scale": 8}
        for _ in range(2):
            viewport = accepted(viewer, tiled)
            assert (viewport["originX"], viewport["originY"]) == (-1, 10), viewport
            assert (viewport["width"], viewport["height"], viewport["stride"]) == (10, 20, 40), viewport
            assert len(viewer.copy_buffer(viewport)) == 800
        stats = accepted(viewer, {"op": "rasterCacheStats", "target": target})["stats"]
        assert stats["tileHits"] > 0 and stats["retainedBytes"] <= 8 * 1024 * 1024, stats
        stale = viewer.wait(viewer.submit(dict(tiled, fontGeneration=1)))
        assert not stale["ok"] and stale["code"] == "invalidArgument", stale
        stale = viewer.wait(viewer.submit(dict(tiled, target=dict(target, revision=1))))
        assert not stale["ok"] and stale["code"] == "staleRevision", stale
        viewer.close()
        pixels = viewer.copy_buffer(frame)
        assert len(pixels) == frame["height"] * frame["stride"]
        viewer.wait_closed()
    buffer_quota_contract(library)
    viewport_budget_contract(library)
    worker_wait_contract(library)
    worker_open_timings_contract(library)
    worker_viewport_open_contract(library)
    worker_viewport_input_contract(library)
    worker_probe_contract(library)
    tiled_cancellation_contract(library)
    cell_edit_contract(library)
    cell_ime_contract(library)
    nested_cell_contract(library)
    print('{"ok":true,"contract":"native-worker","queueCredit":true,"saveRevision":true,'
          '"threadOwnership":true,"workerWait":true,"saveBufferQuotaCleanup":true,"cellEdit":true,"cellIme":true,"nestedCell":true}')


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("library", type=Path)
    run(parser.parse_args().library)
