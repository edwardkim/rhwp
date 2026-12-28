#!/usr/bin/env python3
"""Keep the files embedded by the standalone CLI identical to their repository sources."""

import argparse
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
PACKAGE = Path("crates/rhwp-cli")


def resources(runtime):
    yield Path("LICENSE")
    yield Path("THIRD_PARTY_LICENSES.md")
    for entry in runtime["files"]:
        if entry["consumer"] == (PACKAGE / "src/mcp_serve.rs").as_posix():
            path = Path(entry["path"]).relative_to(PACKAGE)
            if ".." in path.parts or (path != Path("llms.txt") and path.parts[0] != "mydocs"):
                raise ValueError(f"Unexpected CLI resource: {path}")
            yield path


def sync(root, write=False):
    runtime = json.loads((root / "packaging/crates-io/runtime-files.json").read_text(encoding="utf-8"))
    for path in resources(runtime):
        source = root / path
        target = root / PACKAGE / path
        if source.resolve() != source or target.resolve() != target:
            raise ValueError(f"Expected regular repository paths: {path}")
        data = source.read_bytes()
        if target.is_file() and target.read_bytes() == data:
            continue
        if not write:
            raise ValueError(f"Stale {path}. Run python3 scripts/sync_cli_resources.py --write")
        target.parent.mkdir(exist_ok=True, parents=True)
        target.write_bytes(data)
        print(target.relative_to(root))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--write", action="store_true", help="copy updated files into crates/rhwp-cli")
    sync(ROOT, parser.parse_args().write)
