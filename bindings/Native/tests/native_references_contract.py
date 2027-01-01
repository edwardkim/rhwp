#!/usr/bin/env python3
"""Edit links, bookmarks and click-here fields through the native ABI."""

import argparse
from pathlib import Path

from native_equation_contract import NativeWorker, caret, point
from native_story_editing_contract import Editor


class ReferenceEditor(Editor):
    def refer(self, **action):
        return self.command(command="editReference", action=action)

    def ask(self, **query):
        return self.accepted(op="documentQuery", target=self.target, query=query)["data"]

    def rejects(self, code="invalidArgument", **action):
        revision = self.target["revision"]
        assert self.refused(command="editReference", action=action) == code, action
        assert self.target["revision"] == revision


def links(editor):
    editor.new()
    editor.begin(caret(0))
    editor.type("앞 ")
    editor.refer(kind="insertLink", destination={"url": "https://example.com/a"}, text="누리집")
    link = editor.ask(kind="linkAt", position=point(0, 3))["link"]
    assert (link["text"], link["url"], link["destination"]) == ("누리집", "https://example.com/a", "web"), link
    editor.refer(kind="updateLink", position=point(0, 3), fieldId=link["fieldId"],
                 destination={"url": "mailto:a@example.com"}, text="편지")
    link = editor.ask(kind="linkAt", position=point(0, 3))["link"]
    assert (link["text"], link["destination"]) == ("편지", "mail"), link
    editor.rejects("documentError", kind="updateLink", position=point(0, 3), fieldId=link["fieldId"], destination={"bookmark": "없음"})
    editor.refer(kind="removeLink", position=point(0, 3), fieldId=link["fieldId"])
    assert editor.ask(kind="linkAt", position=point(0, 3))["link"] is None


def bookmarks(editor):
    editor.new()
    editor.begin(caret(0))
    editor.type("첫째 둘째")
    editor.select(point(0, 3))
    editor.refer(kind="insertBookmark", name="자리")
    editor.rejects(kind="insertBookmark", name="자리")
    (mark,) = editor.ask(kind="bookmarks")["bookmarks"]
    assert mark["selection"]["focus"]["scalarOffset"] == 3 and not mark["block"], mark
    editor.refer(kind="renameBookmark", place=mark["place"], control=mark["control"], name="둘째 앞")
    (mark,) = editor.ask(kind="bookmarks")["bookmarks"]
    assert mark["name"] == "둘째 앞"
    editor.refer(kind="deleteBookmark", place=mark["place"], control=mark["control"])
    assert editor.ask(kind="bookmarks")["bookmarks"] == []


def fields(editor):
    editor.new()
    editor.begin(caret(0))
    field = {"name": "이름", "guide": "이름 입력", "memo": "도움말", "editable": True}
    editor.refer(kind="insertField", field=field)
    found = editor.ask(kind="fieldAt", position=point(0, 0))["field"]
    assert found["empty"] and found["properties"] == field, found
    editor.refer(kind="fillFields", values=[{"fieldId": found["fieldId"], "value": "홍길동"}])
    listed = editor.ask(kind="fields")["fields"]
    assert listed == [{"fieldId": found["fieldId"], "name": "이름", "guide": "이름 입력", "value": "홍길동"}], listed
    editor.refer(kind="updateField", fieldId=found["fieldId"], field={"name": "성명"})
    assert editor.ask(kind="fieldAt", position=point(0, 1))["field"]["properties"]["name"] == "성명"
    editor.refer(kind="removeField", position=point(0, 1))
    assert editor.ask(kind="fields")["fields"] == []


def run(library):
    with NativeWorker(library) as worker:
        capabilities = worker.host.call("capabilities")
        assert capabilities["referenceEditing"] is True
        editor = ReferenceEditor(worker)
        for part in (links, bookmarks, fields):
            part(editor)
            print(f"{part.__name__}: ok")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("library", type=Path)
    run(parser.parse_args().library)
