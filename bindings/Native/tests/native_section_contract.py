#!/usr/bin/env python3
"""Change section settings and note shapes through the native ABI."""

import argparse
from pathlib import Path

from native_equation_contract import NativeWorker, caret
from native_memo_contract import ToolEditor


def sections(editor):
    editor.new()
    editor.begin(caret(0))
    editor.act("editSection", kind="setSection", section=0, properties={"pageNum": 7, "hideHeader": True})
    saved = editor.ask(kind="sectionSettings", section=0)
    assert saved["pageNum"] == 7 and saved["hideHeader"] is True, saved
    editor.refuses("editSection", kind="setSection", properties={"pageNum": -1})
    editor.refuses("editSection", kind="setSection", properties={"nothing": 1})
    for endnote in (False, True):
        changes = {"numberFormat": "circledDigit", "suffixChar": "]", "noteSpacing": 900}
        editor.act("editSection", kind="setNoteShape", endnote=endnote, properties=changes)
        shape = editor.ask(kind="noteShape", section=0, endnote=endnote)
        assert {key: shape[key] for key in changes} == changes, shape
        editor.refuses("editSection", kind="setNoteShape", endnote=endnote, properties={"noteSpacing": "900"})


def run(library):
    with NativeWorker(library) as worker:
        assert worker.host.call("capabilities")["sectionEditing"] is True
        editor = ToolEditor(worker)
        sections(editor)
        print("sections: ok")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("library", type=Path)
    run(parser.parse_args().library)
