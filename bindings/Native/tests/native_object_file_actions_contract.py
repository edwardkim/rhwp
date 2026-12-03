"""Check original-picture export and whole-object deletion through the public Native ABI."""
import argparse
from io import BytesIO
import re
import struct
from xml.etree import ElementTree
from zipfile import ZIP_DEFLATED, ZipFile
import zlib

from native_editable_object_contract import rewrite_section, set_attributes
from native_equation_contract import NativeWorker, PARAGRAPH_NS, caret
from native_picture_contract import JPEG, PNG


def nested_protected_cell(section):
    # Create a real child table with a protected cell under an editable parent.
    table = re.search(r"<hp:tbl\b.*?</hp:tbl>", section, flags=re.S).group()
    child = set_attributes(table, "tc", protect=1)
    return section.replace(table, re.sub(
        r"(<hp:tc\b.*?<hp:run\b[^>]*>)", lambda m: m.group() + child,
        table, count=1, flags=re.S))


def padded_picture(document):
    # A valid PNG with a large comment compresses to a small HWPX on disk.
    # The worker can read the container within budget but cannot export the PNG.
    comment = b"tEXtComment\0" + b"x" * (2 * 1024 * 1024)
    chunk = struct.pack(">I", len(comment) - 4) + comment + struct.pack(">I", zlib.crc32(comment))
    image = PNG[:-12] + chunk + PNG[-12:]
    result = BytesIO()
    with ZipFile(BytesIO(document)) as original, ZipFile(result, "w") as compressed:
        for name in original.namelist():
            content = image if name.lower().startswith("bindata/") else original.read(name)
            compressed.writestr(name, content, compress_type=ZIP_DEFLATED)
    return result.getvalue()


def bounded_picture_query(library, document, picture):
    data = padded_picture(document)
    assert len(data) < 1024 * 1024
    with NativeWorker(library, {"maxPendingBytes": 1024 * 1024}) as worker:
        opened = worker.wait(worker.open_bytes(data))
        assert opened["ok"], opened
        target = {key: opened["info"][key] for key in ("documentId", "revision")}

        def request(op, **fields):
            return worker.wait(worker.submit(dict(op=op, target=target, address=picture, **fields)))

        for _ in range(2):
            result = request("pictureObject", page=0)
            assert result["ok"] and result["picture"]["canDelete"] and "buffer" not in result
            assert request("exportPictureOriginal")["code"] == "limitExceeded"


def run(library):
    with NativeWorker(library) as worker:
        def call(**request):
            return worker.wait(worker.submit(request))

        def accepted(**request):
            reply = call(**request)
            assert reply["ok"], reply
            return reply

        target = {}

        def adopt(info):
            target.update({k: info[k] for k in ("documentId", "revision")})

        def new():
            adopt(accepted(op="new", replace=target or None)["info"])
            accepted(op="beginEdit", target=target, selection=caret(0))

        def reopen(data, selection=None):
            reply = worker.wait(worker.open_bytes(data, replace=target))
            assert reply["ok"], reply
            adopt(reply["info"])
            if selection is not None:
                accepted(op="beginEdit", target=target, selection=selection)

        def save(fmt):
            saved = accepted(op="prepareSave", target=target, format=fmt)
            data = worker.copy_buffer(saved)
            accepted(op="cancelSave", documentId=target["documentId"], token=saved["token"])
            return data

        def local_count(tag):
            with ZipFile(BytesIO(save("hwpx"))) as package:
                root = ElementTree.fromstring(package.read("Contents/section0.xml"))
                return len(root.findall(".//hp:" + tag, PARAGRAPH_NS))

        def advance(reply):
            assert reply["ok"], reply
            outcome = reply["outcome"]
            target["revision"] = outcome["revision"]
            return outcome

        def edit(name, **fields):
            return advance(call(op="executeCommand", target=target,
                                command={"command": name, **fields}))

        def history(op):
            return advance(accepted(op=op, target=target))

        caps = worker.host.call("capabilities")
        assert caps["exportPictureOriginal"] and caps["deleteTableAndPictureObjects"]
        picture = {"section": 0, "paragraph": 1, "control": 0}
        for asset, mime, extensions in ((PNG, "image/png", ["png"]), (JPEG, "image/jpeg", ["jpeg", "jpg"])):
            new()
            advance(accepted(op="replace", target=target, text="앞뒤"))
            accepted(op="setSelection", target=target, selection=caret(0, 1))
            advance(worker.wait(worker.host.host_request(
                op="workerInsertPicture", worker=worker.worker, target=target, data=asset)["requestId"]))
            formats = {fmt: save(fmt) for fmt in ("hwp", "hwpx")}
            if asset == PNG:
                bounded_picture_query(library, formats["hwpx"], picture)
            for fmt, data in formats.items():
                reopen(data)
                before = accepted(op="info")["info"]
                export = {"op": "exportPictureOriginal", "target": target, "address": picture}
                result = accepted(**export, maxOutputBytes=len(asset))
                assert result["kind"] == "pictureOriginal" and result["target"] == target
                assert result["extension"] in extensions and result["mimeType"] == mime
                assert result["byteLength"] == len(asset) and worker.copy_buffer(result) == asset
                assert call(**export, maxOutputBytes=len(asset) - 1)["code"] == "limitExceeded"
                assert call(**{**export, "address": {**picture, "paragraph": 999}})["code"] == "invalidArgument"
                assert accepted(op="info")["info"] == before

                handle = worker.host.open_bytes(data)
                try:
                    revision = worker.host.request(handle, op="info")["revision"]
                    direct = worker.host.request(handle, op="exportPictureOriginal", expectedRevision=revision,
                                                 address=picture)
                    assert direct["revision"] == revision and worker.host.copy_buffer(direct) == asset
                finally:
                    worker.host.call("close", handle)

                meta = accepted(op="pictureObject", target=target, address=picture, page=0)
                assert meta["picture"]["canDelete"] and "buffer" not in meta
                accepted(op="beginEdit", target=target, selection=caret(0))
                old = dict(target)
                removed = edit("deletePictureObject", picture=picture)
                assert removed["documentChanged"] and removed["historyChanged"] and local_count("pic") == 0
                accepted(op="caretRect", target=target, position=removed["selection"]["focus"])
                assert call(**{**export, "target": old})["code"] == "staleRevision"
                assert call(op="executeCommand", target=old, command={
                    "command": "deletePictureObject", "picture": picture})["code"] == "staleRevision"
                history("undo")
                assert local_count("pic") == 1 and worker.copy_buffer(accepted(**export)) == asset
                history("redo")
                reopen(save(fmt))
                assert local_count("pic") == 0

            locked = rewrite_section(formats["hwpx"], lambda xml: set_attributes(xml, "pic", lock=1))
            reopen(locked, caret(0))
            meta = accepted(op="pictureObject", target=target, page=0, address=picture)["picture"]
            assert not meta["canDelete"] and meta["properties"]["locked"]
            before = accepted(op="info")["info"]
            assert call(op="executeCommand", target=target, command={
                "command": "deletePictureObject", "picture": picture})["code"] == "unsupported"
            assert worker.copy_buffer(accepted(op="exportPictureOriginal", target=target, address=picture)) == asset
            assert accepted(op="info")["info"] == before

        new()
        cell = edit("createTable", rows=1, columns=2)["selection"]["focus"]
        selection = {"anchor": cell, "focus": cell}
        advance(accepted(op="replace", target=target, text="표 안"))
        formats = {fmt: save(fmt) for fmt in ("hwp", "hwpx")}
        for fmt, data in formats.items():
            reopen(data, selection)
            assert accepted(op="tableObject", target=target, page=0, position=cell)["table"]["canDelete"]
            old = dict(target)
            removed = edit("deleteTableObject", position=cell)
            assert removed["documentChanged"] and removed["historyChanged"] and local_count("tbl") == 0
            assert not removed["selection"]["focus"]["cellPath"]
            accepted(op="caretRect", target=target, position=removed["selection"]["focus"])
            assert call(op="executeCommand", target=old, command={
                "command": "deleteTableObject", "position": cell})["code"] == "staleRevision"
            history("undo")
            assert local_count("tbl") == 1
            history("redo")
            reopen(save(fmt))
            assert local_count("tbl") == 0

        for change in (lambda xml: set_attributes(xml, "tbl", lock=1),
                       lambda xml: set_attributes(xml, "tc", protect=1), nested_protected_cell):
            protected = rewrite_section(formats["hwpx"], change)
            # The second cell remains a valid read/edit position.
            other = {**cell, "cellPath": [{**cell["cellPath"][0], "cell": 1}]}
            reopen(protected, {"anchor": other, "focus": other})
            meta = accepted(op="tableObject", target=target, page=0, position=other)["table"]
            assert not meta["canDelete"], meta
            if change is nested_protected_cell:
                assert meta["editable"] and local_count("tbl") == 2
            before = accepted(op="info")["info"]
            assert call(op="executeCommand", target=target, command={
                "command": "deleteTableObject", "position": other})["code"] == "unsupported"
            assert accepted(op="info")["info"] == before


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--library", required=True)
    run(parser.parse_args().library)
