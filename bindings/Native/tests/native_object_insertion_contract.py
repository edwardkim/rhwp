#!/usr/bin/env python3
"""Insert shapes, text boxes and inline equations through the native ABI."""

import argparse
from pathlib import Path

from native_equation_contract import NativeWorker, caret, point
from native_story_editing_contract import Editor


def insert_objects(editor):
    editor.new()
    editor.begin(caret(0))
    editor.type("앞뒤")
    editor.select(point(0, 1))
    inserted = editor.command(command="insertEquation", script="x over 2", inline=True)["selection"]["focus"]
    assert (inserted["paragraph"], inserted["scalarOffset"], inserted["inlineAffinity"]) == (0, 1, 1), inserted
    for shape in ("triangle", "hexagon", "arc", "connectorStrokeArrow"):
        editor.command(command="insertShape", shape=shape, width=7200, height=7200)
    boxed = editor.command(command="insertShape", shape="textBox", width=14400, height=7200)["selection"]["focus"]
    assert len(boxed["cellPath"]) == 1, boxed
    editor.type("상자 글")


def run(library):
    with NativeWorker(library) as worker:
        capabilities = worker.host.call("capabilities")
        assert capabilities["shapeKinds"] is True and capabilities["inlineEquation"] is True
        insert_objects(Editor(worker))
        print("insert_objects: ok")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("library", type=Path)
    run(parser.parse_args().library)
