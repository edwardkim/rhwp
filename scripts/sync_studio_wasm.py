#!/usr/bin/env python3
"""Stage a complete pkg/ web build for hosts that serve rhwp-studio/public/."""
from pathlib import Path
from shutil import copyfile
from tempfile import TemporaryDirectory


ARTIFACTS = ("rhwp.js", "rhwp_bg.wasm", "rhwp.d.ts", "rhwp_bg.wasm.d.ts")


def main() -> None:
    package = Path("pkg")
    public = Path("rhwp-studio/public")
    incomplete = [name for name in ARTIFACTS if not (package / name).is_file()
                  or (package / name).stat().st_size == 0]
    if incomplete:
        raise SystemExit(f"Incomplete Studio WASM package in {package}: {', '.join(incomplete)}")

    with TemporaryDirectory(dir=public, prefix=".wasm-sync-") as directory:
        staging = Path(directory)
        for name in ARTIFACTS:
            copyfile(package / name, staging / name)
        for name in ARTIFACTS:
            (staging / name).replace(public / name)


if __name__ == "__main__":
    main()
