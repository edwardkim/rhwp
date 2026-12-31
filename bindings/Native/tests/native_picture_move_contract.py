#!/usr/bin/env python3
"""관계형 검사. 합성 문서에서 그림을 옮기고 편집 이력 한 건과 이동 전후 주소를 확인한다.

주석 갱신 2026-12-28 11:01 KST. 직전 변경 fe0a94edb4 (2026-12-27 17:04 KST).
근거는 src/native_host/picture_object/picture_move.rs의 이동·실행 취소와
bindings/README.md의 Native 그림 주소 계약이다. 합성 입력의 명령 결과와 상대 위치를
검사하므로 독립 한컴 Print PDF 대비 Native·fresh WASM 실루엣 측정은 비해당이다.
"""

import argparse
from io import BytesIO
from xml.etree import ElementTree
from zipfile import ZipFile

from native_equation_contract import NativeWorker, PARAGRAPH_NS, caret, point
from native_picture_contract import PNG


def run(library):
    with NativeWorker(library) as worker:
        assert worker.host.call("capabilities")["movePictureObject"]
        target = None

        def request(op, **fields):
            return worker.wait(worker.submit({"op": op, "target": target, **fields}))

        def accepted(op, **fields):
            reply = request(op, **fields)
            assert reply["ok"], reply
            return reply

        def change(reply):
            assert reply["ok"], reply
            outcome = reply["outcome"]
            assert outcome["documentChanged"] and outcome["historyChanged"], reply
            assert outcome["revision"] == target["revision"] + 1, reply
            target["revision"] = outcome["revision"]
            return reply

        def fresh():
            nonlocal target
            info = worker.wait(worker.submit({"op": "new", "replace": target}))["info"]
            target = {key: info[key] for key in ("documentId", "revision")}
            accepted("beginEdit", selection=caret(0))

        def insert():
            receipt = worker.host.host_request(op="workerInsertPicture", worker=worker.worker, target=target, data=PNG)
            change(worker.wait(receipt["requestId"]))

        def query(address):
            return accepted("pictureObject", page=0, address=address)["picture"]

        def verify_picture_hit(picture, address):
            bounds = picture["bounds"]
            hit = accepted("editableObjectAt", page=0, x=bounds["x"] + bounds["width"] / 2,
                           y=bounds["y"] + bounds["height"] / 2)
            assert hit["pictureAddress"] == address, hit
            # A cell-local control index must never be used as a body object index.
            assert hit["address"] == (None if address.get("cellPath") else address), hit
            assert hit["object"] is None, hit

        def command(name, **fields):
            return request("executeCommand", command={"command": name, **fields})

        def at(position):
            rect = accepted("caretRect", position=position)["caret"]
            return rect["x"], rect["y"] + rect["height"] / 2

        def move(address, xy, origin=None, **extra):
            left, top = origin or xy
            return command("movePictureObject", picture=address, sourcePage=0, page=0,
                           x=xy[0], y=xy[1], left=left, top=top, **extra)

        def verify_original(address, owner=None):
            image = accepted("exportPictureOriginal", address=address)
            assert worker.copy_buffer(image) == PNG
            prepared = accepted("prepareSave", format="hwpx")
            data = worker.copy_buffer(prepared)
            worker.wait(worker.submit({"op": "cancelSave", "documentId": target["documentId"], "token": prepared["token"]}))
            with ZipFile(BytesIO(data)) as package:
                xml = ElementTree.fromstring(package.read("Contents/section0.xml"))
                assert len(xml.findall(".//hp:pic", PARAGRAPH_NS)) == 1
                if owner is not None:
                    p = xml.findall("hp:p", PARAGRAPH_NS)[owner]
                    assert p.find("hp:run/hp:pic", PARAGRAPH_NS) is not None
                matches = [name for name in package.namelist() if name.lower().startswith("bindata/")]
                assert len(matches) == 1 and package.read(matches[0]) == PNG

        fresh()
        change(accepted("replace", text="앞뒤로"))
        accepted("setSelection", selection=caret(0, 1))
        insert()
        body = {"section": 0, "paragraph": 1, "control": 0}
        change(command("updatePictureObject", picture=body, width=1500, height=750))
        original = query(body)
        assert original is not None and original["properties"]["treatAsChar"]
        verify_picture_hit(original, body)
        target_point = at(point(2, 1))
        revision = dict(target)
        assert not move(body, (-20, target_point[1]))["ok"]
        assert target == revision
        moved = change(move(body, target_point))["movedPicture"]
        assert moved["paragraph"] == 2, moved
        assert query(body) is None and query(moved)["properties"] == original["properties"]
        verify_original(moved, owner=2)
        # Dropping on the same inline slot makes no new revision or undo step.
        b = query(moved)["bounds"]
        same = move(moved, (b["x"] + b["width"] * .25, b["y"] + b["height"] / 2))
        assert same["ok"] and not same["outcome"]["documentChanged"] and same["movedPicture"] == moved, same
        assert same["outcome"]["revision"] == target["revision"]
        stale = request("executeCommand", target=revision,
                        command={"command": "movePictureObject", "picture": body, "sourcePage": 0, "page": 0,
                                 "x": 80, "y": 80, "left": 70, "top": 70})
        assert stale["code"] == "staleRevision", stale
        change(accepted("undo"))
        assert query(body)["properties"] == original["properties"] and query(moved) is None
        change(accepted("redo"))
        assert query(moved)["properties"] == original["properties"]

        # End-aligned offsets have the opposite sign to a physical drag.
        floating = {**original["properties"]["placement"], "treatAsChar": False, "textWrap": "InFrontOfText",
                    "horzRelTo": "Page", "vertRelTo": "Page", "horzAlign": "Right", "vertAlign": "Bottom",
                    "horzOffset": 2400, "vertOffset": 2400}
        change(command("updatePictureObject", picture=moved, placement=floating))
        before = query(moved)
        bounds = before["bounds"]
        left, top = bounds["x"] - 8, bounds["y"] - 5
        moved_float = change(move(moved, (left + bounds["width"] / 2, top + bounds["height"] / 2), (left, top)))
        assert moved_float["movedPicture"] == moved
        after = query(moved)
        assert after["properties"]["placement"] == {**floating, "horzOffset": 3000, "vertOffset": 2775}
        assert abs(after["bounds"]["x"] - left) < 1 and abs(after["bounds"]["y"] - top) < 1, (before, after)
        verify_original(moved, owner=2)
        change(accepted("undo"))
        assert query(moved) == before

        # The destination cell owns the inline slot. One undo restores the original exact path.
        fresh()
        change(accepted("replace", text="앞뒤"))
        accepted("setSelection", selection=caret(0, 1))
        insert()
        table = change(command("createTable", rows=1, columns=2))["outcome"]
        first = table["selection"]["focus"]
        second = {**first, "cellPath": [{**first["cellPath"][0], "cell": 1}]}
        accepted("setSelection", selection={"anchor": second, "focus": second})
        change(accepted("replace", text="목적지"))
        cell_source = change(move(body, at(first)))["movedPicture"]
        assert cell_source["cellPath"] == first["cellPath"]
        assert query(body) is None
        source_picture = query(cell_source)
        assert source_picture is not None
        verify_picture_hit(source_picture, cell_source)
        other_x, other_y = at(second)
        other = accepted("editableObjectAt", page=0, x=other_x, y=other_y)
        assert other["pictureAddress"] is None and other["address"] is None and other["object"] is None, other
        assert source_picture["canDelete"]
        change(command("deletePictureObject", picture=cell_source))
        assert query(cell_source) is None
        change(accepted("undo"))
        assert query(cell_source) == source_picture
        last = {**second, "scalarOffset": 1}
        cell_moved = change(move(cell_source, at(last)))["movedPicture"]
        assert cell_moved["cellPath"] == second["cellPath"], cell_moved
        assert query(cell_source) is None and query(cell_moved)["properties"] == source_picture["properties"]
        verify_picture_hit(query(cell_moved), cell_moved)
        verify_original(cell_moved)
        change(accepted("undo"))
        assert query(cell_source) == source_picture
        change(accepted("redo"))
        assert query(cell_moved)["properties"] == source_picture["properties"]

        # A floating image also changes its owner when it crosses a cell boundary.
        in_cell = {**source_picture["properties"]["placement"], "treatAsChar": False, "textWrap": "InFrontOfText",
                   "horzAlign": "Left", "vertAlign": "Top", "horzOffset": 10, "vertOffset": 10}
        change(command("updatePictureObject", picture=cell_moved, placement=in_cell))
        dest = {**first, "cellPath": [{**first["cellPath"][0], "paragraph": 0}]}
        xy = at(dest)
        returned = change(move(cell_moved, xy))["movedPicture"]
        assert returned["cellPath"] == dest["cellPath"]
        floated = query(returned)
        assert not floated["properties"]["treatAsChar"]
        assert abs(floated["bounds"]["x"] - xy[0]) < 1 and abs(floated["bounds"]["y"] - xy[1]) < 1, (xy, floated)
        verify_original(returned)
        change(accepted("undo"))
        assert query(cell_moved)["properties"]["placement"] == in_cell
    print("Native picture move: inline and floating, cell owners, undo/redo, no-op and byte preservation passed.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--library", required=True)
    run(parser.parse_args().library)
