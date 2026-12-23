#!/usr/bin/env python3
"""Type tabs, words and overwrites through the native ABI."""

import argparse
from pathlib import Path

from native_equation_contract import NativeWorker, caret, point
from native_host import NativeCallError
from native_html_objects_contract import PasteEditor


def keyboard(editor):
    editor.start("하나 둘 셋")
    stops = [editor.command(command="moveWordLeft")["selection"]["focus"]["scalarOffset"] for _ in range(4)]
    assert stops == [5, 3, 0, 0], stops
    moved = editor.command(command="moveWordRight", extendSelection=True)["selection"]
    assert (moved["anchor"]["scalarOffset"], moved["focus"]["scalarOffset"]) == (0, 3), moved
    editor.command(command="deleteWordForward")
    assert editor.text(3) == "둘 셋"
    tab = editor.command(command="insertTextControl", control="tab")
    line = editor.command(command="insertTextControl", control="lineBreak")
    assert (tab["selection"]["focus"]["scalarOffset"], line["selection"]["focus"]["scalarOffset"]) == (1, 2)
    assert line["selection"]["focus"]["paragraph"] == 0
    for control in ("nonBreakingSpace", "fixedWidthSpace"):
        editor.command(command="insertTextControl", control=control)
    assert editor.text(7) == "\t\n\u00a0\u2007둘 셋"
    try:
        editor.command(command="insertTextControl", control="bell")
    except NativeCallError as error:
        assert error.code == "invalidArgument", error.response
    else:
        raise AssertionError("an unknown text control was accepted")


def overwrite(editor):
    editor.start("abcdef")
    editor.select(point(0, 1))
    result = editor.command(command="overwriteText", text="한글")
    assert result["selection"]["focus"]["scalarOffset"] == 3 and editor.text(6) == "a한글def"
    begun = editor.outcome(editor.accepted(op="beginOverwriteComposition", target=editor.target))
    for text in ("ㄱ", "가"):
        editor.outcome(editor.accepted(op="updateComposition", target=editor.target,
                                       compositionId=begun["compositionId"], text=text))
    editor.outcome(editor.accepted(op="commitComposition", target=editor.target,
                                   compositionId=begun["compositionId"]))
    assert editor.text(6) == "a한글가ef"
    # 빈 글로 끝난 조합은 덮어쓴 글자를 되돌린다.
    begun = editor.outcome(editor.accepted(op="beginOverwriteComposition", target=editor.target))
    editor.outcome(editor.accepted(op="updateComposition", target=editor.target,
                                   compositionId=begun["compositionId"], text="나"))
    editor.outcome(editor.accepted(op="cancelComposition", target=editor.target,
                                   compositionId=begun["compositionId"]))
    assert editor.text(6) == "a한글가ef"


def tab_key(editor):
    editor.start("가나다")
    editor.select(point(0, 2))
    assert editor.command(command="setHangingIndent")["documentChanged"]
    editor.new()
    editor.begin(caret(0))
    pasted = editor.paste_html(b"<table><tr><td>1</td><td>2</td></tr></table>")
    assert pasted["ok"], pasted
    editor.outcome(pasted)
    cells = [path for path in table_cells(editor)]
    editor.select(cells[0])
    steps = [editor.command(command="advanceTableCell") for _ in range(2)]
    assert [step["documentChanged"] for step in steps] == [False, True], steps
    assert steps[1]["selection"]["focus"]["cellPath"][0]["cell"] == 2, steps[1]


def table_cells(editor):
    for paragraph in range(2):
        for control in range(4):
            position = point(paragraph)
            position["cellPath"] = [{"control": control, "cell": 0, "paragraph": 0}]
            if editor.send(op="setSelection", target=editor.target,
                           selection={"anchor": position, "focus": position})["ok"]:
                yield position


def run(library, only=None):
    parts = {"keyboard": keyboard, "overwrite": overwrite, "tabKey": tab_key}
    with NativeWorker(library) as worker:
        capabilities = worker.host.call("capabilities")
        for name in ("insertTextControls", "wordEditing", "documentEdgeMovement",
                     "overwriteTyping", "tabKeyCommands"):
            assert capabilities[name] is True, name
        editor = PasteEditor(worker)
        for name, part in parts.items():
            if only in (None, name):
                part(editor)
                print(f"{name}: ok")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("library", type=Path)
    parser.add_argument("--only")
    arguments = parser.parse_args()
    run(arguments.library, arguments.only)
