#!/usr/bin/env python3
"""Check the native caret and hit geometry of the #7785 equation flow."""

import argparse
from io import BytesIO
from math import isclose
from pathlib import Path
import sys
from xml.etree import ElementTree as ET
from zipfile import ZipFile

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "examples"))
from native_worker import NativeWorker


def point(paragraph, offset=0):
    return {"section": 0, "paragraph": paragraph, "scalarOffset": offset, "cellPath": []}


def half_size_latin(data):
    """A visible 50% run in the same line must retain its own caret height."""
    output = BytesIO()
    with ZipFile(BytesIO(data)) as src, ZipFile(output, "w") as dst:
        for entry in src.infolist():
            content = src.read(entry)
            if entry.filename == "Contents/header.xml":
                original = b'<hh:relSz hangul="0" latin="0"'
                assert original in content
                content = content.replace(original, b'<hh:relSz hangul="0" latin="50"', 1)
            dst.writestr(entry, content)
    return output.getvalue()


def run(library):
    sample = Path(__file__).resolve().parents[3] / "samples/hml/exambank_math_equations_min.hwpx"
    data = sample.read_bytes()
    with ZipFile(BytesIO(data)) as source:
        section = ET.fromstring(source.read("Contents/section0.xml"))
        line = section.find("./{*}p/{*}linesegarray/{*}lineseg")
        line_height = int(line.get("vertsize")) * 96 / 7200

    with NativeWorker(library) as worker:
        def open_document(data, previous=None):
            opened = worker.wait(worker.open_bytes(data, replace=previous))
            assert opened["ok"], opened
            return {k: opened["info"][k] for k in ("documentId", "revision")}

        def call(op, **args):
            reply = worker.wait(worker.submit({"op": op, "target": target, **args}))
            assert reply["ok"], (op, args, reply)
            return reply

        def caret(position):
            return call("caretRect", position=position)["caret"]

        target = open_document(data)
        for paragraph in range(5):
            start = caret(point(paragraph))
            assert start["page"] == 0 and isclose(start["height"], line_height, abs_tol=0.05), start
            # Multiple paragraphs share the same physical line. Follow the actual
            # owner selected by hitTest, including at the empty paragraph 4.
            hit = call("hitTest", page=start["page"], x=start["x"],
                       y=start["y"] + start["height"] / 2)["hit"]
            assert hit["caret"] == caret(hit["position"]), hit
        # The original relative sizes are zero. Restoring a caret must not make
        # the invisible source characters advance or displace the equations.
        assert caret(point(1, 1))["x"] == caret(point(1))["x"]
        target = open_document(half_size_latin(data), target)
        latin = caret(point(1))
        assert isclose(latin["height"], line_height / 2, abs_tol=0.05), latin
        assert caret(point(1, 1))["x"] > latin["x"]
        assert isclose(caret(point(2))["height"], line_height, abs_tol=0.05)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--library", required=True)
    run(parser.parse_args().library)
