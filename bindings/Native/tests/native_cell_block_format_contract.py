"""Merged cell selection, revision-safe formatting, history and HWP/HWPX persistence."""

import argparse
import re

from native_editable_object_contract import rewrite_section, set_attributes
from native_equation_contract import NativeWorker, caret


def merged_and_protected(xml, *, protect=False):
    # Preserve the real serializer's coordinates, namespace declarations and paragraphs.
    rows = list(re.finditer(r"<hp:tr>.*?</hp:tr>", xml, flags=re.S))
    assert len(rows) == 2
    top = rows[0].group()
    cells = re.findall(r"<hp:tc\b.*?</hp:tc>", top, flags=re.S)
    assert len(cells) == 3
    width = int(re.search(r'<hp:cellSz\b[^>]*\bwidth="(\d+)"', cells[0])[1])
    merged = set_attributes(set_attributes(cells[0], "cellSpan", colSpan=2), "cellSz", width=width*2)
    xml = xml.replace(top, top.replace(cells[0], merged, 1).replace(cells[1], "", 1), 1)
    if protect:
        row = rows[1].group()
        xml = xml.replace(row, set_attributes(row, "tc", protect=1), 1)
    return xml


def run(library):
    def area(r1, c1, r2, c2):
        return dict(startRow=r1, startColumn=c1, endRow=r2, endColumn=c2)

    with NativeWorker(library) as worker:
        caps = worker.host.call("capabilities")
        assert all(caps[name] for name in ("tableCellSelection", "tableCellGridRange",
                                            "tableCellAppearance", "nonContiguousTableCells",
                                            "tableCellSelectionSummary"))
        def request(op, **fields):
            return worker.wait(worker.submit(dict(op=op, **fields)))

        def checked(op, **fields):
            reply = request(op, **fields)
            assert reply["ok"], reply
            return reply

        info = checked("new")["info"]
        target = {k: info[k] for k in ("documentId", "revision")}
        checked("beginEdit", target=target, selection=caret(0))

        def command(**payload):
            outcome = checked("executeCommand", target=target, command=payload)["outcome"]
            target["revision"] = outcome["revision"]
            return outcome

        def history(op):
            outcome = checked(op, target=target)["outcome"]
            target["revision"] = outcome["revision"]
            return outcome

        def save(fmt):
            r = checked("prepareSave", target=target, format=fmt)
            data = worker.copy_buffer(r)
            checked("cancelSave", documentId=target["documentId"], token=r["token"])
            return data

        template = command(command="createTable", rows=2, columns=3)["selection"]["focus"]
        original = save("hwpx")

        def reopen(data):
            r = worker.wait(worker.open_bytes(data, replace=target))
            assert r["ok"], r
            target.update({k: r["info"][k] for k in target})
            return r["info"]["fontGeneration"]

        def select(rect, **extra):
            return checked("tableCellSelection", target=target, page=0, fontGeneration=font,
                           anchor=template, gridRange=rect, **extra)["selection"]

        def endpoints(s):
            return {k: s[k] for k in ("anchor", "focus")}

        def appearance(s):
            return checked("tableCellAppearance", target=target, selection=endpoints(s))["appearance"]

        patch = dict(fillType="solid", fillColor="#576aBC",
                     borderTop=dict(type=1, width=3, color="#ab3456"),
                     borderLeft=dict(type=1, width=3, color="#ab3456"))
        def apply(selected, scope="outer"):
            return command(command="formatTableCells", selection=endpoints(selected),
                           borderScope=scope, properties=patch)

        doc = rewrite_section(original, merged_and_protected)
        font = reopen(doc)
        block = select(area(0, 1, 1, 1))
        assert block["gridRange"] == area(0, 0, 1, 1) and block["selectedCellCount"] == 3, block
        assert sorted(block["cellIndices"]) == [0, 2, 3] and len(block["bounds"]) == 3
        assert select(area(0, 1, 0, 1))["gridRange"] == area(0, 0, 0, 1)
        summary = select(area(0, 1, 1, 1), summaryOnly=True)
        assert summary == {**block, "bounds": [], "cellIndices": []}
        assert block == select(area(0, 1, 1, 1), summaryOnly=False)
        fields = dict(target=target, page=0, fontGeneration=font, anchor=template,
                      gridRange=area(0, 1, 1, 1), summaryOnly=True)
        for invalid in ({"anchor": None}, {"gridRange": None}, {"focus": template},
                        {"point": {"x": 0, "y": 0}}, {"movement": "left"}, {"all": True},
                        {"extend": True}, {"cells": [0]}, {"outerBorderTolerance": 1},
                        {"page": 500}, {"fontGeneration": font + 1}, {"gridRange": area(1, 0, 3, 0)}):
            assert request("tableCellSelection", **(fields | invalid))["code"] == "invalidArgument"
        before = appearance(block)
        assert before["editable"] and before["selectedCellCount"] == 3
        assert request("tableCellSelection", target=target, page=0, fontGeneration=font,
                       anchor=template, gridRange=area(0,0,3,4))["code"] == "invalidArgument"
        assert request("tableCellSelection", target=target, page=0, fontGeneration=font,
                       anchor=template, gridRange=area(1,1,0,0))["code"] == "invalidArgument"
        assert request("tableCellSelection", target=target, page=0, fontGeneration=font+1,
                       anchor=template)["code"] == "invalidArgument"
        assert request("tableCellSelection", target=target, page=0, fontGeneration=font,
                       anchor=template, cells=[0]*16385)["code"] == "invalidArgument"
        checked("beginEdit", target=target, selection=dict(anchor=template, focus=template))
        stale = dict(target)
        assert apply(summary)["historyChanged"]
        assert request("tableCellSelection", **(fields | {"target": stale}))["code"] == "staleRevision"
        assert not apply(block)["documentChanged"]
        assert request("executeCommand", target=stale, command=dict(command="formatTableCells",
                       selection=endpoints(block), properties=patch))["code"] == "staleRevision"
        assert appearance(block)["values"]["fillColor"] == "#576abc"
        assert appearance(select(area(0,0,0,0)))["values"]["borderTop"]["color"] == "#ab3456"
        assert appearance(select(area(0,2,1,2)))["values"]["fillType"] == "none"
        history("undo")
        assert appearance(block)["values"] == before["values"]
        history("redo")
        assert appearance(block)["values"]["fillColor"] == "#576abc"
        copies = [save(fmt) for fmt in ("hwp", "hwpx")]
        for data in copies:
            font = reopen(data)
            selected = select(area(0,1,1,1))
            assert selected["gridRange"] == area(0,0,1,1) and selected["selectedCellCount"] == 3
            assert appearance(selected)["values"]["fillColor"] == "#576abc"
            assert appearance(select(area(0,0,0,0)))["values"]["borderTop"]["color"] == "#ab3456"
        font = reopen(rewrite_section(original, lambda xml: merged_and_protected(xml, protect=True)))
        protected = select(area(0,1,1,1), summaryOnly=True)
        assert protected == {**select(area(0,1,1,1)), "bounds": [], "cellIndices": []}
        assert not appearance(protected)["editable"]
        checked("beginEdit", target=target, selection=dict(anchor=template, focus=template))
        rejected = request("executeCommand", target=target, command=dict(command="formatTableCells",
                           selection=endpoints(protected), properties=patch))
        assert rejected["code"] == "unsupported", rejected
        assert checked("info")["info"]["revision"] == target["revision"]
        assert appearance(protected)["values"]["fillType"] == "none"
        edge = select(area(1,1,1,1))
        neighbor = request("executeCommand", target=target, command=dict(command="formatTableCells",
                           selection=endpoints(edge), properties={"borderLeft": patch["borderLeft"]}))
        assert neighbor["code"] == "unsupported", neighbor
        command(command="formatTableCells", selection=endpoints(edge),
                properties={"fillColor": "#457819", "fillType": "solid"})
        assert appearance(select(area(1,0,1,0)))["values"]["fillType"] == "none"


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--library", required=True)
    run(parser.parse_args().library)
