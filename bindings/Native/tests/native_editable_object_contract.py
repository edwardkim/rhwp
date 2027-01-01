"""Hit-test, edit, undo and reopen existing body controls via the native worker."""
import argparse
from io import BytesIO
import re
from zipfile import ZipFile

from native_equation_contract import NativeWorker, caret, point
from native_picture_contract import PNG


def rewrite_section(data, edit):
    output = BytesIO()
    with ZipFile(BytesIO(data)) as source, ZipFile(output, "w") as destination:
        for item in source.infolist():
            content = source.read(item)
            if item.filename == "Contents/section0.xml":
                content = edit(content.decode()).encode()
            destination.writestr(item, content)
    return output.getvalue()


def set_attributes(xml, tag, **attributes):
    def update(match):
        value = match.group()
        for key, replacement in attributes.items():
            value, matches = re.subn(fr'\b{key}="[^"]*"', f'{key}="{replacement}"', value)
            assert matches == 1, (tag, key, value)
        return value
    result, count = re.subn(rf'<hp:{tag}\b[^>]*>', update, xml, count=1)
    assert count == 1, tag
    return result


def float_shape(block, tag, layer, object_id):
    block = set_attributes(block, tag, zOrder=layer, id=object_id, textWrap="IN_FRONT_OF_TEXT")
    return set_attributes(block, "pos", treatAsChar=0, allowOverlap=1, vertRelTo="PAPER",
                              horzRelTo="PAPER", vertAlign="TOP", horzAlign="LEFT",
                              vertOffset=7200, horzOffset=7200)


def overlapped_drawings(rectangle, ellipse, rect_z, ellipse_z):
    with ZipFile(BytesIO(ellipse)) as archive:
        section = archive.read("Contents/section0.xml").decode()
    ellipse_xml = re.search(r'<hp:ellipse\b.*?</hp:ellipse>', section, re.S).group()
    def combine(section):
        return re.sub(r'<hp:rect\b.*?</hp:rect>', lambda match:
                      float_shape(match.group(), "rect", rect_z, 100001) +
                      float_shape(ellipse_xml, "ellipse", ellipse_z, 100002), section, count=1, flags=re.S)
    return rewrite_section(rectangle, combine)

def run(library):
    with NativeWorker(library) as worker:
        def submit(**request):
            return worker.wait(worker.submit(request))

        def accepted(**request):
            result = submit(**request)
            assert result["ok"], result
            return result

        def new_target(info):
            return {key: info[key] for key in ("documentId", "revision")}

        def reopen(data, begin_edit=True):
            result = worker.wait(worker.open_bytes(data, replace=target))
            assert result["ok"], result
            target.update(new_target(result["info"]))
            if begin_edit:
                start = accepted(op="pageSetup", target=target, section=0)["pageSetup"]["startPosition"]
                assert start is not None
                accepted(op="beginEdit", target=target, selection={"anchor": start, "focus": start})

        def command(name, **fields):
            return {"op": "executeCommand", "target": dict(target),
                    "command": {"command": name, **fields}}

        def edit(name, **fields):
            outcome = accepted(**command(name, **fields))["outcome"]
            target["revision"] = outcome["revision"]
            return outcome

        def probe(x, y):
            result = accepted(op="editableObjectAt", target=target, page=0, x=x, y=y)
            assert result["kind"] == "editableObject" and result["target"] == target
            assert result["page"] == 0 and "fontGeneration" in result
            assert not (result["pictureAddress"] and result["object"]), result
            return result

        def hit(x, y):
            return probe(x, y)["object"]

        def locate(kind, origin):
            # A new body control is anchored at the original empty paragraph.
            for dy in [4, 10, 0, 20, 30, -4, -12, 40, 52]:
                for dx in [4, 16, 32, 48, 2, 8, 64, 100]:
                    x, y = origin["x"] + dx, origin["y"] + dy
                    obj = hit(x, y)
                    if obj and obj["kind"] == kind:
                        return x, y, obj
            raise AssertionError((kind, origin))

        def save(fmt):
            saved = accepted(op="prepareSave", target=target, format=fmt)
            contents = worker.copy_buffer(saved)
            accepted(op="cancelSave", documentId=target["documentId"], token=saved["token"])
            return contents

        assert worker.host.call("capabilities")["editableObjectAt"]
        assert worker.host.call("capabilities")["shapePlacement"]
        target = new_target(accepted(op="new", replace=None)["info"])
        accepted(op="beginEdit", target=target, selection=caret(0))
        origin = accepted(op="caretRect", target=target, position=point(0))["caret"]
        assert hit(0, 0) is None
        assert submit(op="editableObjectAt", target=target, page=99, x=0, y=0)["code"] == "invalidArgument"

        shape_files = {}
        shape_addresses = {}
        for shape_type in ("rectangle", "ellipse", "line"):
            if shape_files:
                target.update(new_target(accepted(op="new", replace=target)["info"]))
                accepted(op="beginEdit", target=target, selection=caret(0))
            edit("insertShape", shape=shape_type, width=7200, height=3600)
            x, y, obj = locate("shape", origin)
            address = obj["address"]
            placement = obj["properties"]["placement"]
            assert obj["editable"] and obj["properties"] == {"placement": placement,
                "shapeType": shape_type, "width": 7200, "height": 3600}, obj
            bounds = obj["bounds"]
            if shape_type == "ellipse":
                assert hit(bounds["x"] + 1, bounds["y"] + 1) is None
            shape_files[shape_type] = save("hwpx")
            shape_addresses[shape_type] = address
            if shape_type == "rectangle":
                moved = {"treatAsChar": False, "horzRelTo": "Paper", "horzAlign": "Left", "horzOffset": 7200,
                         "vertRelTo": "Paper", "vertAlign": "Top", "vertOffset": 7200, "allowOverlap": True,
                         "textWrap": "InFrontOfText"}
                invalid = command("updateShapeObject", shape=address, properties={
                    "placement": {**moved, "vertOffset": 200001}})
                assert submit(**invalid)["code"] == "invalidArgument"
                fields = {"shape": address, "properties": {"placement": moved}}
                assert edit("updateShapeObject", **fields)["historyChanged"]
                assert hit(144, 120)["properties"]["placement"] == moved
                assert not edit("updateShapeObject", **fields)["documentChanged"]
                target["revision"] = accepted(op="undo", target=target)["outcome"]["revision"]
                assert locate("shape", origin)[2]["properties"]["placement"] == placement
            fields = {"shape": address, "properties": {"width": 8100}}
            before = dict(target)
            changed = edit("updateShapeObject", **fields)
            assert changed["documentChanged"] and changed["historyChanged"]
            assert submit(**{**command("updateShapeObject", **fields), "target": before})["code"] == "staleRevision"
            assert submit(op="editableObjectAt", target=before, page=0, x=x, y=y)["code"] == "staleRevision"
            assert not edit("updateShapeObject", **fields)["documentChanged"]
            invalid = command("updateShapeObject", shape=address, properties={"height": 0})
            assert submit(**invalid)["code"] == "invalidArgument"
            for fmt in ("hwp", "hwpx"):
                reopen(save(fmt))
                _, _, current = locate("shape", origin)
                assert current["properties"] == {"placement": placement,
                    "shapeType": shape_type, "width": 8100, "height": 3600}, current
            edit("updateShapeObject", shape=current["address"], properties={"height": 4100})
            target["revision"] = accepted(op="undo", target=target)["outcome"]["revision"]
            assert locate("shape", origin)[2]["properties"]["height"] == 3600

        # Both controls cover the same inside point. Reverse the z order while
        # keeping paragraph/control order fixed, then hit a rectangle-only corner.
        for rect_z, ellipse_z, expected in ((1, 3, "ellipse"), (3, 1, "rectangle")):
            reopen(overlapped_drawings(shape_files["rectangle"], shape_files["ellipse"], rect_z, ellipse_z))
            center = hit(144, 120)
            assert center and center["properties"]["shapeType"] == expected, (expected, center)
            corner = hit(97, 97)
            assert corner and corner["properties"]["shapeType"] == "rectangle", corner

        # The same page can contain a picture behind an unsupported table.
        # A caller must only dereference the picture picked by the shared walker.
        target.update(new_target(accepted(op="new", replace=target)["info"]))
        accepted(op="beginEdit", target=target, selection=caret(0))
        request = worker.host.host_request(op="workerInsertPicture", worker=worker.worker, target=target, data=PNG)
        inserted = worker.wait(request["requestId"])
        assert inserted["ok"], inserted
        target["revision"] = inserted["outcome"]["revision"]
        # The blank template can store section/column controls in this paragraph.
        for index in range(8):
            addr = {"section": 0, "paragraph": 0, "control": index}
            if accepted(op="pictureObject", target=target, page=0, address=addr)["picture"]:
                break
        else:
            raise AssertionError("newly inserted body picture missing")
        edit("resizePictureObject", picture=addr, width=7200, height=3600)
        picture_file = save("hwpx")
        target.update(new_target(accepted(op="new", replace=target)["info"]))
        accepted(op="beginEdit", target=target, selection=caret(0))
        edit("createTable", rows=1, columns=1)
        with ZipFile(BytesIO(save("hwpx"))) as archive:
            section = archive.read("Contents/section0.xml").decode()
        table = re.search(r'<hp:tbl\b.*?</hp:tbl>', section, re.S).group()

        def overlay_table(xml, include_table):
            def replace(match):
                picture = float_shape(match.group(), "pic", 1, 200001)
                return picture + (float_shape(table, "tbl", 3, 200002) if include_table else "")
            return re.sub(r'<hp:pic\b.*?</hp:pic>', replace, xml, count=1, flags=re.S)

        for covered in (False, True):
            reopen(rewrite_section(picture_file, lambda xml: overlay_table(xml, covered)))
            result = probe(103, 101)
            assert result["object"] is None, result
            if covered:
                assert result["pictureAddress"] is None, result
                # The original standalone body-picture picker still finds it.
                assert accepted(op="pictureObjectAt", target=target, page=0, x=103, y=101)["picture"]
            else:
                picture = accepted(op="pictureObject", target=target, page=0, address=result["pictureAddress"])
                assert picture["picture"]["properties"]["width"] == 7200, picture

        for attrs in ({"lock": 1}, {"protect": 1}, {"widthRelTo": "PAGE"}):
            tag = "rect" if "lock" in attrs else "sz"
            reopen(rewrite_section(shape_files["rectangle"], lambda xml: set_attributes(xml, tag, **attrs)))
            # A relative width can place the rendered edge beyond the visible page.
            address = shape_addresses["rectangle"]
            if "widthRelTo" not in attrs:
                _, _, current = locate("shape", origin)
                address = current["address"]
                assert not current["editable"], current
            denied = submit(**command("updateShapeObject", shape=address, properties={"width": 6000}))
            assert denied["code"] == "unsupported", denied

        def only_first_body_paragraph(xml):
            # The inserted object's blank trailing paragraph is the last child.
            marker = xml.rindex("<hp:p ")
            return xml[:marker] + xml[xml.index("</hp:p>", marker) + len("</hp:p>"):]

        reopen(rewrite_section(shape_files["rectangle"], only_first_body_paragraph), begin_edit=False)
        # 도형만 있는 문단에도 커서를 둘 수 있으므로 편집을 시작할 자리를 준다.
        start = accepted(op="pageSetup", target=target, section=0)["pageSetup"]["startPosition"]
        assert start == {"section": 0, "paragraph": 0, "scalarOffset": 0, "cellPath": []}, start
        assert locate("shape", origin)[2]["editable"]

        def group_rectangle(xml):
            def group(match):
                rect = match.group()
                size = re.search(r'<hp:sz\b[^>]*/>', rect).group()
                position = re.search(r'<hp:pos\b[^>]*/>', rect).group()
                return f'<hp:container groupLevel="0">{rect}{size}{position}</hp:container>'
            return re.sub(r'<hp:rect\b.*?</hp:rect>', group, xml, count=1, flags=re.S)

        reopen(rewrite_section(shape_files["rectangle"], group_rectangle))
        denied = submit(**command("updateShapeObject", shape=shape_addresses["rectangle"], properties={"width": 6000}))
        assert denied["code"] == "unsupported", denied
        assert hit(origin["x"] + 16, origin["y"] + 8) is None

        target.update(new_target(accepted(op="new", replace=target)["info"]))
        accepted(op="beginEdit", target=target, selection=caret(0))
        edit("insertEquation", script="x + y", fontSize=1200)
        _, _, eq = locate("equation", origin)
        assert eq["editable"] and eq["properties"]["script"] == "x + y", eq
        address = eq["address"]
        assert submit(**command("updateShapeObject", shape=address, properties={"width": 4800}))["code"] == "invalidArgument"
        for properties, code in (({"script": " "}, "invalidArgument"), ({"fontSize": 0}, "invalidArgument"),
                                 ({"script": "x" * 4097}, "limitExceeded")):
            assert submit(**command("updateEquationObject", equation=address, properties=properties))["code"] == code
        edit("updateEquationObject", equation=address, properties={"script": "sqrt {x}\r\n+ alpha", "fontSize": 1600})
        assert not edit("updateEquationObject", equation=address, properties={"fontSize": 1600})["documentChanged"]
        for fmt in ("hwp", "hwpx"):
            reopen(save(fmt))
            _, _, eq = locate("equation", origin)
            assert eq["properties"]["script"] == "sqrt {x}\n+ alpha", eq
            assert eq["properties"]["fontSize"] == 1600, eq

        eq_file = save("hwpx")
        reopen(rewrite_section(eq_file, lambda xml: set_attributes(xml, "equation", lock=1)))
        _, _, locked = locate("equation", origin)
        assert not locked["editable"] and locked["properties"]["fontSize"] == 1600
        denied = submit(**command("updateEquationObject", equation=locked["address"], properties={"fontSize": 1200}))
        assert denied["code"] == "unsupported", denied


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--library", required=True)
    run(parser.parse_args().library)
