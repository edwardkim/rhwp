#!/usr/bin/env python3
"""Split tables and set, preview and recalculate cell formulas through the native ABI."""

import argparse
from pathlib import Path

from native_equation_contract import NativeWorker, caret
from native_memo_contract import ToolEditor


def tables(editor):
    editor.new()
    editor.begin(caret(0))
    first = editor.command(command="createTable", rows=2, columns=3)["selection"]["focus"]

    def cell(index):
        path = [*first["cellPath"][:-1], {**first["cellPath"][-1], "cell": index}]
        return {**first, "cellPath": path}

    def tool(at, end=None, **action):
        selection = {"anchor": cell(at), "focus": cell(at if end is None else end)}
        return editor.command(command="editTableTools", selection=selection, action=action)

    for index, text in ((0, "1200"), (1, "34")):
        editor.select(cell(index))
        editor.type(text)
    preview = editor.ask(kind="formulaPreview", position=cell(2), formula="=SUM(left)", format="%g,")
    assert preview["text"] == "1,234", preview
    tool(2, kind="setFormula", formula="=SUM(left)", format="%g,")
    formula = editor.ask(kind="cellFormula", position=cell(2))["formula"]
    assert (formula["formula"], formula["text"]) == ("=SUM(left)", "1,234"), formula
    editor.select(cell(0))
    editor.type("1")
    tool(0, kind="recalculate")
    assert editor.ask(kind="cellFormula", position=cell(2))["formula"]["text"] != "1,234"
    tool(2, kind="removeFormula")
    assert editor.ask(kind="cellFormula", position=cell(2))["formula"] is None
    tool(3, 5, kind="split")


def run(library):
    with NativeWorker(library) as worker:
        assert worker.host.call("capabilities")["tableGridEditing"] is True
        assert worker.host.call("capabilities")["tableTools"] is True
        editor = ToolEditor(worker)
        tables(editor)
        print("tables: ok")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("library", type=Path)
    run(parser.parse_args().library)
