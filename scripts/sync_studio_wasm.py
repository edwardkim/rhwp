#!/usr/bin/env python3
"""Stage a complete pkg/ web build for hosts that serve rhwp-studio/public/."""
from pathlib import Path
from shutil import copyfile
from tempfile import TemporaryDirectory


ARTIFACTS = ("rhwp.js", "rhwp_bg.wasm", "rhwp.d.ts", "rhwp_bg.wasm.d.ts")
# #11307 R1: PDF 가져오기 분리 모듈 — 빌드돼 있으면 함께 동기화한다.
PDF_PACKAGE = Path("pkg-pdf")
PDF_ARTIFACTS = ("rhwp_pdf_wasm.js", "rhwp_pdf_wasm_bg.wasm")


def sync(package: Path, public: Path, names: tuple[str, ...]) -> None:
    incomplete = [name for name in names if not (package / name).is_file()
                  or (package / name).stat().st_size == 0]
    if incomplete:
        raise SystemExit(f"Incomplete Studio WASM package in {package}: {', '.join(incomplete)}")

    with TemporaryDirectory(dir=public, prefix=".wasm-sync-") as directory:
        staging = Path(directory)
        for name in names:
            copyfile(package / name, staging / name)
        for name in names:
            (staging / name).replace(public / name)


def main() -> None:
    public = Path("rhwp-studio/public")
    sync(Path("pkg"), public, ARTIFACTS)
    if PDF_PACKAGE.is_dir():
        sync(PDF_PACKAGE, public, PDF_ARTIFACTS)


if __name__ == "__main__":
    main()
