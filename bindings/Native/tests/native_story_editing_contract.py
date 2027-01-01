#!/usr/bin/env python3
"""Type directly in headers, footers, footnotes and endnotes through the native ABI."""

import argparse
from io import BytesIO
from pathlib import Path
from xml.etree import ElementTree
from zipfile import ZipFile

from native_equation_contract import NativeWorker, caret, point

HP = "{http://www.hancom.co.kr/hwpml/2011/paragraph}"
SAMPLES = Path(__file__).resolve().parents[3] / "samples"


class Editor:
    def __init__(self, worker):
        self.worker = worker
        self.target = None

    def send(self, **request):
        return self.worker.wait(self.worker.submit(request))

    def accepted(self, **request):
        result = self.send(**request)
        assert result["ok"], (request, result)
        return result

    def adopt(self, info):
        self.target = {key: info[key] for key in ("documentId", "revision")}

    def new(self):
        self.adopt(self.accepted(op="new", replace=self.target)["info"])

    def open(self, data):
        opened = self.worker.wait(self.worker.open_bytes(data, replace=self.target))
        assert opened["ok"], opened
        self.adopt(opened["info"])

    def begin(self, selection):
        self.accepted(op="beginEdit", target=self.target, selection=selection)

    def outcome(self, result):
        outcome = result["outcome"]
        self.target["revision"] = outcome["revision"]
        return outcome

    def command(self, **command):
        return self.outcome(self.accepted(op="executeCommand", target=self.target, command=command))

    def refused(self, **command):
        result = self.send(op="executeCommand", target=self.target, command=command)
        assert not result["ok"], (command, result)
        return result["code"]

    def story(self, kind, **action):
        return self.command(command="editStory", action={"kind": kind, **action})

    def type(self, text):
        return self.outcome(self.accepted(op="replace", target=self.target, text=text))

    def select(self, anchor, focus=None):
        selection = {"anchor": anchor, "focus": focus or anchor}
        return self.accepted(op="setSelection", target=self.target, selection=selection)["outcome"]["selection"]

    def focus(self):
        return self.accepted(op="info")["info"]["selection"]["focus"]

    def query(self, kind, **query):
        return self.accepted(op="documentQuery", target=self.target, query={"kind": kind, **query})["data"]

    def caret(self, position, page=None):
        return self.accepted(op="caretRect", target=self.target, position=position, page=page)["caret"]

    def rects(self, anchor, focus, page=None):
        return self.accepted(op="selectionRects", target=self.target, page=page,
                             selection={"anchor": anchor, "focus": focus})["rects"]

    def hit(self, page, x, y, **options):
        return self.accepted(op="hitTest", target=self.target, page=page, x=x, y=y, **options)["hit"]

    def text(self):
        return self.accepted(op="imeContext", target=self.target)["context"]["text"]

    def undo(self):
        return self.outcome(self.accepted(op="undo", target=self.target))

    def redo(self):
        return self.outcome(self.accepted(op="redo", target=self.target))

    def save(self, file_format):
        prepared = self.accepted(op="prepareSave", target=self.target, format=file_format)
        data = self.worker.copy_buffer(prepared)
        self.accepted(op="cancelSave", documentId=self.target["documentId"], token=prepared["token"])
        return data

    def pages(self):
        return self.accepted(op="info")["info"]["pageCount"]


def at(position, offset, paragraph=None):
    moved = {**position, "scalarOffset": offset}
    moved.pop("inlineAffinity", None)
    if paragraph is not None:
        moved["cellPath"] = [*position["cellPath"][:-1], {**position["cellPath"][-1], "paragraph": paragraph}]
    return moved


def middle(rect):
    bounds = rect["bounds"]
    return bounds["x"] + bounds["width"] / 2, bounds["y"] + bounds["height"] / 2


def note_texts(data, tag):
    with ZipFile(BytesIO(data)) as package:
        section = ElementTree.fromstring(package.read("Contents/section0.xml"))
    return ["\n".join("".join(p.itertext()) for p in note.iter(HP + "p")) for note in section.iter(HP + tag)]


def close(left, right, tolerance=1.0):
    return abs(left - right) <= tolerance


def header_footer(editor):
    editor.new()
    editor.begin(caret(0))
    editor.type("첫 쪽 본문")
    # 빈 문단으로 첫 쪽을 채워 둘째 쪽을 만든다.
    editor.outcome(editor.accepted(op="pasteText", target=editor.target, text="\n" * 70))
    editor.type("둘째 쪽 본문")
    info = editor.accepted(op="info")["info"]
    assert editor.pages() >= 2, info
    body = editor.focus()
    assert not body["cellPath"]

    header = editor.query("headerFooter", page=0, isHeader=True)
    assert header["defined"] == [False, False, False], header
    outside = header["bounds"]
    empty = editor.hit(0, outside["x"] + 5, outside["y"] + 5, headerFooter=True)
    assert not empty["position"]["cellPath"], empty

    created = editor.story("openHeaderFooter", page=0, isHeader=True)
    start = created["selection"]["focus"]
    assert created["historyChanged"] and len(start["cellPath"]) == 1 and start["scalarOffset"] == 0, created
    rect = editor.caret(start, 0)
    assert rect["story"] == {"kind": "header", "section": 0, "applyTo": 0, "pathLength": 1}, rect
    assert outside["y"] - 1 <= rect["y"] <= outside["y"] + outside["height"] + 1, (rect, outside)
    # The definition exists now, so the same command only moves the caret.
    assert not editor.story("openHeaderFooter", page=0, isHeader=True)["historyChanged"]

    editor.type("머리말 글 😀")
    end = editor.focus()
    assert end == at(start, 7) and editor.text() == "머리말 글 😀", (end, editor.text())
    editor.command(command="splitParagraph")
    editor.type("둘째 줄")
    second = editor.focus()
    assert second["cellPath"][-1]["paragraph"] == 1 and editor.text() == "둘째 줄"

    first_x = [editor.caret(at(start, offset), 0)["x"] for offset in range(8)]
    assert all(left < right for left, right in zip(first_x, first_x[1:])), first_x
    below, above = editor.caret(second, 0), editor.caret(end, 0)
    assert below["y"] > above["y"], (above, below)
    # A header is drawn on every page. The page picks which copy gets the caret.
    for page in range(2):
        copy = editor.caret(end, page)
        assert copy["page"] == page and close(copy["x"], above["x"], 0.2), copy

    up = editor.command(command="moveUp")["selection"]["focus"]
    assert up["cellPath"][-1]["paragraph"] == 0, up
    assert editor.command(command="moveUp")["selection"]["focus"] == up
    down = editor.command(command="moveDown")["selection"]["focus"]
    assert down["cellPath"][-1]["paragraph"] == 1, down
    assert editor.command(command="moveDown")["selection"]["focus"] == down

    rects = editor.rects(at(start, 1), at(start, 2, 1), 1)
    assert len(rects) == 2 and all(rect["page"] == 1 for rect in rects), rects
    assert rects[0]["bounds"]["y"] < rects[1]["bounds"]["y"]
    assert close(rects[0]["bounds"]["x"], first_x[1])

    # Entering and dragging return header positions only when asked.
    x, y = first_x[3] + 0.5, above["y"] + above["height"] / 2
    assert not editor.hit(0, x, y)["position"]["cellPath"]
    entered = editor.hit(0, x, y, headerFooter=True)
    assert entered["position"] == at(start, 3), entered
    assert entered["caret"]["story"]["kind"] == "header"
    dragged = editor.hit(0, first_x[2] + 0.5, 500, within=start)
    assert dragged["position"]["cellPath"][-1]["paragraph"] == 1, dragged

    editor.select(at(start, 0), at(start, 3))
    editor.command(command="formatCharacters", bold=True)
    shape = editor.accepted(op="selectionFormatting", target=editor.target,
                            fontGeneration=editor.accepted(op="info")["info"]["fontGeneration"],
                            selection={"anchor": at(start, 0), "focus": at(start, 3)})["formatting"]
    assert shape["bold"] in (True, {"uniform": True}, {"kind": "uniform", "value": True}), shape["bold"]
    editor.command(command="setParagraphAlignment", alignment="right")
    assert editor.caret(at(start, 0), 0)["x"] > first_x[0] + 50

    # Joining and deleting across paragraphs stays inside the header.
    everything = editor.command(command="selectAll")["selection"]
    assert everything == {"anchor": at(start, 0), "focus": at(start, 4, 1)}, everything
    editor.select(at(start, 7))
    joined = editor.command(command="deleteForward")["selection"]["focus"]
    assert joined == at(start, 7) and editor.text() == "머리말 글 😀둘째 줄"
    editor.undo()
    editor.select(at(start, 4, 1))
    assert not editor.command(command="deleteForward")["historyChanged"]
    editor.select(at(start, 0, 1))
    joined = editor.command(command="deleteBackward")["selection"]["focus"]
    assert joined == at(start, 7) and editor.text() == "머리말 글 😀둘째 줄"
    editor.undo()
    editor.select(at(start, 2), at(start, 2, 1))
    editor.type("")
    assert editor.text() == "머리 줄", editor.text()
    editor.undo()
    editor.redo()
    editor.undo()

    editor.select(at(start, 4, 1))
    for field in ("pageNumber", "pageCount", "fileName"):
        editor.story("insertField", field=field)
    field_end = editor.focus()
    assert field_end["scalarOffset"] == 7, field_end
    assert editor.caret(field_end, 1)["x"] > editor.caret(at(start, 4, 1), 1)["x"]
    editor.type("쪽")
    assert editor.text().endswith("쪽")
    editor.command(command="deleteBackward")
    editor.command(command="deleteBackward")
    assert editor.focus()["scalarOffset"] == 6

    left = editor.story("leave")["selection"]["focus"]
    assert not left["cellPath"], left
    assert editor.refused(command="editStory", action={"kind": "insertField", "field": "pageCount"}) == "unsupported"

    # Odd and even definitions replace the shared one on their own pages.
    even = editor.story("openHeaderFooter", page=1, isHeader=True, applyTo=1)["selection"]["focus"]
    assert even["cellPath"] != start["cellPath"]
    editor.type("짝수")
    assert editor.caret(even)["page"] == 1
    assert editor.caret(even, 0)["page"] == 1
    assert editor.caret(start, 1)["page"] == 0
    assert editor.query("headerFooter", page=1, isHeader=True)["defined"] == [True, True, False]
    assert editor.query("headerFooterNeighbor", page=0, isHeader=True, forward=True) == {"page": 1}
    assert editor.query("headerFooterNeighbor", page=0, isHeader=True, forward=False) == {"page": None}

    footer = editor.story("applyHeaderFooterTemplate", section=0, isHeader=False, applyTo=0, template=2)
    footer = footer["selection"]["focus"]
    assert editor.caret(footer, 0)["story"]["kind"] == "footer"
    assert editor.caret(at(footer, 1), 0)["x"] > editor.caret(footer, 0)["x"]

    for file_format in ("hwp", "hwpx"):
        data = editor.save(file_format)
        editor.open(data)
        editor.begin(caret(0))
        reopened = editor.story("openHeaderFooter", page=0, isHeader=True)["selection"]["focus"]
        assert editor.text() == "머리말 글 😀", (file_format, editor.text())
        assert editor.caret(reopened, 0)["page"] == 0
        assert not editor.query("pageHide", page=0)["header"]
        editor.select(at(reopened, 1))
        hidden = editor.story("setPageHide", page=0, hide={"header": True, "pageNumber": True})
        assert hidden["historyChanged"], hidden
        assert editor.query("pageHide", page=0) == {
            "header": True, "footer": False, "masterPage": False,
            "border": False, "fill": False, "pageNumber": True}
        assert editor.text() == "머리말 글 😀"
        assert not editor.query("pageHide", page=1)["header"]
        assert not editor.story("setPageHide", page=0, hide={"header": True, "pageNumber": True})["historyChanged"]
        editor.open(editor.save(file_format))
        assert editor.query("pageHide", page=0)["header"], file_format
        editor.begin(caret(0))
        editor.story("setPageHide", page=0, hide={})
        assert not editor.query("pageHide", page=0)["header"]

    opened = editor.story("openHeaderFooter", page=1, isHeader=True, applyTo=1)["selection"]["focus"]
    assert editor.text() == "짝수"
    deleted = editor.story("deleteHeaderFooter", section=0, isHeader=True, applyTo=0)
    assert deleted["selection"]["focus"]["cellPath"][0]["control"] == opened["cellPath"][0]["control"] - 1
    assert editor.text() == "짝수"
    deleted = editor.story("deleteHeaderFooter", section=0, isHeader=True, applyTo=1)
    assert not deleted["selection"]["focus"]["cellPath"], deleted
    assert editor.refused(command="editStory", action={
        "kind": "deleteHeaderFooter", "section": 0, "isHeader": True, "applyTo": 1}) == "invalidArgument"
    editor.undo()
    assert editor.text() == "짝수"


def notes(editor, endnote):
    kind = "endnote" if endnote else "footnote"
    tag = "endNote" if endnote else "footNote"
    editor.new()
    editor.begin(caret(0))
    editor.type("본문 글자")
    editor.select(point(0, 2))
    note = editor.story("insertNote", endnote=endnote)["selection"]["focus"]
    first = note["scalarOffset"]
    assert len(note["cellPath"]) == 1 and first == 2, note
    rect = editor.caret(note)
    assert rect["story"] == {"kind": kind, "section": 0, "pathLength": 1}, rect
    empty_x = rect["x"]

    editor.type("주석 😀 글")
    end = editor.focus()
    assert end["scalarOffset"] == first + 6 and editor.text().endswith("주석 😀 글")
    xs = [editor.caret(at(note, offset))["x"] for offset in range(first, first + 7)]
    assert all(left < right for left, right in zip(xs, xs[1:])), xs
    assert close(xs[0], empty_x, 3.0), (empty_x, xs)

    # The caret and every deletion stay behind the automatic number.
    assert editor.command(command="home")["selection"]["focus"]["scalarOffset"] == first
    assert editor.select(at(note, 0))["focus"]["scalarOffset"] == first
    before = editor.text()
    assert not editor.command(command="deleteBackward")["historyChanged"]
    refused = editor.send(op="replaceRange", target=editor.target, text="",
                          selection={"anchor": at(note, 0), "focus": at(note, first + 1)})
    assert not refused["ok"] and refused["code"] == "unsupported", refused
    assert editor.text() == before

    editor.select(at(note, first + 2))
    editor.command(command="splitParagraph")
    assert editor.text() == " 😀 글"
    second = editor.focus()
    assert editor.caret(second)["y"] > editor.caret(at(note, first))["y"]
    rects = editor.rects(at(note, first), at(second, 3))
    assert len(rects) == 2, rects
    x, y = middle(rects[1])
    hit = editor.hit(rects[1]["page"], x, y)
    assert hit["position"]["cellPath"][-1]["paragraph"] == 1 and hit["caret"]["story"]["kind"] == kind, hit
    x, y = middle(rects[0])
    hit = editor.hit(rects[0]["page"], x, y)
    assert hit["position"]["cellPath"][-1]["paragraph"] == 0, hit
    assert first <= hit["position"]["scalarOffset"] <= first + 2, hit
    assert editor.command(command="moveUp")["selection"]["focus"]["cellPath"][-1]["paragraph"] == 0
    assert editor.command(command="moveDown")["selection"]["focus"]["cellPath"][-1]["paragraph"] == 1
    editor.select(at(second, 0))
    editor.command(command="deleteBackward")
    assert editor.text() == before

    assert editor.refused(command="editStory", action={"kind": "insertNote", "endnote": endnote}) == "unsupported"
    left = editor.story("leave")["selection"]["focus"]
    assert not left["cellPath"] and left["scalarOffset"] == 2, left
    assert editor.query("noteAt", position=left) == {"note": kind}
    assert editor.query("noteAt", position=point(0, 5)) == {"note": None}
    assert editor.story("openNote")["selection"]["focus"] == note
    marked = editor.story("deleteNote")["selection"]["focus"]
    assert not marked["cellPath"] and note_texts(editor.save("hwpx"), tag) == [], marked
    assert editor.refused(command="editStory", action={"kind": "deleteNote"}) == "invalidArgument"
    editor.undo()
    assert editor.focus() == note and len(note_texts(editor.save("hwpx"), tag)) == 1
    editor.select(point(0, 5))
    assert editor.refused(command="editStory", action={"kind": "openNote"}) == "invalidArgument"

    for file_format in ("hwp", "hwpx"):
        data = editor.save(file_format)
        editor.open(data)
        editor.begin(caret(0, 2))
        reopened = editor.story("openNote")["selection"]["focus"]
        assert editor.text().endswith("주석 😀 글"), (file_format, editor.text())
        editor.type("새 ")
        assert note_texts(editor.save("hwpx"), tag)[0].strip().endswith("새 주석 😀 글")
        assert editor.caret(editor.focus())["x"] > editor.caret(reopened)["x"]
        editor.undo()

    # A note can sit in a table cell and still opens from its own marker.
    editor.new()
    editor.begin(caret(0))
    cell = editor.command(command="createTable", rows=2, columns=2)["selection"]["focus"]
    editor.type("칸")
    note = editor.story("insertNote", endnote=endnote)["selection"]["focus"]
    assert len(note["cellPath"]) == len(cell["cellPath"]) + 1, note
    editor.type("칸 주석")
    rect = editor.caret(editor.focus())
    assert rect["story"]["kind"] == kind, rect
    assert editor.caret(note)["x"] < rect["x"]
    x = (editor.caret(note)["x"] + rect["x"]) / 2
    hit = editor.hit(rect["page"], x, rect["y"] + rect["height"] / 2)
    assert hit["position"]["cellPath"] == note["cellPath"], hit
    left = editor.story("leave")["selection"]["focus"]
    assert left["cellPath"] == cell["cellPath"], left
    assert note_texts(editor.save("hwpx"), tag)[0].strip().endswith("칸 주석")


def samples(editor, names=("footnote-01.hwp", "endnote-01.hwp", "footnote-tbox-01.hwp",
                           "issue8520/scaffold_table_footnote.hwpx")):
    """Click every visible line of real notes and read the same line back."""
    checked = 0
    for name in names:
        editor.open((SAMPLES / name).read_bytes())
        sizes = editor.accepted(op="pageSizes", target=editor.target, firstPage=0,
                                pageCount=min(editor.pages(), 32))["sizes"]
        kinds, lines = set(), 0
        # Endnotes close the document, so the last pages count as much as the first.
        for page in sorted({0, 1, len(sizes) - 2, len(sizes) - 1} & set(range(len(sizes)))):
            size = sizes[page]
            seen = set()
            y = 4
            while y < size["height"]:
                hit = editor.hit(page, size["width"] * 0.3, y)
                y += 9
                story = (hit["caret"] or {}).get("story")
                if not story:
                    continue
                key = (str(hit["position"]["cellPath"]), hit["position"]["scalarOffset"])
                if key in seen:
                    continue
                seen.add(key)
                kinds.add(story["kind"])
                bounds = hit["caret"]
                # Continue just below this line, in the gap before the next one.
                y = max(y, int(bounds["y"] + bounds["height"]) + 1)
                assert hit["caret"]["page"] == page, (name, hit)
                again = editor.hit(page, bounds["x"] + 0.2, bounds["y"] + bounds["height"] / 2)
                assert again["position"]["cellPath"] == hit["position"]["cellPath"], (name, hit, again)
                assert abs(again["position"]["scalarOffset"] - hit["position"]["scalarOffset"]) <= 1, (name, hit, again)
                lines += 1
        assert kinds, name
        checked += lines
        print(f"  {name}: {sorted(kinds)} {lines} lines")
    assert checked > 10, checked


def run(library, only=None):
    parts = {"headerFooter": header_footer, "footnote": lambda editor: notes(editor, False),
             "endnote": lambda editor: notes(editor, True), "samples": samples,
             "longNote": lambda editor: samples(editor, ("issue9014/footnote-60-lines.hwpx",))}
    with NativeWorker(library) as worker:
        capabilities = worker.host.call("capabilities")
        assert capabilities["storyTextEditing"] and capabilities["documentQuery"]
        editor = Editor(worker)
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
