#!/usr/bin/env python3
"""Studio production 확인 환경을 한 명령으로 최신화한다 (#11365).

Rust/Cargo 가 바뀐 경우에만 WASM(본편 분리 구성 + pkg-pdf)을 재빌드하고,
항상 `vite build` 로 dist 를 갱신한다. `--serve` 는 production preview
(7701)를 기동한다. Linux·Windows·macOS 공통(python3 + OS별 wasm-pack
wrapper). 포트 규약: 7700 = dev(HMR), 7701 = production 확인.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import os
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
STATE = ROOT / "output" / "studio-prod-refresh" / "state.json"
# #11307: Pages(Studio) 본편 번들 구성 — PDF 파서 표면은 pkg-pdf 가 공급한다.
STUDIO_FEATURES = (
    "console_error_panic_hook,wasm-api,native-webfont-download,"
    "pdf-import,pdf-jbig2,pdf-jpeg2000,pdf-icc"
)
WASM_SOURCES = ("src", "crates", "wasm-modules", "vendor", "Cargo.toml", "Cargo.lock")


def run(command: list[str], cwd: Path = ROOT, env: dict[str, str] | None = None) -> None:
    print(f"$ {' '.join(command)}", flush=True)
    merged = {**os.environ, **(env or {})}
    subprocess.run(command, cwd=cwd, env=merged, check=True)


def capture(*command: str) -> str:
    return subprocess.check_output(command, cwd=ROOT, text=True).strip()


def npx() -> str:
    # Windows 의 npx 는 npx.cmd 라 list 형 subprocess 가 PATHEXT 를 적용하지
    # 않으면 찾지 못한다(#11367 리뷰) — shutil.which 로 해석한다.
    resolved = shutil.which("npx")
    if not resolved:
        raise SystemExit("npx 를 찾지 못했습니다 — Node.js 가 PATH 에 있어야 합니다.")
    return resolved


def wasm_wrapper() -> list[str]:
    if os.name == "nt":
        return ["powershell.exe", "-NoProfile", "-ExecutionPolicy", "Bypass",
                "-File", "scripts/wasm-pack-locked.ps1"]
    return ["sh", "scripts/wasm-pack-locked.sh"]


def rust_changed(previous_sha: str | None, head: str) -> bool:
    if previous_sha is None:
        return True
    try:
        changed = capture("git", "diff", "--name-only", previous_sha, head, "--", *WASM_SOURCES)
    except subprocess.CalledProcessError:
        return True  # 기록된 SHA 가 더 이상 없음(리베이스 등) — 안전하게 재빌드.
    if changed:
        print(f"[wasm] {previous_sha[:10]} 이후 엔진 소스 변경 감지:")
        for line in changed.splitlines()[:8]:
            print(f"  {line}")
    return bool(changed)


def dirty_engine_tree() -> bool:
    # 미커밋 엔진 변경(신규 .rs 포함)도 production 확인 대상이다(#11367 리뷰).
    status = capture("git", "status", "--porcelain", "--untracked-files=all", "--", *WASM_SOURCES)
    return bool(status)


def build_wasm() -> None:
    # 구성 전환 stale 링크 함정(#11307): fingerprint-fresh 가 이전 구성의
    # 공유 산출물을 재사용할 수 있어 재링크를 강제한다.
    (ROOT / "src" / "lib.rs").touch()
    wrapper = wasm_wrapper()
    run(wrapper + ["--target", "web", "--out-dir", "pkg",
                   "--no-default-features", "--features", STUDIO_FEATURES])
    run(wrapper + ["wasm-modules/rhwp-pdf-wasm", "--target", "web",
                   "--release", "--out-dir", "../../pkg-pdf"])
    glue = (ROOT / "pkg" / "rhwp.js").read_text(encoding="utf-8")
    if "class PdfImportRequest" in glue:
        raise SystemExit("본편 pkg 에 PDF 파서 표면이 남아 있습니다 — 분리 구성 빌드가 아닙니다(#11307).")


def summarize() -> None:
    for name in ("pkg/rhwp_bg.wasm", "pkg-pdf/rhwp_pdf_wasm_bg.wasm"):
        path = ROOT / name
        if not path.is_file():
            raise SystemExit(f"산출물이 없습니다: {name}")
        data = path.read_bytes()
        digest = hashlib.sha256(data).hexdigest()[:16]
        print(f"[요약] {name}: {len(data) / 1048576:.2f} MiB, sha256 {digest}")
    dist = ROOT / "rhwp-studio" / "dist" / "index.html"
    if not dist.is_file():
        raise SystemExit("rhwp-studio/dist 빌드가 없습니다.")
    print("[요약] rhwp-studio/dist 갱신 완료 — production 확인: http://localhost:7701")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--serve", action="store_true",
                        help="빌드 후 vite preview(7701)를 포그라운드로 기동")
    parser.add_argument("--force-wasm", action="store_true", help="변경 감지와 무관하게 wasm 재빌드")
    parser.add_argument("--skip-wasm", action="store_true", help="wasm 재빌드를 건너뜀(산출물 존재 필수)")
    args = parser.parse_args()

    head = capture("git", "rev-parse", "HEAD")
    previous = None
    if STATE.is_file():
        previous = json.loads(STATE.read_text(encoding="utf-8")).get("wasm_source_sha")

    dirty = dirty_engine_tree()
    if dirty and not args.skip_wasm:
        print("[wasm] 커밋되지 않은 엔진 변경 감지 — 재빌드한다(작업 트리 기준).")
    need_wasm = args.force_wasm or (not args.skip_wasm and (dirty or rust_changed(previous, head)))
    if args.skip_wasm:
        need_wasm = False
    if need_wasm:
        build_wasm()
        if dirty:
            # 작업 트리 내용은 SHA 로 고정되지 않는다 — 기록을 남기지 않아
            # 다음 실행도 더티가 해소될 때까지 재빌드하게 한다.
            print("[wasm] 더티 트리 빌드 — source SHA 기록은 생략한다.")
        else:
            STATE.parent.mkdir(parents=True, exist_ok=True)
            STATE.write_text(json.dumps({"wasm_source_sha": head}), encoding="utf-8")
    else:
        print(f"[wasm] 엔진 변경 없음(기록 {str(previous)[:10]}) — 재빌드 생략")

    run([npx(), "vite", "build"], cwd=ROOT / "rhwp-studio")
    summarize()

    if args.serve:
        run([npx(), "vite", "preview", "--port", "7701", "--host", "0.0.0.0"],
            cwd=ROOT / "rhwp-studio")
    return 0


if __name__ == "__main__":
    sys.exit(main())
