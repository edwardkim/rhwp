#!/usr/bin/env python3
"""Prepare the preview app's smoke assets from the repository samples."""

from pathlib import Path
import shutil


def main() -> None:
    app = Path(__file__).resolve().parents[1]
    repo = app.parents[1]
    samples = {
        "sample.hwp": repo / "samples/basic/issue2007_nested_cell_pagination_42065.hwp",
        "sample.hwpx": repo / "samples/issue5599_oracle/3191107_leave_request_form.hwpx",
    }
    for source in samples.values():
        if not source.is_file():
            raise SystemExit(f"Missing repository sample: {source}")

    assets = app / "assets" / "smoke"
    assets.mkdir(parents=True, exist_ok=True)
    for name, source in samples.items():
        shutil.copyfile(source, assets / name)


if __name__ == "__main__":
    main()
