#!/usr/bin/env python3
"""Make styles and list definitions and copy formats through the native ABI."""

import argparse
from pathlib import Path

from native_equation_contract import NativeWorker, caret, point
from native_memo_contract import ToolEditor


def styles(editor):
    editor.new()
    editor.begin(caret(0))
    editor.type("굵은 글과 보통 글")
    editor.act("editStyle", kind="create", name="내 양식", character={"bold": True}, paragraph={"alignment": "center"})
    style = editor.ask(kind="styles")["styles"][-1]
    assert style["name"] == "내 양식", style
    shape = editor.ask(kind="styleShape", id=style["id"])
    assert shape["character"]["bold"] and shape["paragraph"]["alignment"] == "center"
    editor.act("editStyle", kind="update", id=style["id"], name="새 양식")
    editor.act("editStyle", kind="delete", id=style["id"])
    editor.refuses("editStyle", "unsupported", kind="delete", id=0)

    level = {"format": "제^1조", "numberFormat": 0, "start": 1, "align": 0, "useInstWidth": True,
             "autoIndent": True, "widthAdjust": 0, "textOffset": 50}
    editor.act("editStyle", kind="defineNumbering", levels=[level] * 7)
    assert editor.ask(kind="listDefinitions")["numberings"][-1]["levels"][0]["format"] == "제^1조"
    editor.act("editStyle", kind="changeLevel", down=True)
    editor.act("editStyle", kind="restartNumbering", restart={"kind": "new", "start": 4})

    tail = {"anchor": point(0, 6), "focus": point(0, 9)}
    editor.span(6, 9)
    editor.refuses("editStyle", kind="pasteFormat", selection=tail)
    editor.span(0, 2)
    editor.command(command="formatTextShape", selection={"anchor": point(0, 0), "focus": point(0, 2)},
                   cellBlock=False, paragraph={}, character={"bold": True, "textColor": "#cc0000"})
    revision = editor.target["revision"]
    editor.accepted(op="executeCommand", target=editor.target,
                    command={"command": "editStyle", "action": {"kind": "copyFormat", "position": point(0, 1)}})
    assert editor.target["revision"] == revision
    editor.span(6, 9)
    editor.act("editStyle", kind="pasteFormat", selection=tail)


def run(library):
    with NativeWorker(library) as worker:
        assert worker.host.call("capabilities")["styleEditing"] is True
        editor = ToolEditor(worker)
        styles(editor)
        print("styles: ok")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("library", type=Path)
    run(parser.parse_args().library)
