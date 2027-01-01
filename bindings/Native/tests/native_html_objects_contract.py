#!/usr/bin/env python3
"""Paste HTML with tables and embedded pictures through the native ABI."""

import argparse
from pathlib import Path

from native_equation_contract import NativeWorker, caret, point
from native_host import NativeCallError
from native_story_editing_contract import Editor

PIXEL = ("data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk"
         "+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==")


class PasteEditor(Editor):
    def start(self, text):
        self.new()
        self.begin(caret(0))
        return self.type(text)

    def text(self, length, paragraph=0):
        selection = {"anchor": point(paragraph), "focus": point(paragraph, length)}
        kept = self.focus()
        self.accepted(op="setSelection", target=self.target, selection=selection)
        payload = self.accepted(op="copyFragment", target=self.target,
                                source={"kind": "text", "selection": selection})
        self.worker.copy_buffer(payload)
        self.select(kept)
        return payload["payload"]["plainText"]

    def paste_html(self, html, target=None):
        request = self.worker.host.host_request(op="workerPasteHtml", worker=self.worker.worker,
                                                target=target or self.target, data=html)
        return self.worker.wait(request["requestId"])


def html_objects(editor):
    capabilities = editor.worker.host.call("capabilities")
    limit = capabilities["maxHtmlObjectBytes"]
    editor.start("앞")
    pasted = editor.paste_html(f'<table><tr><td>칸<img src="{PIXEL}"></td></tr></table><p>뒤</p>'.encode())
    assert pasted["ok"] and pasted["outcome"]["documentChanged"], pasted
    before = dict(editor.target)
    editor.outcome(pasted)
    stale = editor.paste_html(b"<p>x</p>", target=before)
    assert not stale["ok"] and stale["code"] == "staleRevision", stale
    undone = editor.outcome(editor.accepted(op="undo", target=editor.target))
    assert undone["documentChanged"] and editor.text(1) == "앞"
    for data in (b"\xff\xfe", b"x" * (limit + 1)):
        try:
            refused = editor.paste_html(data)
        except NativeCallError as error:
            assert error.code in ("invalidArgument", "limitExceeded", "byteCapacity"), error
        else:
            assert not refused["ok"], refused


def run(library):
    with NativeWorker(library) as worker:
        assert worker.host.call("capabilities")["htmlObjectPaste"] is True
        html_objects(PasteEditor(worker))
    print("htmlObjects: ok")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("library", type=Path)
    run(parser.parse_args().library)
