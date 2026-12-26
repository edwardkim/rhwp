#!/usr/bin/env python3
"""Native page border API and file round-trip contract.

Classification: synthetic API / serialization invariant, 2026-12-26 22:55 KST.
Evidence: saved/blank_hwpx.hwpx, explicit edits and independent ZIP/XML reads.
Based on a79094f0dec. No rendered page or Hancom visual match is asserted.
"""

import argparse
from io import BytesIO
from pathlib import Path
from xml.etree import ElementTree as ET
from zipfile import ZipFile

from native_equation_contract import NativeWorker, caret


def contents(data, path, local_name):
    with ZipFile(BytesIO(data)) as archive:
        xml = ET.fromstring(archive.read(path))
    return [dict(node.attrib) for node in xml.iter() if node.tag.rsplit("}", 1)[-1] == local_name]


def run(library):
    with NativeWorker(library) as worker:
        def request(op, **args):
            return worker.wait(worker.submit({"op": op, **args}))

        def ok(op, **args):
            result = request(op, **args)
            assert result["ok"], result
            return result

        def get():
            result = ok("pageBorderFill", target=target, page=0)
            assert result["kind"] == "pageBorderFill" and result["target"] == target
            return result["borderFill"]["properties"]

        def edit(op, **args):
            result = ok(op, target=target, **args)["outcome"]
            target["revision"] = result["revision"]
            return result

        def apply(patch):
            return edit("executeCommand", command={"command": "setPageBorderFill", "section": 0, "properties": patch})

        def save(fmt):
            prepared = ok("prepareSave", target=target, format=fmt)
            data = worker.copy_buffer(prepared)
            ok("cancelSave", documentId=target["documentId"], token=prepared["token"])
            return data

        def reloaded(data):
            handle = worker.host.open_bytes(data)
            try:
                revision = worker.host.request(handle, op="info")["revision"]
                result = worker.host.request(handle, op="pageBorderFill", expectedRevision=revision, page=0)
                assert result["ok"]
                return result["borderFill"]["properties"]
            finally:
                worker.host.call("close", handle)

        assert worker.host.call("capabilities")["pageBorderFill"]
        blank = (Path(__file__).resolve().parents[3] / "saved" / "blank_hwpx.hwpx").read_bytes()
        opened = worker.wait(worker.open_bytes(blank))
        assert opened["ok"], opened
        info = opened["info"]
        target = {key: info[key] for key in ("documentId", "revision")}
        source = ok("pageBorderFill", target=target, page=0)["borderFill"]
        assert source["section"] == 0 and source["startPosition"] == caret(0)["focus"]
        initial = source["properties"]
        ok("beginEdit", target=target, selection=caret(0))
        patch = {"basis": "page", "spacingLeft": 7087, "spacingRight": 180, "spacingTop": 40, "spacingBottom": 0,
                 "fillArea": "border", "hideBorder": True, "hideFill": True,
                 "borderLeft": {"type": 8, "width": 13, "color": "#AB1014"},
                 "borderRight": {"type": 3, "width": 2, "color": "#343536"},
                 "fillType": "solid", "fillColor": "#edbd8b", "patternColor": "#0123ff", "patternType": 0}
        outcome = apply(patch)
        assert outcome["documentChanged"] and outcome["historyChanged"] and outcome["selection"] == caret(0)
        changed = get()
        for key, value in patch.items():
            expected = {**value, "color": value["color"].lower()} if key.startswith("border") else value
            assert changed[key] == expected, (key, changed[key], expected)
        assert changed["borderTop"] == initial["borderTop"] and changed["borderBottom"] == initial["borderBottom"]
        rev = target["revision"]
        assert not apply(patch)["documentChanged"] and target["revision"] == rev
        apply({"borderLeft": {"width": 7}, "patternType": 5})
        final = get()
        assert final["borderLeft"] == {**changed["borderLeft"], "width": 7}
        assert all(final[k] == changed[k] for k in ("borderRight", "fillColor", "hideFill", "basis"))
        edit("undo")
        assert get() == changed
        edit("undo")
        assert get() == initial
        edit("redo")
        edit("redo")
        for invalid in ({"spacingLeft": 7088}, {"basis": "outside"}, {"borderTop": {"color": "#fff"}},
                        {"fillType": "gradient"}, {"borderFillId": 1}, {"patternType": 8}, {"firstPageFill": True}, {"firstPageBorder": True}, {}):
            rejected = request("executeCommand", target=target, command={
                "command": "setPageBorderFill", "section": 0, "properties": invalid})
            assert not rejected["ok"] and rejected["code"] == "invalidArgument", rejected
        assert get() == final
        for fmt in ("hwp", "hwpx"):
            data = save(fmt)
            restored = reloaded(data)
            for key in final.keys() - {"borderFillId"}:
                assert restored[key] == final[key], (fmt, key, final[key], restored[key])
            if fmt == "hwpx":
                sheet = "Contents/section0.xml"
                def sides(data):
                    return {v["type"]: v for v in contents(data, sheet, "pageBorderFill")}
                before, after = sides(blank), sides(data)
                assert after["EVEN"] == before["EVEN"] and after["ODD"] == before["ODD"]
                assert after["BOTH"]["fillArea"] == "BORDER"
                visibility = contents(data, sheet, "visibility")[0]
                assert visibility["border"] == visibility["fill"] == "HIDE_ALL"
        apply({"hideBorder": False, "hideFill": False, "firstPageBorder": True, "firstPageFill": True})
        for fmt in ("hwp", "hwpx"):
            data = save(fmt)
            state = reloaded(data)
            assert state["firstPageBorder"] and state["firstPageFill"] and not state["hideFill"]
            if fmt == "hwpx":
                visibility = contents(data, "Contents/section0.xml", "visibility")[0]
                assert visibility["border"] == visibility["fill"] == "SHOW_FIRST"
        apply({"fillType": "none"})
        assert get()["fillType"] == "none" and get()["borderRight"] == final["borderRight"]
        print("Page borders: worker + direct queries, partial edges, hatch, section flags, undo/redo, HWP/HWPX and parity preservation.")


if __name__ == "__main__":
    options = argparse.ArgumentParser()
    options.add_argument("--library", required=True)
    run(options.parse_args().library)
