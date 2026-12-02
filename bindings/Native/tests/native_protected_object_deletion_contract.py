"""A table owns its drawings and equations, including children of unlocked groups."""
import argparse
from io import BytesIO
import re
from xml.etree import ElementTree
from zipfile import ZipFile

from native_editable_object_contract import rewrite_section, set_attributes
from native_equation_contract import NativeWorker, PARAGRAPH_NS, caret


def section(document):
    with ZipFile(BytesIO(document)) as archive:
        return archive.read("Contents/section0.xml").decode()


def run(library):
    with NativeWorker(library) as worker:
        target = {}

        def accept(op, **fields):
            reply = worker.wait(worker.submit({"op": op, **fields}))
            assert reply["ok"], reply
            return reply

        def adopt(info):
            target.update({k: info[k] for k in ("documentId", "revision")})

        def new():
            adopt(accept("new", replace=target or None)["info"])
            accept("beginEdit", target=target, selection=caret(0))

        def edit(name, **fields):
            out = accept("executeCommand", target=target, command={"command": name, **fields})["outcome"]
            target["revision"] = out["revision"]
            return out

        def save():
            saved = accept("prepareSave", target=target, format="hwpx")
            data = worker.copy_buffer(saved)
            accept("cancelSave", documentId=target["documentId"], token=saved["token"])
            return data

        new()
        point = edit("createTable", rows=1, columns=2)["selection"]["focus"]
        table_file = save()
        other = {**point, "cellPath": [{**point["cellPath"][0], "cell": 1}]}
        new()
        edit("insertShape", shape="rectangle", width=7200, height=3600)
        rect = re.search(r"<hp:rect\b.*?</hp:rect>", section(save()), flags=re.S).group()
        new()
        edit("insertEquation", script="x+1")
        equation = re.search(r"<hp:equation\b.*?</hp:equation>", section(save()), flags=re.S).group()
        locked = set_attributes(rect, "rect", lock=1)
        group = "<hp:container>" + locked + "</hp:container>"

        for child, tag, can_delete in [
            (locked, ".//hp:rect", False),
            (group, ".//hp:container/hp:rect", False),
            (set_attributes(equation, "equation", lock=1), ".//hp:equation", False),
            (set_attributes(rect, "sz", protect=1), ".//hp:rect", True),
        ]:
            document = rewrite_section(table_file, lambda xml: re.sub(
                r"(<hp:tc\b.*?<hp:run\b[^>]*>)", lambda m: m.group() + child,
                xml, count=1, flags=re.S))
            reopened = worker.wait(worker.open_bytes(document, replace=target))
            assert reopened["ok"], reopened
            adopt(reopened["info"])
            accept("beginEdit", target=target, selection={"anchor": other, "focus": other})
            root = ElementTree.fromstring(section(save()))
            nested = root.find(".//hp:tc" + tag[1:], PARAGRAPH_NS)
            assert nested is not None and nested.get("lock") == ("0" if can_delete else "1"), tag
            table = accept("tableObject", target=target, position=other, page=0)["table"]
            assert table["editable"] and table["canDelete"] is can_delete, (tag, table)
            if can_delete:
                assert edit("deleteTableObject", position=other)["documentChanged"]
            else:
                before = accept("info")["info"]
                reply = worker.wait(worker.submit({"op": "executeCommand", "target": target,
                    "command": {"command": "deleteTableObject", "position": other}}))
                assert reply["code"] == "unsupported" and accept("info")["info"] == before


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--library", required=True)
    run(parser.parse_args().library)
