#!/usr/bin/env python3
"""Write, answer, change and remove memos through the native ABI."""

import argparse
from pathlib import Path

from native_equation_contract import NativeWorker, caret, point
from native_references_contract import ReferenceEditor


class ToolEditor(ReferenceEditor):
    def act(self, command, /, **action):
        return self.command(command=command, action=action)

    def refuses(self, command, code="invalidArgument", /, **action):
        revision = self.target["revision"]
        assert self.refused(command=command, action=action) == code, action
        assert self.target["revision"] == revision

    def span(self, start, end, paragraph=0):
        self.select(point(paragraph, start), point(paragraph, end))


def memos(editor):
    editor.new()
    editor.begin(caret(0))
    editor.type("메모를 단 글")
    editor.refuses("editMemo", kind="insert", author="", text="고른 글이 없다")
    editor.span(0, 2)
    editor.act("editMemo", kind="insert", author="가", text="첫 줄\n둘째 줄")
    (memo,) = editor.ask(kind="memos")["memos"]
    assert (memo["author"], memo["text"], memo["anchorText"]) == ("가", "첫 줄\n둘째 줄", "메모"), memo
    editor.act("editMemo", kind="reply", id=memo["id"], author="나", text="답")
    editor.act("editMemo", kind="setText", id=memo["id"], text="고친 글")
    found = editor.ask(kind="memos")["memos"]
    assert sorted(item["text"] for item in found) == ["고친 글", "답"], found
    editor.act("editMemo", kind="remove", id=memo["id"])
    assert editor.ask(kind="memos")["memos"] == []
    shape = {**editor.ask(kind="memoShape", section=0), "width": 12000, "fillColor": "#FFEECC"}
    editor.act("editMemo", kind="setShape", shape=shape)
    assert editor.ask(kind="memoShape", section=0) == shape


def run(library):
    with NativeWorker(library) as worker:
        assert worker.host.call("capabilities")["memoEditing"] is True
        editor = ToolEditor(worker)
        memos(editor)
        print("memos: ok")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("library", type=Path)
    run(parser.parse_args().library)
