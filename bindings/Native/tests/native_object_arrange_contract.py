#!/usr/bin/env python3
"""Group, order, caption and delete body objects through the native ABI."""

import argparse
from pathlib import Path

from native_equation_contract import NativeWorker, caret
from native_memo_contract import ToolEditor


def arrange(editor):
    editor.new()
    editor.begin(caret(0))
    editor.type("앞")
    for kind in ("rectangle", "ellipse"):
        editor.command(command="insertShape", shape=kind, width=7200, height=3600)

    # Sweep the page and collect the object address under each point.
    def hits():
        found = []
        for y in range(0, 400, 5):
            for x in (150, 250):
                reply = editor.accepted(op="editableObjectAt", target=editor.target, page=0, x=x, y=y)
                if reply["address"] and reply["address"] not in found:
                    found.append(reply["address"])
        return found

    parts = hits()
    assert len(parts) == 2, parts
    state = editor.ask(kind="objectState", object=parts[0])
    assert state["canCaption"] and state["canGroup"] and state["canDelete"], state
    assert state["caption"] is None and not state["canUngroup"] and not state["isChart"], state

    layout = {"side": "bottom", "align": "center", "width": 8504, "spacing": 850}
    editor.act("arrangeObjects", kind="setCaption", object=parts[0], layout=layout)
    caption = editor.ask(kind="objectState", object=parts[0])["caption"]
    assert caption["layout"] == layout, caption
    editor.select(caption["start"])
    editor.type("설명")
    assert "설명" in editor.ask(kind="objectState", object=parts[0])["caption"]["text"]
    editor.act("arrangeObjects", kind="removeCaption", object=parts[0])

    editor.refuses("arrangeObjects", kind="ungroup", object=parts[0])
    editor.refuses("arrangeObjects", kind="group", objects=parts[:1])
    editor.act("arrangeObjects", kind="order", object=parts[0], to="front")
    group = {"command": "arrangeObjects", "action": {"kind": "group", "objects": parts}}
    reply = editor.accepted(op="executeCommand", target=editor.target, command=group)
    editor.target["revision"] = reply["outcome"]["revision"]
    grouped = reply["object"]
    assert hits() == [grouped], grouped
    state = editor.ask(kind="objectState", object=grouped)
    assert state["canUngroup"] and not state["canCaption"], state
    editor.act("arrangeObjects", kind="ungroup", object=grouped)
    parts = hits()
    assert len(parts) == 2, parts
    editor.act("arrangeObjects", kind="delete", object=parts[0])
    assert len(hits()) == 1


def run(library):
    with NativeWorker(library) as worker:
        assert worker.host.call("capabilities")["objectArrange"] is True
        editor = ToolEditor(worker)
        arrange(editor)
        print("arrange: ok")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("library", type=Path)
    run(parser.parse_args().library)
