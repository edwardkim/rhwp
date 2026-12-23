#!/usr/bin/env python3
# 관계형 검사. 생산 프로세스 종료 후 별도 소비 프로세스에서 서식·표·셀 안 그림을 함께 붙여넣는다.
# 주석 갱신 2026-12-24T04:31:42+09:00.
# 공개 C ABI로 HWPX 조각을 생성하고 ZIP의 XML·이미지 바이트를 원본 선택과 대조한다.
# 선택 밖 JPEG·텍스트 제외, 중첩 붙여넣기의 객체 ID, 실패 시 원본 보존과 한 번의 Undo를 검사한다.
# 원래 JPEG가 있는 HWP에 혼합 조각을 붙이고 두 번 저장·재열기하여, 원본 그림 바이트와 신규 셀 안 PNG의 소유권·서식을 확인한다.
# 외부 그림 글머리표와 참조되지 않은 BMP가 든 실제 양식도 본문을 편집하고 HWP로 두 번 저장해 원본 그림으로 노출되는지 검사한다.
# 인라인 표의 양쪽에서 여러 줄을 붙이고 실제 문단 순서·커서·단일 Undo/Redo·HWP/HWPX 재열기를 대조한다.
# 근거는 bindings/README.md의 문서 사이의 클립보드 계약과 아래 produce/consume 실행 절차다.
# 객체·파일 소유 및 구조 보존을 검사하므로 독립 한컴 Print PDF의 페이지 픽셀 일치율은 비해당이다.
"""Transfer an actual rich clipboard stream after the producing process exits."""
import argparse
from base64 import b64encode
from copy import deepcopy
import io
from pathlib import Path
import subprocess
import sys
import tempfile
from xml.etree import ElementTree as ET
from zipfile import ZipFile

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "examples"))
from native_worker import NativeWorker
from native_picture_contract import PNG, JPEG


def position(paragraph=0, offset=0):
    return {"section": 0, "paragraph": paragraph, "scalarOffset": offset, "cellPath": []}


def span(start, end=None):
    return {"anchor": start, "focus": start if end is None else end}


def command(worker, op, **args):
    reply = worker.wait(worker.submit({"op": op, **args}))
    assert reply["ok"], reply
    return reply


class Document:
    def __init__(self, worker, content=None):
        self.worker = worker
        if content is None:
            opened = command(worker, "new", replace=None)["info"]
        else:
            response = worker.wait(worker.open_bytes(content))
            assert response["ok"], response
            opened = response["info"]
        self.target = {key: opened[key] for key in ("documentId", "revision")}
        self.call("beginEdit", selection=span(position()))

    def call(self, op, **args):
        return command(self.worker, op, target=self.target, **args)

    def edit(self, reply):
        assert reply["ok"], reply
        result = reply["outcome"]
        assert result["revision"] == self.target["revision"] + 1 and result["documentChanged"]
        self.target["revision"] = result["revision"]
        return result["selection"]["focus"]

    def binary(self, op, data, **args):
        receipt = self.worker.host.host_request(op=op, worker=self.worker.worker, target=self.target,
                                                data=data, **args)
        return self.worker.wait(receipt["requestId"])

    def saved(self):
        return self.worker.copy_buffer(self.call("exportRecoverySnapshot", format="hwpx"))

    def copy(self, source):
        reply = self.call("copyFragment", source=source)
        assert reply["kind"] == "clipboardFragment" and reply["target"] == self.target
        return self.worker.copy_buffer(reply)


def inspect(raw):
    with ZipFile(io.BytesIO(raw)) as package:
        root = ET.fromstring(package.read("Contents/section0.xml"))
        paragraphs = root.findall("{*}p")
        labels = ["".join(t.text or "" for t in p.findall("{*}run/{*}t")) for p in paragraphs]
        assets = [package.read(name) for name in package.namelist() if name.lower().startswith("bindata/")]
        header = ET.fromstring(package.read("Contents/header.xml"))
        return labels, root, assets, header


def rich_content(raw):
    labels, root, assets, header = inspect(raw)
    assert root.find(".//{*}tbl") is not None and root.find(".//{*}pic") is not None
    assert any(t.text == "셀 안쪽" for t in root.findall(".//{*}t"))
    assert PNG in assets
    colors = {p.get("id"): p.get("textColor", "").upper() for p in header.findall(".//{*}charPr")}
    runs = root.findall("{*}p/{*}run")
    red = "".join(text.text or "" for run in runs if colors.get(run.get("charPrIDRef")) == "#B00046"
                  for text in run.findall("{*}t"))
    assert "선택😀" in red and "대상" not in red, red
    return labels, assets


def rewrite_section(raw, update):
    result = io.BytesIO()
    with ZipFile(io.BytesIO(raw)) as source, ZipFile(result, "w") as output:
        for entry in source.infolist():
            contents = source.read(entry)
            if entry.filename == "Contents/section0.xml":
                for _, mapping in ET.iterparse(io.BytesIO(contents), events=("start-ns",)):
                    ET.register_namespace(*mapping)
                root = ET.fromstring(contents)
                update(root)
                contents = ET.tostring(root, encoding="utf-8", xml_declaration=True)
            output.writestr(entry, contents)
    return result.getvalue()


def check_adjacent_pictures(library, baseline, first_cell):
    def add_neighbor(section):
        run = next(r for r in section.findall(".//{*}tc/{*}subList/{*}p/{*}run")
                   if r.find("{*}pic") is not None)
        first = run.find("{*}pic")
        body_picture, = section.findall("{*}p/{*}run/{*}pic")
        neighbor = deepcopy(first)
        neighbor.set("id", "2147480000")
        neighbor.find(".//{*}img").set("binaryItemIDRef",
                                       body_picture.find(".//{*}img").get("binaryItemIDRef"))
        run.insert(list(run).index(first) + 1, neighbor)

    with NativeWorker(library) as worker:
        doc = Document(worker, rewrite_section(baseline, add_neighbor))
        boundaries = [dict(first_cell, scalarOffset=len("셀 안쪽"), inlineAffinity=i) for i in range(3)]
        before = doc.saved()
        frames = []
        for index, expected in enumerate((PNG, JPEG)):
            source = {"kind": "text", "selection": span(boundaries[index + 1], boundaries[index])}
            _, section, assets, _ = inspect(doc.copy(source))
            assert len(section.findall(".//{*}pic")) == 1 and assets == [expected]
            rects = doc.call("selectionRects", selection=source["selection"])["rects"]
            assert rects and all(r["bounds"]["width"] > 0 and r["bounds"]["height"] > 0 for r in rects), rects
            frames.append(rects)
        assert frames[0] != frames[1], frames
        # Capture the right-hand picture, then move the live caret before cutting.
        selected = {"kind": "text", "selection": span(boundaries[2], boundaries[1])}
        doc.call("setSelection", selection=span(boundaries[0]))
        caret = doc.edit(doc.call("removeFragment", source=selected))
        assert caret["scalarOffset"] == len("셀 안쪽") and caret["inlineAffinity"] == 1, caret
        remaining = inspect(doc.saved())[1].findall(".//{*}tc/{*}subList/{*}p/{*}run/{*}pic")
        assert len(remaining) == 1
        doc.edit(doc.call("undo"))
        assert doc.saved() == before


def produce(library, path):
    with NativeWorker(library) as worker:
        doc = Document(worker)
        doc.edit(doc.call("pasteText", text="비공개 처음\n선택😀\n끝🌱\n비공개 끝"))
        doc.edit(doc.binary("workerInsertPicture", JPEG))
        doc.call("setSelection", selection=span(position(1, 0), position(1, 3)))
        doc.edit(doc.call("executeCommand", command={"command": "formatCharacters", "textColor": "#b00046", "bold": True}))
        doc.call("setSelection", selection=span(position(1, 3)))
        first_cell = doc.edit(doc.call("executeCommand", command={"command": "createTable", "rows": 1, "columns": 2}))
        doc.edit(doc.call("replace", text="셀 안쪽"))
        picture = f'<img src="data:image/png;base64,{b64encode(PNG).decode()}">'
        doc.edit(doc.binary("workerPasteHtml", picture.encode()))
        baseline = doc.saved()
        labels, _, binaries, _ = inspect(baseline)
        assert PNG in binaries and JPEG in binaries
        selection = span(position(labels.index("끝🌱"), 2), position(labels.index("선택😀"), 0))
        doc.call("setSelection", selection=selection)
        prior = command(worker, "info")["info"]
        fragment = doc.copy({"kind": "text", "selection": selection})
        copied, assets = rich_content(fragment)
        assert copied[0] == "선택😀" and copied[-1] == "끝🌱" and assets == [PNG]
        with ZipFile(io.BytesIO(fragment)) as archive:
            for name in archive.namelist():
                data = archive.read(name)
                assert "비공개".encode() not in data and JPEG not in data
        assert doc.saved() == baseline and command(worker, "info")["info"] == prior
        # Object copy works independently of the active body range.
        table, = inspect(doc.copy({"kind": "table", "position": first_cell}))[1].findall(".//{*}tbl")
        assert table.find(".//{*}pic") is not None
        captured = {"kind": "text", "selection": selection}
        stale = dict(doc.target, revision=doc.target["revision"] - 1)
        rejected = worker.wait(worker.submit({"op": "removeFragment", "target": stale, "source": captured}))
        assert rejected["code"] == "staleRevision" and doc.saved() == baseline
        with NativeWorker(library) as other:
            protected = Document(other, rewrite_section(baseline, lambda root: root.find(".//{*}tc").set("protect", "1")))
            protected.call("setSelection", selection=span(first_cell))
            state = command(other, "info")["info"]
            protected_before = protected.saved()
            denied = protected.binary("workerPasteFragment", fragment)
            assert denied["code"] == "unsupported" and protected.saved() == protected_before, denied
            assert command(other, "info")["info"] == state
        check_adjacent_pictures(library, baseline, first_cell)
        doc.edit(doc.call("removeFragment", source=captured))
        labels, root, _, _ = inspect(doc.saved())
        assert "비공개 처음" in labels and "비공개 끝" in labels and root.find(".//{*}tbl") is None
        doc.edit(doc.call("undo"))
        assert doc.saved() == baseline
        path.write_bytes(fragment)


def save_document(doc, output_format="hwp", destination=None):
    pending = doc.call("prepareSave", format=output_format)
    data = doc.worker.copy_buffer(pending)
    signature = bytes.fromhex("d0cf11e0a1b11ae1") if output_format == "hwp" else b"PK\x03\x04"
    assert data.startswith(signature) and pending["report"]["count"] == 0
    if destination is not None:
        destination.write_bytes(data)
    saved = command(doc.worker, "acknowledgeSave", documentId=doc.target["documentId"], token=pending["token"])
    assert not saved["isDirty"]
    return data


def resave_into_hwp(library, fragment):
    # Start with an actual binary HWP which already owns a different picture.
    with NativeWorker(library) as worker:
        source = Document(worker)
        source.edit(source.binary("workerInsertPicture", JPEG))
        data = save_document(source)
    with NativeWorker(library) as worker:
        destination = Document(worker, data)
        destination.edit(destination.binary("workerPasteFragment", fragment))
        data = save_document(destination)

    for reopen in range(2):
        with NativeWorker(library) as worker:
            doc = Document(worker, data)
            snapshot = doc.saved()
            labels, assets = rich_content(snapshot)
            # 원래 그림은 붙여넣은 글 뒤의 제 문단에 남는다.
            assert [label for label in labels if label] == ["선택😀", "끝🌱"], labels
            assert sorted(assets) == sorted([JPEG, PNG])
            with ZipFile(io.BytesIO(snapshot)) as package:
                section = ET.fromstring(package.read("Contents/section0.xml"))
                body_picture, = section.findall("{*}p/{*}run/{*}pic")
                image_id = body_picture.find(".//{*}img").get("binaryItemIDRef")
                manifest = ET.fromstring(package.read("Contents/content.hpf"))
                entry, = (item for item in manifest.findall(".//{*}item") if item.get("id") == image_id)
                assert entry.get("media-type") == "image/jpeg" and package.read(entry.get("href")) == JPEG
                cell_picture, = section.findall(".//{*}tc//{*}pic")
                image_id = cell_picture.find(".//{*}img").get("binaryItemIDRef")
                entry, = (item for item in manifest.findall(".//{*}item") if item.get("id") == image_id)
                assert package.read(entry.get("href")) == PNG
            if reopen == 0:
                data = save_document(doc)


def check_unowned_hwp_images(library):
    repository = Path(__file__).resolve().parents[3]
    fixtures = (
        ("tests/fixtures/semanticist21_next10_review/paragraph-head-edited.hwp", "Golf picture bullet", 1),
        ("samples/issue8582/word_hcr_p100_hwp5b.hwp", "가나다 ABC", 0),
    )
    edit_text = "링크 검증 "
    with tempfile.TemporaryDirectory() as directory:
        for relative, body_label, picture_bullets in fixtures:
            source = repository / relative
            for phase in range(3):
                with NativeWorker(library) as worker:
                    doc = Document(worker, source.read_bytes())
                    labels, _, assets, header = inspect(doc.saved())
                    assert not assets, f"{relative}: a link or unused image became embedded on open {phase + 1}"
                    assert any(label.startswith(body_label) for label in labels), (relative, body_label)
                    assert sum(b.get("useImage") == "1" for b in header.findall(".//{*}bullet")) == picture_bullets
                    if phase == 0:
                        doc.edit(doc.call("replaceRange", selection=span(position()), text=edit_text))
                    else:
                        assert any(label.startswith(edit_text) for label in labels), relative
                    if phase < 2:
                        source = Path(directory) / f"{Path(relative).stem}-{phase + 1}.hwp"
                        save_document(doc, destination=source)


def inline_body(raw):
    section = inspect(raw)[1]
    return [
        "".join(
            "\ufffc" if node.tag.endswith("}tbl") else (node.text or "")
            for run in paragraph.findall("{*}run")
            for node in run
            if node.tag.endswith(("}t", "}tbl"))
        )
        for paragraph in section.findall("{*}p")
    ]


def check_inline_multiline_pastes(library, source):
    original = inline_body(source)
    assert original == ["\ufffc", ""]
    for edge in (0, 1):
        point = position()
        if edge:
            point["inlineAffinity"] = edge
        for text in ("\n가", "가\n나", "가\n", "가😀\n\n나🌱", "가😀\n둘\n나🌱"):
            rows = text.split("\n")
            expected = list(rows)
            if edge:
                expected[0] = "\ufffc" + expected[0]
            else:
                expected[-1] += "\ufffc"
            expected.extend(original[1:])
            end = position(len(rows) - 1, len(rows[-1]))
            with NativeWorker(library) as worker:
                doc = Document(worker, source)
                doc.call("setSelection", selection=span(point))
                focus = doc.edit(doc.call("pasteText", text=text))
                assert focus == end and inline_body(doc.saved()) == expected, (edge, text, focus)
                assert doc.edit(doc.call("undo")) == point and inline_body(doc.saved()) == original
                assert doc.edit(doc.call("redo")) == end and inline_body(doc.saved()) == expected
                for fmt in ("hwp", "hwpx"):
                    data = save_document(doc, fmt)
                    with NativeWorker(library) as other:
                        assert inline_body(Document(other, data).saved()) == expected, (edge, text, fmt)
                doc.edit(doc.call("replace", text="!"))
                expected[len(rows) - 1] = rows[-1] + "!" + ("\ufffc" if edge == 0 else "")
                assert inline_body(doc.saved()) == expected


def check_inline_clipboard(library):
    with NativeWorker(library) as worker:
        doc = Document(worker)
        cell = doc.edit(doc.call("executeCommand", command={"command": "createTable", "rows": 1, "columns": 1}))
        source = rewrite_section(doc.saved(), lambda root: root.find(".//{*}tbl/{*}pos").set("treatAsChar", "1"))
    check_inline_multiline_pastes(library, source)
    locked = rewrite_section(source, lambda root: root.find(".//{*}tc").set("protect", "1"))
    with NativeWorker(library) as worker:
        doc = Document(worker, locked)
        doc.call("setSelection", selection=span(cell))
        before = doc.saved()
        info = command(worker, "info")["info"]
        failed = worker.wait(worker.submit({"op": "pasteText", "target": doc.target, "text": "가\n나"}))
        assert failed.get("code") == "unsupported" and doc.saved() == before
        assert command(worker, "info")["info"] == info


def consume(library, path):
    fragment = path.read_bytes()
    with NativeWorker(library) as worker:
        doc = Document(worker)
        doc.edit(doc.call("replace", text="대상🌲끝"))
        doc.call("setSelection", selection=span(position(0, 2)))
        before = doc.saved()
        state = command(worker, "info")["info"]
        bad = doc.binary("workerPasteFragment", b"invalid")
        assert not bad["ok"] and bad["code"] == "invalidArgument" and doc.saved() == before
        too_many = io.BytesIO()
        with ZipFile(too_many, "w") as package:
            for index in range(2049):
                package.writestr(f"entry{index}", b"")
        denied = doc.binary("workerPasteFragment", too_many.getvalue())
        assert denied["code"] == "limitExceeded" and doc.saved() == before, denied
        assert command(worker, "info")["info"] == state
        doc.edit(doc.binary("workerPasteFragment", fragment))
        after = doc.saved()
        labels, assets = rich_content(after)
        assert labels[0] == "대상선택😀" and labels[-1] == "끝🌱🌲끝" and assets == [PNG]
        doc.edit(doc.call("undo"))
        assert doc.saved() == before
        doc.edit(doc.call("redo"))
        assert doc.saved() == after
        with NativeWorker(library) as other:
            reopened = Document(other, after)
            assert rich_content(reopened.saved()) == (labels, assets)
        # Repeated paste into a cell reuses the identical image and assigns fresh table identities.
        cell = doc.edit(doc.call("executeCommand", command={"command": "createTable", "rows": 1, "columns": 1}))
        doc.call("setSelection", selection=span(cell))
        doc.edit(doc.binary("workerPasteFragment", fragment))
        _, nested, assets, _ = inspect(doc.saved())
        assert nested.find(".//{*}tc//{*}tbl") is not None and assets == [PNG]
        ids = [node.get("id") for node in nested.findall(".//{*}tbl")]
        assert len(ids) == 3 and len(ids) == len(set(ids)), ids

    resave_into_hwp(library, fragment)
    check_unowned_hwp_images(library)
    check_inline_clipboard(library)


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--library", required=True, type=Path)
    parser.add_argument("--produce", type=Path)
    parser.add_argument("--consume", type=Path)
    args = parser.parse_args()
    if args.produce:
        produce(args.library, args.produce)
    elif args.consume:
        consume(args.library, args.consume)
    else:
        with tempfile.TemporaryDirectory() as directory:
            path = str(Path(directory) / "fragment.hwpx")
            for phase in ("--produce", "--consume"):
                subprocess.run([sys.executable, "-B", __file__, "--library", str(args.library), phase, path], check=True)
        print("Cross-process mixed clipboard, resource isolation, HWP link ownership, nested paste, failure rollback and single Undo passed.")
