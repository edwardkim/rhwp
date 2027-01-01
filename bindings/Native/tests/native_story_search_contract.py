#!/usr/bin/env python3
"""Search and replace in headers as well as the body through the native ABI."""

import argparse
from pathlib import Path

from native_equation_contract import NativeWorker, caret
from native_story_editing_contract import Editor


def search_stories(editor):
    editor.new()
    editor.begin(caret(0))
    editor.type("찾을 말")
    editor.command(command="editStory", action={"kind": "openHeaderFooter", "page": 0, "isHeader": True})
    editor.type("머리말의 찾을 말")

    def search(**options):
        reply = editor.accepted(op="searchText", target=editor.target,
                                request={"query": "찾을 말", "caseSensitive": False, "maxMatches": 8, **options})
        return reply["result"]["matches"]

    assert len(search()) == 1
    assert len(search(includeStories=True)) == 2
    replaced = editor.accepted(op="replaceAllMatches", target=editor.target, text="바꾼 말",
                               request={"query": "찾을 말", "caseSensitive": False, "maxMatches": 8,
                                        "includeStories": True})
    editor.outcome(replaced["result"])
    assert replaced["result"]["replacedCount"] == 2 and search(includeStories=True) == []


def run(library):
    with NativeWorker(library) as worker:
        assert worker.host.call("capabilities")["storySearch"] is True
        search_stories(Editor(worker))
        print("search_stories: ok")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("library", type=Path)
    run(parser.parse_args().library)
