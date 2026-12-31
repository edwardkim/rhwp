#!/usr/bin/env python3
"""작업 1274: PDF/SVG 시각 비교를 돕는 Visual Sweep 도구."""

from __future__ import annotations

import argparse
import hashlib
import html as html_lib
import importlib.util
import io
import json
import math
import os
import platform
import re
import shutil
import subprocess
import sys
import tempfile
import time
from dataclasses import dataclass
from functools import lru_cache
from pathlib import Path

from PIL import Image, ImageChops, ImageDraw, ImageFilter, ImageFont, features

try:
    from scripts.visual_sweep_workers import ordered_page_map
    from scripts.visual_sweep_images import open_page_rgb, page_rgb
    from scripts.visual_sweep_pdf import PDF_RASTERIZER, pdf_raster_commands, pdf_rasterizer_provenance
except ModuleNotFoundError:
    from visual_sweep_workers import ordered_page_map
    from visual_sweep_images import open_page_rgb, page_rgb
    from visual_sweep_pdf import PDF_RASTERIZER, pdf_raster_commands, pdf_rasterizer_provenance


LABEL_FONT_ENV = "RHWP_VISUAL_SWEEP_LABEL_FONT"
OVERLAY_LEGEND = "색상: 파랑=RHWP만 · 빨강=PDF만 · 주황=양쪽 차이 · 회색=RGB 허용 범위"
LABEL_FONT_REQUIRED_TEXT = (
    f"{OVERLAY_LEGEND} "
    "판정값 raw 실루엣(2px 이웃) = 확인 불가. 0123456789%, "
    "진단용 색상 경계 보정 = 보정 픽셀 · 남은 불일치"
)
LABEL_FONTCONFIG_FAMILIES = (
    "Noto Sans CJK KR:lang=ko",
    "NanumGothic:lang=ko",
    "UnDotum:lang=ko",
    "Malgun Gothic:lang=ko",
    "Apple SD Gothic Neo:lang=ko",
)
LABEL_FONT_PATHS_BY_PLATFORM = {
    "Linux": (
        "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/truetype/nanum/NanumGothic.ttf",
        "/usr/share/fonts/truetype/nanum/NanumGothicCoding.ttf",
        "/usr/share/fonts/truetype/unfonts-core/UnDotum.ttf",
    ),
    "Darwin": (
        "/System/Library/Fonts/AppleSDGothicNeo.ttc",
        "/System/Library/Fonts/Supplemental/AppleGothic.ttf",
        "/System/Library/Fonts/Supplemental/Arial Unicode.ttf",
        "/System/Library/Fonts/Supplemental/Arial.ttf",
        "/Library/Fonts/Arial Unicode.ttf",
    ),
    "Windows": (
        "C:/Windows/Fonts/malgun.ttf",
        "C:/Windows/Fonts/malgunbd.ttf",
        "C:/Windows/Fonts/gulim.ttc",
        "C:/Windows/Fonts/batang.ttc",
    ),
}

FRAME_OVERFLOW_PIXEL_LIMIT = 20
FRAME_OVERFLOW_EXTRA_PIXEL_LIMIT = 12
FRAME_OVERFLOW_TOLERATED_BLEED_PX = 12
FRAME_BOTTOM_GLYPH_BLEED_TOLERANCE_PX = 6
FRAME_INTERIOR_DECORATION_MIN_BOTTOM_MARGIN_PX = 16
DEFAULT_RHWP_BIN = "target/pr-review/debug/rhwp"
# 가운데 정렬 미주 구분선은 Chrome 페이지 래스터 폭의 거의 절반을 차지할 수 있다.
# 페이지 경계선이 아니므로 더 엄격한 선 길이 기준은
# 아래쪽 테두리 선을 선택할 때만 적용한다.
FRAME_BOTTOM_RULE_MIN_COVERAGE = 0.60
# 표의 아래 괘선처럼 내용 영역 안의 선은 용지 경계가 될 수 없다.
# 실제 페이지 테두리는 물리적인 꼬리말 가장자리에 있다.
# 그런 선이 없으면 알려진 페이지 래스터 경계를 쓰는 대체 경로가 더 안전하다.
FRAME_BOTTOM_CANDIDATE_MIN_PAGE_FRACTION = 0.94
FRAME_PAGE_NUMBER_FOOTER_BLEED_DELTA_TOLERANCE_PX = 4
CONTENT_BOTTOM_DELTA_LIMIT_PX = 36.0
RED_MARKER_DRIFT_LIMIT_PX = 18.0
RED_MARKER_CLUSTER_GAP_PX = 8
RED_MARKER_TEXT_MIN_HEIGHT_PX = 6.0
RED_MARKER_TEXT_MAX_HEIGHT_PX = 24.0
RED_MARKER_TEXT_MIN_PIXELS = 30.0
QUESTION_MARKER_COUNT_DELTA_LIMIT = 2
QUESTION_MARKER_FLOW_COUNT_DELTA_LIMIT = 3
QUESTION_MARKER_FLOW_MAX_DRIFT_PX = 180.0
QUESTION_MARKER_FLOW_SMALL_RED_MAX_PX = 80.0
QUESTION_MARKER_FLOW_LINE_MEAN_PX = 80.0
QUESTION_MARKER_FLOW_LARGE_DRIFT_PX = 180.0
LINE_BAND_DRIFT_LIMIT_PX = 42.0
LINE_BAND_DRIFT_MEAN_LIMIT_PX = 60.0
LINE_BAND_DRIFT_P90_LIMIT_PX = 120.0
COLUMN_LINE_DRIFT_MEAN_LIMIT_PX = 42.0
COLUMN_LINE_DRIFT_P90_LIMIT_PX = 70.0
# 본문이 그림 주변에서 세로 열로 붕괴하는 경우처럼 한 단의 줄 띠 개수와
# 세로 흐름이 PDF와 크게 다른 형상은 일반 단 위치 차이보다 강한 검토 신호다.
# 글꼴 차이만으로 생기는 작은 기준선 이동은 이 조합을 만족하지 않는다.
COLUMN_TEXT_FLOW_COLLAPSE_MIN_BAND_COUNT_DELTA = 3
COLUMN_TEXT_FLOW_COLLAPSE_MEAN_DRIFT_LIMIT_PX = 80.0
COLUMN_TEXT_FLOW_COLLAPSE_P90_DRIFT_LIMIT_PX = 120.0
EQUATION_OVERLAP_LIMIT = 0.08
EQUATION_OVERLAP_MIN_PX = 4.0
EQUATION_FLOW_LINE_OVERLAP_TOLERANCE_PX = 8.0
TEXT_RUN_INK_HEIGHT_LIMIT_PX = 16.0
LINE_ORDER_OVERLAP_LIMIT = 0.65
LINE_ORDER_OVERLAP_MIN_PX = 4.0
QUESTION_TITLE_OVERLAP_MIN_PX = 3.0
FRAME_TAIL_LINE_OVERFLOW_MIN_PX = 4.0
COLUMN_X_OVERLAP_LIMIT = 0.55
QUESTION_MARKER_Y_DRIFT_LIMIT_PX = 42.0
DEFAULT_PIXEL_DIFF_THRESHOLD = 32
SILHOUETTE_METHOD = "threshold_boundary_color_support_v1"
PR_REVIEW_MIN_RAW_MATCH_PERCENT = 90.0
VISUAL_SWEEP_RUN_SCHEMA_VERSION = 2
VISUAL_SWEEP_PAGE_SCHEMA_VERSION = 1
LARGE_INK_TILE_SIZE = 16
LARGE_INK_TILE_MIN_PIXELS = 20
LARGE_INK_REGION_MIN_WIDTH_PX = 72.0
LARGE_INK_REGION_MIN_HEIGHT_PX = 48.0
LARGE_INK_REGION_DRIFT_LIMIT_PX = 80.0
ENDNOTE_SEPARATOR_MIN_RUN_PX = 70
ENDNOTE_SEPARATOR_GAP_DRIFT_LIMIT_PX = 18.0
LEGACY_GLYPH_MIN_INK_PIXELS = 24
LEGACY_GLYPH_MAX_INK_MATCH_PERCENT = 80.0
RIGHT_TABLE_LEFT_STRIP_MIN_PDF_INK_DENSITY = 0.025
RIGHT_TABLE_LEFT_STRIP_MAX_RHWP_TO_PDF_INK_RATIO = 0.15
RIGHT_TABLE_LEFT_STRIP_MIN_WIDTH_PX = 48
RIGHT_TABLE_LEFT_STRIP_MIN_HEIGHT_PX = 48
QUESTION_TITLE_RE = re.compile(r"^\s*문\s*(\d+)")
CHOICE_MARKER_ONLY_RE = re.compile(r"^[①-⑳]+$")
PAGE_NUMBER_FOOTER_RE = re.compile(r"^\s*-\s*\d+\s*-\s*$")
PAPER_SIZE_FOOTER_RE = re.compile(
    r"^\s*\d+(?:\.\d+)?mm[×x]\d+(?:\.\d+)?mm\[.+\]\s*$"
)
PDF_PAGE_RE = re.compile(r'<page\s+[^>]*width="([0-9.]+)"\s+height="([0-9.]+)"')
PDF_WORD_RE = re.compile(
    r'<word\s+[^>]*xMin="([0-9.]+)"\s+yMin="([0-9.]+)"\s+'
    r'xMax="([0-9.]+)"\s+yMax="([0-9.]+)"[^>]*>(.*?)</word>'
)
RENDER_TREE_INVISIBLE_TEXT = "\U000f081c"


def strip_render_tree_invisible_text(text: str) -> str:
    return "".join(ch for ch in text if ch not in RENDER_TREE_INVISIBLE_TEXT)


@dataclass(frozen=True)
class Target:
    key: str
    hwp: Path
    pdf: Path


# 시험지 기본 대상은 사용자 지시에 따라 제거했다. --file-target으로 명시한다.
TARGETS: dict[str, Target] = {}


def run(
    cmd: list[str],
    *,
    cwd: Path,
    log_path: Path | None = None,
    verbose: bool = True,
    allow_failure: bool = False,
    encoding_errors: str | None = None,
) -> subprocess.CompletedProcess[str]:
    if verbose:
        print("+ " + " ".join(cmd), flush=True)
    proc = subprocess.run(
        cmd, cwd=cwd, text=True, capture_output=True, check=False,
        encoding="utf-8", errors=encoding_errors,
    )
    if log_path is not None:
        log_path.parent.mkdir(parents=True, exist_ok=True)
        log_path.write_text(proc.stdout + proc.stderr, encoding="utf-8")
    if proc.returncode != 0:
        if allow_failure:
            return proc
        if proc.stdout:
            print(proc.stdout, file=sys.stdout)
        if proc.stderr:
            print(proc.stderr, file=sys.stderr)
        raise SystemExit(proc.returncode)
    return proc


def clean_dir(path: Path) -> None:
    if path.exists():
        shutil.rmtree(path)
    path.mkdir(parents=True, exist_ok=True)


def resolve_input_path(root: Path, path: Path) -> Path:
    return path if path.is_absolute() else root / path


def safe_rel_str(root: Path, path: Path) -> str:
    try:
        return str(path.relative_to(root))
    except ValueError:
        return str(path)


def safe_target_key(value: str) -> str:
    key = value.strip() or "custom"
    key = re.sub(r"[\\/:\s]+", "-", key)
    key = re.sub(r"[^0-9A-Za-z가-힣_.-]+", "-", key)
    key = re.sub(r"-+", "-", key).strip(".-")
    return key or "custom"


def parse_page_selection(page_values: list[int] | None, pages_values: list[str] | None) -> list[int] | None:
    selected: set[int] = set()
    for page in page_values or []:
        if page < 1:
            raise SystemExit("--page는 1 이상의 페이지 번호를 사용해야 합니다.")
        selected.add(page)

    for spec in pages_values or []:
        for part in spec.split(","):
            token = part.strip()
            if not token:
                continue
            if "-" in token:
                start_text, end_text = token.split("-", 1)
                try:
                    start = int(start_text.strip())
                    end = int(end_text.strip())
                except ValueError as exc:
                    raise SystemExit(f"--pages 범위를 해석할 수 없습니다: {token}") from exc
                if start < 1 or end < 1 or end < start:
                    raise SystemExit(f"--pages 범위가 올바르지 않습니다: {token}")
                selected.update(range(start, end + 1))
                continue
            try:
                page = int(token)
            except ValueError as exc:
                raise SystemExit(f"--pages 페이지 번호를 해석할 수 없습니다: {token}") from exc
            if page < 1:
                raise SystemExit("--pages는 1 이상의 페이지 번호를 사용해야 합니다.")
            selected.add(page)

    return sorted(selected) if selected else None


def filter_paths_by_pages(paths: list[Path], selected_pages: list[int] | None) -> list[Path]:
    if not selected_pages:
        return paths
    selected = set(selected_pages)
    return [path for path in paths if page_num(path) in selected]


def raster_paths_for_selected_pages(
    paths: list[Path], selected_pages: list[int] | None
) -> list[Path]:
    """비용이 큰 래스터 변환 전에 요청한 입력만 반환한다.

    한 쪽짜리 HWP는 SVG 파일명에 쪽 번호 1 대신 내부 문서번호를 사용할 수 있다.
    한 쪽을 요청했는데 번호가 맞지 않으면 유일한 SVG를 변환하는 기존 대체 경로를 유지한다.
    입력 그룹 사이의 전체 대응 검증은 아래에서 계속 수행한다."""
    selected_paths = filter_paths_by_pages(paths, selected_pages)
    if selected_paths or not selected_pages:
        return selected_paths
    if len(paths) == 1 and selected_pages and len(selected_pages) == 1:
        return paths
    return []


def ensure_selected_pages_available(
    selected_pages: list[int],
    groups: dict[str, list[Path]],
) -> None:
    missing_by_group: dict[str, list[int]] = {}
    for group_name, paths in groups.items():
        available = {page_num(path) for path in paths}
        missing = [page for page in selected_pages if page not in available]
        if missing:
            missing_by_group[group_name] = missing
    if missing_by_group:
        details = ", ".join(
            f"{name}: {pages}" for name, pages in sorted(missing_by_group.items())
        )
        raise SystemExit(f"선택한 페이지의 산출물을 찾을 수 없습니다: {details}")


def use_singleton_page_fallback(
    selected_pages: list[int] | None,
    all_groups: dict[str, list[Path]],
    selected_groups: dict[str, list[Path]],
) -> bool:
    """한 쪽 문서의 파일명 숫자가 문서번호일 때 선택 쪽의 대응을 보정한다."""
    if not selected_pages or len(selected_pages) != 1:
        return False
    if all(selected_groups.values()):
        return False
    return all(len(paths) == 1 for paths in all_groups.values())


def page_num(path: Path) -> int:
    matches = re.findall(r"(\d+)", path.stem)
    if not matches:
        return 1
    return int(matches[-1])


def ensure_tools(svg_rasterizer: str = "webfont") -> None:
    required = [PDF_RASTERIZER, "pdftotext", "pdfinfo"]
    if svg_rasterizer == "rsvg":
        required.append("rsvg-convert")
    elif svg_rasterizer != "native-skia":
        required.append("node")
    missing = [tool for tool in required if shutil.which(tool) is None]
    if not pdf_rasterizer_provenance()["available"]:
        missing.append("pypdfium2 (PDFium 라이브러리 포함)")
    if missing:
        raise SystemExit("필수 도구가 없습니다: " + ", ".join(missing))


def svg_raster_command(
    root: Path,
    svg_path: Path,
    png_path: Path,
    zoom: float,
    svg_rasterizer: str,
) -> list[str]:
    if svg_rasterizer == "rsvg":
        return [
            "rsvg-convert",
            "-f",
            "png",
            "--zoom",
            f"{zoom:.8f}",
            "-o",
            str(png_path),
            str(svg_path),
        ]
    return [
        "node",
        str(root / "scripts" / "rasterize-svg-webfonts.mjs"),
        "--input",
        str(svg_path),
        "--output",
        str(png_path),
        "--zoom",
        f"{zoom:.8f}",
    ]


def rasterized_sources(root, sources, png_dir, zoom, rasterizer, workers=1):
    if rasterizer == "png":
        for page, source, tree, pdf in sources:
            target = png_dir / f"rhwp_{page:03d}.png"
            if source.resolve() != target.resolve():
                shutil.copyfile(source, target)
            yield page, source, tree, pdf
        return
    try:
        from scripts.visual_sweep_raster import rasterized_sources as capture
    except ModuleNotFoundError:
        from visual_sweep_raster import rasterized_sources as capture
    yield from capture(root, sources, png_dir, zoom, rasterizer, run,
                       svg_raster_command, write_json_atomic, workers=workers)


def load_note_shape(root: Path, hwp: Path, rhwp_bin: str, out_path: Path) -> dict[str, object]:
    proc = run([rhwp_bin, "dump-note-shape", str(hwp)], cwd=root)
    out_path.write_text(proc.stdout, encoding="utf-8")
    try:
        return json.loads(proc.stdout)
    except json.JSONDecodeError as exc:
        raise SystemExit(f"미주 모양 JSON을 해석할 수 없습니다: {out_path}: {exc}") from exc


def compact_note_shape(note_shape: dict[str, object]) -> list[dict[str, object]]:
    compact: list[dict[str, object]] = []
    sections = note_shape.get("sections", [])
    if not isinstance(sections, list):
        return compact

    for section in sections:
        if not isinstance(section, dict):
            continue
        row: dict[str, object] = {"section": section.get("section")}
        for key, out_key in (("footnoteShape", "footnote"), ("endnoteShape", "endnote")):
            shape = section.get(key)
            if not isinstance(shape, dict):
                continue
            ui = shape.get("ui")
            raw = shape.get("raw")
            if not isinstance(ui, dict) or not isinstance(raw, dict):
                continue
            row[out_key] = {
                "separatorAboveMm": _note_mm(ui, "separatorAbove"),
                "separatorBelowMm": _note_mm(ui, "separatorBelow"),
                "betweenNotesMm": _note_mm(ui, "betweenNotes"),
                "separatorEnabled": bool(
                    raw.get("separatorLineType") and raw.get("separatorLineWidth")
                ),
                "separatorLengthMm": _note_mm(raw, "separatorLength"),
                "rawSeparatorMarginTopMm": _note_mm(raw, "separatorMarginTop"),
                "rawSeparatorMarginBottomMm": _note_mm(raw, "separatorMarginBottom"),
                "rawNoteSpacingMm": _note_mm(raw, "noteSpacing"),
                "rawUnknownMm": _note_mm(raw, "rawUnknown"),
            }
        compact.append(row)
    return compact


def _note_mm(shape_values: dict[str, object], key: str) -> float | None:
    value = shape_values.get(key)
    if not isinstance(value, dict):
        return None
    mm = value.get("mm")
    return mm if isinstance(mm, (int, float)) else None


def _note_hu(shape_values: dict[str, object], key: str) -> int | None:
    value = shape_values.get(key)
    if not isinstance(value, dict):
        return None
    hu = value.get("hu")
    return hu if isinstance(hu, int) else None


def first_endnote_shape(compact_shapes: list[dict[str, object]]) -> dict[str, object]:
    for section in compact_shapes:
        endnote = section.get("endnote")
        if isinstance(endnote, dict):
            return endnote
    return {}


def write_json_atomic(path: Path, value: object) -> None:
    """--resume이 부분 저장된 체크포인트를 읽지 않도록 JSON을 기록한다."""
    path.parent.mkdir(parents=True, exist_ok=True)
    serialized = json.dumps(value, ensure_ascii=False, indent=2) + "\n"
    file_descriptor, temp_name = tempfile.mkstemp(
        prefix=f".{path.name}.", suffix=".tmp", dir=path.parent
    )
    try:
        with os.fdopen(file_descriptor, "w", encoding="utf-8") as handle:
            handle.write(serialized)
            handle.flush()
            os.fsync(handle.fileno())
        Path(temp_name).replace(path)
    except BaseException:
        Path(temp_name).unlink(missing_ok=True)
        raise


def load_json_object(path: Path, label: str) -> dict[str, object]:
    try:
        loaded = json.loads(path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as exc:
        raise SystemExit(f"{label} JSON을 읽을 수 없습니다: {path}: {exc}") from exc
    if not isinstance(loaded, dict):
        raise SystemExit(f"{label} JSON 최상위 값은 객체여야 합니다: {path}")
    return loaded


def sha256_file(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as handle:
        while chunk := handle.read(1024 * 1024):
            digest.update(chunk)
    return digest.hexdigest()


def git_head_identifier(root: Path) -> str:
    proc = subprocess.run(
        ["git", "rev-parse", "HEAD"],
        cwd=root,
        text=True,
        capture_output=True,
        check=False,
    )
    if proc.returncode != 0:
        raise SystemExit(f"Git HEAD를 확인할 수 없습니다: {proc.stderr.strip()}")
    head = proc.stdout.strip()
    if not head:
        raise SystemExit("Git HEAD가 비어 있습니다.")
    return head


def rhwp_binary_identifier(root: Path, rhwp_bin: str) -> dict[str, str]:
    configured = Path(rhwp_bin)
    if configured.is_absolute():
        resolved = configured
    else:
        local_path = root / configured
        found_on_path = shutil.which(rhwp_bin)
        resolved = local_path if local_path.exists() else Path(found_on_path or rhwp_bin)
    if not resolved.exists() or not resolved.is_file():
        raise SystemExit(f"rhwp 실행 파일을 식별할 수 없습니다: {rhwp_bin}")
    return {
        "configured": rhwp_bin,
        "path": safe_rel_str(root, resolved.resolve()),
        "sha256": sha256_file(resolved),
    }


def git_head_commit_timestamp(root: Path) -> float:
    proc = subprocess.run(
        ["git", "show", "-s", "--format=%ct", "HEAD"],
        cwd=root,
        text=True,
        capture_output=True,
        check=False,
    )
    if proc.returncode != 0:
        raise SystemExit(f"Git HEAD 시각을 확인할 수 없습니다: {proc.stderr.strip()}")
    try:
        return float(proc.stdout.strip())
    except ValueError as error:
        raise SystemExit("Git HEAD 시각이 비어 있거나 올바르지 않습니다.") from error


def ensure_default_rhwp_binary_is_current(root: Path, rhwp_bin: str) -> None:
    """현재 체크아웃의 HEAD보다 먼저 빌드된 기본 디버그 실행 파일을 거부한다.

    명시적인 --rhwp-bin은 호출자가 관리하므로 별도로 빌드한 산출물을 가리킬 수 있다.
    기본 target/debug/rhwp를 확인 없이 재사용하면 과거 코드의 출력을 시각 증거로 삼게 되므로
    기본 실행 파일에는 최신 빌드 확인을 적용한다."""
    if Path(rhwp_bin) != Path(DEFAULT_RHWP_BIN):
        return
    binary = root / rhwp_bin
    if not binary.is_file():
        return
    if binary.stat().st_mtime < git_head_commit_timestamp(root):
        raise SystemExit(
            f"기본 {DEFAULT_RHWP_BIN}가 현재 HEAD보다 오래되었습니다. "
            "`cargo build --locked`로 다시 빌드하거나, 검증할 최신 실행 파일을 "
            "--rhwp-bin으로 명시하세요."
        )


def image_decoding_provenance() -> dict[str, str | None]:
    source = Path(__file__).with_name("visual_sweep_images.py")
    return {
        "alpha_background": "#ffffff",
        "script_sha256": sha256_file(source),
        "pillow_version": Image.__version__,
        "pillow_core_sha256": sha256_file(Path(Image.core.__file__)),
        "zlib_version": features.version_codec("zlib"),
    }


def sweep_provenance(
    root: Path,
    hwp: Path,
    pdf: Path,
    rhwp_bin: str,
    svg_rasterizer: str,
) -> dict[str, object]:
    return {
        "hwp": {"path": safe_rel_str(root, hwp), "sha256": sha256_file(hwp)},
        "pdf": {"path": safe_rel_str(root, pdf), "sha256": sha256_file(pdf)},
        "git_head": git_head_identifier(root),
        "sweep_script": {
            "path": safe_rel_str(root, Path(__file__).resolve()),
            "sha256": sha256_file(Path(__file__).resolve()),
        },
        "image_decoding": image_decoding_provenance(),
        "svg_rasterizer": svg_rasterizer,
        "pdf_rasterizer": pdf_rasterizer_provenance(),
        "comparison_profile": "print",
        "rhwp_binary": rhwp_binary_identifier(root, rhwp_bin),
    }


def wasm_package_provenance(root: Path, package: Path, rasterizer: str = "svg") -> dict[str, object]:
    files = [package / "rhwp.js", package / "rhwp_bg.wasm"]
    if any(not path.is_file() for path in files):
        raise SystemExit("--wasm-pkg에는 wasm-pack --target web의 rhwp.js와 rhwp_bg.wasm이 필요합니다.")
    exporter = root / "scripts" / ("export-wasm-png-for-sweep.mjs" if rasterizer == "png" else "export-wasm-for-sweep.mjs")
    return {
        "files": [{"path": str(path.resolve()), "sha256": sha256_file(path)} for path in files],
        "exporter_sha256": sha256_file(exporter),
        "font_registration_sha256": (sha256_file(root / "scripts/visual-sweep-font-registration.mjs")
                                     if rasterizer == "png" else None),
        "comparison_profile": "print",
        "font_policy": ("document embedded glyph resources; requested Canvas families supplied once per worker"
                        if rasterizer == "png" else "same-input native export-svg --font-style --profile print; font-face CSS only"),
        "render_tree": "WASM getPageRenderTree",
    }


def svg_font_face_rules(svg_path: Path) -> list[str]:
    """앞부분의 CSS만 읽는다. 본문을 포함한 SVG는 수 GB에 이를 수 있다."""
    chunks: list[bytes] = []
    tail = b""
    with svg_path.open("rb") as source:
        while chunk := source.read(1024 * 1024):
            chunks.append(chunk)
            if b"</style>" in tail + chunk:
                break
            tail = chunk[-8:]
    css = b"".join(chunks).split(b"</style>", 1)[0].decode("utf-8")
    return re.findall(r"@font-face\s*\{[^{}]*\}", css, re.IGNORECASE)


def apply_svg_font_policy(svg: str, policy_rules: list[str]) -> str:
    """글꼴 별칭만 보충한다. WASM의 텍스트·좌표·그리기 노드는 그대로 보존한다."""
    def family(rule: str) -> str:
        match = re.search(r"font-family\s*:\s*([^;}]+)", rule, re.IGNORECASE)
        return match.group(1).strip().strip("\"'").casefold() if match else ""

    faces = re.compile(r"@font-face\s*\{[^{}]*\}", re.IGNORECASE)
    declared = {family(rule) for rule in faces.findall(svg)}
    # 선언된 글꼴 목록과 실제 페이지의 참조를 구분한다. 다른 쪽의 글꼴은 넣지 않는다.
    content = faces.sub("", svg)
    references = [value for _, value in re.findall(
        r"\bfont-family\s*=\s*([\"'])(.*?)\1", content, re.IGNORECASE | re.DOTALL
    )]
    styles = re.findall(r"<style\b[^>]*>(.*?)</style>", content, re.IGNORECASE | re.DOTALL)
    styles += [html_lib.unescape(value) for _, value in re.findall(
        r"\bstyle\s*=\s*([\"'])(.*?)\1", content, re.IGNORECASE | re.DOTALL
    )]
    references += [value for style in styles for value in re.findall(
        r"\bfont-family\s*:\s*([^;}]+)", style, re.IGNORECASE
    )]
    used = {
        name.strip().strip("\"'").casefold()
        for value in references
        for name in re.findall(r'"[^\"]*"|\'[^\']*\'|[^,]+', html_lib.unescape(value))
    }
    rules = list(dict.fromkeys(
        rule for rule in policy_rules if family(rule) in used and family(rule) not in declared
    ))
    if not rules:
        return svg
    opening = re.search(r"<svg\b[^>]*>", svg)
    if opening is None:
        raise SystemExit("WASM SVG root가 없습니다.")
    end = opening.end()
    return svg[:end] + "<style>" + "\n".join(rules) + "</style>" + svg[end:]


def default_sweep_font_paths() -> list[Path]:
    """경로가 지정되지 않았을 때 로컬 렌더러가 사용하는 설치 글꼴을 찾는다."""
    configured = os.environ.get("RHWP_FONT_PATH", "")
    if configured:
        return [Path(value) for value in configured.split(os.pathsep) if value]
    if platform.system() == "Darwin":
        user_fonts = Path.home() / "Library/Fonts"
        try:
            if user_fonts.is_dir():
                return [user_fonts]
        except OSError:
            # 최소 글꼴 격리에서 읽을 수 없는 경로는 설치 근거가 아니다.
            pass
    return []


def linux_system_font_files() -> list[Path]:
    """WASM 직접 출력에 Fontconfig가 실제 등록한 프로그램을 공급한다."""
    if platform.system() != "Linux":
        return []
    try:
        result = subprocess.run(
            ["fc-list", "--format", "%{file}\n"],
            check=True,
            capture_output=True,
            text=True,
            timeout=30,
        )
    except (OSError, subprocess.SubprocessError):
        return []
    supported = {".ttf", ".otf", ".ttc", ".woff", ".woff2"}
    return sorted({
        path for value in result.stdout.splitlines()
        if (path := Path(value)).is_file() and path.suffix.lower() in supported
    })


def svg_font_export_options(root: Path, mode: str | None, paths: list[Path], *, allow_files: bool = False) -> tuple[list[str], dict[str, object]]:
    """검증에 공급할 글꼴과 해시를 고정한다. 글꼴 파일은 진단용 SVG에만 포함한다."""
    if mode == "subset":
        raise SystemExit(
            "SVG 서브셋 임베딩은 Unicode cmap을 보존하지 않아 검증에 사용할 수 없습니다. "
            "--embed-fonts=full 또는 설치 글꼴을 쓰는 기본 모드로 재실행하세요."
        )
    if paths and mode is None:
        raise SystemExit("--font-path는 --embed-fonts와 함께 사용해야 합니다.")
    source = "explicit" if paths else "none"
    if mode == "full" and not paths:
        paths = default_sweep_font_paths()
        if paths:
            source = "RHWP_FONT_PATH" if os.environ.get("RHWP_FONT_PATH") else "macOS_user_fonts"
    args = ["--embed-fonts=full"] if mode == "full" else ["--font-style"]
    files = []
    for directory in paths:
        directory = resolve_input_path(root, directory)
        if allow_files and directory.is_file():
            candidates = [directory]
        elif directory.is_dir():
            candidates = sorted(directory.rglob("*"))
        else:
            raise SystemExit(f"폰트 디렉터리가 없습니다: {directory}")
        args.extend(["--font-path", str(directory)])
        for path in candidates:
            if path.is_file() and path.suffix.lower() in {".ttf", ".otf", ".ttc", ".woff", ".woff2"}:
                files.append({"path": str(path), "sha256": sha256_file(path)})
    if mode == "full" and paths and not files:
        raise SystemExit("공급한 폰트 디렉터리에 지원하는 글꼴 파일이 없습니다.")
    return args, {"mode": mode or "local", "source": source, "files": files}


def inspect_svg_embedded_fonts(svg_path: Path) -> list[dict[str, object]]:
    """픽셀 점수를 계산하기 전에 임베딩한 글꼴의 유니코드 매핑을 검사한다.

    cmap이 없는 PDF용 부분 글꼴은 글리프가 있어도 SVG 텍스트를 표시할 수 없다.
    이 검사는 실제 글꼴 선택이나 모든 글자의 표시를 입증하지 않는다.
    local()/외부 URL 글꼴은 검사 대상이 아니며 PNG 직접 판독은 계속 필요하다."""
    try:
        from scripts.visual_sweep_font_cmap import embedded_font_rules, inspect_embedded_font_rule
    except ModuleNotFoundError:
        # 저장소 루트에서 CLI로 직접 실행할 때의 scripts 검색 경로.
        from visual_sweep_font_cmap import embedded_font_rules, inspect_embedded_font_rule

    records: list[dict[str, object]] = []
    svg = svg_path.read_text(encoding="utf-8")
    for rule in embedded_font_rules(svg):
        records.extend(inspect_embedded_font_rule(rule))
    return records


def check_sweep_embedded_fonts(svg_paths: list[Path], report_path: Path, *, workers: int = 1) -> None:
    pages = []
    inspector = inspect_svg_embedded_fonts
    if workers > 1:
        try:
            from scripts.visual_sweep_font_cmap import inspect_svg_embedded_fonts as inspector
        except ModuleNotFoundError:
            from visual_sweep_font_cmap import inspect_svg_embedded_fonts as inspector
    for index, (path, fonts) in enumerate(zip(svg_paths, ordered_page_map(inspector, svg_paths, workers)), 1):
        pages.append({"svg": str(path), "fonts": fonts})
        if index == 1 or index % 10 == 0 or index == len(svg_paths):
            print(f"Embedded font check pages: {index}/{len(svg_paths)}", flush=True)
    failures = [
        f"{Path(page['svg']).name}: {font['family']}: {font['reason']}"
        for page in pages for font in page["fonts"] if font["status"] == "failed"
    ]
    write_json_atomic(report_path, {
        "status": "failed" if failures else "passed",
        "embedded_font_count": sum(len(page["fonts"]) for page in pages),
        "scope": "embedded font Unicode cmap only; direct PNG inspection still required",
        "pages": pages,
    })
    if failures:
        raise SystemExit("임베딩 글꼴 검사 실패 — 캡처/시각 통과 판정을 중단합니다.\n" + "\n".join(failures))


def wasm_export_has_pages(base: Path, selected_pages: list[int] | None) -> bool:
    """완료 표식만으로 다른 쪽의 부분 내보내기를 재사용하지 않는다."""
    metadata = base / "wasm-export-complete.json"
    if not metadata.is_file():
        return False
    count = load_json_object(metadata, "WASM export").get("pageCount")
    if type(count) is not int or count < 1:
        return False
    expected = set(range(1, count + 1))
    required = set(selected_pages) if selected_pages is not None else expected
    return bool(required) and required <= expected and all(
        required <= {page_num(path) for path in (base / folder).glob(pattern)}
        for folder, pattern in (("svg", "*.svg"), ("render_tree", "*.json"))
    )


def export_wasm_target(root: Path, hwp: Path, package: Path, rhwp_bin: str, base: Path, font_environment: Path | None = None, font_args: list[str] | None = None, compat: str = "2022", selected_pages: list[int] | None = None, *, print_job_context: Path | None = None) -> None:
    environment_args = ["--compat", compat]
    if font_environment:
        environment_args.extend(["--font-environment", str(font_environment)])
    if print_job_context:
        environment_args.extend(["--print-job-context", str(print_job_context)])
    wasm_dir = base / "wasm"
    policy_dir = base / "font_policy"
    # 이전 실행이 중간에 끝났으면 부분 SVG/JSON을 내보내기 성공 결과로 사용하지 않는다.
    (base / "wasm-export-complete.json").unlink(missing_ok=True)
    for folder in (wasm_dir, policy_dir, base / "svg", base / "render_tree"):
        clean_dir(folder)
    run(
        ["node", str(root / "scripts/export-wasm-for-sweep.mjs"), "--pkg", str(package),
         "--input", str(hwp), "--out", str(wasm_dir), *environment_args],
        cwd=root, log_path=base / "wasm-export.log",
    )
    run(
        [rhwp_bin, "export-svg", str(hwp), *(font_args or ["--font-style"]),
         "--profile", "print", "-o", str(policy_dir), *environment_args],
        cwd=root, log_path=base / "font-policy.log",
    )
    policies = {page_num(path): path for path in policy_dir.glob("*.svg")}
    manifest = load_json_object(wasm_dir / "manifest.json", "WASM export")
    if manifest.get("layoutGeneration") != compat:
        raise SystemExit("WASM 산출물의 조판 세대가 요청한 기준 출력과 다릅니다.")
    count = manifest.get("pageCount")
    raw = {page_num(path): path for path in (wasm_dir / "raw_svg").glob("*.svg")}
    trees = {page_num(path): path for path in (wasm_dir / "render_tree").glob("*.json")}
    expected = set(range(1, count + 1)) if type(count) is int and count > 0 else set()
    if not expected or set(raw) != expected or set(trees) != expected or not policies:
        raise SystemExit("WASM SVG/render tree 페이지가 누락됐거나 글꼴 정책이 없습니다.")
    # 별칭은 문서의 글꼴 공급 계약이다. 네이티브의 페이지 소속을 WASM에 강제하지 않는다.
    # 전체 글꼴 SVG에는 본문도 있다. CSS만 읽어 긴 문서의 반복 스캔을 피한다.
    requested = set(selected_pages) if selected_pages is not None else expected
    if not requested or not requested <= expected:
        raise SystemExit(f"요청 쪽이 WASM 전체 {count}쪽 범위를 벗어납니다.")
    policy_rules = {}
    policy_sources = []
    for path in policies.values():
        rules = svg_font_face_rules(path)
        policy_rules.update(dict.fromkeys(rules))
        policy_sources.append({
            "path": str(path), "bytes": path.stat().st_size,
            "font_face_css_sha256": hashlib.sha256("\n".join(rules).encode("utf-8")).hexdigest(),
        })
        # 이 실행이 만든 정책용 중간 SVG만 정리한다. 원본 WASM과 최종 출력은 보존한다.
        path.unlink()
    write_json_atomic(base / "font-policy-sources.json", {"removed_svg": policy_sources})
    for page in sorted(requested):
        svg = apply_svg_font_policy(raw[page].read_text(encoding="utf-8"), list(policy_rules))
        (base / "svg" / raw[page].name).write_text(svg, encoding="utf-8")
        shutil.copyfile(trees[page], base / "render_tree" / trees[page].name)
    # 출력 복사까지 끝난 경우에만 내보내기 완료를 표시한다.
    write_json_atomic(base / "wasm-export-complete.json", manifest)


def export_native_target(
    root: Path, hwp: Path, rhwp_bin: str, base: Path,
    selected_pages: list[int] | None, font_args: list[str], environment_args: list[str],
    *, print_args: list[str] | None = None,
) -> None:
    """선택한 쪽만 내보내고 전체 문서 쪽수와 실제 산출물 개수를 구분한다."""
    svg_dir = base / "svg"
    tree_dir = base / "render_tree"
    metadata_path = base / "native-export.json"
    metadata = load_json_object(metadata_path, "Native export") if metadata_path.exists() else {}
    page_count = metadata.get("pageCount")
    svg_paths = list(svg_dir.glob("*.svg"))
    svg_pages = {page_num(path) for path in svg_paths}
    # 단일 쪽 문서는 쪽 번호 없이 원문 파일명으로 저장된다. 일부 쪽만 있는 다쪽
    # 문서를 단일 쪽으로 오인하지 않도록 CLI의 단일 쪽 파일명 계약만 허용한다.
    if (svg_dir / f"{hwp.stem}.svg").is_file():
        svg_pages = {1}
    tree_pages = {page_num(path) for path in tree_dir.glob("*.json")}
    if selected_pages and isinstance(page_count, int) and max(selected_pages) > page_count:
        raise SystemExit(f"요청 쪽이 Native 전체 {page_count}쪽 범위를 벗어납니다.")

    if selected_pages:
        missing_svg = [page for page in selected_pages if page not in svg_pages]
        missing_tree = [page for page in selected_pages if page not in tree_pages]
    else:
        # 부분 내보내기를 이어받으면서 전체 쪽을 요청하면 전체를 다시 내보낸다.
        partial = bool(metadata) and not metadata.get("all_pages_exported", False)
        expected_pages = set(range(1, page_count + 1)) if isinstance(page_count, int) else None
        missing_svg = [None] if (
            not svg_paths or partial or (expected_pages is not None and svg_pages != expected_pages)
        ) else []
        missing_tree = [None] if (
            not tree_pages or partial or (expected_pages is not None and tree_pages != expected_pages)
        ) else []
    for page in missing_svg:
        page_args = ["-p", str(page - 1)] if page is not None else []
        log_name = f"export_{page:03}.log" if page is not None else "export.log"
        proc = run(
            [rhwp_bin, "export-svg", str(hwp), *font_args, "--profile", "print", "-o", str(svg_dir),
             *page_args, *environment_args, *(print_args or []), "--json"],
            cwd=root, log_path=base / log_name,
        )
        try:
            envelope = json.loads(proc.stdout)
        except (TypeError, json.JSONDecodeError) as exc:
            raise SystemExit("Native export stdout JSON을 읽을 수 없습니다.") from exc
        count = envelope.get("pageCount") if isinstance(envelope, dict) else None
        pages = envelope.get("pages") if isinstance(envelope, dict) else None
        if not isinstance(count, int) or count < 1 or not isinstance(pages, list):
            raise SystemExit("Native export 전체 쪽수 또는 산출물 목록이 올바르지 않습니다.")
        expected = {page - 1} if page is not None else set(range(count))
        actual = {item.get("page") for item in pages if isinstance(item, dict)}
        if actual != expected or envelope.get("renderedCount") != len(expected):
            raise SystemExit("Native export 요청 쪽의 산출물이 누락됐습니다.")
        if page_count is not None and count != page_count:
            raise SystemExit("동일 입력의 Native 전체 쪽수가 export 사이에 달라졌습니다.")
        page_count = count
        metadata = {"pageCount": count, "all_pages_exported": False}
        write_json_atomic(metadata_path, metadata)
    for page in missing_tree:
        page_args = ["-p", str(page - 1)] if page is not None else []
        log_name = f"render_tree_{page:03}.log" if page is not None else "render_tree.log"
        run(
            [rhwp_bin, "export-render-tree", str(hwp), "-o", str(tree_dir),
             *page_args, *environment_args],
            cwd=root, log_path=base / log_name,
        )
    if selected_pages and isinstance(page_count, int) and max(selected_pages) > page_count:
        raise SystemExit(f"요청 쪽이 Native 전체 {page_count}쪽 범위를 벗어납니다.")
    if selected_pages is None and metadata:
        metadata["all_pages_exported"] = True
        write_json_atomic(metadata_path, metadata)


def run_manifest_path(base: Path) -> Path:
    return base / "run_manifest.json"


def page_manifest_dir(base: Path) -> Path:
    return base / "pages"


def run_manifest_for_target(
    base: Path,
    target: Target,
    provenance: dict[str, object],
    dpi: int,
    pixel_diff_threshold: int,
    font_mismatch_evidence: dict[str, object] | None = None,
    *,
    resume: bool,
) -> dict[str, object]:
    path = run_manifest_path(base)
    immutable = {
        "schema_version": VISUAL_SWEEP_RUN_SCHEMA_VERSION,
        "key": target.key,
        "provenance": provenance,
        "dpi": dpi,
        "pixel_diff_threshold": pixel_diff_threshold,
        "font_mismatch_evidence": font_mismatch_evidence,
    }
    if not resume:
        manifest = {
            **immutable,
            "requested_pages": [],
            "requested_page_shards": [],
            "run_state": "incomplete",
        }
        write_json_atomic(path, manifest)
        return manifest

    if not path.exists():
        raise SystemExit(f"--resume 출력에 run manifest가 없습니다: {path}")
    manifest = load_json_object(path, "run manifest")
    mismatches = [key for key, expected in immutable.items() if manifest.get(key) != expected]
    if mismatches:
        raise SystemExit(
            "--resume provenance가 기존 실행과 다릅니다: " + ", ".join(mismatches)
        )
    return manifest


def page_numbers_from_manifest(value: object) -> list[int]:
    if not isinstance(value, list):
        return []
    return sorted({item for item in value if isinstance(item, int) and item >= 1})


def record_requested_page_shard(
    base: Path,
    run_manifest: dict[str, object],
    requested_pages: list[int],
) -> dict[str, object]:
    previous_pages = page_numbers_from_manifest(run_manifest.get("requested_pages"))
    merged_pages = sorted(set(previous_pages) | set(requested_pages))
    raw_shards = run_manifest.get("requested_page_shards")
    shards = (
        [page_numbers_from_manifest(item) for item in raw_shards if isinstance(item, list)]
        if isinstance(raw_shards, list)
        else []
    )
    if requested_pages and requested_pages not in shards:
        shards.append(requested_pages)
    run_manifest["requested_pages"] = merged_pages
    run_manifest["requested_page_shards"] = shards
    run_manifest["run_state"] = "incomplete"
    write_json_atomic(run_manifest_path(base), run_manifest)
    return run_manifest


def relative_artifact(base: Path, path: Path) -> str:
    return str(path.relative_to(base))


REQUIRED_PAGE_ARTIFACTS = (
    "source",
    "render_tree",
    "rhwp_png",
    "pdf_png",
    "compare",
    "overlay",
    "review",
    "analysis",
)


def valid_page_manifests(base: Path) -> dict[int, dict[str, object]]:
    completed: dict[int, dict[str, object]] = {}
    for path in sorted(page_manifest_dir(base).glob("page-*.json")):
        try:
            manifest = load_json_object(path, "page manifest")
        except SystemExit:
            print(f"경고: 손상된 page manifest를 재생성합니다: {path}", flush=True)
            continue
        page = manifest.get("page")
        artifacts = manifest.get("artifacts")
        if not isinstance(page, int) or page < 1 or not isinstance(artifacts, dict):
            print(f"경고: 불완전한 page manifest를 재생성합니다: {path}", flush=True)
            continue
        valid = True
        for key in REQUIRED_PAGE_ARTIFACTS:
            artifact = artifacts.get(key, artifacts.get("svg") if key == "source" else None)
            if not isinstance(artifact, str):
                valid = False
                break
            artifact_path = base / artifact
            try:
                artifact_path.relative_to(base)
            except ValueError:
                valid = False
                break
            if not artifact_path.is_file():
                valid = False
                break
        if valid:
            completed[page] = manifest
        else:
            print(f"경고: 산출물이 빠진 page manifest를 재생성합니다: {path}", flush=True)
    return completed


def page_artifact_path(base: Path, manifest: dict[str, object], key: str) -> Path:
    artifacts = manifest.get("artifacts")
    if not isinstance(artifacts, dict) or not isinstance(artifacts.get(key), str):
        raise SystemExit(f"page manifest에 {key} 산출물이 없습니다.")
    return base / str(artifacts[key])


def overlay_summary_for_metrics(
    metrics: list[dict[str, object]], pixel_diff_threshold: int
) -> dict[str, object]:
    pixel_matches = [
        float(item["pixel_match_percent"])
        for item in metrics
        if isinstance(item.get("pixel_match_percent"), (int, float))
    ]
    ink_matches = [
        float(item["ink_match_percent"])
        for item in metrics
        if isinstance(item.get("ink_match_percent"), (int, float))
    ]
    proxy_matches = [
        float(item["visual_accuracy_proxy_percent"])
        for item in metrics
        if isinstance(item.get("visual_accuracy_proxy_percent"), (int, float))
    ]
    tolerant_matches = [
        float(item["tolerant_content_match_percent"])
        for item in metrics
        if isinstance(item.get("tolerant_content_match_percent"), (int, float))
    ]
    raw_matches = [
        float(item["silhouette_raw_match_percent"])
        for item in metrics
        if isinstance(item.get("silhouette_raw_match_percent"), (int, float))
    ]
    worst_pixel = min(pixel_matches) if pixel_matches else None
    worst_ink = min(ink_matches) if ink_matches else None
    worst_proxy = min(proxy_matches) if proxy_matches else None
    worst_tolerant = min(tolerant_matches) if tolerant_matches else None
    return {
        "compared_pages": len(metrics),
        "average_silhouette_raw_match_percent": round(sum(raw_matches) / len(raw_matches), 5)
        if raw_matches else None,
        "worst_silhouette_raw_match_percent": round(min(raw_matches), 5)
        if raw_matches else None,

        "pixel_diff_threshold": pixel_diff_threshold,
        "average_pixel_match_percent": round(sum(pixel_matches) / len(pixel_matches), 5)
        if pixel_matches
        else None,
        "worst_pixel_match_percent": round(worst_pixel, 5)
        if worst_pixel is not None
        else None,
        "average_ink_match_percent": round(sum(ink_matches) / len(ink_matches), 5)
        if ink_matches
        else None,
        "worst_ink_match_percent": round(worst_ink, 5)
        if worst_ink is not None
        else None,
        "average_visual_accuracy_proxy_percent": round(sum(proxy_matches) / len(proxy_matches), 5)
        if proxy_matches
        else None,
        "worst_visual_accuracy_proxy_percent": round(worst_proxy, 5)
        if worst_proxy is not None
        else None,
        "average_tolerant_content_match_percent": round(
            sum(tolerant_matches) / len(tolerant_matches), 5
        )
        if tolerant_matches
        else None,
        "worst_tolerant_content_match_percent": round(worst_tolerant, 5)
        if worst_tolerant is not None
        else None,
        "worst_pages": [
            item["page"]
            for item in sorted(
                metrics,
                key=lambda row: float(row.get("visual_accuracy_proxy_percent", 100.0)),
            )[:10]
        ],
    }


def pr_review_gate(
    metrics: list[dict[str, object]],
    *,
    expected_pages: list[int] | None = None,
    font_mismatch_evidence: dict[str, object] | None = None,
    document_page_counts: dict[str, int] | None = None,
) -> dict[str, object]:
    """생성한 검토 PNG의 PR 검토 판정을 반환한다.

    색상 경계 보정 전2px 실루엣(raw) 일치율이 90% 미만이면 승인 근거가 되지 않는다.
    원인 진단용 래스터 산출물은 모두 보존하되 결과 명세에 재검토 필요를 기록하고
    main은 실패로 끝난다. 근거를 갖춘 해결 불가능한 글꼴 차이는 직접 검토한 쪽의
    낮은 점수만 예외로 인정하며 측정 누락은 면제하지 않는다."""
    below_threshold: list[dict[str, object]] = []
    unavailable: list[object] = []
    measured_pages: set[int] = set()
    for item in metrics:
        page = item.get("page")
        if isinstance(page, int):
            measured_pages.add(page)
        value = item.get("silhouette_raw_match_percent")
        if isinstance(value, bool) or not isinstance(value, (int, float)) or not math.isfinite(value) or not 0 <= value <= 100:
            unavailable.append(page)
        elif value < PR_REVIEW_MIN_RAW_MATCH_PERCENT:
            below_threshold.append(
                {
                    "page": page,
                    "silhouette_raw_match_percent": round(float(value), 5),
                }
            )

    if expected_pages is not None:
        unavailable.extend(
            page for page in sorted(set(expected_pages)) if page not in measured_pages
        )

    evidence = font_mismatch_evidence or {}
    reviewed_pages = evidence.get("affected_pages", [])
    font_exception = (
        evidence.get("font_issue_unresolvable") is True
        and evidence.get("layout_geometry_matched") is True
        and evidence.get("page_count_matched") is True
        and isinstance(reviewed_pages, list)
        and all(item["page"] in reviewed_pages for item in below_threshold)
    )
    page_count_mismatch = bool(document_page_counts) and (
        document_page_counts.get("rhwp") != document_page_counts.get("pdf")
    )
    if unavailable or page_count_mismatch:
        status = "re_review_required"
    elif below_threshold:
        status = "font_mismatch_exception" if font_exception else "re_review_required"
    else:
        status = "passed"
    return {
        "status": status,
        "metric": "silhouette_raw_match_percent",
        "minimum_silhouette_raw_match_percent": PR_REVIEW_MIN_RAW_MATCH_PERCENT,
        "below_threshold_pages": below_threshold,
        "unavailable_metric_pages": unavailable,
        "font_mismatch_evidence": font_mismatch_evidence,
        "document_page_counts": document_page_counts,
        "page_count_mismatch": page_count_mismatch,
    }


def review_gate_reason(gate: dict[str, object]) -> str:
    """검출된 점수·지표·쪽수 결함을 실제 사유로 표시한다."""
    reasons = [
        f"p{item.get('page')}={item.get('silhouette_raw_match_percent')}%"
        for item in gate.get("below_threshold_pages", [])
        if isinstance(item, dict)
    ]
    unavailable = gate.get("unavailable_metric_pages", [])
    if unavailable:
        reasons.append(f"측정 불가 쪽: {unavailable}")
    counts = gate.get("document_page_counts")
    if gate.get("page_count_mismatch") and isinstance(counts, dict):
        reasons.append(f"전체 쪽수 불일치: RHWP {counts.get('rhwp')}쪽 / PDF {counts.get('pdf')}쪽")
    quality = gate.get("quality_regression")
    if isinstance(quality, dict) and quality.get("status") == "re_review_required":
        for check in quality.get("checks", []):
            label = f"{check.get('contract')}/{check.get('condition', '')}"
            if check.get("reason"):
                reasons.append(f"{label}: {check['reason']}")
            for loss in check.get("regressions", []):
                reasons.append(f"{label} p{loss['page']}: {loss['drop_pp']}%p 하락")
            if check.get("missing_pages"):
                reasons.append(f"{label}: 미검증 쪽 {check['missing_pages']}")
        if not quality.get("checks"):
            reasons.append(f"품질 회귀 증거 오류: {quality.get('error', quality.get('reason'))}")
    return ", ".join(reasons) or "검증 지표 부족"


def font_mismatch_evidence_record(
    root: Path, evidence: Path | None, *, hwp: Path | None = None, pdf: Path | None = None
) -> dict[str, object] | None:
    """해결 불가능한 글꼴 문제의 쪽별 근거를 검증하고 해시로 고정한다."""
    if evidence is None:
        return None
    resolved = resolve_input_path(root, evidence)
    if not resolved.is_file():
        raise SystemExit(f"--font-mismatch-evidence 파일이 없습니다: {resolved}")
    try:
        details = json.loads(resolved.read_text(encoding="utf-8"))
    except (ValueError, UnicodeError) as exc:
        raise SystemExit("--font-mismatch-evidence는 글꼴 예외 계약의 UTF-8 JSON이어야 합니다.") from exc
    if not isinstance(details, dict):
        raise SystemExit("글꼴 예외 증거는 JSON object여야 합니다.")
    for field in ("font_issue_unresolvable", "layout_geometry_matched", "page_count_matched"):
        if details.get(field) is not True:
            raise SystemExit(f"글꼴 예외 증거의 {field}: true가 필요합니다.")
    for field in ("unresolvable_reason", "geometry_review_evidence"):
        if not isinstance(details.get(field), str) or not details[field].strip():
            raise SystemExit(f"글꼴 예외 증거의 {field} 근거가 필요합니다.")
    for field in ("pdf_fonts", "rhwp_fonts", "font_supply_attempts"):
        values = details.get(field)
        if not isinstance(values, list) or not values or not all(isinstance(v, str) and v.strip() for v in values):
            raise SystemExit(f"글꼴 예외 증거의 {field} 목록이 필요합니다.")
    pages = details.get("affected_pages")
    if not isinstance(pages, list) or not pages or not all(type(page) is int and page > 0 for page in pages):
        raise SystemExit("글꼴 예외 증거에는 1-based affected_pages가 필요합니다.")
    if details.get("source_sha") != git_head_identifier(root):
        raise SystemExit("글꼴 예외 증거의 source_sha가 현재 head와 다릅니다.")
    for field, path in (("hwp_sha256", hwp), ("pdf_sha256", pdf)):
        if path is not None and details.get(field) != sha256_file(path):
            raise SystemExit(f"글꼴 예외 증거의 {field}가 실제 비교 입력과 다릅니다.")
    return {
        "path": safe_rel_str(root, resolved),
        "sha256": sha256_file(resolved),
        **{field: details[field] for field in (
            "font_issue_unresolvable", "layout_geometry_matched", "page_count_matched", "affected_pages"
        )},
    }


def select_source_page_paths(
    all_svg_paths: list[Path],
    all_tree_paths: list[Path],
    all_pdf_paths: list[Path],
    selected_pages: list[int] | None,
) -> list[tuple[int, Path, Path, Path]]:
    svg_paths = filter_paths_by_pages(all_svg_paths, selected_pages)
    tree_paths = filter_paths_by_pages(all_tree_paths, selected_pages)
    pdf_paths = filter_paths_by_pages(all_pdf_paths, selected_pages)
    singleton_page: int | None = None
    if not selected_pages and len(svg_paths) == len(tree_paths) == len(pdf_paths) == 1:
        # 전체 한 쪽을 내보내면 SVG 이름에는 문서번호가 남을 수 있다.
        # 실제 쪽 번호를 가진 트리와 PDF가 일치할 때 그 번호를 사용한다.
        tree_page = page_num(tree_paths[0])
        if tree_page == page_num(pdf_paths[0]):
            singleton_page = tree_page
    if selected_pages:
        selected_groups = {
            "svg": svg_paths,
            "render_tree": tree_paths,
            "pdf_png": pdf_paths,
        }
        all_groups = {
            "svg": all_svg_paths,
            "render_tree": all_tree_paths,
            "pdf_png": all_pdf_paths,
        }
        if use_singleton_page_fallback(selected_pages, all_groups, selected_groups):
            print(
                (
                    "Selected page singleton fallback: 산출물 파일명 숫자가 선택 페이지와 "
                    "다르지만 모든 비교 그룹이 단일 페이지라 1:1로 매칭합니다."
                ),
                flush=True,
            )
            svg_paths = all_svg_paths
            tree_paths = all_tree_paths
            pdf_paths = all_pdf_paths
            singleton_page = selected_pages[0]
        else:
            ensure_selected_pages_available(selected_pages, selected_groups)

    if not (len(svg_paths) == len(tree_paths) == len(pdf_paths)):
        raise SystemExit(
            "SVG, render tree, PDF raster의 선택 페이지 수가 일치하지 않습니다: "
            f"svg={len(svg_paths)}, tree={len(tree_paths)}, pdf={len(pdf_paths)}"
        )
    pages: list[tuple[int, Path, Path, Path]] = []
    seen: set[int] = set()
    for svg_path, tree_path, pdf_path in zip(svg_paths, tree_paths, pdf_paths):
        # 문서명 속 연도·문서번호 대신 확인한 실제/선택 쪽을
        # 짝짓기, 파일명과 측정 기록에 일관되게 사용한다.
        page = singleton_page if singleton_page is not None else page_num(svg_path)
        if page in seen:
            raise SystemExit(f"선택 페이지 번호가 중복되었습니다: {page}")
        seen.add(page)
        pages.append((page, svg_path, tree_path, pdf_path))
    return pages


def page_has_flag(page: dict[str, object], flag: str) -> bool:
    flags = page.get("flags")
    return isinstance(flags, list) and flag in flags


def visual_summary_for_pages(
    pages: list[dict[str, object]],
    metrics_path: Path,
    question_flow_path: Path,
) -> tuple[dict[str, object], list[dict[str, object]]]:
    flagged_pages = [page for page in pages if page_has_flag(page, "") or bool(page.get("flags"))]

    def flagged_numbers(flag: str) -> list[object]:
        return [page.get("page") for page in flagged_pages if page_has_flag(page, flag)]

    def separator_visible(page: dict[str, object]) -> bool:
        shape = page.get("endnote_shape_ui")
        return isinstance(shape, dict) and bool(shape.get("separator_visible"))

    def separator_selected(page: dict[str, object], side: str) -> bool:
        gap = page.get("endnote_separator_gap")
        if not isinstance(gap, dict):
            return False
        target = gap.get(side)
        return isinstance(target, dict) and bool(target.get("selected"))

    def no_separator_has_content(page: dict[str, object]) -> bool:
        value = page.get("endnote_no_separator_content_start")
        if not isinstance(value, dict):
            return False
        for side in ("rhwp", "pdf"):
            side_value = value.get(side)
            if isinstance(side_value, dict) and side_value.get("content_start_y") is not None:
                return True
        return False

    def paired_marker_gap(page: dict[str, object]) -> bool:
        value = page.get("between_notes_marker_gap")
        return isinstance(value, dict) and int(value.get("paired_gap_count", 0)) > 0

    summary = {
        "analyzed_pages": len(pages),
        "flagged_page_count": len(flagged_pages),
        "frame_overflow_pages": flagged_numbers("frame_overflow_pixels"),
        "content_bottom_drift_pages": flagged_numbers("content_bottom_drift"),
        "red_marker_drift_pages": flagged_numbers("red_marker_drift"),
        "question_marker_flow_drift_pages": flagged_numbers("question_marker_flow_drift"),
        "line_band_drift_pages": flagged_numbers("line_band_drift"),
        "column_line_band_drift_pages": flagged_numbers("column_line_band_drift"),
        "column_text_flow_collapse_pages": flagged_numbers("column_text_flow_collapse"),
        "large_ink_region_drift_pages": flagged_numbers("large_ink_region_drift"),
        "endnote_separator_gap_drift_pages": flagged_numbers("endnote_separator_gap_drift"),
        "endnote_separator_observed_pages": [
            page.get("page")
            for page in pages
            if separator_visible(page)
            and (separator_selected(page, "rhwp") or separator_selected(page, "pdf"))
        ],
        "endnote_separator_gap_pages": [
            page.get("page")
            for page in pages
            if isinstance(page.get("endnote_separator_gap"), dict)
            and page["endnote_separator_gap"].get("gap_delta_px") is not None
        ],
        "endnote_no_separator_content_pages": [
            page.get("page")
            for page in pages
            if not separator_visible(page) and no_separator_has_content(page)
        ],
        "between_notes_marker_gap_pages": [page.get("page") for page in pages if paired_marker_gap(page)],
        "equation_text_overlap_pages": flagged_numbers("equation_text_overlap"),
        "square_wrap_text_overlap_pages": flagged_numbers("square_wrap_text_overlap"),
        "deferred_square_picture_top_drift_pages": flagged_numbers("deferred_square_picture_top_drift"),
        "right_table_left_strip_text_deficit_pages": flagged_numbers(
            "right_table_left_strip_text_deficit"
        ),
        "question_title_text_overlap_pages": flagged_numbers("question_title_text_overlap"),
        "line_order_overlap_pages": flagged_numbers("line_order_overlap"),
        "render_tree_frame_tail_overflow_pages": flagged_numbers("render_tree_frame_tail_overflow"),
        "question_marker_drift_pages": flagged_numbers("question_marker_drift"),
        "legacy_glyph_visual_pages": flagged_numbers("legacy_glyph_visual_mismatch"),
        "metrics_json": str(metrics_path),
        "question_flow_json": str(question_flow_path),
    }
    return summary, flagged_pages


def update_root_summary(out_root: Path, manifest: dict[str, object]) -> None:
    summary_path = out_root / "summary.json"
    existing: list[object] = []
    if summary_path.exists():
        try:
            loaded = json.loads(summary_path.read_text(encoding="utf-8"))
            if isinstance(loaded, list):
                existing = loaded
        except (OSError, json.JSONDecodeError):
            pass
    key = manifest.get("key")
    next_items = [
        item for item in existing if not isinstance(item, dict) or item.get("key") != key
    ]
    next_items.append(manifest)
    write_json_atomic(summary_path, next_items)


def write_target_status(
    root: Path,
    out_root: Path,
    base: Path,
    target: Target,
    run_manifest: dict[str, object],
    all_svg_paths: list[Path],
    all_tree_paths: list[Path],
    all_pdf_paths: list[Path],
    compact_shapes: list[dict[str, object]],
    pdf_question_markers: list[dict[str, object]],
    pixel_diff_threshold: int,
    font_mismatch_evidence: dict[str, object] | None = None,
) -> dict[str, object]:
    completed = valid_page_manifests(base)
    completed_pages = sorted(completed)
    requested_pages = page_numbers_from_manifest(run_manifest.get("requested_pages"))
    missing_pages = sorted(set(requested_pages) - set(completed_pages))
    run_state = "complete" if requested_pages and not missing_pages else "incomplete"

    ordered_manifests = [completed[page] for page in completed_pages]
    compare_pages = [page_artifact_path(base, page, "compare") for page in ordered_manifests]
    overlay_pages = [page_artifact_path(base, page, "overlay") for page in ordered_manifests]
    review_pages = [page_artifact_path(base, page, "review") for page in ordered_manifests]
    overlay_metrics = [
        page.get("overlay_metrics")
        for page in ordered_manifests
        if isinstance(page.get("overlay_metrics"), dict)
    ]
    visual_pages = [
        page.get("visual_metrics")
        for page in ordered_manifests
        if isinstance(page.get("visual_metrics"), dict)
    ]
    overlay_summary = overlay_summary_for_metrics(overlay_metrics, pixel_diff_threshold)
    review_gate = pr_review_gate(
        overlay_metrics,
        expected_pages=requested_pages or completed_pages,
        font_mismatch_evidence=font_mismatch_evidence,
        document_page_counts=run_manifest.get("document_page_counts"),
    )
    overlay_metrics_path = base / "overlay" / "overlay_metrics.json"
    write_json_atomic(
        overlay_metrics_path,
        {"summary": overlay_summary, "pages": overlay_metrics},
    )

    analysis_dir = base / "analysis"
    metrics_path = analysis_dir / "metrics.json"
    flagged_path = analysis_dir / "flagged_pages.json"
    question_flow_path = analysis_dir / "question_flow.json"
    tree_paths = [page_artifact_path(base, page, "render_tree") for page in ordered_manifests]
    rhwp_pngs = [page_artifact_path(base, page, "rhwp_png") for page in ordered_manifests]
    question_markers = collect_render_tree_question_markers(
        tree_paths,
        rhwp_pngs,
        completed_pages,
    )
    question_drifts = build_question_marker_drifts(question_markers, pdf_question_markers)
    write_json_atomic(
        question_flow_path,
        {
            "rhwp_question_markers": question_markers,
            "pdf_question_markers": pdf_question_markers,
            "question_marker_drifts_by_page": question_drifts,
        },
    )
    write_json_atomic(metrics_path, visual_pages)
    visual_summary, flagged_pages = visual_summary_for_pages(
        visual_pages, metrics_path, question_flow_path
    )
    write_json_atomic(flagged_path, flagged_pages)

    contact = None
    overlay_contact = None
    review_contact = None
    if compare_pages:
        contact = make_contact_sheet(compare_pages, base / "contact_sheet.png")
        overlay_contact = make_contact_sheet(overlay_pages, base / "overlay_contact_sheet.png")
        review_contact = make_contact_sheet(review_pages, base / "review_contact_sheet.png")

    run_manifest["run_state"] = run_state
    write_json_atomic(run_manifest_path(base), run_manifest)
    manifest = {
        "key": target.key,
        "hwp": run_manifest["provenance"]["hwp"]["path"],
        "pdf": run_manifest["provenance"]["pdf"]["path"],
        "requested_pages": requested_pages,
        "completed_pages": completed_pages,
        "missing_pages": missing_pages,
        "run_state": run_state,
        "run_manifest": safe_rel_str(root, run_manifest_path(base)),
        "exported_svg_pages": len(all_svg_paths) if run_manifest["provenance"].get("raster_backend", "svg").startswith("svg") else 0,
        "exported_source_pages": len(all_svg_paths),
        "exported_render_tree_pages": len(all_tree_paths),
        "exported_pdf_pages": len(all_pdf_paths),
        "rasterized_svg_pages": len(completed_pages) if run_manifest["provenance"].get("raster_backend", "svg").startswith("svg") else 0,
        "rasterized_pdf_pages": len(all_pdf_paths),
        "svg_pages": len(completed_pages) if run_manifest["provenance"].get("raster_backend", "svg").startswith("svg") else 0,
        "render_tree_pages": len(completed_pages),
        "pdf_pages": len(completed_pages),
        "compare_pages": len(compare_pages),
        "overlay_pages": len(overlay_pages),
        "review_pages": len(review_pages),
        "pdf_question_markers": len(pdf_question_markers),
        "contact_sheet": safe_rel_str(root, contact) if contact else None,
        "overlay_contact_sheet": safe_rel_str(root, overlay_contact) if overlay_contact else None,
        "review_contact_sheet": safe_rel_str(root, review_contact) if review_contact else None,
        "analysis_dir": safe_rel_str(root, analysis_dir),
        "overlay_dir": safe_rel_str(root, base / "overlay"),
        "review_dir": safe_rel_str(root, base / "review"),
        "note_shape": compact_shapes,
        "note_shape_json": safe_rel_str(root, analysis_dir / "note_shape.json"),
        "overlay_metrics": overlay_summary,
        "overlay_metrics_json": safe_rel_str(root, overlay_metrics_path),
        "pr_review_gate": review_gate,
        "visual_metrics": visual_summary,
        "flagged_pages": flagged_pages,
    }
    native_metadata_path = base / "native-export.json"
    if native_metadata_path.exists():
        native_metadata = load_json_object(native_metadata_path, "Native export")
        manifest["native_document_pages"] = native_metadata["pageCount"]
        manifest["native_export_metadata"] = safe_rel_str(root, native_metadata_path)
    manifest["provenance"] = run_manifest["provenance"]
    write_json_atomic(base / "manifest.json", manifest)
    update_root_summary(out_root, manifest)
    return manifest


def render_target(
    root: Path,
    target: Target,
    out_root: Path,
    rhwp_bin: str,
    dpi: int,
    pixel_diff_threshold: int,
    selected_pages: list[int] | None,
    *,
    resume: bool,
    svg_rasterizer: str,
    wasm_pkg: Path | None = None,
    font_environment: Path | None = None,
    print_job_context: Path | None = None,
    print_bmp_full_color: bool = False,
    print_jpeg_full_color: bool = False,
    print_png_full_color: bool = False,
    observed_font_receipt: Path | None = None,
    embed_fonts: str | None = None,
    font_paths: list[Path] | None = None,
    font_mismatch_evidence: Path | None = None,
    silhouette_only: bool = False,
    excluded_regions: dict[int, list[tuple[int, int, int, int]]] | None = None,
    exclusion_evidence: dict[str, object] | None = None,
    linked_images: list[dict[str, str]] | None = None,
    compat: str = "2022",
    page_workers: int = 4,
    rasterizer: str = "svg",
) -> dict[str, object]:
    print(f"== {target.key} ==", flush=True)
    if dpi <= 0:
        raise SystemExit(f"DPI는 양수여야 합니다: {dpi}")
    if exclusion_evidence is not None:
        if dpi != 96 or not silhouette_only:
            raise SystemExit("연결 그림 제외는 96dpi 실루엣 전용입니다")
        for label, actual in (("source", root / target.hwp), ("pdf", root / target.pdf)):
            if sha256_file(actual) != exclusion_evidence[label]["sha256"]:
                raise SystemExit(f"연결 그림 제외 증거의 {label}가 실제 대상과 다릅니다")
        info = json.loads(run([rhwp_bin, "info", str(root / target.hwp), "--json"], cwd=root).stdout)
        if info.get("sections") != 1:
            raise SystemExit("연결 그림 제외는 구역 소유를 확인할 수 있는 단일 구역 문서만 지원합니다")
    hwp = resolve_input_path(root, target.hwp)
    pdf = resolve_input_path(root, target.pdf)
    if not hwp.exists():
        raise SystemExit(f"HWP 파일이 없습니다: {hwp}")
    if not pdf.exists():
        raise SystemExit(f"PDF 파일이 없습니다: {pdf}")
    font_mismatch_record = font_mismatch_evidence_record(root, font_mismatch_evidence, hwp=hwp, pdf=pdf)

    automatic_font_paths = not font_paths
    native_webfonts = None
    if rasterizer == "png" and wasm_pkg is None:
        try:
            from scripts import visual_sweep_native_webfonts
        except ModuleNotFoundError:
            import visual_sweep_native_webfonts
        try:
            if font_environment is not None:
                font_environment = resolve_input_path(root, font_environment)
            prepared = visual_sweep_native_webfonts.prepare(
                root, hwp, rhwp_bin, font_paths or default_sweep_font_paths(),
                font_environment, compat, dpi,
            )
        except (Exception, SystemExit) as error:
            failure = {"key": target.key, "run_state": "failed",
                       "pr_review_gate": {"status": "re_review_required",
                                          "reason": "native_webfont_preparation_failed"},
                       "error": str(error)}
            write_json_atomic(out_root / safe_target_key(target.key) / "manifest.json", failure)
            update_root_summary(out_root, failure)
            raise SystemExit(f"Native 웹폰트 준비 실패: {error}") from error
        font_paths = prepared["font_paths"]
        font_environment = prepared["font_environment"]
        native_webfonts = prepared["evidence"]

    base = out_root / safe_target_key(target.key)
    svg_dir = base / "svg"
    rhwp_png_dir = base / "rhwp_png"
    pdf_png_dir = base / "pdf_png"
    compare_dir = base / "compare"
    overlay_dir = base / "overlay"
    review_dir = base / "review"
    analysis_dir = base / "analysis"
    tree_dir = base / "render_tree"
    pdf_bbox_html = base / "pdf_bbox.html"
    if resume:
        base.mkdir(parents=True, exist_ok=True)
    else:
        # 기본 실행은 이 대상의 이전 산출물을 새 실행과 섞지 않는다.
        # --resume일 때만 이 디렉터리를 보존한다.
        clean_dir(base)
    directories = [svg_dir, rhwp_png_dir, pdf_png_dir, tree_dir, analysis_dir]
    if not silhouette_only:
        directories.extend([compare_dir, overlay_dir, review_dir, page_manifest_dir(base)])
    for directory in directories:
        directory.mkdir(parents=True, exist_ok=True)

    environment_args = ["--compat", compat]
    if print_bmp_full_color:
        environment_args.append("--print-bmp-full-color")
    if print_jpeg_full_color:
        environment_args.append("--print-jpeg-full-color")
    if print_png_full_color:
        environment_args.append("--print-png-full-color")
    rgb555_metadata = (reference_print_png_rgb555(root, pdf)
                       if rasterizer == "png" and not print_png_full_color else None)
    print_png_rgb555 = rgb555_metadata is not None
    if print_png_rgb555:
        environment_args.append("--print-png-rgb555")
    if font_environment is not None:
        font_environment = resolve_input_path(root, font_environment)
        environment_args.extend(["--font-environment", str(font_environment)])
    print_args = []
    if print_job_context is not None:
        print_job_context = resolve_input_path(root, print_job_context)
        print_args = ["--print-job-context", str(print_job_context)]
    provenance = sweep_provenance(root, hwp, pdf, rhwp_bin, svg_rasterizer)
    if print_job_context is not None:
        provenance["print_job_context"] = {
            "path": str(print_job_context), "sha256": sha256_file(print_job_context),
        }
    if native_webfonts is not None:
        provenance["native_webfont_fallback"] = native_webfonts
    png_module = None
    if rasterizer == "png":
        try:
            from scripts import visual_sweep_png as png_module
        except ModuleNotFoundError:
            import visual_sweep_png as png_module
        provenance["raster_backend"] = png_module.png_backend(wasm_pkg)
        provenance["png_exporter_sha256"] = sha256_file(Path(png_module.__file__))
        provenance["svg_rasterizer"] = None
    else:
        provenance["raster_backend"] = "svg-" + svg_rasterizer
    provenance["layout_generation"] = compat
    if print_bmp_full_color:
        provenance["print_bmp_full_color"] = True
    if print_jpeg_full_color:
        provenance["print_jpeg_full_color"] = True
    if print_png_full_color:
        provenance["print_png_full_color"] = True
    if rgb555_metadata is not None:
        provenance["print_png_rgb555"] = True
        provenance["print_png_rgb555_reference_metadata"] = rgb555_metadata
    if exclusion_evidence is not None:
        provenance["linked_image_exclusions"] = exclusion_evidence
    if linked_images:
        provenance["linked_images"] = linked_images
    if font_environment is not None:
        provenance["font_environment"] = {
            "path": str(font_environment),
            "sha256": hashlib.sha256(font_environment.read_bytes()).hexdigest(),
        }
    if observed_font_receipt is not None:
        if wasm_pkg is None or rasterizer != "png":
            raise SystemExit("실제 글꼴 관측은 WASM 직접 PNG 경로에만 적용할 수 있습니다.")
        observed_font_receipt = resolve_input_path(root, observed_font_receipt)
        provenance["observed_font_receipt"] = {
            "path": str(observed_font_receipt),
            "sha256": sha256_file(observed_font_receipt),
        }
    if wasm_pkg is not None:
        provenance["wasm"] = wasm_package_provenance(root, wasm_pkg, rasterizer)
    system_font_supply = False
    if png_module is not None and not font_paths:
        font_paths = default_sweep_font_paths()
        if wasm_pkg is not None and not font_paths:
            font_paths = linux_system_font_files()
            system_font_supply = bool(font_paths)
    font_args, font_supply = svg_font_export_options(
        root, "full" if png_module and font_paths else embed_fonts, font_paths or [],
        allow_files=png_module is not None,
    )
    if png_module is not None:
        font_supply["mode"] = "direct-font-programs"
        if automatic_font_paths and font_paths:
            font_supply["source"] = "RHWP_FONT_PATH" if os.environ.get("RHWP_FONT_PATH") else "automatic_local_and_web"
        if system_font_supply:
            font_supply["source"] = "system_fontconfig"
    provenance["font_supply"] = font_supply
    if wasm_pkg is not None and rasterizer == "svg":
        provenance["wasm"]["font_policy"] = "same-input native " + " ".join(font_args) + "; font-face CSS only"
    run_manifest = run_manifest_for_target(
        base,
        target,
        provenance,
        dpi,
        pixel_diff_threshold,
        font_mismatch_record,
        resume=resume,
    )

    note_shape_path = analysis_dir / "note_shape.json"
    if resume and note_shape_path.exists():
        note_shape = load_json_object(note_shape_path, "미주 모양")
    else:
        note_shape = load_note_shape(root, hwp, rhwp_bin, note_shape_path)
    compact_shapes = compact_note_shape(note_shape)
    if png_module is not None:
        try:
            if not (resume and png_module.png_export_has_pages(base, wasm_pkg is not None, selected_pages)):
                if wasm_pkg is not None:
                    png_module.export_wasm_png(sys.modules[__name__], root, hwp, wasm_pkg, base,
                                              selected_pages, font_paths or [], font_environment, compat,
                                              dpi, page_workers, observed_font_receipt,
                                              linked_images=linked_images or (exclusion_evidence.get("assets", []) if exclusion_evidence else None),
                                              print_png_rgb555=print_png_rgb555,
                                              print_bmp_full_color=print_bmp_full_color,
                                              print_jpeg_full_color=print_jpeg_full_color,
                                              print_png_full_color=print_png_full_color,
                                              print_job_context=print_job_context)
                else:
                    png_module.export_native_png(sys.modules[__name__], root, hwp, rhwp_bin, base,
                                                selected_pages, font_paths or [], [*environment_args, *print_args],
                                                dpi, page_workers)
        except (Exception, SystemExit):
            run_manifest['run_state'] = 'failed'
            write_json_atomic(run_manifest_path(base), run_manifest)
            failure = {'key': target.key, 'run_state': 'failed',
                       'pr_review_gate': {'status': 're_review_required', 'reason': 'raster_export_failed'}}
            write_json_atomic(base / 'manifest.json', failure)
            update_root_summary(out_root, failure)
            raise
    elif wasm_pkg is not None:
        if not wasm_export_has_pages(base, selected_pages):
            export_wasm_target(root, hwp, wasm_pkg, rhwp_bin, base, font_environment, font_args,
                               compat, selected_pages, print_job_context=print_job_context)
    else:
        export_native_target(root, hwp, rhwp_bin, base, selected_pages, font_args, environment_args,
                             print_args=print_args)

    all_svg_paths = sorted((rhwp_png_dir.glob("*.png") if png_module else svg_dir.glob("*.svg")), key=page_num)
    all_tree_paths = sorted(tree_dir.glob("*.json"), key=page_num)
    print(f"{rasterizer.upper()} export pages: {len(all_svg_paths)}", flush=True)
    if not all_svg_paths or not all_tree_paths:
        raise SystemExit("렌더 source 또는 render tree export 산출물이 없습니다.")

    # 네이티브·WASM과 새 실행·이어받기 모두 래스터·체크포인트 재사용 전에 검사한다.
    # 글꼴 불일치 예외도 손상된 글꼴 데이터의 검사를 우회하지 못한다.
    font_check_path = analysis_dir / "embedded_font_check.json"
    failure_reason = "invalid_embedded_font"
    try:
        if png_module is None:
            check_sweep_embedded_fonts(
                raster_paths_for_selected_pages(all_svg_paths, selected_pages),
                font_check_path,
                workers=page_workers,
            )
        # 일부 쪽만 캡처해도 문서 전체 쪽수의 차이는 숨기지 않는다.
        failure_reason = "unavailable_document_page_counts"
        metadata_path = base / ("wasm-export-complete.json" if wasm_pkg is not None else "native-export.json")
        document_counts = document_page_counts(root, pdf, metadata_path)
    except (SystemExit, subprocess.CalledProcessError):
        # 필수 증거를 확인하지 못하면 과거 passed 판정의 요약을 남기지 않는다.
        run_manifest["run_state"] = "failed"
        write_json_atomic(run_manifest_path(base), run_manifest)
        failure = {
            "key": target.key,
            "run_state": "failed",
            "embedded_font_check": str(font_check_path),
            "pr_review_gate": {"status": "re_review_required", "reason": failure_reason},
        }
        write_json_atomic(base / "manifest.json", failure)
        update_root_summary(out_root, failure)
        raise

    run_manifest["document_page_counts"] = document_counts
    write_json_atomic(run_manifest_path(base), run_manifest)

    pdf_prefix = pdf_png_dir / "pdf"
    if not resume and selected_pages is None:
        run(pdf_raster_commands(pdf, dpi, pdf_prefix, None)[0], cwd=root)
    else:
        existing_pdf_pages = {page_num(path) for path in pdf_png_dir.glob("*.png")}
        requested_pdf_pages = selected_pages or [page_num(path) for path in all_svg_paths]
        for page in requested_pdf_pages:
            if page not in existing_pdf_pages:
                run(pdf_raster_commands(pdf, dpi, pdf_prefix, [page])[0], cwd=root)
    if silhouette_only:
        all_pdf_pngs = sorted(pdf_png_dir.glob("*.png"), key=page_num)
        if exclusion_evidence is not None:
            selected_set = set(selected_pages) if selected_pages is not None else None
            regions = [entry for entry in exclusion_evidence["regions"]
                       if selected_set is None or entry["page"] in selected_set]
            validate_linked_image_regions(all_tree_paths, regions)
        sources = select_source_page_paths(
            all_svg_paths, all_tree_paths, all_pdf_pngs, selected_pages
        )
        pairs = []
        for page, _, _, pdf_path in rasterized_sources(
            root, sources, rhwp_png_dir, dpi / 96.0, "png" if png_module else svg_rasterizer, workers=page_workers
        ):
            pairs.append((page, rhwp_png_dir / f"rhwp_{page:03d}.png", pdf_path))
        manifest = write_silhouette_tsv(pairs, base, target.key, document_counts=document_counts, dpi=dpi,
                                        workers=page_workers, excluded_regions=excluded_regions,
                                        exclusion_evidence=exclusion_evidence,
                                        resume=resume and (base / "silhouette-metrics").is_dir())
        manifest["provenance"] = provenance
        manifest["exported_svg_pages"] = len(list(svg_dir.glob("*.svg")))
        manifest["exported_png_source_pages"] = len(all_svg_paths) if png_module else 0
        manifest["exported_render_tree_pages"] = len(all_tree_paths)
        manifest["exported_pdf_pages"] = len(all_pdf_pngs)
        write_json_atomic(base / "silhouette_manifest.json", manifest)
        update_root_summary(out_root, manifest)
        return manifest

    # PDF 텍스트 계층은 문항 표식 위치 차이의 후보 검출에만 사용한다.
    # 일부 구형 HWP의 PDF는 PUA 문자열 때문에 Poppler의 pdftotext가 중단되지만
    # 래스터 페이지는 유효한 시각 기준으로 남는다. 이런 경우에도 래스터의
    # 비교·겹침 경로는 유지하고 표식 분석만 생략한다.
    if pdf_bbox_html.exists():
        pdf_bbox_html.unlink()
    pdf_bbox_proc = run(
        ["pdftotext", "-bbox-layout", str(pdf), str(pdf_bbox_html)],
        cwd=root,
        allow_failure=True,
    )
    if pdf_bbox_proc.returncode != 0:
        if pdf_bbox_html.exists():
            pdf_bbox_html.unlink()
        print(
            "경고: pdftotext bbox 추출에 실패해 PDF 문항 marker 분석은 생략합니다 "
            f"(exit {pdf_bbox_proc.returncode}).",
            flush=True,
        )

    all_pdf_pngs = sorted(pdf_png_dir.glob("*.png"), key=page_num)
    source_pages = select_source_page_paths(
        all_svg_paths,
        all_tree_paths,
        all_pdf_pngs,
        selected_pages,
    )
    if not source_pages:
        raise SystemExit("선택한 페이지의 SVG/render tree/PDF 산출물이 없습니다.")
    requested_page_numbers = [page for page, _, _, _ in source_pages]
    if selected_pages:
        print(f"Selected pages: {selected_pages}", flush=True)
    run_manifest = record_requested_page_shard(base, run_manifest, requested_page_numbers)
    pdf_question_markers = extract_pdf_question_markers(pdf_bbox_html, all_pdf_pngs)
    # 첫 체크포인트 전에 미완료 요약을 남긴다. 이후 SIGTERM으로 종료돼도
    # 요청·완료·누락 상태가 함께 남아 시각 비교를 완료한 것처럼 보이지 않는다.
    write_target_status(
        root,
        out_root,
        base,
        target,
        run_manifest,
        all_svg_paths,
        all_tree_paths,
        all_pdf_pngs,
        compact_shapes,
        pdf_question_markers,
        pixel_diff_threshold,
        font_mismatch_record,
    )

    svg_zoom = dpi / 96.0
    completed = valid_page_manifests(base)
    for page in completed:
        print(f"resume: p{page:03d} checkpoint를 재사용합니다.", flush=True)
    pending = [source for source in source_pages if source[0] not in completed]
    # 단위 없는 SVG 크기는 CSS px(96dpi)다. 같은 확대율로 쪽마다 캡처·checkpoint한다.
    for page, svg_path, tree_path, pdf_path in rasterized_sources(
        root, pending, rhwp_png_dir, svg_zoom, "png" if png_module else svg_rasterizer, workers=page_workers
    ):
        png = rhwp_png_dir / f"rhwp_{page:03d}.png"
        capture_label = f"{target.key} (WASM)" if wasm_pkg is not None else target.key
        compare_pages = make_compares([png], [pdf_path], compare_dir, capture_label)
        if len(compare_pages) != 1:
            raise SystemExit(f"p{page:03d} compare 산출물을 만들지 못했습니다.")
        overlay_path = overlay_dir / f"overlay_{page:03d}.png"
        overlay_metrics = make_overlay_page(
            png,
            pdf_path,
            overlay_path,
            capture_label,
            page - 1,
            pixel_diff_threshold=pixel_diff_threshold,
        )
        review_pages = make_review_panels(
            compare_pages,
            [overlay_path],
            [overlay_metrics],
            review_dir,
        )
        if len(review_pages) != 1:
            raise SystemExit(f"p{page:03d} review 산출물을 만들지 못했습니다.")
        page_markers = collect_render_tree_question_markers([tree_path], [png], [page])
        question_drifts = build_question_marker_drifts(
            page_markers, pdf_question_markers
        ).get(page, [])
        visual_metrics = analyze_page(
            png,
            pdf_path,
            None if png_module else svg_path,
            tree_path,
            analysis_dir,
            target.key,
            page - 1,
            question_drifts,
            first_endnote_shape(compact_shapes),
            pixel_diff_threshold,
        )
        analysis_path = analysis_dir / f"page_{page:03d}.json"
        write_json_atomic(analysis_path, visual_metrics)
        page_manifest = {
            "schema_version": VISUAL_SWEEP_PAGE_SCHEMA_VERSION,
            "page": page,
            "artifacts": {
                "source": relative_artifact(base, svg_path),
                "svg": None if png_module else relative_artifact(base, svg_path),
                "render_tree": relative_artifact(base, tree_path),
                "rhwp_png": relative_artifact(base, png),
                "pdf_png": relative_artifact(base, pdf_path),
                "compare": relative_artifact(base, compare_pages[0]),
                "overlay": relative_artifact(base, overlay_path),
                "review": relative_artifact(base, review_pages[0]),
                "analysis": relative_artifact(base, analysis_path),
            },
            "overlay_metrics": overlay_metrics,
            "visual_metrics": visual_metrics,
        }
        # 위 산출물이 모두 성공한 뒤에만 이 쪽을 완료로 공개한다.
        write_json_atomic(page_manifest_dir(base) / f"page-{page:03d}.json", page_manifest)
        completed[page] = page_manifest
        write_target_status(
            root,
            out_root,
            base,
            target,
            run_manifest,
            all_svg_paths,
            all_tree_paths,
            all_pdf_pngs,
            compact_shapes,
            pdf_question_markers,
            pixel_diff_threshold,
            font_mismatch_record,
        )

    manifest = write_target_status(
        root,
        out_root,
        base,
        target,
        run_manifest,
        all_svg_paths,
        all_tree_paths,
        all_pdf_pngs,
        compact_shapes,
        pdf_question_markers,
        pixel_diff_threshold,
        font_mismatch_record,
    )
    print(
        f"Raster PNG pages: rhwp={len(valid_page_manifests(base))}, pdf={len(all_pdf_pngs)}",
        flush=True,
    )
    return manifest


def is_content_pixel(pixel: tuple[int, int, int]) -> bool:
    r, g, b = pixel
    if r >= 244 and g >= 244 and b >= 244:
        return False
    return min(r, g, b) < 232 or max(r, g, b) - min(r, g, b) > 24


def subpixel_tolerant_content_match_details(
    rhwp: Image.Image, pdf: Image.Image, *, radius_px: int = 2
) -> dict[str, object]:
    """작은 래스터 변환 오프셋을 허용해 내용 실루엣을 비교한다.

    엄격한 잉크 지표는 색상·픽셀 차이의 검토 기준으로 남긴다. 이 값은
    안티앨리어싱·서브픽셀 차이를 구분해 보여 주는 보조 지표다."""
    if radius_px < 0:
        raise ValueError("radius_px must be non-negative")
    rhwp, pdf = padded_pair(rhwp, pdf)
    # 8비트 RGB에서 채널차>24이면 최소 채널은230 이하이므로,
    # 기존 is_content_pixel의 내용 픽셀 판정은 최소 채널<232와 정확히 같다.
    # PIL 연산으로 같은 마스크를 만들며 임계값이나 비교 영역은 바꾸지 않는다.
    def content_mask(image: Image.Image) -> Image.Image:
        r, g, b = image.split()
        minimum = ImageChops.darker(ImageChops.darker(r, g), b)
        return minimum.point([255 if value < 232 else 0 for value in range(256)])

    rhwp_mask = content_mask(rhwp)
    pdf_mask = content_mask(pdf)
    if radius_px:
        kernel = radius_px * 2 + 1
        rhwp_near = rhwp_mask.filter(ImageFilter.MaxFilter(kernel))
        pdf_near = pdf_mask.filter(ImageFilter.MaxFilter(kernel))
    else:
        rhwp_near = rhwp_mask
        pdf_near = pdf_mask

    content_union = ImageChops.lighter(rhwp_mask, pdf_mask).histogram()[255]
    unresolved_mask = ImageChops.lighter(
        ImageChops.subtract(rhwp_mask, pdf_near),
        ImageChops.subtract(pdf_mask, rhwp_near),
    )
    raw_mismatched = unresolved_mask.histogram()[255]
    mismatched = raw_mismatched
    # 이진화 경계의 양쪽에 걸친 유사한 유색 픽셀도 같은 위치에 내용이 있다.
    # 진짜 흰 배경은 제외하므로 옅은 그림의 누락을 색상 허용치로 숨기지 않는다.
    rhwp_channels, pdf_channels = rhwp.split(), pdf.split()
    rhwp_min = ImageChops.darker(ImageChops.darker(*rhwp_channels[:2]), rhwp_channels[2])
    pdf_min = ImageChops.darker(ImageChops.darker(*pdf_channels[:2]), pdf_channels[2])
    visible = ImageChops.multiply(
        rhwp_min.point([255 if value < 244 else 0 for value in range(256)]),
        pdf_min.point([255 if value < 244 else 0 for value in range(256)]),
    )
    delta_channels = [ImageChops.difference(a, b) for a, b in zip(rhwp_channels, pdf_channels)]
    max_delta = ImageChops.lighter(ImageChops.lighter(*delta_channels[:2]), delta_channels[2])
    similar = max_delta.point([
        255 if value <= DEFAULT_PIXEL_DIFF_THRESHOLD else 0 for value in range(256)
    ])
    boundary_disagreement = ImageChops.difference(rhwp_mask, pdf_mask)
    same_position_support = ImageChops.multiply(
        boundary_disagreement, ImageChops.multiply(visible, similar)
    )
    reconciled = ImageChops.multiply(unresolved_mask, same_position_support).histogram()[255]
    mismatched -= reconciled
    details = {
        "silhouette_method": SILHOUETTE_METHOD,
        "silhouette_raw_match_percent": round((1.0 - raw_mismatched / content_union) * 100.0, 5)
        if content_union else 100.0,
        "silhouette_raw_unmatched_pixels": raw_mismatched,
        "silhouette_boundary_reconciled_pixels": reconciled,
        "silhouette_color_tolerance": DEFAULT_PIXEL_DIFF_THRESHOLD,
        "silhouette_content_union_pixels": content_union,
        "tolerant_content_match_percent": round((1.0 - mismatched / content_union) * 100.0, 5)
        if content_union else 100.0,
    }
    return details


def subpixel_tolerant_content_match_percent(
    rhwp: Image.Image, pdf: Image.Image, *, radius_px: int = 2
) -> float:
    """공통 실루엣 계산 결과의 일치율만 반환한다."""
    return float(subpixel_tolerant_content_match_details(
        rhwp, pdf, radius_px=radius_px
    )["tolerant_content_match_percent"])


def is_dark_pixel(pixel: tuple[int, int, int]) -> bool:
    r, g, b = pixel
    return r < 110 and g < 110 and b < 110


def is_frame_line_pixel(pixel: tuple[int, int, int]) -> bool:
    r, g, b = pixel
    # rsvg-convert가 0.5px 테두리 선을 회색 안티앨리어싱 픽셀로 내보내는 경우가 있다.
    return max(r, g, b) < 210 and max(r, g, b) - min(r, g, b) <= 12


def is_red_marker_pixel(pixel: tuple[int, int, int]) -> bool:
    r, g, b = pixel
    return r > 170 and g < 120 and b < 120 and r - max(g, b) > 45


def is_horizontal_rule_pixel(pixel: tuple[int, int, int]) -> bool:
    r, g, b = pixel
    if r >= 244 and g >= 244 and b >= 244:
        return False
    if is_red_marker_pixel(pixel):
        return False
    if r < 130 and g < 130 and b < 130:
        return True
    if g > 120 and r < 150 and b < 150 and g - max(r, b) > 20:
        return True
    return max(r, g, b) < 220 and max(r, g, b) - min(r, g, b) <= 18


def detect_frame(image: Image.Image) -> tuple[int, int, int, int]:
    rgb = page_rgb(image)
    w, h = rgb.size
    px = rgb.load()

    row_counts = []
    for y in range(h):
        count = 0
        for x in range(w):
            if is_frame_line_pixel(px[x, y]):
                count += 1
        row_counts.append(count)

    col_counts = []
    for x in range(w):
        count = 0
        for y in range(h):
            if is_frame_line_pixel(px[x, y]):
                count += 1
        col_counts.append(count)

    top_candidates = [
        (count, y)
        for y, count in enumerate(row_counts[: max(1, h // 3)])
        if y > h * 0.03 and count > w * 0.45
    ]
    bottom_candidates = [
        (count, y)
        for y, count in enumerate(row_counts[int(h * 0.60) :], start=int(h * 0.60))
        if count > w * FRAME_BOTTOM_RULE_MIN_COVERAGE
    ]
    left_candidates = [
        (count, x)
        for x, count in enumerate(col_counts[: max(1, w // 3)])
        if x > w * 0.02 and count > h * 0.45
    ]
    right_candidates = [
        (count, x)
        for x, count in enumerate(col_counts[int(w * 0.60) :], start=int(w * 0.60))
        if count > h * 0.45
    ]

    top = max(top_candidates)[1] if top_candidates else round(h * 0.067)
    bottom = max(bottom_candidates, key=lambda item: item[1])[1] if bottom_candidates else round(h * 0.977)
    if bottom < h * FRAME_BOTTOM_CANDIDATE_MIN_PAGE_FRACTION:
        bottom = round(h * 0.977)
    left = max(left_candidates)[1] if left_candidates else round(w * 0.033)
    right = max(right_candidates)[1] if right_candidates else round(w * 0.967)
    return left, top, right, bottom


def frames_are_interior_decorations(
    rhwp: Image.Image,
    rhwp_frame: tuple[int, int, int, int],
    pdf: Image.Image,
    pdf_frame: tuple[int, int, int, int],
) -> bool:
    """감지한 양쪽 아래 선이 각각 물리 페이지 내부에 있는지 확인한다.

    detect_frame은 두드러진 선을 찾으므로 용지 가장자리 대신 본문이나 장식 테두리를
    찾을 수 있다. 선 아래 텍스트가 있다는 사실만으로 페이지 넘침이 되지는 않는다.
    원 측정값은 보존하되 양쪽에 충분한 용지 여백이 있으면 테두리 넘침 실패로 분류하지 않는다."""
    rhwp_bottom_margin = rhwp.height - 1 - rhwp_frame[3]
    pdf_bottom_margin = pdf.height - 1 - pdf_frame[3]
    return (
        rhwp_bottom_margin >= FRAME_INTERIOR_DECORATION_MIN_BOTTOM_MARGIN_PX
        and pdf_bottom_margin >= FRAME_INTERIOR_DECORATION_MIN_BOTTOM_MARGIN_PX
    )


def horizontal_rule_candidates(
    image: Image.Image,
    *,
    frame: tuple[int, int, int, int],
    expected_length_px: float | None = None,
) -> list[dict[str, float]]:
    rgb = page_rgb(image)
    px = rgb.load()
    left, top, right, bottom = frame
    frame_w = right - left
    if expected_length_px is not None and expected_length_px > 0.0:
        min_len = max(ENDNOTE_SEPARATOR_MIN_RUN_PX, int(expected_length_px * 0.55))
        max_len = max(min_len, int(expected_length_px * 1.35))
    else:
        min_len = ENDNOTE_SEPARATOR_MIN_RUN_PX
        max_len = max(min_len, int(frame_w * 0.58))
    raw_runs: list[dict[str, float]] = []
    y_start = max(0, top + 8)
    y_end = min(rgb.height - 1, bottom - 8)
    x_start = max(0, left + 4)
    x_end = min(rgb.width - 1, right - 4)

    for y in range(y_start, y_end + 1):
        x = x_start
        while x <= x_end:
            while x <= x_end and not is_horizontal_rule_pixel(px[x, y]):
                x += 1
            run_start = x
            while x <= x_end and is_horizontal_rule_pixel(px[x, y]):
                x += 1
            run_end = x - 1
            length = run_end - run_start + 1
            if min_len <= length <= max_len:
                raw_runs.append(
                    {
                        "x0": float(run_start),
                        "x1": float(run_end),
                        "y0": float(y),
                        "y1": float(y),
                        "length": float(length),
                    }
                )

    merged: list[dict[str, float]] = []
    for run in raw_runs:
        if (
            merged
            and run["y0"] - merged[-1]["y1"] <= 2
            and min(run["x1"], merged[-1]["x1"]) - max(run["x0"], merged[-1]["x0"]) >= min_len * 0.5
        ):
            band = merged[-1]
            band["x0"] = min(band["x0"], run["x0"])
            band["x1"] = max(band["x1"], run["x1"])
            band["y1"] = max(band["y1"], run["y1"])
            band["length"] = max(band["length"], run["length"])
        else:
            merged.append(dict(run))

    for band in merged:
        band["cy"] = round((band["y0"] + band["y1"]) / 2.0, 1)
        band["gap_height"] = round(band["y1"] - band["y0"] + 1.0, 1)
    return merged


def first_band_below(bands: list[dict[str, float]], y: float) -> dict[str, float] | None:
    for band in bands:
        if band["y0"] > y:
            return band
    return None


def endnote_separator_gap_measure(
    image: Image.Image,
    *,
    frame: tuple[int, int, int, int],
    expected_separator: bool,
    expected_length_px: float | None = None,
    candidates_override: list[dict[str, float]] | None = None,
    anchor_y: float | None = None,
) -> dict[str, object]:
    candidates = []
    if expected_separator:
        candidates = (
            candidates_override
            if candidates_override is not None
            else horizontal_rule_candidates(
                image,
                frame=frame,
                expected_length_px=expected_length_px,
            )
        )
    content_bands = row_bands(
        image,
        frame=frame,
        predicate=is_content_pixel,
        min_pixels_per_row=8,
        gap=2,
    )
    red_bands = row_bands(
        image,
        frame=frame,
        predicate=is_red_marker_pixel,
        min_pixels_per_row=3,
        gap=2,
    )
    if not expected_separator:
        return {
            "expected_separator": False,
            "candidate_count": len(candidates),
            "selected": None,
            "gap_px": None,
            "first_content_y": None,
            "first_marker_y": None,
            "candidates": [
                {key: round(value, 1) for key, value in candidate.items()}
                for candidate in candidates[-4:]
            ],
        }

    scored: list[tuple[float, dict[str, object]]] = []
    for candidate in candidates:
        if anchor_y is not None and abs(candidate["cy"] - anchor_y) > 90.0:
            continue
        content = first_band_below(content_bands, candidate["y1"] + 2.0)
        marker = first_band_below(red_bands, candidate["y1"] + 2.0)
        if content is None:
            continue
        marker_gap = marker["y0"] - candidate["y1"] if marker else None
        if marker_gap is None or marker_gap < 0 or marker_gap > 220:
            continue
        note_top_y = marker["y0"] if marker is not None else content["y0"]
        content_gap = note_top_y - candidate["y1"]
        # 첫 미주 표식 바로 위의 선을 우선한다. 같은 거리라면 더 아래쪽 후보가 구분선일 가능성이 높다.
        length_score = 0.0
        if expected_length_px is not None and expected_length_px > 0.0:
            length_score = abs(candidate["length"] - expected_length_px) * 0.05
        anchor_score = abs(candidate["cy"] - anchor_y) * 0.2 if anchor_y is not None else 0.0
        score = marker_gap + length_score + anchor_score - candidate["y1"] * 0.001
        scored.append(
            (
                score,
                {
                    "candidate": candidate,
                    "content": content,
                    "marker": marker,
                    "note_top_y": note_top_y,
                    "gap_px": content_gap,
                    "marker_gap_px": marker_gap,
                },
            )
        )

    if not scored:
        return {
            "expected_separator": True,
            "candidate_count": len(candidates),
            "selected": None,
            "gap_px": None,
            "first_content_y": None,
            "first_marker_y": None,
            "candidates": [
                {key: round(value, 1) for key, value in candidate.items()}
                for candidate in candidates[-6:]
            ],
        }

    selected = min(scored, key=lambda item: item[0])[1]
    candidate = selected["candidate"]
    content = selected["content"]
    marker = selected["marker"]
    assert isinstance(candidate, dict)
    assert isinstance(content, dict)
    assert isinstance(marker, dict)
    return {
        "expected_separator": True,
        "candidate_count": len(candidates),
        "selected": {key: round(float(value), 1) for key, value in candidate.items()},
        "gap_px": round(float(selected["gap_px"]), 1),
        "marker_gap_px": round(float(selected["marker_gap_px"]), 1),
        "first_content_y": round(float(selected["note_top_y"]), 1),
        "first_marker_y": round(float(marker["y0"]), 1),
        "candidates": [
            {key: round(value, 1) for key, value in candidate.items()}
            for candidate in candidates[-6:]
        ],
    }


def lower_note_content_start(
    content_bands: list[dict[str, float]],
    red_bands: list[dict[str, float]],
    frame: tuple[int, int, int, int],
) -> dict[str, object]:
    left, top, right, bottom = frame
    lower_y = top + (bottom - top) * 0.45
    lower_content = [band for band in content_bands if band["y0"] >= lower_y]
    lower_red = [band for band in red_bands if band["y0"] >= lower_y]
    first_content = lower_content[0] if lower_content else None
    first_marker = lower_red[0] if lower_red else None
    start_candidates = [
        float(band["y0"])
        for band in (first_content, first_marker)
        if isinstance(band, dict)
    ]
    return {
        "frame_bottom_y": bottom,
        "content_band_count": len(content_bands),
        "marker_count": len(red_bands),
        "first_lower_content_y": round(float(first_content["y0"]), 1)
        if first_content is not None
        else None,
        "first_lower_marker_y": round(float(first_marker["y0"]), 1)
        if first_marker is not None
        else None,
        "content_start_y": round(min(start_candidates), 1) if start_candidates else None,
        "bottom_content_y": round(float(content_bands[-1]["y1"]), 1)
        if content_bands
        else None,
        "frame_width_px": right - left,
    }


def content_bounds(
    image: Image.Image,
    *,
    x_min: int,
    x_max: int,
    y_min: int,
    y_max: int,
) -> tuple[int, int, int, int, int] | None:
    rgb = page_rgb(image)
    w, h = rgb.size
    px = rgb.load()
    x_min = max(0, x_min)
    x_max = min(w - 1, x_max)
    y_min = max(0, y_min)
    y_max = min(h - 1, y_max)
    found = False
    min_x = w
    min_y = h
    max_x = -1
    max_y = -1
    count = 0
    for y in range(y_min, y_max + 1):
        for x in range(x_min, x_max + 1):
            if is_content_pixel(px[x, y]):
                found = True
                count += 1
                min_x = min(min_x, x)
                min_y = min(min_y, y)
                max_x = max(max_x, x)
                max_y = max(max_y, y)
    if not found:
        return None
    return min_x, min_y, max_x, max_y, count


def row_bands(
    image: Image.Image,
    *,
    frame: tuple[int, int, int, int],
    predicate,
    min_pixels_per_row: int,
    gap: int = 2,
) -> list[dict[str, float]]:
    rgb = page_rgb(image)
    px = rgb.load()
    left, top, right, bottom = frame
    rows: list[tuple[int, int, int, int]] = []
    for y in range(max(0, top + 2), min(rgb.height, bottom - 1)):
        xs = [x for x in range(max(0, left + 2), min(rgb.width, right - 1)) if predicate(px[x, y])]
        if len(xs) >= min_pixels_per_row:
            rows.append((y, min(xs), max(xs), len(xs)))
    bands: list[dict[str, float]] = []
    for y, min_x, max_x, count in rows:
        if not bands or y - bands[-1]["y1"] > gap:
            bands.append({"y0": y, "y1": y, "x0": min_x, "x1": max_x, "pixels": count})
        else:
            band = bands[-1]
            band["y1"] = y
            band["x0"] = min(band["x0"], min_x)
            band["x1"] = max(band["x1"], max_x)
            band["pixels"] += count
    for band in bands:
        band["cy"] = (band["y0"] + band["y1"]) / 2.0
    return bands


def cluster_marker_bands(
    bands: list[dict[str, float]],
    *,
    max_gap_px: int = RED_MARKER_CLUSTER_GAP_PX,
) -> list[dict[str, float]]:
    clusters: list[dict[str, float]] = []
    for band in bands:
        if not clusters or band["y0"] - clusters[-1]["y1"] > max_gap_px:
            clusters.append(dict(band))
            continue
        cluster = clusters[-1]
        cluster["y1"] = max(cluster["y1"], band["y1"])
        cluster["x0"] = min(cluster["x0"], band["x0"])
        cluster["x1"] = max(cluster["x1"], band["x1"])
        cluster["pixels"] += band["pixels"]
        cluster["cy"] = (cluster["y0"] + cluster["y1"]) / 2.0
    return clusters


def marker_text_bands(bands: list[dict[str, float]]) -> list[dict[str, float]]:
    filtered: list[dict[str, float]] = []
    for band in bands:
        height = band["y1"] - band["y0"] + 1.0
        if (
            RED_MARKER_TEXT_MIN_HEIGHT_PX <= height <= RED_MARKER_TEXT_MAX_HEIGHT_PX
            and band["pixels"] >= RED_MARKER_TEXT_MIN_PIXELS
        ):
            filtered.append(band)
    return filtered


def column_marker_text_bands(
    image: Image.Image,
    frame: tuple[int, int, int, int],
) -> list[dict[str, float]]:
    left, top, right, bottom = frame
    mid = int(round((left + right) / 2.0))
    markers: list[dict[str, float]] = []
    for column, (x0, x1) in enumerate(((left, mid), (mid, right))):
        if x1 - x0 < 24:
            continue
        raw = row_bands(
            image,
            frame=(x0, top, x1, bottom),
            predicate=is_red_marker_pixel,
            min_pixels_per_row=3,
            gap=2,
        )
        for band in marker_text_bands(cluster_marker_bands(raw)):
            item = dict(band)
            item["column"] = column
            markers.append(item)
    return markers


def compare_ordered_y(
    rhwp_bands: list[dict[str, float]],
    pdf_bands: list[dict[str, float]],
) -> dict[str, float | int | None]:
    count = min(len(rhwp_bands), len(pdf_bands))
    if count == 0:
        return {
            "rhwp_count": len(rhwp_bands),
            "pdf_count": len(pdf_bands),
            "paired": 0,
            "max_abs_delta_px": None,
            "mean_abs_delta_px": None,
        }
    deltas = [rhwp_bands[i]["cy"] - pdf_bands[i]["cy"] for i in range(count)]
    abs_deltas = [abs(delta) for delta in deltas]
    sorted_abs = sorted(abs_deltas)
    p90_index = min(len(sorted_abs) - 1, max(0, int(len(sorted_abs) * 0.9) - 1))
    return {
        "rhwp_count": len(rhwp_bands),
        "pdf_count": len(pdf_bands),
        "paired": count,
        "max_abs_delta_px": round(max(abs_deltas), 1),
        "p90_abs_delta_px": round(sorted_abs[p90_index], 1),
        "mean_abs_delta_px": round(sum(abs_deltas) / len(abs_deltas), 1),
    }

def column_frame(frame: tuple[int, int, int, int], column: int) -> tuple[int, int, int, int]:
    left, top, right, bottom = frame
    mid = (left + right) // 2
    if column == 0:
        return left, top, max(left, mid - 2), bottom
    return min(right, mid + 2), top, right, bottom


def mask_content_regions(
    image: Image.Image,
    rectangles: list[tuple[int, int, int, int]],
) -> Image.Image:
    """지정된 영역을 흰색으로 지운 복사본을 반환한다.

    단 흐름 신호는 떠 있는 그림 주위의 재조판도 검출하도록 래스터의 줄 띠를 측정한다.
    가운데 정렬 표의 빽빽한 괘선과 셀 텍스트는 문단의 기준선이 아니다.
    그 신호에서는 해당 표 영역만 가린다. 외부 연결 그림 제외 비교에서도 명시된
    양쪽 영역을 가린다. 원 래스터는 변경하지 않는다."""
    if not rectangles:
        return image
    masked = image.copy()
    draw = ImageDraw.Draw(masked)
    for left, top, right, bottom in rectangles:
        if right <= left or bottom <= top:
            continue
        draw.rectangle((left, top, right - 1, bottom - 1), fill="white")
    return masked


def column_line_band_drifts(
    rhwp: Image.Image,
    pdf: Image.Image,
    rhwp_frame: tuple[int, int, int, int],
    pdf_frame: tuple[int, int, int, int],
    *,
    rhwp_mask_rectangles: list[tuple[int, int, int, int]] | None = None,
    pdf_mask_rectangles: list[tuple[int, int, int, int]] | None = None,
) -> list[dict[str, object]]:
    rhwp_for_flow = mask_content_regions(rhwp, rhwp_mask_rectangles or [])
    pdf_for_flow = mask_content_regions(pdf, pdf_mask_rectangles or [])
    drifts: list[dict[str, object]] = []
    for column in (0, 1):
        rhwp_column_frame = column_frame(rhwp_frame, column)
        pdf_column_frame = column_frame(pdf_frame, column)
        rhwp_bands = row_bands(
            rhwp_for_flow,
            frame=rhwp_column_frame,
            predicate=is_content_pixel,
            min_pixels_per_row=8,
            gap=2,
        )
        pdf_bands = row_bands(
            pdf_for_flow,
            frame=pdf_column_frame,
            predicate=is_content_pixel,
            min_pixels_per_row=8,
            gap=2,
        )
        drift = compare_ordered_y(rhwp_bands, pdf_bands)
        drifts.append(
            {
                "column": column,
                "rhwp_frame": list(rhwp_column_frame),
                "pdf_frame": list(pdf_column_frame),
                "drift": drift,
                "rhwp_first_band": rhwp_bands[0] if rhwp_bands else None,
                "rhwp_last_band": rhwp_bands[-1] if rhwp_bands else None,
                "pdf_first_band": pdf_bands[0] if pdf_bands else None,
                "pdf_last_band": pdf_bands[-1] if pdf_bands else None,
            }
        )
    return drifts


def column_line_band_drift_candidates(drifts: list[dict[str, object]]) -> list[dict[str, object]]:
    candidates: list[dict[str, object]] = []
    for item in drifts:
        drift = item.get("drift")
        if not isinstance(drift, dict):
            continue
        mean = drift.get("mean_abs_delta_px")
        p90 = drift.get("p90_abs_delta_px")
        if not isinstance(mean, (int, float)) or not isinstance(p90, (int, float)):
            continue
        if mean >= COLUMN_LINE_DRIFT_MEAN_LIMIT_PX and p90 >= COLUMN_LINE_DRIFT_P90_LIMIT_PX:
            candidates.append(item)
    return candidates


def column_text_flow_collapse_candidates(
    drifts: list[dict[str, object]],
    *,
    has_reflowing_float: bool = True,
) -> list[dict[str, object]]:
    """신뢰도가 높은 단별 텍스트 흐름 붕괴 후보를 반환한다.

    일반적인 글꼴·래스터 차이는 여러 기준선을 조금씩 옮길 수 있다.
    이 규칙은 같은 단의 줄 띠 개수도 크게 달라져야 발동한다. Square/Tight/Through 그림
    옆에서 텍스트가 좁은 세로 띠로 재조판되는 실패 등을 검출한다. 한 단짜리 목차의
    오른쪽 쪽 번호 열은 비슷해 보이지만 흐름을 바꾸는 떠 있는 객체가 없으므로 이 강한
    후보로 분류하지 않는다. 검토 후보이며 자동 통과·실패 판정은 아니다."""
    if not has_reflowing_float:
        return []

    candidates: list[dict[str, object]] = []
    for item in drifts:
        drift = item.get("drift")
        if not isinstance(drift, dict):
            continue
        rhwp_count = drift.get("rhwp_count")
        pdf_count = drift.get("pdf_count")
        mean = drift.get("mean_abs_delta_px")
        p90 = drift.get("p90_abs_delta_px")
        if not all(isinstance(value, (int, float)) for value in (rhwp_count, pdf_count, mean, p90)):
            continue
        band_count_delta = abs(int(rhwp_count) - int(pdf_count))
        if (
            band_count_delta >= COLUMN_TEXT_FLOW_COLLAPSE_MIN_BAND_COUNT_DELTA
            and float(mean) >= COLUMN_TEXT_FLOW_COLLAPSE_MEAN_DRIFT_LIMIT_PX
            and float(p90) >= COLUMN_TEXT_FLOW_COLLAPSE_P90_DRIFT_LIMIT_PX
        ):
            candidate = dict(item)
            candidate["band_count_delta"] = band_count_delta
            candidate["reason"] = "column_line_count_and_y_flow_diverge"
            candidates.append(candidate)
    return candidates


def render_tree_has_reflowing_text_flow_float(tree: dict[str, object]) -> bool:
    """인접 본문의 가용 폭을 줄일 수 있는 떠 있는 객체가 해당 쪽에 있는지 확인한다.

    column_line_band_drifts는 래스터를 항상 두 절반으로 나눈다. 한 단짜리 페이지에서도
    떠 있는 객체 옆의 좁은 흐름을 감지하지만 목차의 쪽 번호 열을 가짜 둘째 단으로 볼 수 있다.
    렌더 트리의 textWrap 값이 실제 배치 모드를 나타내므로 본문을 재조판할 수 있는
    모드의 그림이 해당 쪽에 있을 때만 흐름 붕괴 검출을 활성화한다."""
    reflowing_wraps = {"Square", "Tight", "Through"}

    def walk(node: object) -> bool:
        if not isinstance(node, dict):
            return False
        if (
            node.get("type") == "Image"
            and node.get("textWrap") in reflowing_wraps
        ):
            return True
        children = node.get("children")
        return isinstance(children, list) and any(walk(child) for child in children)

    return walk(tree)


def compare_adjacent_marker_gaps(
    rhwp_bands: list[dict[str, float]],
    pdf_bands: list[dict[str, float]],
    *,
    expected_between_notes_mm: object,
) -> dict[str, object]:
    def marker_y_by_column(bands: list[dict[str, float]]) -> list[list[float]]:
        columns = sorted(
            {int(band.get("column", 0)) for band in bands if isinstance(band, dict)}
        )
        if not columns:
            columns = [0]
        return [
            [
                round(float(band["cy"]), 1)
                for band in bands
                if int(band.get("column", 0)) == column
            ]
            for column in columns
        ]

    rhwp_y_by_column = marker_y_by_column(rhwp_bands)
    pdf_y_by_column = marker_y_by_column(pdf_bands)
    rhwp_y = [y for column in rhwp_y_by_column for y in column]
    pdf_y = [y for column in pdf_y_by_column for y in column]
    rhwp_gaps = [
        round(column[index + 1] - column[index], 1)
        for column in rhwp_y_by_column
        for index in range(max(0, len(column) - 1))
    ]
    pdf_gaps = [
        round(column[index + 1] - column[index], 1)
        for column in pdf_y_by_column
        for index in range(max(0, len(column) - 1))
    ]
    paired = min(len(rhwp_gaps), len(pdf_gaps))
    pairs = [
        {
            "prev_index": index,
            "next_index": index + 1,
            "rhwp_gap_px": rhwp_gaps[index],
            "pdf_gap_px": pdf_gaps[index],
            "delta_px": round(rhwp_gaps[index] - pdf_gaps[index], 1),
        }
        for index in range(paired)
    ]
    abs_deltas = [abs(float(pair["delta_px"])) for pair in pairs]
    expected_between_notes_px = mm_to_px(expected_between_notes_mm)
    return {
        "expected_between_notes_mm": expected_between_notes_mm
        if isinstance(expected_between_notes_mm, (int, float))
        else None,
        "expected_between_notes_px": round(expected_between_notes_px, 1)
        if expected_between_notes_px is not None
        else None,
        "rhwp_marker_count": len(rhwp_y),
        "pdf_marker_count": len(pdf_y),
        "paired_gap_count": paired,
        "max_abs_delta_px": round(max(abs_deltas), 1) if abs_deltas else None,
        "mean_abs_delta_px": round(sum(abs_deltas) / len(abs_deltas), 1)
        if abs_deltas
        else None,
        "rhwp_marker_y": rhwp_y,
        "pdf_marker_y": pdf_y,
        "rhwp_marker_y_by_column": rhwp_y_by_column,
        "pdf_marker_y_by_column": pdf_y_by_column,
        "rhwp_gaps_px": rhwp_gaps,
        "pdf_gaps_px": pdf_gaps,
        "pairs": pairs,
    }


def is_question_marker_flow_drift(
    red_drift: dict[str, float | int | None],
    line_drift: dict[str, float | int | None],
    large_region_drift: dict[str, object],
    *,
    has_question_marker_drift: bool = True,
) -> bool:
    """문항 표식이 쪽·단의 흐름 자체를 다르게 따르는 강한 후보인지 판정한다."""
    # 유색 차트와 SmartArt도 래스터만 보는 빨강·잉크 규칙을 만족할 수 있다.
    # 의미를 확인하려면 렌더 트리와 PDF 사이에서도
    # 해당 쪽의 ``문N`` 표식 위치 차이가 있어야 한다.
    if not has_question_marker_drift:
        return False

    rhwp_count = int(red_drift.get("rhwp_count") or 0)
    pdf_count = int(red_drift.get("pdf_count") or 0)
    count_delta = abs(rhwp_count - pdf_count)
    red_max = red_drift.get("max_abs_delta_px")
    line_mean = line_drift.get("mean_abs_delta_px")
    line_p90 = line_drift.get("p90_abs_delta_px")
    large_max = large_region_drift.get("max_abs_delta_px")
    large_count_delta = abs(
        int(large_region_drift.get("rhwp_count") or 0)
        - int(large_region_drift.get("pdf_count") or 0)
    )
    if count_delta < QUESTION_MARKER_FLOW_COUNT_DELTA_LIMIT:
        return False

    line_is_structural = (
        isinstance(line_mean, (int, float))
        and (
            line_mean >= QUESTION_MARKER_FLOW_LINE_MEAN_PX
            or (
                isinstance(line_p90, (int, float))
                and line_p90 >= LINE_BAND_DRIFT_P90_LIMIT_PX
            )
        )
    )
    large_is_structural = large_count_delta >= QUESTION_MARKER_COUNT_DELTA_LIMIT or (
        isinstance(large_max, (int, float))
        and large_max >= QUESTION_MARKER_FLOW_LARGE_DRIFT_PX
    )
    red_is_structural = count_delta >= QUESTION_MARKER_COUNT_DELTA_LIMIT or (
        isinstance(red_max, (int, float))
        and red_max >= QUESTION_MARKER_FLOW_MAX_DRIFT_PX
    )
    if (
        count_delta >= QUESTION_MARKER_COUNT_DELTA_LIMIT
        and isinstance(red_max, (int, float))
        and red_max < QUESTION_MARKER_FLOW_SMALL_RED_MAX_PX
        and not line_is_structural
    ):
        return False

    return red_is_structural and (line_is_structural or large_is_structural)


def large_ink_regions(
    image: Image.Image,
    *,
    frame: tuple[int, int, int, int],
) -> list[dict[str, float]]:
    left, top, right, bottom = frame
    tile = LARGE_INK_TILE_SIZE
    pixels = image.load()
    marked: set[tuple[int, int]] = set()
    grid_w = max(0, (right - left + tile - 1) // tile)
    grid_h = max(0, (bottom - top + tile - 1) // tile)

    for gy in range(grid_h):
        y0 = top + gy * tile
        y1 = min(bottom, y0 + tile)
        for gx in range(grid_w):
            x0 = left + gx * tile
            x1 = min(right, x0 + tile)
            count = 0
            for y in range(y0, y1):
                for x in range(x0, x1):
                    if is_content_pixel(pixels[x, y]):
                        count += 1
                        if count >= LARGE_INK_TILE_MIN_PIXELS:
                            marked.add((gx, gy))
                            break
                if (gx, gy) in marked:
                    break

    regions: list[dict[str, float]] = []
    seen: set[tuple[int, int]] = set()
    for start in sorted(marked, key=lambda item: (item[1], item[0])):
        if start in seen:
            continue
        stack = [start]
        seen.add(start)
        xs: list[int] = []
        ys: list[int] = []
        while stack:
            gx, gy = stack.pop()
            xs.append(gx)
            ys.append(gy)
            for nx, ny in ((gx - 1, gy), (gx + 1, gy), (gx, gy - 1), (gx, gy + 1)):
                neighbor = (nx, ny)
                if neighbor in marked and neighbor not in seen:
                    seen.add(neighbor)
                    stack.append(neighbor)

        x0 = left + min(xs) * tile
        y0 = top + min(ys) * tile
        x1 = min(right, left + (max(xs) + 1) * tile)
        y1 = min(bottom, top + (max(ys) + 1) * tile)
        width = float(x1 - x0)
        height = float(y1 - y0)
        frame_width = float(right - left)
        frame_height = float(bottom - top)
        if width < LARGE_INK_REGION_MIN_WIDTH_PX or height < LARGE_INK_REGION_MIN_HEIGHT_PX:
            continue
        if width >= frame_width * 0.85 and height >= frame_height * 0.80:
            continue
        if y1 <= top + 90:
            continue
        regions.append(
            {
                "x0": float(x0),
                "y0": float(y0),
                "x1": float(x1),
                "y1": float(y1),
                "w": width,
                "h": height,
                "cy": float((y0 + y1) / 2.0),
                "tiles": float(len(xs)),
            }
        )
    return regions


def compare_large_ink_regions(
    rhwp_regions: list[dict[str, float]],
    pdf_regions: list[dict[str, float]],
) -> dict[str, object]:
    count = min(len(rhwp_regions), len(pdf_regions))
    if count == 0:
        return {
            "rhwp_count": len(rhwp_regions),
            "pdf_count": len(pdf_regions),
            "paired": 0,
            "max_abs_delta_px": None,
            "mean_abs_delta_px": None,
            "rhwp_regions": rhwp_regions[:8],
            "pdf_regions": pdf_regions[:8],
        }

    deltas = [rhwp_regions[index]["cy"] - pdf_regions[index]["cy"] for index in range(count)]
    abs_deltas = [abs(delta) for delta in deltas]
    return {
        "rhwp_count": len(rhwp_regions),
        "pdf_count": len(pdf_regions),
        "paired": count,
        "deltas_px": [round(delta, 1) for delta in deltas],
        "max_abs_delta_px": round(max(abs_deltas), 1),
        "mean_abs_delta_px": round(sum(abs_deltas) / len(abs_deltas), 1),
        "rhwp_regions": [
            {key: round(value, 1) for key, value in region.items()}
            for region in rhwp_regions[:8]
        ],
        "pdf_regions": [
            {key: round(value, 1) for key, value in region.items()}
            for region in pdf_regions[:8]
        ],
    }


def bbox_overlap_ratio(a: tuple[float, float, float, float], b: tuple[float, float, float, float]) -> float:
    ax, ay, aw, ah = a
    bx, by, bw, bh = b
    x0 = max(ax, bx)
    y0 = max(ay, by)
    x1 = min(ax + aw, bx + bw)
    y1 = min(ay + ah, by + bh)
    if x1 <= x0 or y1 <= y0:
        return 0.0
    area = (x1 - x0) * (y1 - y0)
    return area / max(1.0, min(aw * ah, bw * bh))


def bbox_overlap_size(
    a: tuple[float, float, float, float],
    b: tuple[float, float, float, float],
) -> tuple[float, float]:
    ax, ay, aw, ah = a
    bx, by, bw, bh = b
    width = max(0.0, min(ax + aw, bx + bw) - max(ax, bx))
    height = max(0.0, min(ay + ah, by + bh) - max(ay, by))
    return width, height


def interval_overlap_ratio(a0: float, a1: float, b0: float, b1: float) -> float:
    overlap = min(a1, b1) - max(a0, b0)
    if overlap <= 0.0:
        return 0.0
    return overlap / max(1.0, min(a1 - a0, b1 - b0))


def bbox_x_overlap_ratio(a: tuple[float, float, float, float], b: tuple[float, float, float, float]) -> float:
    ax, _, aw, _ = a
    bx, _, bw, _ = b
    return interval_overlap_ratio(ax, ax + aw, bx, bx + bw)


def bbox_y_overlap_ratio(a: tuple[float, float, float, float], b: tuple[float, float, float, float]) -> float:
    _, ay, _, ah = a
    _, by, _, bh = b
    return interval_overlap_ratio(ay, ay + ah, by, by + bh)


def text_run_ink_bbox(box: tuple[float, float, float, float]) -> tuple[float, float, float, float]:
    x, y, w, h = box
    return (x, y, w, min(h, TEXT_RUN_INK_HEIGHT_LIMIT_PX))


def point_in_bbox(
    x: int,
    y: int,
    box: tuple[float, float, float, float],
    pad: float = 0.0,
) -> bool:
    bx, by, bw, bh = box
    return bx - pad <= x <= bx + bw + pad and by - pad <= y <= by + bh + pad


def image_ink_bbox(
    image: Image.Image | None,
    box: tuple[float, float, float, float],
    *,
    exclude_boxes: list[tuple[float, float, float, float]] | None = None,
) -> tuple[float, float, float, float] | None:
    if image is None:
        return None
    x, y, w, h = box
    left = max(0, int(x))
    top = max(0, int(y))
    right = min(image.width - 1, int(x + w + 0.999))
    bottom = min(image.height - 1, int(y + h + 0.999))
    if left > right or top > bottom:
        return None
    excludes = exclude_boxes or []
    min_x = min_y = 10**9
    max_x = max_y = -1
    pixels = image.load()
    for py in range(top, bottom + 1):
        for px in range(left, right + 1):
            if any(point_in_bbox(px, py, exclude, pad=1.0) for exclude in excludes):
                continue
            if is_content_pixel(pixels[px, py]):
                min_x = min(min_x, px)
                min_y = min(min_y, py)
                max_x = max(max_x, px)
                max_y = max(max_y, py)
    if max_x < min_x or max_y < min_y:
        return None
    return (float(min_x), float(min_y), float(max_x - min_x + 1), float(max_y - min_y + 1))


def path_parent_and_index(path: str) -> tuple[str, int] | None:
    if "/" not in path:
        return None
    parent, _, index_text = path.rpartition("/")
    try:
        return parent, int(index_text)
    except ValueError:
        return None


def is_adjacent_flow_equation_overlap(
    equation: dict[str, object],
    text_run: dict[str, object],
    overlap_px: float,
) -> bool:
    if overlap_px > EQUATION_FLOW_LINE_OVERLAP_TOLERANCE_PX:
        return False
    eq_line_path = equation.get("line_path")
    text_line_path = text_run.get("line_path")
    if not isinstance(eq_line_path, str) or not isinstance(text_line_path, str):
        return False
    eq_parent = path_parent_and_index(eq_line_path)
    text_parent = path_parent_and_index(text_line_path)
    if eq_parent is None or text_parent is None:
        return False
    if eq_parent[0] != text_parent[0] or eq_parent[1] != text_parent[1] + 1:
        return False
    eq_box = equation.get("bbox")
    text_box = text_run.get("bbox")
    if not isinstance(eq_box, tuple) or not isinstance(text_box, tuple):
        return False
    return eq_box[1] >= text_box[1]


def path_segments(path: object) -> list[str]:
    if not isinstance(path, str):
        return []
    return path.split("/")


def render_tree_sibling_box(
    node_boxes: dict[str, tuple[float, float, float, float]],
    segments: list[str],
    depth: int,
) -> tuple[str, tuple[float, float, float, float]] | None:
    if depth >= len(segments):
        return None
    sibling_path = "/".join(segments[: depth + 1])
    sibling_box = node_boxes.get(sibling_path)
    if sibling_box is None:
        return None
    return sibling_path, sibling_box


def is_column_sibling_boundary_false_positive(
    equation: dict[str, object],
    text_run: dict[str, object],
    node_boxes: dict[str, tuple[float, float, float, float]],
) -> bool:
    eq_segments = path_segments(equation.get("path"))
    text_segments = path_segments(text_run.get("path"))
    if len(eq_segments) < 4 or len(text_segments) < 4:
        return False
    common_len = 0
    for eq_part, text_part in zip(eq_segments, text_segments):
        if eq_part != text_part:
            break
        common_len += 1
    if common_len == 0 or common_len >= min(len(eq_segments), len(text_segments)):
        return False
    parent_path = "/".join(eq_segments[:common_len])
    parent_box = node_boxes.get(parent_path)
    eq_sibling = render_tree_sibling_box(node_boxes, eq_segments, common_len)
    text_sibling = render_tree_sibling_box(node_boxes, text_segments, common_len)
    if parent_box is None or eq_sibling is None or text_sibling is None:
        return False
    _, eq_col_box = eq_sibling
    _, text_col_box = text_sibling
    parent_h = parent_box[3]
    if parent_h <= 0.0:
        return False
    looks_like_columns = (
        eq_col_box[3] >= parent_h * 0.6
        and text_col_box[3] >= parent_h * 0.6
        and eq_col_box[2] >= 100.0
        and text_col_box[2] >= 100.0
        and abs(eq_col_box[1] - text_col_box[1]) <= 2.0
        and abs(eq_col_box[3] - text_col_box[3]) <= max(2.0, parent_h * 0.05)
    )
    if not looks_like_columns or eq_col_box[0] >= text_col_box[0]:
        return False
    eq_box = equation.get("bbox")
    text_box = text_run.get("bbox")
    if not isinstance(eq_box, tuple) or not isinstance(text_box, tuple):
        return False
    text_starts_column = abs(text_box[0] - text_col_box[0]) <= 2.0
    equation_bbox_crosses_boundary = eq_box[0] + eq_box[2] > text_col_box[0]
    return text_starts_column and equation_bbox_crosses_boundary


def render_tree_bbox(node: dict[str, object]) -> tuple[float, float, float, float] | None:
    bbox = node.get("bbox")
    if not isinstance(bbox, dict):
        return None
    try:
        x = float(bbox["x"])
        y = float(bbox["y"])
        w = float(bbox["w"])
        h = float(bbox["h"])
    except (KeyError, TypeError, ValueError):
        return None
    if w <= 0.0 or h <= 0.0:
        return None
    return x, y, w, h


def legacy_glyph_codepoints(text: str) -> list[str]:
    """화면에 표시되는 옛자모·PUA 코드포인트를 일정한 표시 순서로 반환한다.

    렌더 트리의 TextRun은 모델 오프셋용 원문과 실제 표시용 displayText를 함께 가질 수 있다.
    실제 표시값이 있으면 호출자가 이를 전달해야 한다. 이미 표시용으로 변환한 옛 제품명은
    남은 옛 글리프 후보가 아니다. 일반 글꼴의 래스터 차이 때문에 모든 텍스트가 후보가
    되지 않도록 검출 범위를 옛 문자 영역으로 제한한다."""

    codepoints: list[str] = []
    for char in text:
        codepoint = ord(char)
        is_old_hangul = (
            0x1100 <= codepoint <= 0x11FF
            or 0xA960 <= codepoint <= 0xA97F
            or 0xD7B0 <= codepoint <= 0xD7FF
        )
        is_private_use = 0xE000 <= codepoint <= 0xF8FF
        if (is_old_hangul or is_private_use) and f"U+{codepoint:04X}" not in codepoints:
            codepoints.append(f"U+{codepoint:04X}")
    return codepoints


def render_tree_visual_text(node: dict[str, object]) -> str | None:
    """렌더 트리의 TextRun이 실제로 그리는 텍스트를 반환한다.

    text는 모델·오프셋의 원문이다. displayText는 필드 표식, PUA 확장, 옛 제품명 글리프
    관례 등 명시적인 표시 변환 결과이므로 시각 비교의 의미 검사에서 우선 사용한다."""

    display_text = node.get("displayText")
    if isinstance(display_text, str):
        return display_text
    text = node.get("text")
    return text if isinstance(text, str) else None


def raster_bbox_for_render_tree_bbox(
    page_tree: dict[str, object],
    bbox: tuple[float, float, float, float],
    image: Image.Image,
) -> list[int] | None:
    page_bbox = render_tree_bbox(page_tree)
    if page_bbox is None:
        return None
    _, _, page_width, page_height = page_bbox
    if page_width <= 0.0 or page_height <= 0.0:
        return None
    x, y, width, height = bbox
    scale_x = image.width / page_width
    scale_y = image.height / page_height
    left = max(0, int(x * scale_x) - 2)
    top = max(0, int(y * scale_y) - 2)
    right = min(image.width, int((x + width) * scale_x + 0.9999) + 2)
    bottom = min(image.height, int((y + height) * scale_y + 0.9999) + 2)
    if right <= left or bottom <= top:
        return None
    return [left, top, right - left, bottom - top]


def render_tree_body_table_masks(
    page_tree: dict[str, object] | None,
    image: Image.Image,
) -> list[tuple[int, int, int, int]]:
    """문단 흐름 신호를 위해 본문 표의 상자를 이미지 좌표로 투영한다.

    표 자체의 셀과 괘선을 좌우 문단의 단으로 오인하지 않아야 한다.
    단 흐름 검출은 Body 영역만 검사하므로 머리말·꼬리말·각주 표는 의도적으로 제외한다."""
    if page_tree is None:
        return []
    masks: list[tuple[int, int, int, int]] = []

    def visit(node: dict[str, object], region: str = "outside") -> None:
        node_type = node.get("type")
        if node_type in {"Body", "FootnoteArea", "Footer", "Header"}:
            region = str(node_type)
        if region == "Body" and node_type == "Table":
            bbox = render_tree_bbox(node)
            if bbox is not None:
                raster = raster_bbox_for_render_tree_bbox(page_tree, bbox, image)
                if raster is not None:
                    left, top, width, height = raster
                    masks.append((left, top, left + width, top + height))
            # 자식 셀 텍스트는 같은 표에 속하므로 중복 추가하지 않는다.
            return
        children = node.get("children")
        if isinstance(children, list):
            for child in children:
                if isinstance(child, dict):
                    visit(child, region)

    visit(page_tree)
    return masks


def render_tree_right_table_left_strip_text_deficit_candidates(
    page_tree: dict[str, object] | None,
    rhwp_image: Image.Image,
    pdf_image: Image.Image,
) -> list[dict[str, object]]:
    """오른쪽 표 옆에서 PDF에는 글자가 있지만 rhwp에서는 빈 띠를 찾는다.

    글자취급이 아닌 HWPX Square 표의 감싸기 모드는 렌더 트리에 드러나지 않는다.
    뒤 문단의 앞부분이 누락돼도 트리는 표의 실제 사각형을 제공한다. 본문 왼쪽 끝부터
    오른쪽 표까지의 띠가 rhwp에서는 거의 비어 있지만 한컴 PDF에는 여러 줄의 잉크가 남는다.
    이 실패는 겹침이 없어서 줄 겹침·넘침 검사로 검출하지 못하므로 이를 보완한다.

    래스터를 근거로 한 후보 신호만 반환한다. 단독 오른쪽 정렬 표는 양쪽 띠가 모두 비어
    있으므로 제외한다. 글꼴 기준선 차이만으로 글자 띠의 잉크가 PDF 대비 15%까지 줄지는 않는다."""
    if page_tree is None:
        return []

    body: dict[str, object] | None = None
    tables: list[dict[str, object]] = []

    def visit(node: dict[str, object], region: str = "outside") -> None:
        nonlocal body
        node_type = node.get("type")
        if node_type in {"Body", "FootnoteArea", "Footer", "Header"}:
            region = str(node_type)
        if node_type == "Body" and body is None:
            body = node
        if region == "Body" and node_type == "Table":
            # 중첩 표의 셀은 소유자인 최상위 표에 속하므로
            # 별도의 가짜 왼쪽 띠를 만들지 않아야 한다.
            tables.append(node)
            return
        children = node.get("children")
        if isinstance(children, list):
            for child in children:
                if isinstance(child, dict):
                    visit(child, region)

    visit(page_tree)
    if body is None:
        return []
    body_bbox = render_tree_bbox(body)
    if body_bbox is None:
        return []
    body_x, body_y, body_width, body_height = body_bbox
    body_right = body_x + body_width
    body_bottom = body_y + body_height

    rhwp_gray = rhwp_image.convert("L")
    pdf_gray = pdf_image.convert("L")

    def ink_stats(image: Image.Image, raster_bbox: list[int]) -> tuple[int, float]:
        left, top, width, height = raster_bbox
        histogram = image.crop((left, top, left + width, top + height)).histogram()
        ink = sum(histogram[:232])
        return ink, ink / max(1, width * height)

    candidates: list[dict[str, object]] = []
    for table in tables:
        table_bbox = render_tree_bbox(table)
        if table_bbox is None:
            continue
        table_x, table_y, table_width, table_height = table_bbox
        if (
            table_width <= 0.0
            or table_height <= 0.0
            or table_x <= body_x
            or table_y + table_height <= body_y
            or table_y >= body_bottom
            or table_x >= body_right
        ):
            continue
        strip_bbox = (
            body_x,
            max(body_y, table_y),
            min(table_x, body_right) - body_x,
            min(table_y + table_height, body_bottom) - max(body_y, table_y),
        )
        rhwp_strip = raster_bbox_for_render_tree_bbox(page_tree, strip_bbox, rhwp_image)
        pdf_strip = raster_bbox_for_render_tree_bbox(page_tree, strip_bbox, pdf_image)
        if rhwp_strip is None or pdf_strip is None:
            continue
        if (
            rhwp_strip[2] < RIGHT_TABLE_LEFT_STRIP_MIN_WIDTH_PX
            or rhwp_strip[3] < RIGHT_TABLE_LEFT_STRIP_MIN_HEIGHT_PX
            or pdf_strip[2] < RIGHT_TABLE_LEFT_STRIP_MIN_WIDTH_PX
            or pdf_strip[3] < RIGHT_TABLE_LEFT_STRIP_MIN_HEIGHT_PX
        ):
            continue
        rhwp_ink, rhwp_density = ink_stats(rhwp_gray, rhwp_strip)
        pdf_ink, pdf_density = ink_stats(pdf_gray, pdf_strip)
        if (
            pdf_density < RIGHT_TABLE_LEFT_STRIP_MIN_PDF_INK_DENSITY
            or rhwp_ink > pdf_ink * RIGHT_TABLE_LEFT_STRIP_MAX_RHWP_TO_PDF_INK_RATIO
        ):
            continue
        candidates.append(
            {
                "pi": table.get("pi"),
                "ci": table.get("ci"),
                "table_bbox": [round(value, 1) for value in table_bbox],
                "left_strip_bbox": [round(value, 1) for value in rhwp_strip],
                "pdf_ink_pixels": pdf_ink,
                "rhwp_ink_pixels": rhwp_ink,
                "pdf_ink_density": round(pdf_density, 4),
                "rhwp_ink_density": round(rhwp_density, 4),
                "rhwp_to_pdf_ink_ratio": round(rhwp_ink / max(1, pdf_ink), 4),
            }
        )
    candidates.sort(
        key=lambda item: float(item["rhwp_to_pdf_ink_ratio"])
    )
    return candidates[:20]


def render_tree_body_raster_frame(
    page_tree: dict[str, object] | None,
    image: Image.Image,
) -> tuple[int, int, int, int] | None:
    """트리에 본문 경계가 있으면 래스터 좌표로 반환한다.

    명시적인 용지 테두리가 없는 쪽의 넓은 표 괘선을 일반 래스터 감지기가 페이지 위쪽으로
    오인할 수 있다. 텍스트 흐름 대조는 실제 Body 경계 상자를 우선한다.
    이 정보가 없는 기존 문서는 일반 대체 경로를 계속 사용한다."""
    if page_tree is None:
        return None

    def visit(node: dict[str, object]) -> tuple[float, float, float, float] | None:
        if node.get("type") == "Body":
            return render_tree_bbox(node)
        children = node.get("children")
        if isinstance(children, list):
            for child in children:
                if isinstance(child, dict):
                    found = visit(child)
                    if found is not None:
                        return found
        return None

    body_bbox = visit(page_tree)
    if body_bbox is None:
        return None
    raster = raster_bbox_for_render_tree_bbox(page_tree, body_bbox, image)
    if raster is None:
        return None
    left, top, width, height = raster
    return left, top, left + width, top + height


def ink_match_in_bbox(
    rhwp: Image.Image,
    pdf: Image.Image,
    bbox: list[int],
    *,
    pixel_diff_threshold: int,
) -> dict[str, object]:
    """렌더 트리의 TextRun 경계 상자 하나에서 시각 잉크 일치율을 측정한다."""

    left, top, width, height = bbox
    right = min(rhwp.width, left + width)
    bottom = min(rhwp.height, top + height)
    rhwp_pixels = rhwp.load()
    pdf_pixels = pdf.load()
    ink_union_pixels = 0
    ink_diff_pixels = 0
    for y in range(top, bottom):
        for x in range(left, right):
            rhwp_pixel = rhwp_pixels[x, y]
            pdf_pixel = pdf_pixels[x, y]
            if not (is_content_pixel(rhwp_pixel) or is_content_pixel(pdf_pixel)):
                continue
            ink_union_pixels += 1
            if max(abs(rhwp_pixel[index] - pdf_pixel[index]) for index in range(3)) > pixel_diff_threshold:
                ink_diff_pixels += 1
    ink_match_percent = (
        (1.0 - ink_diff_pixels / ink_union_pixels) * 100.0
        if ink_union_pixels
        else None
    )
    return {
        "ink_union_pixels": ink_union_pixels,
        "ink_diff_pixels": ink_diff_pixels,
        "ink_match_percent": round(ink_match_percent, 5) if ink_match_percent is not None else None,
    }


def render_tree_legacy_glyph_visual_candidates(
    page_tree: dict[str, object] | None,
    rhwp_image: Image.Image,
    pdf_image: Image.Image,
    *,
    pixel_diff_threshold: int,
) -> list[dict[str, object]]:
    """국소 PDF/SVG 잉크가 크게 다른 옛 글리프의 TextRun을 찾는다.

    통과·실패 단정이 아닌 검토 후보를 반환한다. 기준 출력은 전용 글리프나 제품명 관례를
    사용할 수 있지만 원본 중간 표현은 보존해야 한다. 구조 차이가 없어도 실제 글리프가
    뚜렷하게 다른 경우를 추가로 검출한다."""

    if page_tree is None:
        return []
    rhwp, pdf = padded_pair(rhwp_image, pdf_image)
    candidates: list[dict[str, object]] = []

    def visit(node: dict[str, object], path: str) -> None:
        bbox = render_tree_bbox(node)
        source_text = node.get("text")
        visual_text = render_tree_visual_text(node)
        if node.get("type") == "TextRun" and isinstance(visual_text, str) and bbox is not None:
            codepoints = legacy_glyph_codepoints(visual_text)
            raster_bbox = raster_bbox_for_render_tree_bbox(page_tree, bbox, rhwp)
            if codepoints and raster_bbox is not None:
                metrics = ink_match_in_bbox(
                    rhwp,
                    pdf,
                    raster_bbox,
                    pixel_diff_threshold=pixel_diff_threshold,
                )
                match = metrics["ink_match_percent"]
                if (
                    metrics["ink_union_pixels"] >= LEGACY_GLYPH_MIN_INK_PIXELS
                    and isinstance(match, (int, float))
                    and match <= LEGACY_GLYPH_MAX_INK_MATCH_PERCENT
                ):
                    candidates.append(
                        {
                            "path": path,
                            "pi": node.get("pi"),
                            "text": visual_text[:96],
                            "source_text": source_text[:96]
                            if isinstance(source_text, str) and source_text != visual_text
                            else None,
                            "codepoints": codepoints,
                            "render_tree_bbox": [round(value, 1) for value in bbox],
                            "bbox": raster_bbox,
                            **metrics,
                        }
                    )
        children = node.get("children")
        if isinstance(children, list):
            for index, child in enumerate(children):
                if isinstance(child, dict):
                    visit(child, f"{path}/{index}")

    visit(page_tree, "root")
    candidates.sort(
        key=lambda item: (
            float(item.get("ink_match_percent") or 100.0),
            -int(item.get("ink_union_pixels") or 0),
        )
    )
    return candidates[:20]


def load_render_tree(tree_path: Path) -> dict[str, object] | None:
    if not tree_path.exists():
        return None
    try:
        tree = json.loads(tree_path.read_text(encoding="utf-8"))
    except (json.JSONDecodeError, OSError):
        return None
    if isinstance(tree, dict) and isinstance(tree.get("tree"), dict):
        tree = tree["tree"]
    if not isinstance(tree, dict):
        return None
    return tree


@lru_cache(maxsize=1)
def fidelity_compare_layout_module() -> object:
    """규칙을 복제하지 않고 정본 조판 검출기를 불러온다.

    visual_sweep.py는 fidelity_compare --layout-ledger에 필요한 렌더 트리를 이미 갖고 있다.
    같은 검출기를 재사용하여 빠른 충실도 검사에서 찾은 Square/Tight/Through 그림과 본문
    겹침 후보가 Visual Sweep의 flagged=0 결과로 묻히지 않도록 한다."""
    module_path = (
        Path(__file__).resolve().parents[1]
        / "tools"
        / "fidelity_compare"
        / "fidelity_compare.py"
    )
    spec = importlib.util.spec_from_file_location("rhwp_fidelity_compare_layout", module_path)
    if spec is None or spec.loader is None:
        raise RuntimeError(f"fidelity layout detector를 불러올 수 없습니다: {module_path}")
    module = importlib.util.module_from_spec(spec)
    sys.modules[spec.name] = module
    try:
        spec.loader.exec_module(module)
    except Exception:
        sys.modules.pop(spec.name, None)
        raise
    return module


def render_tree_square_wrap_text_overlap_candidates(
    tree: dict[str, object] | None,
) -> list[dict[str, object]]:
    """정본의 Square/Tight/Through 겹침·가장자리 간격 후보를 반환한다."""
    if (
        tree is None
        or tree.get("type") != "Page"
        or not isinstance(tree.get("children"), list)
    ):
        # 충실도 연계 검사는 실패를 감추지 않아야 한다. 누락·손상된 렌더 트리를
        # 빈 후보 목록으로 취급하면 잘못 내보낸 결과가 근거 없는
        # ``flagged=0`` 판정으로 바뀐다.
        raise RuntimeError("fidelity Square-wrap 검출에 유효한 render tree가 필요합니다")
    module = fidelity_compare_layout_module()
    detector = getattr(module, "square_wrap_text_overlap_candidates", None)
    if not callable(detector):
        raise RuntimeError("fidelity layout detector에 square_wrap_text_overlap 후보 함수가 없습니다")
    raw_candidates = detector(tree)
    if not isinstance(raw_candidates, list) or not all(
        isinstance(candidate, dict) for candidate in raw_candidates
    ):
        raise RuntimeError("fidelity Square-wrap 후보 형식이 올바르지 않습니다")
    return raw_candidates


def render_tree_deferred_square_picture_top_drift_candidates(
    tree: dict[str, object] | None,
) -> list[dict[str, object]]:
    """네이티브에서 이월한 Square 그림의 페이지 상단 오프셋 후보를 반환한다.

    검출기는 fidelity_compare에 두어 빠른 조판 기록과 래스터 검토가
    같은 HWP5 소유·배치 정보를 기준으로 분류하도록 한다."""
    if (
        tree is None
        or tree.get("type") != "Page"
        or not isinstance(tree.get("children"), list)
    ):
        raise RuntimeError("fidelity deferred Square 검출에 유효한 render tree가 필요합니다")
    module = fidelity_compare_layout_module()
    detector = getattr(module, "deferred_square_picture_page_top_drift_candidates", None)
    if not callable(detector):
        raise RuntimeError("fidelity layout detector에 deferred Square 후보 함수가 없습니다")
    raw_candidates = detector(tree)
    if not isinstance(raw_candidates, list) or not all(
        isinstance(candidate, dict) for candidate in raw_candidates
    ):
        raise RuntimeError("fidelity deferred Square 후보 형식이 올바르지 않습니다")
    return raw_candidates


def mm_to_px(mm: object, dpi: int = 96) -> float | None:
    if not isinstance(mm, (int, float)) or mm <= 0:
        return None
    return float(mm) / 25.4 * dpi


def render_tree_separator_candidates(
    tree_path: Path,
    *,
    frame: tuple[int, int, int, int],
    expected_length_px: float | None,
) -> list[dict[str, float]]:
    tree = load_render_tree(tree_path)
    if tree is None:
        return []
    left, top, right, bottom = frame
    candidates: list[dict[str, float]] = []

    def visit(node: dict[str, object]) -> None:
        bbox = render_tree_bbox(node)
        if bbox is not None and node.get("type") == "Line":
            x, y, w, h = bbox
            horizontal = w >= ENDNOTE_SEPARATOR_MIN_RUN_PX and h <= 5.0
            in_frame = left + 2 <= x <= right - 2 and top + 2 <= y <= bottom - 2
            length_matches = True
            if expected_length_px is not None and expected_length_px > 0.0:
                length_matches = expected_length_px * 0.55 <= w <= expected_length_px * 1.35
            if horizontal and in_frame and length_matches:
                candidates.append(
                    {
                        "x0": round(x, 1),
                        "x1": round(x + w, 1),
                        "y0": round(y, 1),
                        "y1": round(y + h, 1),
                        "length": round(w, 1),
                        "cy": round(y + h / 2.0, 1),
                        "gap_height": round(h, 1),
                    }
                )
        children = node.get("children")
        if isinstance(children, list):
            for child in children:
                if isinstance(child, dict):
                    visit(child)

    visit(tree)
    return candidates


def collect_render_tree_text_lines(
    tree: dict[str, object],
    *,
    include_visual_empty: bool = False,
) -> list[dict[str, object]]:
    lines: list[dict[str, object]] = []

    def line_text(node: dict[str, object]) -> str:
        parts: list[str] = []
        children = node.get("children")
        if isinstance(children, list):
            for child in children:
                if not isinstance(child, dict):
                    continue
                if child.get("type") == "TextRun":
                    text = render_tree_visual_text(child)
                    if isinstance(text, str):
                        parts.append(text)
                elif child.get("type") == "Equation":
                    parts.append("[EQ]")
        return "".join(parts)

    def visit(node: dict[str, object], path: str) -> None:
        bbox = render_tree_bbox(node)
        if bbox is not None and node.get("type") == "TextLine":
            text = line_text(node)
            visible_text = strip_render_tree_invisible_text(text)
            visual_empty = include_visual_empty and not text.strip() and bbox[3] >= 20.0
            if visible_text.strip() or visual_empty:
                lines.append(
                    {
                        "path": path,
                        "bbox": bbox,
                        "pi": node.get("pi"),
                        "text": visible_text[:96] if visible_text.strip() else "[VISUAL]",
                    }
                )
        children = node.get("children")
        if isinstance(children, list):
            for index, child in enumerate(children):
                if isinstance(child, dict):
                    visit(child, f"{path}/{index}")

    visit(tree, "root")

    current_question: str | None = None
    current_question_text: str | None = None
    for line in lines:
        text = str(line.get("text", ""))
        match = QUESTION_TITLE_RE.match(text)
        if match:
            current_question = f"문{match.group(1)}"
            current_question_text = text
        line["question"] = current_question
        line["question_text"] = current_question_text
    return lines

def column_index(center_x: float, image_width: int) -> int:
    return 0 if center_x < image_width / 2.0 else 1


def extract_pdf_question_markers(pdf_bbox_html: Path, pdf_pngs: list[Path]) -> list[dict[str, object]]:
    if not pdf_bbox_html.exists():
        return []

    markers: list[dict[str, object]] = []
    page_index = -1
    page_width = 1.0
    page_height = 1.0
    image_width = 1
    image_height = 1
    try:
        lines = pdf_bbox_html.read_text(encoding="utf-8").splitlines()
    except OSError:
        return []

    for line in lines:
        page_match = PDF_PAGE_RE.search(line)
        if page_match:
            page_index += 1
            page_width = max(1.0, float(page_match.group(1)))
            page_height = max(1.0, float(page_match.group(2)))
            if page_index < len(pdf_pngs):
                with Image.open(pdf_pngs[page_index]) as image:
                    image_width, image_height = image.size
            continue

        word_match = PDF_WORD_RE.search(line)
        if not word_match or page_index < 0:
            continue
        text = html_lib.unescape(word_match.group(5)).strip()
        question_match = QUESTION_TITLE_RE.match(text)
        if not question_match:
            continue

        x0 = float(word_match.group(1)) * image_width / page_width
        y0 = float(word_match.group(2)) * image_height / page_height
        x1 = float(word_match.group(3)) * image_width / page_width
        y1 = float(word_match.group(4)) * image_height / page_height
        bbox = [round(x0, 1), round(y0, 1), round(x1 - x0, 1), round(y1 - y0, 1)]
        center_x = x0 + (x1 - x0) / 2.0
        markers.append(
            {
                "source": "pdf",
                "page": page_index + 1,
                "number": int(question_match.group(1)),
                "question": f"문{question_match.group(1)}",
                "text": text,
                "bbox": bbox,
                "column": column_index(center_x, image_width),
            }
        )
    return markers


def collect_render_tree_question_markers(
    tree_paths: list[Path],
    rhwp_pngs: list[Path],
    page_numbers: list[int] | None = None,
) -> list[dict[str, object]]:
    markers: list[dict[str, object]] = []
    for page_index, tree_path in enumerate(tree_paths):
        page_number = page_numbers[page_index] if page_numbers and page_index < len(page_numbers) else page_index + 1
        tree = load_render_tree(tree_path)
        if tree is None:
            continue
        image_width = 1
        if page_index < len(rhwp_pngs):
            with Image.open(rhwp_pngs[page_index]) as image:
                image_width = image.size[0]
        for line in collect_render_tree_text_lines(tree):
            text = str(line.get("text", ""))
            question_match = QUESTION_TITLE_RE.match(text)
            if not question_match:
                continue
            bbox = line.get("bbox")
            if not isinstance(bbox, tuple):
                continue
            x, _, w, _ = bbox
            markers.append(
                {
                    "source": "rhwp",
                    "page": page_number,
                    "number": int(question_match.group(1)),
                    "question": f"문{question_match.group(1)}",
                    "text": text[:96],
                    "pi": line.get("pi"),
                    "path": line.get("path"),
                    "bbox": [round(v, 1) for v in bbox],
                    "column": column_index(x + w / 2.0, image_width),
                }
            )
    return markers


def markers_by_question(markers: list[dict[str, object]]) -> dict[int, list[dict[str, object]]]:
    by_number: dict[int, list[dict[str, object]]] = {}
    for marker in markers:
        number = marker.get("number")
        if isinstance(number, int):
            by_number.setdefault(number, []).append(marker)
    return by_number


def marker_y(marker: dict[str, object]) -> float | None:
    bbox = marker.get("bbox")
    if not isinstance(bbox, list) or len(bbox) != 4:
        return None
    try:
        return float(bbox[1])
    except (TypeError, ValueError):
        return None


def marker_match_score(rhwp_marker: dict[str, object], pdf_marker: dict[str, object]) -> float:
    rhwp_page = int(rhwp_marker.get("page", 0))
    pdf_page = int(pdf_marker.get("page", 0))
    page_cost = abs(rhwp_page - pdf_page) * 2000.0
    column_cost = 350.0 if rhwp_marker.get("column") != pdf_marker.get("column") else 0.0
    rhwp_y = marker_y(rhwp_marker)
    pdf_y = marker_y(pdf_marker)
    y_cost = abs(rhwp_y - pdf_y) if rhwp_y is not None and pdf_y is not None else 500.0
    return page_cost + column_cost + y_cost


def build_question_marker_drifts(
    rhwp_markers: list[dict[str, object]],
    pdf_markers: list[dict[str, object]],
) -> dict[int, list[dict[str, object]]]:
    pdf_by_number = markers_by_question(pdf_markers)
    by_page: dict[int, list[dict[str, object]]] = {}

    for rhwp_marker in rhwp_markers:
        number = rhwp_marker.get("number")
        if not isinstance(number, int):
            continue
        pdf_candidates = pdf_by_number.get(number, [])
        pdf_marker = min(pdf_candidates, key=lambda item: marker_match_score(rhwp_marker, item)) if pdf_candidates else None
        reasons: list[str] = []
        y_delta: float | None = None
        page_delta: int | None = None

        if pdf_marker is None:
            reasons.append("missing_pdf_marker")
            page = int(rhwp_marker.get("page", 1))
        else:
            rhwp_page = int(rhwp_marker.get("page", 0))
            pdf_page = int(pdf_marker.get("page", 0))
            page_delta = rhwp_page - pdf_page
            if page_delta != 0:
                reasons.append("page_drift")
            if rhwp_marker.get("column") != pdf_marker.get("column"):
                reasons.append("column_drift")

            rhwp_bbox = rhwp_marker.get("bbox")
            pdf_bbox = pdf_marker.get("bbox")
            if isinstance(rhwp_bbox, list) and isinstance(pdf_bbox, list) and len(rhwp_bbox) == 4 and len(pdf_bbox) == 4:
                y_delta = float(rhwp_bbox[1]) - float(pdf_bbox[1])
                if abs(y_delta) >= QUESTION_MARKER_Y_DRIFT_LIMIT_PX:
                    reasons.append("y_drift")
            page = rhwp_page or pdf_page or 1

        if not reasons:
            continue

        candidate = {
            "number": number,
            "question": f"문{number}",
            "reasons": reasons,
            "page_delta": page_delta,
            "y_delta_px": round(y_delta, 1) if y_delta is not None else None,
            "rhwp_page": rhwp_marker.get("page"),
            "pdf_page": pdf_marker.get("page") if pdf_marker else None,
            "rhwp_column": rhwp_marker.get("column"),
            "pdf_column": pdf_marker.get("column") if pdf_marker else None,
            "rhwp_pi": rhwp_marker.get("pi"),
            "rhwp_text": rhwp_marker.get("text"),
            "pdf_text": pdf_marker.get("text") if pdf_marker else None,
            "rhwp_bbox": rhwp_marker.get("bbox"),
            "pdf_bbox": pdf_marker.get("bbox") if pdf_marker else None,
        }
        by_page.setdefault(page, []).append(candidate)

    for candidates in by_page.values():
        candidates.sort(
            key=lambda item: (
                abs(float(item["page_delta"] or 0)) * 1000.0,
                abs(float(item["y_delta_px"] or 0.0)),
            ),
            reverse=True,
        )
    return by_page


def render_tree_equation_overlap_candidates(
    tree_path: Path,
    rhwp_image_path: Path | None = None,
) -> list[dict[str, object]]:
    tree = load_render_tree(tree_path)
    if tree is None:
        return []
    rhwp_image = open_page_rgb(rhwp_image_path) if rhwp_image_path else None

    equations: list[dict[str, object]] = []
    text_runs: list[dict[str, object]] = []
    node_boxes: dict[str, tuple[float, float, float, float]] = {}

    def line_text(node: dict[str, object]) -> str:
        parts: list[str] = []
        children = node.get("children")
        if isinstance(children, list):
            for child in children:
                if not isinstance(child, dict):
                    continue
                if child.get("type") == "TextRun":
                    text = child.get("text")
                    if isinstance(text, str):
                        parts.append(text)
                elif child.get("type") == "Equation":
                    parts.append("[EQ]")
        return "".join(parts)

    def is_equation_overlap_noise(
        equation: dict[str, object],
        text_run: dict[str, object],
        ratio: float,
    ) -> bool:
        eq_line_text = str(equation.get("line_text") or "")
        text_line_text = str(text_run.get("line_text") or "")
        text = str(text_run.get("text") or "")
        text_box = text_run["bbox"]
        assert isinstance(text_box, tuple)
        stripped = text.strip()
        if equation.get("line_pi") == text_run.get("pi"):
            return True
        if QUESTION_TITLE_RE.match(eq_line_text) or QUESTION_TITLE_RE.match(text_line_text):
            return True
        if "\ufffc" in text:
            return True
        if CHOICE_MARKER_ONLY_RE.match(stripped):
            return True
        if text_box[3] >= 20.0 and ratio < 0.12:
            return True
        return False

    def visit(
        node: dict[str, object],
        path: str,
        line_path: str | None = None,
        current_line_text: str = "",
        current_line_pi: object | None = None,
    ) -> None:
        bbox = render_tree_bbox(node)
        if bbox is not None:
            node_boxes[path] = bbox
        node_type = node.get("type")
        current_line_path = path if node_type == "TextLine" else line_path
        next_line_text = line_text(node) if node_type == "TextLine" else current_line_text
        next_line_pi = node.get("pi") if node_type == "TextLine" else current_line_pi
        if bbox is not None and node_type == "Equation":
            equations.append(
                {
                    "path": path,
                    "bbox": bbox,
                    "line_path": current_line_path,
                    "line_text": next_line_text,
                    "line_pi": next_line_pi,
                }
            )
        elif bbox is not None and node_type == "TextRun":
            text = render_tree_visual_text(node)
            if isinstance(text, str) and strip_render_tree_invisible_text(text).strip():
                text_runs.append(
                    {
                        "path": path,
                        "bbox": bbox,
                        "line_path": current_line_path,
                        "line_text": next_line_text,
                        "pi": node.get("pi"),
                        "line_pi": next_line_pi,
                        "text": strip_render_tree_invisible_text(text)[:32],
                    }
                )

        children = node.get("children")
        if isinstance(children, list):
            for index, child in enumerate(children):
                if isinstance(child, dict):
                    visit(child, f"{path}/{index}", current_line_path, next_line_text, next_line_pi)

    visit(tree, "root")

    candidates = []
    for eq_idx, equation in enumerate(equations):
        eq_box = equation["bbox"]
        assert isinstance(eq_box, tuple)
        for text_idx, text_run in enumerate(text_runs):
            text_box = text_run["bbox"]
            assert isinstance(text_box, tuple)
            if equation.get("line_path") == text_run.get("line_path"):
                continue
            # TextRun bbox는 줄 높이를 포함하므로, 바로 위 텍스트 줄의
            # 아래쪽 줄 상자와 다음 수식 줄이 겹치는 정상 배치를 제외한다.
            if text_box[1] < eq_box[1] and (text_box[1] + text_box[3]) > eq_box[1]:
                continue
            adjusted_text_box = text_run_ink_bbox(text_box)
            coarse_ratio = bbox_overlap_ratio(eq_box, adjusted_text_box)
            coarse_overlap_px = min(
                eq_box[1] + eq_box[3],
                adjusted_text_box[1] + adjusted_text_box[3],
            ) - max(eq_box[1], adjusted_text_box[1])
            if is_equation_overlap_noise(equation, text_run, coarse_ratio):
                continue
            if coarse_ratio < EQUATION_OVERLAP_LIMIT or coarse_overlap_px < EQUATION_OVERLAP_MIN_PX:
                continue
            if is_column_sibling_boundary_false_positive(equation, text_run, node_boxes):
                continue
            text_exclude_boxes = [
                run["bbox"]
                for run in text_runs
                if isinstance(run.get("bbox"), tuple)
                and bbox_overlap_ratio(eq_box, run["bbox"]) > 0
            ]
            eq_ink_box = image_ink_bbox(
                rhwp_image,
                eq_box,
                exclude_boxes=text_exclude_boxes,
            )
            text_ink_box = image_ink_bbox(rhwp_image, adjusted_text_box)
            effective_eq_box = eq_ink_box or eq_box
            effective_text_box = text_ink_box or adjusted_text_box
            ratio = bbox_overlap_ratio(effective_eq_box, effective_text_box)
            overlap_width, overlap_height = bbox_overlap_size(effective_eq_box, effective_text_box)
            overlap_px = min(
                effective_eq_box[1] + effective_eq_box[3],
                effective_text_box[1] + effective_text_box[3],
            ) - max(effective_eq_box[1], effective_text_box[1])
            if is_adjacent_flow_equation_overlap(equation, text_run, overlap_px):
                continue
            if (
                ratio >= EQUATION_OVERLAP_LIMIT
                and overlap_width >= 3.0
                and overlap_height >= 2.5
                and overlap_px >= EQUATION_OVERLAP_MIN_PX
            ):
                candidates.append(
                    {
                        "equation_index": eq_idx,
                        "text_index": text_idx,
                        "overlap_ratio": round(ratio, 3),
                        "overlap_width_px": round(overlap_width, 1),
                        "overlap_height_px": round(overlap_height, 1),
                        "overlap_px": round(overlap_px, 1),
                        "equation_path": equation["path"],
                        "text_path": text_run["path"],
                        "text_pi": text_run.get("pi"),
                        "text": text_run.get("text"),
                        "equation_line_pi": equation.get("line_pi"),
                        "equation_line_text": equation.get("line_text"),
                        "text_line_text": text_run.get("line_text"),
                        "equation_bbox": [round(v, 1) for v in eq_box],
                        "text_bbox": [round(v, 1) for v in text_box],
                        "adjusted_text_bbox": [round(v, 1) for v in adjusted_text_box],
                        "equation_ink_bbox": [round(v, 1) for v in eq_ink_box]
                        if eq_ink_box
                        else None,
                        "text_ink_bbox": [round(v, 1) for v in text_ink_box]
                        if text_ink_box
                        else None,
                    }
                )
    candidates.sort(key=lambda item: item["overlap_ratio"], reverse=True)
    return candidates[:20]


def render_tree_question_title_overlap_candidates(tree_path: Path) -> list[dict[str, object]]:
    tree = load_render_tree(tree_path)
    if tree is None:
        return []

    lines = collect_render_tree_text_lines(tree)

    candidates: list[dict[str, object]] = []
    for index, title_line in enumerate(lines[:-1]):
        title_text = str(title_line.get("text", ""))
        if not QUESTION_TITLE_RE.match(title_text):
            continue
        next_line = lines[index + 1]
        title_box = title_line["bbox"]
        next_box = next_line["bbox"]
        assert isinstance(title_box, tuple)
        assert isinstance(next_box, tuple)
        ratio = bbox_overlap_ratio(title_box, next_box)
        _, overlap_height = bbox_overlap_size(title_box, next_box)
        if ratio >= 0.05 and overlap_height >= QUESTION_TITLE_OVERLAP_MIN_PX:
            candidates.append(
                {
                    "title_index": index,
                    "next_index": index + 1,
                    "overlap_ratio": round(ratio, 3),
                    "overlap_px": round(overlap_height, 1),
                    "title_path": title_line["path"],
                    "next_path": next_line["path"],
                    "title_pi": title_line.get("pi"),
                    "next_pi": next_line.get("pi"),
                    "title_text": title_text,
                    "next_text": next_line.get("text"),
                    "title_bbox": [round(v, 1) for v in title_box],
                    "next_bbox": [round(v, 1) for v in next_box],
                }
            )
    candidates.sort(key=lambda item: item["overlap_ratio"], reverse=True)
    return candidates[:20]


def render_tree_line_order_overlap_candidates(tree_path: Path) -> list[dict[str, object]]:
    tree = load_render_tree(tree_path)
    if tree is None:
        return []

    lines = collect_render_tree_text_lines(tree, include_visual_empty=True)
    candidates: list[dict[str, object]] = []
    for index, prev_line in enumerate(lines[:-1]):
        next_line = lines[index + 1]
        # ``collect_render_tree_text_lines``는 문서 순서로 펼친 목록이다.
        # 인접한 두 항목이 본문의 마지막 줄과 FootnoteArea의 첫 줄일 수 있다.
        # 이 최상위 형제 노드는 논리적인 경계 상자가 닿거나 겹치더라도
        # 하나의 텍스트 흐름을 이루지 않는다.
        prev_root_child = str(prev_line["path"]).split("/", 2)[:2]
        next_root_child = str(next_line["path"]).split("/", 2)[:2]
        if prev_root_child != next_root_child:
            continue
        prev_box = prev_line["bbox"]
        next_box = next_line["bbox"]
        assert isinstance(prev_box, tuple)
        assert isinstance(next_box, tuple)
        prev_pi = prev_line.get("pi")
        next_pi = next_line.get("pi")
        if prev_pi is not None and prev_pi == next_pi:
            continue
        prev_text = str(prev_line.get("text") or "")
        next_text = str(next_line.get("text") or "")
        if prev_text == "[VISUAL]" and not QUESTION_TITLE_RE.match(next_text):
            continue
        if "[EQ]" in prev_text and QUESTION_TITLE_RE.match(next_text):
            continue
        if (
            next_text == "[VISUAL]"
            and prev_text != "[VISUAL]"
            and not QUESTION_TITLE_RE.match(prev_text)
            and next_box[1] < prev_box[1]
            and next_box[1] + next_box[3] <= prev_box[1] + prev_box[3] + LINE_ORDER_OVERLAP_MIN_PX
        ):
            continue
        if bbox_x_overlap_ratio(prev_box, next_box) < COLUMN_X_OVERLAP_LIMIT:
            continue
        px, py, pw, ph = prev_box
        nx, ny, nw, nh = next_box
        overlap_px = min(py + ph, ny + nh) - max(py, ny)
        if overlap_px < LINE_ORDER_OVERLAP_MIN_PX:
            continue
        y_ratio = bbox_y_overlap_ratio(prev_box, next_box)
        if y_ratio < LINE_ORDER_OVERLAP_LIMIT:
            continue
        candidates.append(
            {
                "prev_index": index,
                "next_index": index + 1,
                "question": next_line.get("question") or prev_line.get("question"),
                "question_text": next_line.get("question_text") or prev_line.get("question_text"),
                "overlap_ratio": round(y_ratio, 3),
                "overlap_px": round(overlap_px, 1),
                "y_delta": round(ny - py, 1),
                "prev_path": prev_line["path"],
                "next_path": next_line["path"],
                "prev_pi": prev_pi,
                "next_pi": next_pi,
                "prev_text": prev_line.get("text"),
                "next_text": next_line.get("text"),
                "prev_bbox": [round(v, 1) for v in prev_box],
                "next_bbox": [round(v, 1) for v in next_box],
            }
        )
    candidates.sort(key=lambda item: (item["overlap_ratio"], item["overlap_px"]), reverse=True)
    return candidates[:20]


def render_tree_frame_tail_candidates(
    tree_path: Path,
    frame: tuple[int, int, int, int],
    *,
    page_tree: dict[str, object] | None = None,
    raster_image: Image.Image | None = None,
) -> list[dict[str, object]]:
    tree = page_tree or load_render_tree(tree_path)
    if tree is None:
        return []

    left, top, right, bottom = frame
    mid_x = (left + right) / 2.0
    candidates: list[dict[str, object]] = []
    raster_pixels = page_rgb(raster_image).load() if raster_image is not None else None
    for line in collect_render_tree_text_lines(tree):
        tree_box = line["bbox"]
        assert isinstance(tree_box, tuple)
        # 렌더 트리는 CSS 픽셀의 페이지 좌표를 쓰지만 테두리는 선택한 래스터 DPI를 따른다.
        # 좌표를 그대로 비교하면 96dpi에서는 우연히 맞지만
        # 144dpi 이상에서는 페이지 밖에 있거나 조상의 잘라내기로 가려진
        # 이어받기 노드를 하단 넘침으로 오인한다.
        # 먼저 좌표를 투영한다. 래스터 밖에 완전히 놓인 상자는 이 물리 페이지에서
        # 그려지지 않으므로 테두리 하단 결함이 아니다.
        if raster_image is not None:
            raster_box = raster_bbox_for_render_tree_bbox(tree, tree_box, raster_image)
            if raster_box is None:
                continue
            raster_left, raster_top, raster_width, raster_height = raster_box
            # 렌더 트리는 조상 Cell의 잘라내기 영역 밖에 일부 이어받기 노드를
            # 의도적으로 보존한다. 투영한 상자가 용지와 교차하더라도
            # 그 상자에서 실제로 그려지는 내용은 없다.
            # 이런 노드 때문에 정상적인 높은 DPI 페이지를
            # 하단 넘침 후보로 바꾸지 않아야 한다.
            assert raster_pixels is not None
            has_visible_ink = any(
                is_content_pixel(raster_pixels[px, py])
                for py in range(raster_top, raster_top + raster_height)
                for px in range(raster_left, raster_left + raster_width)
            )
            if not has_visible_ink:
                continue
            x, y, w, h = (
                float(raster_left),
                float(raster_top),
                float(raster_width),
                float(raster_height),
            )
        else:
            x, y, w, h = tree_box
        if y < top or x + w < left + 2 or x > right - 2:
            continue
        overflow_px = y + h - bottom
        if overflow_px < FRAME_TAIL_LINE_OVERFLOW_MIN_PX:
            continue
        text = str(line.get("text") or "")
        stripped = strip_render_tree_invisible_text(text).replace("\ufffc", "").strip()
        if not stripped and "[EQ]" not in text:
            continue
        candidates.append(
            {
                "path": line["path"],
                "pi": line.get("pi"),
                "question": line.get("question"),
                "question_text": line.get("question_text"),
                "text": text[:96],
                "overflow_px": round(overflow_px, 1),
                "frame_bottom": bottom,
                "column": 0 if x + w / 2.0 < mid_x else 1,
                "bbox": [round(v, 1) for v in (x, y, w, h)],
                "render_tree_bbox": [round(v, 1) for v in tree_box],
            }
        )
    candidates.sort(key=lambda item: item["overflow_px"], reverse=True)
    return candidates[:20]


def suppress_tolerated_frame_tail_candidates(
    candidates: list[dict[str, object]],
    *,
    rhwp_out_pixels: int,
    rhwp_outside_frame_bleed_px: int,
    pdf_outside_frame_bleed_px: int,
    content_bottom_delta: float | None,
    question_marker_drifts: list[dict[str, object]],
) -> tuple[list[dict[str, object]], list[dict[str, object]]]:
    active: list[dict[str, object]] = []
    suppressed: list[dict[str, object]] = []

    marker_is_stable = not question_marker_drifts
    bottom_is_close = content_bottom_delta is None or abs(content_bottom_delta) < 16.0
    for item in candidates:
        overflow = float(item.get("overflow_px") or 0.0)
        bbox = item.get("bbox")
        text = str(item.get("text") or "")
        line_height = float(bbox[3]) if isinstance(bbox, list) and len(bbox) == 4 else 0.0
        small_bottom_bleed = overflow <= 6.0 and rhwp_out_pixels <= 300
        equation_line_height_bleed = overflow <= 12.0 and rhwp_out_pixels <= 10 and (
            "[EQ]" in text or line_height >= 20.0
        )
        actual_bottom_bleed_is_tolerated = (
            0 < rhwp_outside_frame_bleed_px <= FRAME_BOTTOM_GLYPH_BLEED_TOLERANCE_PX
            and pdf_outside_frame_bleed_px <= FRAME_BOTTOM_GLYPH_BLEED_TOLERANCE_PX
            and rhwp_out_pixels <= 300
        )
        actual_bottom_extent_is_tolerated = (
            0 < rhwp_outside_frame_bleed_px <= FRAME_BOTTOM_GLYPH_BLEED_TOLERANCE_PX
            and pdf_outside_frame_bleed_px <= FRAME_BOTTOM_GLYPH_BLEED_TOLERANCE_PX
        )
        equation_logical_box_bleed = (
            "[EQ]" in text
            and line_height > 0.0
            and overflow <= line_height + FRAME_BOTTOM_GLYPH_BLEED_TOLERANCE_PX
            and actual_bottom_bleed_is_tolerated
            and (content_bottom_delta is None or abs(content_bottom_delta) < CONTENT_BOTTOM_DELTA_LIMIT_PX)
        )
        text_logical_box_bleed = (
            line_height > 0.0
            and overflow <= line_height
            and actual_bottom_extent_is_tolerated
            and (content_bottom_delta is None or abs(content_bottom_delta) < CONTENT_BOTTOM_DELTA_LIMIT_PX)
        )
        paper_size_footer_bleed = (
            PAPER_SIZE_FOOTER_RE.match(text) is not None
            and line_height > 0.0
            and overflow <= line_height + FRAME_BOTTOM_GLYPH_BLEED_TOLERANCE_PX
            and abs(rhwp_outside_frame_bleed_px - pdf_outside_frame_bleed_px) <= 2
            and (content_bottom_delta is None or abs(content_bottom_delta) < 16.0)
        )
        page_number_footer_bleed = (
            PAGE_NUMBER_FOOTER_RE.match(text) is not None
            and line_height > 0.0
            and overflow <= 64.0
            # 같은 꼬리말 잉크가 독립적으로 감지한 PDF/RHWP 테두리를
            # 안티앨리어싱 픽셀 몇 개만큼 양쪽 방향으로 넘을 수 있다.
            and abs(rhwp_outside_frame_bleed_px - pdf_outside_frame_bleed_px)
            <= FRAME_PAGE_NUMBER_FOOTER_BLEED_DELTA_TOLERANCE_PX
            and (content_bottom_delta is None or abs(content_bottom_delta) < 16.0)
            and rhwp_out_pixels <= 128
        )

        if marker_is_stable and (
            (bottom_is_close and (small_bottom_bleed or equation_line_height_bleed))
            or equation_logical_box_bleed
            or text_logical_box_bleed
            or paper_size_footer_bleed
            or page_number_footer_bleed
        ):
            reason = "small_visual_tail_bleed"
            if paper_size_footer_bleed:
                reason = "paper_size_footer_bleed"
            elif page_number_footer_bleed:
                reason = "page_number_footer_bleed"
            suppressed.append({**item, "suppressed_reason": reason})
        else:
            active.append(item)

    return active, suppressed


def analyze_page(
    rhwp_path: Path,
    pdf_path: Path,
    svg_path: Path | None,
    tree_path: Path,
    analysis_dir: Path,
    key: str,
    page_index: int,
    question_marker_drifts: list[dict[str, object]],
    endnote_shape: dict[str, object],
    pixel_diff_threshold: int,
) -> dict[str, object]:
    rhwp = open_page_rgb(rhwp_path)
    pdf = open_page_rgb(pdf_path)
    rhwp_frame = detect_frame(rhwp)
    pdf_frame = detect_frame(pdf)
    frame_is_interior_decoration = frames_are_interior_decorations(
        rhwp,
        rhwp_frame,
        pdf,
        pdf_frame,
    )
    rl, rt, rr, rb = rhwp_frame
    pl, pt, pr, pb = pdf_frame

    rhwp_out = content_bounds(rhwp, x_min=rl + 2, x_max=rr - 2, y_min=rb + 3, y_max=rhwp.height - 1)
    pdf_out = content_bounds(pdf, x_min=pl + 2, x_max=pr - 2, y_min=pb + 3, y_max=pdf.height - 1)
    rhwp_inside = content_bounds(rhwp, x_min=rl + 2, x_max=rr - 2, y_min=rt + 2, y_max=rb - 2)
    pdf_inside = content_bounds(pdf, x_min=pl + 2, x_max=pr - 2, y_min=pt + 2, y_max=pb - 2)

    rhwp_red_raw = row_bands(
        rhwp,
        frame=rhwp_frame,
        predicate=is_red_marker_pixel,
        min_pixels_per_row=3,
        gap=2,
    )
    pdf_red_raw = row_bands(
        pdf,
        frame=pdf_frame,
        predicate=is_red_marker_pixel,
        min_pixels_per_row=3,
        gap=2,
    )
    rhwp_red_by_y = marker_text_bands(cluster_marker_bands(rhwp_red_raw))
    pdf_red_by_y = marker_text_bands(cluster_marker_bands(pdf_red_raw))
    rhwp_red = column_marker_text_bands(rhwp, rhwp_frame)
    pdf_red = column_marker_text_bands(pdf, pdf_frame)
    rhwp_bands = row_bands(
        rhwp,
        frame=rhwp_frame,
        predicate=is_content_pixel,
        min_pixels_per_row=8,
        gap=2,
    )
    pdf_bands = row_bands(
        pdf,
        frame=pdf_frame,
        predicate=is_content_pixel,
        min_pixels_per_row=8,
        gap=2,
    )
    red_drift = compare_ordered_y(rhwp_red, pdf_red)
    line_drift = compare_ordered_y(rhwp_bands, pdf_bands)
    page_tree = load_render_tree(tree_path)
    square_wrap_text_overlaps = render_tree_square_wrap_text_overlap_candidates(page_tree)
    deferred_square_picture_top_drifts = (
        render_tree_deferred_square_picture_top_drift_candidates(page_tree)
    )
    right_table_left_strip_text_deficits = (
        render_tree_right_table_left_strip_text_deficit_candidates(page_tree, rhwp, pdf)
    )
    column_line_drifts = column_line_band_drifts(rhwp, pdf, rhwp_frame, pdf_frame)
    column_line_drift_candidates = column_line_band_drift_candidates(column_line_drifts)
    rhwp_table_masks = render_tree_body_table_masks(page_tree, rhwp)
    pdf_table_masks = render_tree_body_table_masks(page_tree, pdf)
    rhwp_flow_frame = render_tree_body_raster_frame(page_tree, rhwp) or rhwp_frame
    pdf_flow_frame = render_tree_body_raster_frame(page_tree, pdf) or pdf_frame
    column_text_flow_drifts = column_line_band_drifts(
        rhwp,
        pdf,
        rhwp_flow_frame,
        pdf_flow_frame,
        rhwp_mask_rectangles=rhwp_table_masks,
        pdf_mask_rectangles=pdf_table_masks,
    )
    has_reflowing_text_flow_float = render_tree_has_reflowing_text_flow_float(page_tree)
    column_text_flow_collapse = column_text_flow_collapse_candidates(
        column_text_flow_drifts,
        has_reflowing_float=has_reflowing_text_flow_float,
    )
    large_region_drift = compare_large_ink_regions(
        large_ink_regions(rhwp, frame=rhwp_frame),
        large_ink_regions(pdf, frame=pdf_frame),
    )
    expected_separator = bool(endnote_shape.get("separatorEnabled"))
    endnote_shape_ui = {
        "separator_visible": expected_separator,
        "separator_above_mm": endnote_shape.get("separatorAboveMm"),
        "between_notes_mm": endnote_shape.get("betweenNotesMm"),
        "separator_below_mm": endnote_shape.get("separatorBelowMm"),
        "separator_length_mm": endnote_shape.get("separatorLengthMm"),
    }
    expected_separator_length_px = mm_to_px(endnote_shape.get("separatorLengthMm"))
    rhwp_separator_candidates = (
        render_tree_separator_candidates(
            tree_path,
            frame=rhwp_frame,
            expected_length_px=expected_separator_length_px,
        )
        if expected_separator
        else []
    )
    rhwp_separator_gap = endnote_separator_gap_measure(
        rhwp,
        frame=rhwp_frame,
        expected_separator=expected_separator,
        expected_length_px=expected_separator_length_px,
        candidates_override=rhwp_separator_candidates,
    )
    selected_rhwp_separator = rhwp_separator_gap.get("selected")
    separator_anchor_y = (
        selected_rhwp_separator.get("cy")
        if isinstance(selected_rhwp_separator, dict)
        and isinstance(selected_rhwp_separator.get("cy"), (int, float))
        else None
    )
    pdf_separator_gap = endnote_separator_gap_measure(
        pdf,
        frame=pdf_frame,
        expected_separator=expected_separator,
        expected_length_px=expected_separator_length_px,
        anchor_y=float(separator_anchor_y) if separator_anchor_y is not None else None,
    )
    no_separator_content_start = None
    if not expected_separator:
        no_separator_content_start = {
            "rhwp": lower_note_content_start(rhwp_bands, rhwp_red_by_y, rhwp_frame),
            "pdf": lower_note_content_start(pdf_bands, pdf_red_by_y, pdf_frame),
        }
    between_notes_marker_gap = compare_adjacent_marker_gaps(
        rhwp_red,
        pdf_red,
        expected_between_notes_mm=endnote_shape.get("betweenNotesMm"),
    )
    separator_gap_delta = None
    if isinstance(rhwp_separator_gap.get("gap_px"), (int, float)) and isinstance(
        pdf_separator_gap.get("gap_px"),
        (int, float),
    ):
        separator_gap_delta = round(
            float(rhwp_separator_gap["gap_px"]) - float(pdf_separator_gap["gap_px"]),
            1,
        )
    equation_overlaps = render_tree_equation_overlap_candidates(tree_path, rhwp_path)
    question_title_overlaps = render_tree_question_title_overlap_candidates(tree_path)
    line_order_overlaps = render_tree_line_order_overlap_candidates(tree_path)
    frame_tail_overflows = render_tree_frame_tail_candidates(
        tree_path,
        rhwp_frame,
        page_tree=page_tree,
        raster_image=rhwp,
    )
    legacy_glyph_visual_candidates = render_tree_legacy_glyph_visual_candidates(
        page_tree,
        rhwp,
        pdf,
        pixel_diff_threshold=pixel_diff_threshold,
    )

    rhwp_out_pixels = rhwp_out[4] if rhwp_out else 0
    pdf_out_pixels = pdf_out[4] if pdf_out else 0
    rhwp_out_max_y = rhwp_out[3] if rhwp_out else None
    pdf_out_max_y = pdf_out[3] if pdf_out else None
    rhwp_outside_frame_bleed_px = (
        max(0, rhwp_out_max_y - rb) if rhwp_out_max_y is not None else 0
    )
    pdf_outside_frame_bleed_px = max(0, pdf_out_max_y - pb) if pdf_out_max_y is not None else 0
    rhwp_bottom = rhwp_inside[3] if rhwp_inside else None
    pdf_bottom = pdf_inside[3] if pdf_inside else None
    content_bottom_delta = None
    if rhwp_bottom is not None and pdf_bottom is not None:
        content_bottom_delta = round(float(rhwp_bottom - pdf_bottom), 1)
    frame_tail_overflows, suppressed_frame_tail_overflows = suppress_tolerated_frame_tail_candidates(
        frame_tail_overflows,
        rhwp_out_pixels=rhwp_out_pixels,
        rhwp_outside_frame_bleed_px=rhwp_outside_frame_bleed_px,
        pdf_outside_frame_bleed_px=pdf_outside_frame_bleed_px,
        content_bottom_delta=content_bottom_delta,
        question_marker_drifts=question_marker_drifts,
    )

    flags: list[str] = []
    rhwp_out_extent = None
    pdf_out_extent = None
    if rhwp_out_max_y is not None:
        rhwp_out_extent = int(rhwp_out_max_y - rb)
    if pdf_out_max_y is not None:
        pdf_out_extent = int(pdf_out_max_y - pb)
    paper_size_footer_frame_bleed = any(
        item.get("suppressed_reason") == "paper_size_footer_bleed"
        for item in suppressed_frame_tail_overflows
    ) and (
        abs(rhwp_outside_frame_bleed_px - pdf_outside_frame_bleed_px) <= 2
        and content_bottom_delta is not None
        and abs(content_bottom_delta) <= FRAME_BOTTOM_GLYPH_BLEED_TOLERANCE_PX
        and rhwp_out_pixels <= pdf_out_pixels + 64
    )
    tolerated_rhwp_frame_bleed = (
        rhwp_out_extent is not None
        and 0 < rhwp_out_extent <= FRAME_OVERFLOW_TOLERATED_BLEED_PX
        and (content_bottom_delta is None or abs(content_bottom_delta) < CONTENT_BOTTOM_DELTA_LIMIT_PX)
    )
    content_bottom_matches = (
        content_bottom_delta is not None
        and abs(content_bottom_delta) <= FRAME_BOTTOM_GLYPH_BLEED_TOLERANCE_PX
    )
    minor_rhwp_glyph_bleed = (
        rhwp_out_pixels > 0
        and rhwp_outside_frame_bleed_px <= FRAME_BOTTOM_GLYPH_BLEED_TOLERANCE_PX
        and (
            pdf_outside_frame_bleed_px <= FRAME_BOTTOM_GLYPH_BLEED_TOLERANCE_PX
            or content_bottom_matches
        )
    )
    if (
        not frame_is_interior_decoration
        and
        rhwp_out_pixels > max(FRAME_OVERFLOW_PIXEL_LIMIT, pdf_out_pixels + FRAME_OVERFLOW_EXTRA_PIXEL_LIMIT)
        and not tolerated_rhwp_frame_bleed
        and not minor_rhwp_glyph_bleed
        and not paper_size_footer_frame_bleed
    ):
        flags.append("frame_overflow_pixels")
    content_bottom_drift = content_bottom_delta is not None and abs(content_bottom_delta) >= CONTENT_BOTTOM_DELTA_LIMIT_PX
    red_counts_match = red_drift["rhwp_count"] == red_drift["pdf_count"]
    red_mean = red_drift["mean_abs_delta_px"]
    red_p90 = red_drift.get("p90_abs_delta_px")
    red_marker_drift_is_stable = (
        red_counts_match
        and red_drift["paired"] >= 2
        and red_mean is not None
        and red_p90 is not None
        and red_mean >= RED_MARKER_DRIFT_LIMIT_PX * 0.5
        and red_p90 >= RED_MARKER_DRIFT_LIMIT_PX
    )
    red_marker_drift = (
        red_drift["max_abs_delta_px"] is not None
        and red_drift["max_abs_delta_px"] >= RED_MARKER_DRIFT_LIMIT_PX
        and red_marker_drift_is_stable
    )
    line_mean = line_drift["mean_abs_delta_px"]
    line_p90 = line_drift.get("p90_abs_delta_px")
    line_band_drift = (
        line_mean is not None
        and (
            line_mean >= LINE_BAND_DRIFT_MEAN_LIMIT_PX
            or (
                line_p90 is not None
                and line_mean >= LINE_BAND_DRIFT_LIMIT_PX
                and line_p90 >= LINE_BAND_DRIFT_P90_LIMIT_PX
            )
        )
    )
    large_ink_region_drift = (
        (red_marker_drift or line_band_drift)
        and (
            large_region_drift["rhwp_count"] != large_region_drift["pdf_count"]
            or (
                large_region_drift["max_abs_delta_px"] is not None
                and large_region_drift["max_abs_delta_px"] >= LARGE_INK_REGION_DRIFT_LIMIT_PX
            )
        )
    )
    if is_question_marker_flow_drift(
        red_drift,
        line_drift,
        large_region_drift,
        has_question_marker_drift=bool(question_marker_drifts),
    ):
        flags.append("question_marker_flow_drift")
    if equation_overlaps:
        flags.append("equation_text_overlap")
    if square_wrap_text_overlaps:
        flags.append("square_wrap_text_overlap")
    if deferred_square_picture_top_drifts:
        flags.append("deferred_square_picture_top_drift")
    if right_table_left_strip_text_deficits:
        flags.append("right_table_left_strip_text_deficit")
    if (
        expected_separator
        and separator_gap_delta is not None
        and abs(separator_gap_delta) >= ENDNOTE_SEPARATOR_GAP_DRIFT_LIMIT_PX
    ):
        flags.append("endnote_separator_gap_drift")
    if question_title_overlaps:
        flags.append("question_title_text_overlap")
    if line_order_overlaps:
        flags.append("line_order_overlap")
    if column_text_flow_collapse:
        flags.append("column_text_flow_collapse")
    frame_tail_flow_overflow = bool(
        not frame_is_interior_decoration
        and frame_tail_overflows
        and (column_line_drift_candidates or rhwp_out_pixels > 0)
    )
    if frame_tail_flow_overflow:
        flags.append("render_tree_frame_tail_overflow")
    if question_marker_drifts:
        flags.append("question_marker_drift")
    semantic_flow_flags = bool(
        equation_overlaps
        or square_wrap_text_overlaps
        or deferred_square_picture_top_drifts
        or right_table_left_strip_text_deficits
        or question_title_overlaps
        or line_order_overlaps
        or frame_tail_flow_overflow
        or question_marker_drifts
    )
    if content_bottom_drift and (rhwp_out_pixels > 0 or semantic_flow_flags):
        flags.append("content_bottom_drift")
    if red_marker_drift and question_marker_drifts:
        flags.append("red_marker_drift")
    if line_band_drift and semantic_flow_flags:
        flags.append("line_band_drift")
    if column_line_drift_candidates and semantic_flow_flags:
        flags.append("column_line_band_drift")
    if large_ink_region_drift and semantic_flow_flags:
        flags.append("large_ink_region_drift")
    if legacy_glyph_visual_candidates:
        flags.append("legacy_glyph_visual_mismatch")

    annotated = None
    if flags:
        annotated_path = analysis_dir / f"annotated_{page_index + 1:03d}.png"
        annotated = make_annotation(
            rhwp,
            pdf,
            rhwp_frame,
            pdf_frame,
            rhwp_out,
            pdf_out,
            flags,
            key,
            page_index,
            annotated_path,
            {
                "equation_text_overlap": equation_overlaps,
                "square_wrap_text_overlap": square_wrap_text_overlaps,
                "deferred_square_picture_top_drift": deferred_square_picture_top_drifts,
                "right_table_left_strip_text_deficit": right_table_left_strip_text_deficits,
                "question_title_text_overlap": question_title_overlaps,
                "line_order_overlap": line_order_overlaps,
                "render_tree_frame_tail_overflow": frame_tail_overflows,
                "question_marker_drift": question_marker_drifts,
                "column_line_band_drift": column_line_drift_candidates,
                "column_text_flow_collapse": column_text_flow_collapse,
                "legacy_glyph_visual": legacy_glyph_visual_candidates,
            },
        )

    return {
        "page": page_index + 1,
        "flags": flags,
        "rhwp_frame": list(rhwp_frame),
        "pdf_frame": list(pdf_frame),
        "rhwp_outside_frame_pixels": rhwp_out_pixels,
        "pdf_outside_frame_pixels": pdf_out_pixels,
        "rhwp_outside_frame_max_y": rhwp_out_max_y,
        "pdf_outside_frame_max_y": pdf_out_max_y,
        "rhwp_outside_frame_extent_px": rhwp_out_extent,
        "pdf_outside_frame_extent_px": pdf_out_extent,
        "frame_is_interior_decoration": frame_is_interior_decoration,
        "frame_overflow_tolerated_bleed": tolerated_rhwp_frame_bleed,
        "paper_size_footer_frame_bleed": paper_size_footer_frame_bleed,
        "rhwp_outside_frame_bleed_px": rhwp_outside_frame_bleed_px,
        "pdf_outside_frame_bleed_px": pdf_outside_frame_bleed_px,
        "content_bottom_delta_px": content_bottom_delta,
        "red_marker_drift": red_drift,
        "line_band_drift": line_drift,
        "column_line_band_drift": column_line_drifts,
        "column_line_band_drift_candidates": column_line_drift_candidates,
        "column_text_flow_masked_line_band_drift": column_text_flow_drifts,
        "column_text_flow_table_masks": {
            "rhwp": [list(mask) for mask in rhwp_table_masks],
            "pdf": [list(mask) for mask in pdf_table_masks],
        },
        "column_text_flow_body_frames": {
            "rhwp": list(rhwp_flow_frame),
            "pdf": list(pdf_flow_frame),
        },
        "column_text_flow_reflowing_float_present": has_reflowing_text_flow_float,
        "column_text_flow_collapse_candidates": column_text_flow_collapse,
        "large_ink_region_drift": large_region_drift,
        "endnote_shape_ui": endnote_shape_ui,
        "endnote_separator_gap": {
            "expected_separator": expected_separator,
            "separator_below_mm": endnote_shape.get("separatorBelowMm"),
            "separator_above_mm": endnote_shape.get("separatorAboveMm"),
            "between_notes_mm": endnote_shape.get("betweenNotesMm"),
            "separator_length_px": round(expected_separator_length_px, 1)
            if expected_separator_length_px is not None
            else None,
            "rhwp": rhwp_separator_gap,
            "pdf": pdf_separator_gap,
            "gap_delta_px": separator_gap_delta,
        },
        "endnote_no_separator_content_start": no_separator_content_start,
        "between_notes_marker_gap": between_notes_marker_gap,
        "svg": str(svg_path) if svg_path is not None else None,
        "render_tree_json": str(tree_path),
        "equation_text_overlap_candidates": equation_overlaps,
        "square_wrap_text_overlap_candidates": square_wrap_text_overlaps,
        "deferred_square_picture_top_drift_candidates": deferred_square_picture_top_drifts,
        "right_table_left_strip_text_deficit_candidates": right_table_left_strip_text_deficits,
        "question_title_text_overlap_candidates": question_title_overlaps,
        "line_order_overlap_candidates": line_order_overlaps,
        "render_tree_frame_tail_overflow_candidates": frame_tail_overflows,
        "render_tree_frame_tail_overflow_suppressed_candidates": suppressed_frame_tail_overflows,
        "question_marker_drift_candidates": question_marker_drifts,
        "legacy_glyph_visual_candidates": legacy_glyph_visual_candidates,
        "annotated": str(annotated) if annotated else None,
    }


def make_annotation(
    rhwp: Image.Image,
    pdf: Image.Image,
    rhwp_frame: tuple[int, int, int, int],
    pdf_frame: tuple[int, int, int, int],
    rhwp_out: tuple[int, int, int, int, int] | None,
    pdf_out: tuple[int, int, int, int, int] | None,
    flags: list[str],
    key: str,
    page_index: int,
    out_path: Path,
    render_overlays: dict[str, list[dict[str, object]]] | None = None,
) -> Path:
    label_h = 40
    gutter = 16
    width = max(rhwp.width, pdf.width)
    height = max(rhwp.height, pdf.height)
    canvas = Image.new("RGB", (width * 2 + gutter, height + label_h), "white")
    canvas.paste(rhwp, (0, label_h))
    canvas.paste(pdf, (width + gutter, label_h))
    draw = ImageDraw.Draw(canvas)
    font = label_font()
    draw.text((8, 8), f"{key} p{page_index + 1:03d} rhwp flags={','.join(flags)}", fill=(180, 0, 0), font=font)
    draw.text((width + gutter + 8, 8), f"{key} p{page_index + 1:03d} pdf", fill=(20, 20, 20), font=font)
    for offset_x, frame, out in ((0, rhwp_frame, rhwp_out), (width + gutter, pdf_frame, pdf_out)):
        left, top, right, bottom = frame
        draw.rectangle(
            [offset_x + left, label_h + top, offset_x + right, label_h + bottom],
            outline=(0, 120, 255),
            width=2,
        )
        if out:
            x0, y0, x1, y1, _ = out
            draw.rectangle(
                [offset_x + x0, label_h + y0, offset_x + x1, label_h + y1],
                outline=(255, 0, 0),
                width=3,
            )
    if render_overlays:
        draw_render_tree_overlays(draw, label_h, render_overlays, width + gutter)
    out_path.parent.mkdir(parents=True, exist_ok=True)
    canvas.save(out_path)
    return out_path


def draw_render_tree_overlays(
    draw: ImageDraw.ImageDraw,
    label_h: int,
    render_overlays: dict[str, list[dict[str, object]]],
    pdf_offset_x: int,
) -> None:
    font = label_font()

    for index, item in enumerate(render_overlays.get("column_line_band_drift", [])[:4]):
        drift = item.get("drift")
        if not isinstance(drift, dict):
            continue
        label = (
            f"column flow c{item.get('column')} "
            f"mean={drift.get('mean_abs_delta_px')} "
            f"p90={drift.get('p90_abs_delta_px')} "
            f"max={drift.get('max_abs_delta_px')}"
        )
        draw.text((18, label_h + 18 + index * 20), label, fill=(180, 0, 0), font=font)

    for index, item in enumerate(render_overlays.get("column_text_flow_collapse", [])[:4]):
        drift = item.get("drift")
        if not isinstance(drift, dict):
            continue
        label = (
            f"TEXT FLOW COLLAPSE c{item.get('column')} "
            f"band-delta={item.get('band_count_delta')} "
            f"mean={drift.get('mean_abs_delta_px')} p90={drift.get('p90_abs_delta_px')}"
        )
        draw.text((18, label_h + 110 + index * 20), label, fill=(220, 0, 0), font=font)

    def draw_bbox(
        box: object,
        color: tuple[int, int, int],
        width: int = 3,
        *,
        offset_x: int = 0,
    ) -> tuple[float, float] | None:
        if not isinstance(box, list) or len(box) != 4:
            return None
        try:
            x, y, w, h = (float(v) for v in box)
        except (TypeError, ValueError):
            return None
        draw.rectangle(
            [offset_x + x, label_h + y, offset_x + x + w, label_h + y + h],
            outline=color,
            width=width,
        )
        return offset_x + x, label_h + y

    for item in render_overlays.get("question_marker_drift", [])[:8]:
        anchor = draw_bbox(item.get("rhwp_bbox"), (255, 0, 0), 3)
        draw_bbox(item.get("pdf_bbox"), (0, 140, 0), 3, offset_x=pdf_offset_x)
        if anchor is not None:
            x, y = anchor
            label = (
                f"{item.get('question')} "
                f"p {item.get('rhwp_page')} vs {item.get('pdf_page')} "
                f"dy={item.get('y_delta_px')} "
                f"{','.join(str(v) for v in item.get('reasons', []))}"
            )
            draw.text((x, max(label_h + 2, y - 18)), label, fill=(255, 0, 0), font=font)
    for item in render_overlays.get("line_order_overlap", [])[:6]:
        anchor = draw_bbox(item.get("prev_bbox"), (116, 59, 205), 3)
        draw_bbox(item.get("next_bbox"), (255, 128, 0), 3)
        if anchor is not None:
            x, y = anchor
            label = (
                f"line {item.get('question') or ''} "
                f"pi {item.get('prev_pi')}->{item.get('next_pi')} "
                f"r={item.get('overlap_ratio')}"
            )
            draw.text((x, max(label_h + 2, y - 18)), label, fill=(116, 59, 205), font=font)
    for item in render_overlays.get("render_tree_frame_tail_overflow", [])[:6]:
        anchor = draw_bbox(item.get("bbox"), (255, 0, 0), 3)
        if anchor is not None:
            x, y = anchor
            label = (
                f"frame tail pi {item.get('pi')} "
                f"c{item.get('column')} +{item.get('overflow_px')}px"
            )
            draw.text((x, max(label_h + 2, y - 18)), label, fill=(255, 0, 0), font=font)
    for item in render_overlays.get("equation_text_overlap", [])[:4]:
        anchor = draw_bbox(item.get("equation_bbox"), (255, 160, 0), 2)
        draw_bbox(item.get("text_bbox"), (220, 0, 160), 2)
        if anchor is not None:
            x, y = anchor
            label = f"eq/text pi {item.get('text_pi')} r={item.get('overlap_ratio')}"
            draw.text((x, max(label_h + 2, y - 18)), label, fill=(180, 80, 0), font=font)
    for item in render_overlays.get("square_wrap_text_overlap", [])[:4]:
        anchor = draw_bbox(item.get("image_bbox"), (220, 0, 0), 3)
        draw_bbox(item.get("first_line_bbox"), (255, 140, 0), 2)
        draw_bbox(item.get("last_line_bbox"), (255, 140, 0), 2)
        if anchor is not None:
            x, y = anchor
            label = (
                f"{item.get('text_wrap')} wrap/text pi {item.get('pi')} "
                f"c{item.get('ci')} lines={item.get('overlap_line_count')}"
            )
            draw.text((x, max(label_h + 2, y - 18)), label, fill=(220, 0, 0), font=font)
    for item in render_overlays.get("right_table_left_strip_text_deficit", [])[:4]:
        anchor = draw_bbox(item.get("left_strip_bbox"), (220, 0, 0), 3)
        draw_bbox(item.get("table_bbox"), (255, 140, 0), 2)
        if anchor is not None:
            x, y = anchor
            label = (
                f"table left strip pi {item.get('pi')} c{item.get('ci')} "
                f"ink={item.get('rhwp_ink_pixels')}/{item.get('pdf_ink_pixels')}"
            )
            draw.text((x, max(label_h + 2, y - 18)), label, fill=(220, 0, 0), font=font)
    for item in render_overlays.get("deferred_square_picture_top_drift", [])[:4]:
        anchor = draw_bbox(item.get("image_bbox"), (180, 0, 180), 3)
        draw_bbox(item.get("first_wrap_line_bbox"), (110, 0, 180), 2)
        if anchor is not None:
            x, y = anchor
            label = (
                f"deferred Square pi {item.get('pi')} c{item.get('ci')} "
                f"+{item.get('image_top_drift_px')}px"
            )
            draw.text((x, max(label_h + 2, y - 18)), label, fill=(180, 0, 180), font=font)
    for item in render_overlays.get("question_title_text_overlap", [])[:4]:
        anchor = draw_bbox(item.get("title_bbox"), (0, 150, 180), 2)
        draw_bbox(item.get("next_bbox"), (220, 60, 0), 2)
        if anchor is not None:
            x, y = anchor
            label = f"title pi {item.get('title_pi')}->{item.get('next_pi')}"
            draw.text((x, max(label_h + 2, y - 18)), label, fill=(0, 120, 140), font=font)
    for item in render_overlays.get("legacy_glyph_visual", [])[:6]:
        anchor = draw_bbox(item.get("bbox"), (180, 0, 180), 3)
        if anchor is not None:
            x, y = anchor
            codes = ",".join(str(value) for value in item.get("codepoints", []))
            label = (
                f"legacy glyph pi {item.get('pi')} "
                f"ink={item.get('ink_match_percent')}% {codes}"
            )
            draw.text((x, max(label_h + 2, y - 18)), label, fill=(180, 0, 180), font=font)


def analyze_pages(
    rhwp_pngs: list[Path],
    pdf_pngs: list[Path],
    svg_paths: list[Path],
    tree_paths: list[Path],
    analysis_dir: Path,
    key: str,
    pdf_question_markers: list[dict[str, object]],
    endnote_shape: dict[str, object],
    pixel_diff_threshold: int,
) -> dict[str, object]:
    page_count = min(len(rhwp_pngs), len(pdf_pngs), len(svg_paths), len(tree_paths))
    page_numbers = [page_num(path) for path in rhwp_pngs[:page_count]]
    rhwp_question_markers = collect_render_tree_question_markers(
        tree_paths[:page_count],
        rhwp_pngs[:page_count],
        page_numbers,
    )
    question_marker_drifts_by_page = build_question_marker_drifts(rhwp_question_markers, pdf_question_markers)

    question_flow_path = analysis_dir / "question_flow.json"
    question_flow_path.write_text(
        json.dumps(
            {
                "rhwp_question_markers": rhwp_question_markers,
                "pdf_question_markers": pdf_question_markers,
                "question_marker_drifts_by_page": question_marker_drifts_by_page,
            },
            ensure_ascii=False,
            indent=2,
        )
        + "\n",
        encoding="utf-8",
    )

    pages = [
        analyze_page(
            rhwp_pngs[index],
            pdf_pngs[index],
            svg_paths[index],
            tree_paths[index],
            analysis_dir,
            key,
            page_numbers[index] - 1,
            question_marker_drifts_by_page.get(page_numbers[index], []),
            endnote_shape,
            pixel_diff_threshold,
        )
        for index in range(page_count)
    ]
    flagged_pages = [page for page in pages if page["flags"]]
    metrics_path = analysis_dir / "metrics.json"
    metrics_path.write_text(json.dumps(pages, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    summary = {
        "analyzed_pages": page_count,
        "flagged_page_count": len(flagged_pages),
        "frame_overflow_pages": [page["page"] for page in flagged_pages if "frame_overflow_pixels" in page["flags"]],
        "content_bottom_drift_pages": [page["page"] for page in flagged_pages if "content_bottom_drift" in page["flags"]],
        "red_marker_drift_pages": [page["page"] for page in flagged_pages if "red_marker_drift" in page["flags"]],
        "question_marker_flow_drift_pages": [
            page["page"] for page in flagged_pages if "question_marker_flow_drift" in page["flags"]
        ],
        "line_band_drift_pages": [page["page"] for page in flagged_pages if "line_band_drift" in page["flags"]],
        "column_line_band_drift_pages": [
            page["page"] for page in flagged_pages if "column_line_band_drift" in page["flags"]
        ],
        "column_text_flow_collapse_pages": [
            page["page"] for page in flagged_pages if "column_text_flow_collapse" in page["flags"]
        ],
        "large_ink_region_drift_pages": [
            page["page"] for page in flagged_pages if "large_ink_region_drift" in page["flags"]
        ],
        "endnote_separator_gap_drift_pages": [
            page["page"] for page in flagged_pages if "endnote_separator_gap_drift" in page["flags"]
        ],
        "endnote_separator_observed_pages": [
            page["page"]
            for page in pages
            if page["endnote_shape_ui"]["separator_visible"]
            and (
                page["endnote_separator_gap"]["rhwp"]["selected"]
                or page["endnote_separator_gap"]["pdf"]["selected"]
            )
        ],
        "endnote_separator_gap_pages": [
            page["page"]
            for page in pages
            if page["endnote_separator_gap"]["gap_delta_px"] is not None
        ],
        "endnote_no_separator_content_pages": [
            page["page"]
            for page in pages
            if not page["endnote_shape_ui"]["separator_visible"]
            and page["endnote_no_separator_content_start"] is not None
            and (
                page["endnote_no_separator_content_start"]["rhwp"]["content_start_y"] is not None
                or page["endnote_no_separator_content_start"]["pdf"]["content_start_y"] is not None
            )
        ],
        "between_notes_marker_gap_pages": [
            page["page"]
            for page in pages
            if page["between_notes_marker_gap"]["paired_gap_count"] > 0
        ],
        "equation_text_overlap_pages": [page["page"] for page in flagged_pages if "equation_text_overlap" in page["flags"]],
        "square_wrap_text_overlap_pages": [
            page["page"] for page in flagged_pages if "square_wrap_text_overlap" in page["flags"]
        ],
        "deferred_square_picture_top_drift_pages": [
            page["page"]
            for page in flagged_pages
            if "deferred_square_picture_top_drift" in page["flags"]
        ],
        "right_table_left_strip_text_deficit_pages": [
            page["page"]
            for page in flagged_pages
            if "right_table_left_strip_text_deficit" in page["flags"]
        ],
        "question_title_text_overlap_pages": [
            page["page"] for page in flagged_pages if "question_title_text_overlap" in page["flags"]
        ],
        "line_order_overlap_pages": [page["page"] for page in flagged_pages if "line_order_overlap" in page["flags"]],
        "render_tree_frame_tail_overflow_pages": [
            page["page"] for page in flagged_pages if "render_tree_frame_tail_overflow" in page["flags"]
        ],
        "question_marker_drift_pages": [
            page["page"] for page in flagged_pages if "question_marker_drift" in page["flags"]
        ],
        "legacy_glyph_visual_pages": [
            page["page"] for page in flagged_pages if "legacy_glyph_visual_mismatch" in page["flags"]
        ],
        "metrics_json": str(metrics_path),
        "question_flow_json": str(question_flow_path),
    }
    flagged_path = analysis_dir / "flagged_pages.json"
    flagged_path.write_text(json.dumps(flagged_pages, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(
        f"analysis: {key} flagged={len(flagged_pages)}/{page_count} "
        f"frame={summary['frame_overflow_pages']} red={summary['red_marker_drift_pages']} "
        f"qflow={summary['question_marker_flow_drift_pages']} "
        f"line={summary['line_band_drift_pages']} column={summary['column_line_band_drift_pages']} "
        f"flowcollapse={summary['column_text_flow_collapse_pages']} "
        f"sep={summary['endnote_separator_gap_drift_pages']} "
        f"eq={summary['equation_text_overlap_pages']} "
        f"wrap={summary['square_wrap_text_overlap_pages']} "
        f"deferred={summary['deferred_square_picture_top_drift_pages']} "
        f"tablewrap={summary['right_table_left_strip_text_deficit_pages']} "
        f"title={summary['question_title_text_overlap_pages']} "
        f"order={summary['line_order_overlap_pages']} "
        f"tail={summary['render_tree_frame_tail_overflow_pages']} "
        f"question={summary['question_marker_drift_pages']} "
        f"large={summary['large_ink_region_drift_pages']} "
        f"glyph={summary['legacy_glyph_visual_pages']}",
        flush=True,
    )
    return {"summary": summary, "flagged_pages": flagged_pages}


def fontconfig_label_font_path() -> Path | None:
    fc_match = shutil.which("fc-match")
    if not fc_match:
        return None
    for family in LABEL_FONTCONFIG_FAMILIES:
        proc = subprocess.run(
            [fc_match, "-f", "%{file}\n", family],
            text=True,
            capture_output=True,
            check=False,
        )
        if proc.returncode != 0:
            continue
        font_path = Path(proc.stdout.splitlines()[0].strip()) if proc.stdout.strip() else None
        if font_path and font_path.exists():
            return font_path
    return None


def env_label_font_paths() -> list[Path]:
    env_value = os.environ.get(LABEL_FONT_ENV)
    if not env_value:
        return []
    return [
        Path(os.path.expandvars(os.path.expanduser(item)))
        for item in env_value.split(os.pathsep)
        if item.strip()
    ]


def known_label_font_paths() -> list[Path]:
    current = platform.system()
    platform_order = [current, *(name for name in LABEL_FONT_PATHS_BY_PLATFORM if name != current)]
    return [
        Path(font_path)
        for platform_name in platform_order
        for font_path in LABEL_FONT_PATHS_BY_PLATFORM.get(platform_name, ())
    ]


def dedupe_paths(paths: list[Path]) -> list[Path]:
    deduped: list[Path] = []
    seen: set[str] = set()
    for path in paths:
        key = str(path)
        if key in seen:
            continue
        seen.add(key)
        deduped.append(path)
    return deduped


def configured_label_font_paths() -> list[Path]:
    paths = env_label_font_paths()
    fc_path = fontconfig_label_font_path()
    if fc_path:
        paths.append(fc_path)
    paths.extend(known_label_font_paths())
    return dedupe_paths(paths)


@lru_cache(maxsize=1)
def label_font() -> ImageFont.ImageFont:
    # 로드 가능한 라틴 글꼴도 한글을 .notdef 사각형으로 그릴 수 있다.
    # 문서 본문용 글꼴 선택과 별개로, 도구의 범례·판정 문자를 실제로 지원하는지 확인한다.
    fallback = Path(__file__).resolve().parents[1] / "ttfs/opensource/NotoSansKR-Regular.ttf"
    for font_path in dedupe_paths([*configured_label_font_paths(), fallback]):
        if font_path.exists():
            try:
                font = ImageFont.truetype(str(font_path), 18)
            except OSError:
                continue
            if label_font_has_required_glyphs(font_path):
                return font
    raise RuntimeError(
        "Visual Sweep 한글 라벨을 표시할 글꼴이 없습니다. "
        f"{LABEL_FONT_ENV}에 한글을 지원하는 글꼴을 지정하거나 {fallback}을 확인하세요."
    )


def label_font_has_required_glyphs(font_path: Path) -> bool:
    """FreeType이 선택하는 첫 face의 Unicode cmap에서 라벨 문자 지원을 확인한다."""
    from fontTools.ttLib import TTFont, TTLibError

    try:
        with TTFont(font_path, fontNumber=0, lazy=True) as font:
            cmap = font.getBestCmap() if "cmap" in font else None
            return bool(cmap) and all(
                cmap.get(ord(char)) not in (None, ".notdef")
                for char in LABEL_FONT_REQUIRED_TEXT
                if not char.isspace()
            )
    except (OSError, TTLibError):
        return False


def label_line_height(font: ImageFont.ImageFont) -> int:
    """라벨 한 줄의 높이(px)를 반환한다. 글꼴이 비어 있어도 최소 높이를 보장한다."""
    bbox = font.getbbox("Ag가")
    return max(12, bbox[3] - bbox[1] + 4)


def wrap_label_lines(
    text: str, font: ImageFont.ImageFont, max_width: int
) -> list[str]:
    """[#7349] 라벨을 캔버스 폭 안에서 접는다.

    긴 대상 키와 지표 조합을 한 줄로 그리면 오른쪽에서 잘렸다. 문서 이미지는 보존하고
    라벨만 여러 줄로 나눈다. 공백 기준으로 접되 한 낱말이 폭보다 길면 문자 단위로 자른다."""
    if max_width <= 0:
        return [text]

    def width_of(value: str) -> int:
        bbox = font.getbbox(value)
        return bbox[2] - bbox[0]

    lines: list[str] = []
    current = ""
    for token in text.split(" "):
        candidate = f"{current} {token}".strip()
        if current and width_of(candidate) > max_width:
            lines.append(current)
            current = token
        else:
            current = candidate
        while width_of(current) > max_width and len(current) > 1:
            cut = len(current)
            while cut > 1 and width_of(current[:cut]) > max_width:
                cut -= 1
            lines.append(current[:cut])
            current = current[cut:]
    if current:
        lines.append(current)
    return lines or [text]


def draw_label_block(
    draw: ImageDraw.ImageDraw,
    xy: tuple[int, int],
    lines: list[str],
    font: ImageFont.ImageFont,
    fill: tuple[int, int, int],
) -> None:
    x, y = xy
    step = label_line_height(font)
    for index, line in enumerate(lines):
        draw.text((x, y + index * step), line, fill=fill, font=font)


def padded_pair(left_image: Image.Image, right_image: Image.Image) -> tuple[Image.Image, Image.Image]:
    width = max(left_image.width, right_image.width)
    height = max(left_image.height, right_image.height)
    left = Image.new("RGB", (width, height), "white")
    right = Image.new("RGB", (width, height), "white")
    left.paste(page_rgb(left_image), (0, 0))
    right.paste(page_rgb(right_image), (0, 0))
    return left, right


def overlay_color(
    rhwp_pixel: tuple[int, int, int],
    pdf_pixel: tuple[int, int, int],
    *,
    threshold: int,
) -> tuple[tuple[int, int, int], bool, bool, bool]:
    max_delta = max(abs(rhwp_pixel[channel] - pdf_pixel[channel]) for channel in range(3))
    rhwp_ink = is_content_pixel(rhwp_pixel)
    pdf_ink = is_content_pixel(pdf_pixel)
    union_ink = rhwp_ink or pdf_ink
    if max_delta <= threshold:
        avg = tuple((rhwp_pixel[channel] + pdf_pixel[channel]) // 2 for channel in range(3))
        gray = int(avg[0] * 0.299 + avg[1] * 0.587 + avg[2] * 0.114)
        return (gray, gray, gray), False, union_ink, False
    if rhwp_ink and not pdf_ink:
        return (40, 100, 255), True, union_ink, True
    if pdf_ink and not rhwp_ink:
        return (255, 40, 40), True, union_ink, True
    if rhwp_ink and pdf_ink:
        return (255, 150, 0), True, union_ink, True
    return (255, 190, 220), True, union_ink, False


def make_overlay_page(
    rhwp_path: Path,
    pdf_path: Path,
    out_path: Path,
    key: str,
    page_index: int,
    *,
    pixel_diff_threshold: int,
) -> dict[str, object]:
    rhwp_raw = open_page_rgb(rhwp_path)
    pdf_raw = open_page_rgb(pdf_path)
    rhwp, pdf = padded_pair(rhwp_raw, pdf_raw)
    width, height = rhwp.size
    overlay = Image.new("RGB", (width, height), "white")
    rhwp_px = rhwp.load()
    pdf_px = pdf.load()
    out_px = overlay.load()

    diff_pixels = 0
    ink_union_pixels = 0
    ink_diff_pixels = 0
    max_channel_delta = 0
    total_abs_delta = 0
    bbox_min_x = width
    bbox_min_y = height
    bbox_max_x = -1
    bbox_max_y = -1

    for y in range(height):
        for x in range(width):
            rhwp_pixel = rhwp_px[x, y]
            pdf_pixel = pdf_px[x, y]
            channel_deltas = [abs(rhwp_pixel[channel] - pdf_pixel[channel]) for channel in range(3)]
            max_delta = max(channel_deltas)
            max_channel_delta = max(max_channel_delta, max_delta)
            total_abs_delta += sum(channel_deltas)
            color, is_diff, union_ink, ink_diff = overlay_color(
                rhwp_pixel,
                pdf_pixel,
                threshold=pixel_diff_threshold,
            )
            out_px[x, y] = color
            if union_ink:
                ink_union_pixels += 1
            if is_diff:
                diff_pixels += 1
                bbox_min_x = min(bbox_min_x, x)
                bbox_min_y = min(bbox_min_y, y)
                bbox_max_x = max(bbox_max_x, x)
                bbox_max_y = max(bbox_max_y, y)
            if ink_diff:
                ink_diff_pixels += 1

    total_pixels = width * height
    diff_ratio = diff_pixels / total_pixels if total_pixels else 0.0
    ink_diff_ratio = ink_diff_pixels / ink_union_pixels if ink_union_pixels else 0.0
    pixel_match_percent = (1.0 - diff_ratio) * 100.0
    ink_match_percent = (1.0 - ink_diff_ratio) * 100.0 if ink_union_pixels else None
    visual_accuracy_proxy_percent = ink_match_percent if ink_match_percent is not None else pixel_match_percent
    tolerant_radius_px = 2
    silhouette_details = subpixel_tolerant_content_match_details(
        rhwp, pdf, radius_px=tolerant_radius_px
    )
    diff_bbox = None
    if bbox_max_x >= 0:
        diff_bbox = [bbox_min_x, bbox_min_y, bbox_max_x, bbox_max_y]

    font = label_font()
    title_lines = wrap_label_lines(f"{key} p{page_index + 1:03d}", font, width - 16)
    # 범례를 이미지에 포함해 원본의 글자색과 차이 표시색을 구별한다.
    comment_lines = [
        line
        for label in (OVERLAY_LEGEND, *review_comment_lines(silhouette_details))
        for line in wrap_label_lines(label, font, width - 16)
    ]
    # [#7349] 긴 대상 키와 한국어 검토 설명을 모두 캔버스 폭 안에서 접는다.
    label_h = max(30, 10 + len(title_lines) * label_line_height(font))
    footer_h = max(30, 10 + len(comment_lines) * label_line_height(font))
    canvas = Image.new("RGB", (width, height + label_h + footer_h), "white")
    canvas.paste(overlay, (0, label_h))
    draw = ImageDraw.Draw(canvas)
    draw_label_block(draw, (8, 5), title_lines, font, (20, 20, 20))
    draw_label_block(
        draw, (8, label_h + height + 5), comment_lines, font, (20, 20, 20)
    )
    out_path.parent.mkdir(parents=True, exist_ok=True)
    canvas.save(out_path)

    return {
        "page": page_index + 1,
        "rhwp_png": str(rhwp_path),
        "pdf_png": str(pdf_path),
        "overlay_png": str(out_path),
        "width": width,
        "height": height,
        "pixel_diff_threshold": pixel_diff_threshold,
        "overlay_color_legend": {
            "rhwp_only": "blue",
            "pdf_only": "red",
            "both_different": "orange",
            "matching": "gray",
        },
        "total_pixels": total_pixels,
        "diff_pixels": diff_pixels,
        "diff_ratio": round(diff_ratio, 8),
        "pixel_match_percent": round(pixel_match_percent, 5),
        "ink_union_pixels": ink_union_pixels,
        "ink_diff_pixels": ink_diff_pixels,
        "ink_diff_ratio": round(ink_diff_ratio, 8) if ink_union_pixels else None,
        "ink_match_percent": round(ink_match_percent, 5) if ink_match_percent is not None else None,
        "visual_accuracy_proxy_percent": round(visual_accuracy_proxy_percent, 5),
        "tolerant_content_match_radius_px": tolerant_radius_px,
        **silhouette_details,
        "mean_abs_channel_delta": round(total_abs_delta / (total_pixels * 3), 3)
        if total_pixels
        else 0.0,
        "max_channel_delta": max_channel_delta,
        "diff_bbox": diff_bbox,
    }


def make_overlay_compares(
    rhwp_pngs: list[Path],
    pdf_pngs: list[Path],
    out_dir: Path,
    key: str,
    *,
    pixel_diff_threshold: int,
) -> dict[str, object]:
    count = min(len(rhwp_pngs), len(pdf_pngs))
    pages: list[Path] = []
    metrics: list[dict[str, object]] = []
    for index in range(count):
        page_number = page_num(rhwp_pngs[index])
        out = out_dir / f"overlay_{page_number:03d}.png"
        page_metrics = make_overlay_page(
            rhwp_pngs[index],
            pdf_pngs[index],
            out,
            key,
            page_number - 1,
            pixel_diff_threshold=pixel_diff_threshold,
        )
        pages.append(out)
        metrics.append(page_metrics)

    summary = overlay_summary_for_metrics(metrics, pixel_diff_threshold)
    metrics_path = out_dir / "overlay_metrics.json"
    metrics_path.write_text(
        json.dumps({"summary": summary, "pages": metrics}, ensure_ascii=False, indent=2) + "\n",
        encoding="utf-8",
    )
    return {"pages": pages, "metrics": metrics, "metrics_path": metrics_path, "summary": summary}


def review_comment_lines(metrics: dict[str, object]) -> list[str]:
    raw = metrics.get("silhouette_raw_match_percent")
    if not isinstance(raw, (int, float)):
        return ["판정값 raw 실루엣(2px 이웃) = 확인 불가."]
    labels = [f"판정값 raw 실루엣(2px 이웃) = {raw:.2f}%."]
    adjusted = metrics.get("tolerant_content_match_percent")
    reconciled = metrics.get("silhouette_boundary_reconciled_pixels")
    unmatched = metrics.get("silhouette_raw_unmatched_pixels")
    if (
        isinstance(adjusted, (int, float))
        and isinstance(reconciled, int)
        and isinstance(unmatched, int)
        and 0 < reconciled <= unmatched
    ):
        labels.append(
            f"진단용 색상 경계 보정 = {adjusted:.2f}% · "
            f"보정 {reconciled:,}픽셀 · 남은 불일치 {unmatched - reconciled:,}픽셀"
        )
    return labels


def make_review_panels(
    compare_pages: list[Path],
    overlay_pages: list[Path],
    overlay_metrics: list[dict[str, object]],
    out_dir: Path,
) -> list[Path]:
    overlays_by_page = {page_num(path): path for path in overlay_pages}
    review_pages: list[Path] = []
    gutter = 18
    for compare_path in compare_pages:
        page = page_num(compare_path)
        overlay_path = overlays_by_page.get(page)
        if overlay_path is None:
            continue
        compare = open_page_rgb(compare_path)
        overlay = open_page_rgb(overlay_path)
        width = compare.width + gutter + overlay.width
        # 겹침 이미지 자체가 상단 대상 키와 하단 한국어 지표를 이미 포함한다. 검토 이미지에서 같은
        # 하단 설명을 다시 만들면 지표가 두 번 출력되므로 두 패널의 최대 높이만 사용한다.
        height = max(compare.height, overlay.height)
        canvas = Image.new("RGB", (width, height), "white")
        canvas.paste(compare, (0, 0))
        overlay_x = compare.width + gutter
        canvas.paste(overlay, (overlay_x, 0))
        out = out_dir / f"review_{page:03d}.png"
        out.parent.mkdir(parents=True, exist_ok=True)
        canvas.save(out)
        review_pages.append(out)
    return review_pages


def make_compares(rhwp_pngs: list[Path], pdf_pngs: list[Path], out_dir: Path, key: str) -> list[Path]:
    count = min(len(rhwp_pngs), len(pdf_pngs))
    font = label_font()
    pages: list[Path] = []
    for index in range(count):
        rhwp = open_page_rgb(rhwp_pngs[index])
        pdf = open_page_rgb(pdf_pngs[index])
        page_number = page_num(rhwp_pngs[index])
        width = max(rhwp.width, pdf.width)
        height = max(rhwp.height, pdf.height)
        gutter = 16
        # [#7349] 좌·우 라벨도 각 패널 폭 안에서 접는다.
        left_lines = wrap_label_lines(f"{key} p{page_number:03d} rhwp", font, width - 16)
        right_lines = wrap_label_lines(f"{key} p{page_number:03d} pdf", font, width - 16)
        label_h = max(
            30,
            10 + max(len(left_lines), len(right_lines)) * label_line_height(font),
        )
        canvas = Image.new("RGB", (width * 2 + gutter, height + label_h), "white")
        draw = ImageDraw.Draw(canvas)
        draw_label_block(draw, (8, 5), left_lines, font, (20, 20, 20))
        draw_label_block(draw, (width + gutter + 8, 5), right_lines, font, (20, 20, 20))
        canvas.paste(rhwp, (0, label_h))
        canvas.paste(pdf, (width + gutter, label_h))
        out = out_dir / f"compare_{page_number:03d}.png"
        canvas.save(out)
        pages.append(out)
    return pages


def make_contact_sheet(compare_pages: list[Path], out_path: Path) -> Path:
    if not compare_pages:
        raise SystemExit("비교 PNG가 없습니다.")
    cols = 2
    thumb_w = 520
    gap = 14
    font = label_font()
    thumbs: list[Image.Image] = []
    for page in compare_pages:
        image = open_page_rgb(page)
        ratio = thumb_w / image.width
        thumb = image.resize((thumb_w, max(1, int(image.height * ratio))))
        labeled = Image.new("RGB", (thumb.width, thumb.height + 26), "white")
        labeled.paste(thumb, (0, 26))
        ImageDraw.Draw(labeled).text((4, 2), page.stem, fill=(20, 20, 20), font=font)
        thumbs.append(labeled)

    rows = (len(thumbs) + cols - 1) // cols
    row_h = max(t.height for t in thumbs)
    sheet = Image.new("RGB", (cols * thumb_w + (cols - 1) * gap, rows * row_h + (rows - 1) * gap), "white")
    for i, thumb in enumerate(thumbs):
        x = (i % cols) * (thumb_w + gap)
        y = (i // cols) * (row_h + gap)
        sheet.paste(thumb, (x, y))
    out_path.parent.mkdir(parents=True, exist_ok=True)
    sheet.save(out_path)
    return out_path


def reference_print_png_rgb555(root: Path, pdf: Path) -> dict[str, str] | None:
    """한컴 2022 Hancom PDF Print의 이미지 색 전달을 기준 PDF에서 선택한다."""
    info = run(["pdfinfo", str(pdf)], cwd=root, verbose=False, encoding_errors="replace")
    values = {
        key.lower(): value.strip()
        for key, value in re.findall(r"^(Creator|Producer):[ \t]*([^\r\n]*)", info.stdout, re.MULTILINE)
    }
    if (re.fullmatch(r"Hwp 2022(?: [0-9]+(?:\.[0-9]+)*)?", values.get("creator", ""), re.IGNORECASE)
            and re.fullmatch(r"Hancom PDF(?: [0-9]+(?:\.[0-9]+)*)?", values.get("producer", ""), re.IGNORECASE)):
        return values
    return None


def document_page_counts(root: Path, pdf: Path, export_metadata: Path) -> dict[str, int]:
    """선택한 래스터 개수와 구별한 원본 두 문서의 전체 쪽수를 읽는다."""
    rhwp_count = load_json_object(export_metadata, "전체 쪽수").get("pageCount")
    # Some Windows Poppler builds emit legacy PDF metadata bytes even with
    # UTF-8 requested. Only the ASCII Pages field is authoritative here;
    # unrelated title/creator bytes must not break the reader thread.
    info = run(["pdfinfo", str(pdf)], cwd=root, verbose=False, encoding_errors="replace")
    match = re.search(r"^Pages:\s+(\d+)\s*$", info.stdout, re.MULTILINE)
    if isinstance(rhwp_count, bool) or not isinstance(rhwp_count, int) or rhwp_count < 1 or match is None:
        raise SystemExit("RHWP 또는 기준 PDF의 전체 쪽수를 확인할 수 없습니다.")
    pdf_count = int(match.group(1))
    if pdf_count < 1:
        raise SystemExit("기준 PDF의 전체 쪽수가 올바르지 않습니다.")
    return {"rhwp": rhwp_count, "pdf": pdf_count}


def silhouette_pair_metrics(pair):
    """이미지 경로만 작업자에게 전달하고 같은 지표·입력 해시를 계산한다."""
    page, rhwp_path, pdf_path = pair[:3]
    excluded = pair[3] if len(pair) == 4 else []
    with Image.open(rhwp_path) as rhwp, Image.open(pdf_path) as pdf:
        if excluded:
            if rhwp.size != pdf.size:
                raise ValueError(f"p{page}: 제외 영역 비교는 같은 크기의 원본 PNG가 필요합니다")
            for left, top, right, bottom in excluded:
                if not (0 <= left < right <= rhwp.width and 0 <= top < bottom <= rhwp.height):
                    raise ValueError(f"p{page}: 제외 영역이 PNG 밖에 있습니다")
            rhwp = mask_content_regions(rhwp.convert("RGB"), excluded)
            pdf = mask_content_regions(pdf.convert("RGB"), excluded)
        details = subpixel_tolerant_content_match_details(rhwp, pdf)
    if excluded:
        details["excluded_rectangles_px"] = [list(rect) for rect in excluded]
    return page, details, {
        "page": page,
        "rhwp_png": str(rhwp_path),
        "rhwp_sha256": hashlib.sha256(rhwp_path.read_bytes()).hexdigest(),
        "pdf_png": str(pdf_path),
        "pdf_sha256": hashlib.sha256(pdf_path.read_bytes()).hexdigest(),
    }


def write_silhouette_tsv(
    pairs: list[tuple[int, Path, Path]], out_dir: Path, key: str,
    *, document_counts: dict[str, int] | None = None, workers: int = 1,
    excluded_regions: dict[int, list[tuple[int, int, int, int]]] | None = None,
    exclusion_evidence: dict[str, object] | None = None,
    resume: bool = False, dpi: int | None = None,
) -> dict[str, object]:
    """이미지 증적을 새로 만들지 않고 같은 2px 보조 지표와 입력 해시만 저장한다."""
    if not pairs:
        raise SystemExit("실루엣 비교 입력이 없습니다.")
    out_dir.mkdir(parents=True, exist_ok=True)
    tsv = out_dir / "silhouette.tsv"
    checkpoint_dir = out_dir / "silhouette-metrics"
    if not resume:
        clean_dir(checkpoint_dir)
    else:
        if not checkpoint_dir.is_dir():
            raise SystemExit(f"실루엣 쪽 체크포인트가 없습니다: {checkpoint_dir}")
    checkpoint_identity = {
        "key": key,
        "pages": [page for page, _, _ in pairs],
        "exclusion_evidence": exclusion_evidence.get("sha256") if exclusion_evidence else None,
    }
    identity_path = checkpoint_dir / "manifest.json"
    if resume:
        if not identity_path.is_file() or load_json_object(identity_path, "실루엣 쪽 목록") != checkpoint_identity:
            raise SystemExit("실루엣 재개 대상의 쪽 목록 또는 제외 증거가 바뀌었습니다")
    else:
        write_json_atomic(identity_path, checkpoint_identity)
    tsv.unlink(missing_ok=True)
    write_json_atomic(out_dir / "silhouette_manifest.json", {
        "key": key, "mode": "silhouette_only", "run_state": "incomplete",
        "pr_review_gate": {"status": "not_evaluated", "reason": "실루엣 계산 진행 중"},
    })
    metrics = []
    inputs = []
    temporary_tsv = out_dir / "silhouette.tsv.tmp"
    with temporary_tsv.open("w", encoding="utf-8") as stream:
        header = "page\ttolerant_content_match_percent\tbelow_90\tsilhouette_raw_match_percent\tsilhouette_boundary_reconciled_pixels"
        stream.write(header + ("\texcluded_linked_image_regions" if exclusion_evidence is not None else "") + "\n")
        compare_pairs = [(page, rhwp, pdf, (excluded_regions or {}).get(page, []))
                         for page, rhwp, pdf in pairs] if excluded_regions else pairs
        producer = {
            "sweep": sha256_file(Path(__file__)),
            "image_helpers": sha256_file(Path(__file__).with_name("visual_sweep_images.py")),
            "exclusion_evidence": exclusion_evidence.get("sha256") if exclusion_evidence else None,
            "image_decoding": image_decoding_provenance(),
        }
        cached = {}
        missing = []
        for pair in compare_pairs:
            page, rhwp_path, pdf_path = pair[:3]
            path = checkpoint_dir / f"p{page:06d}.json"
            identity = {
                "rhwp_sha256": sha256_file(rhwp_path), "pdf_sha256": sha256_file(pdf_path),
                "excluded": [list(rect) for rect in (pair[3] if len(pair) == 4 else [])],
                "method": SILHOUETTE_METHOD, "producer": producer,
            }
            if resume and path.exists():
                saved = load_json_object(path, "실루엣 쪽 체크포인트")
                if saved.get("identity") != identity:
                    raise SystemExit(f"실루엣 p{page} 입력 또는 계산 환경이 바뀌었습니다")
                saved_input = saved["inputs"]
                saved_input.update({"rhwp_png": str(rhwp_path), "pdf_png": str(pdf_path)})
                cached[page] = (page, saved["details"], saved_input)
            else:
                missing.append(pair)
        for page, details, inputs_for_page in ordered_page_map(silhouette_pair_metrics, missing, workers):
            pair = next(item for item in compare_pairs if item[0] == page)
            identity = {
                "rhwp_sha256": inputs_for_page["rhwp_sha256"], "pdf_sha256": inputs_for_page["pdf_sha256"],
                "excluded": [list(rect) for rect in (pair[3] if len(pair) == 4 else [])],
                "method": SILHOUETTE_METHOD, "producer": producer,
            }
            write_json_atomic(checkpoint_dir / f"p{page:06d}.json", {
                "identity": identity, "details": details, "inputs": inputs_for_page,
            })
            cached[page] = (page, details, inputs_for_page)
        for page in sorted(cached):
            _, details, inputs_for_page = cached[page]
            value = details["tolerant_content_match_percent"]
            metrics.append({"page": page, **details})
            stream.write(f"{page}\t{value:.2f}\t{int(details['silhouette_raw_match_percent'] < PR_REVIEW_MIN_RAW_MATCH_PERCENT)}"
                         f"\t{details['silhouette_raw_match_percent']:.2f}"
                         f"\t{details['silhouette_boundary_reconciled_pixels']}"
                         + (f"\t{len((excluded_regions or {}).get(page, []))}" if exclusion_evidence is not None else "") + "\n")
            inputs.append(inputs_for_page)
    temporary_tsv.replace(tsv)
    gate = pr_review_gate(metrics, font_mismatch_evidence=None, document_page_counts=document_counts)
    if gate["status"] == "passed":
        gate = {**gate, "status": "not_evaluated", "reason": "실루엣 보조값만 산출; 직접 시각·각주·본문 소유 검토 필요"}
    manifest = {
        "key": key, "mode": "silhouette_only", "run_state": "complete",
        "requested_pages": [page for page, _, _ in pairs],
        "completed_pages": [page for page, _, _ in pairs],
        "missing_pages": [], "tsv": str(tsv), "tsv_sha256": sha256_file(tsv),
        "dpi": dpi, "radius_px": 2,
        "inputs": inputs, "metrics": metrics, "silhouette_method": SILHOUETTE_METHOD,
        "image_decoding": image_decoding_provenance(),
        "color_tolerance": DEFAULT_PIXEL_DIFF_THRESHOLD, "pr_review_gate": gate,
    }
    if exclusion_evidence is not None:
        manifest["excluded_regions"] = exclusion_evidence
        if gate["status"] != "re_review_required":
            manifest["pr_review_gate"] = {**gate, "status": "not_evaluated",
                "reason": "외부 연결 그림 영역 제외 비교; 해당 영역과 겹친 내용은 검증하지 않았습니다"}
    write_json_atomic(out_dir / "silhouette_manifest.json", manifest)
    print(f"실루엣 보조값 {len(pairs)}쪽: {tsv}", flush=True)
    # 표시값은 TSV와 같은 정밀도로 출력하고 실제 일치 여부는 정수 픽셀로 센다.
    # 출력이 100.00%여도 반올림 전 미대응 픽셀이 있을 수 있다.
    minimum = min(float(item["silhouette_raw_match_percent"]) for item in metrics)
    unmatched = [item.get("silhouette_raw_unmatched_pixels") for item in metrics]
    exact = sum(value == 0 for value in unmatched) if all(type(value) is int for value in unmatched) else None
    print(json.dumps({"key": key, "pages": len(metrics), "minimum": f"{minimum:.2f}",
                      "exact100": exact}, ensure_ascii=False), flush=True)
    return manifest


def load_linked_image_exclusions(path: Path) -> tuple[dict[int, list[tuple[int, int, int, int]]], dict[str, object]]:
    """명시된 원본·PDF 해시와 쪽별 연결 그림 영역을 검증한다."""
    evidence = json.loads(path.read_text(encoding="utf-8"))
    if evidence.get("kind") != "linked-image-exclusions-v1" or evidence.get("dpi") != 96:
        raise ValueError("외부 그림 제외 증거의 종류 또는 DPI가 올바르지 않습니다")
    for label in ("source", "pdf"):
        entry = evidence.get(label, {})
        target = Path(entry.get("path", ""))
        if not target.is_file() or sha256_file(target) != entry.get("sha256"):
            raise ValueError(f"외부 그림 제외 증거의 {label} 해시가 다릅니다")
    regions: dict[int, list[tuple[int, int, int, int]]] = {}
    for entry in evidence.get("regions", []):
        page, rect = entry.get("page"), entry.get("rect_px")
        if type(page) is not int or page < 1 or not isinstance(rect, list) or len(rect) != 4 or any(type(v) is not int for v in rect):
            raise ValueError("외부 그림 제외 쪽 또는 사각형이 올바르지 않습니다")
        if not entry.get("external_path") or not entry.get("control"):
            raise ValueError("외부 그림 제외에는 원본 경로와 컨트롤 주소가 필요합니다")
        regions.setdefault(page, []).append(tuple(rect))
    if not regions:
        raise ValueError("외부 그림 제외 영역이 없습니다")
    assets = evidence.get("assets", [])
    if not isinstance(assets, list):
        raise ValueError("연결 그림 공급 목록은 배열이어야 합니다")
    names = set()
    for asset in assets:
        name, target = asset.get("name"), Path(asset.get("path", ""))
        if (not isinstance(name, str) or not name or Path(name).name != name
                or "\\" in name or name in names):
            raise ValueError("연결 그림 공급 파일명은 고유한 basename이어야 합니다")
        if not target.is_file() or sha256_file(target) != asset.get("sha256"):
            raise ValueError(f"연결 그림 공급 파일 해시가 다릅니다: {name}")
        names.add(name)
    if assets:
        expected = {entry["external_path"].replace("\\", "/").rsplit("/", 1)[-1]
                    for entry in evidence["regions"]}
        if names != expected:
            raise ValueError("연결 그림 공급 목록과 제외 컨트롤의 파일명이 다릅니다")
    return regions, {"manifest": str(path), "sha256": sha256_file(path),
                     "kind": evidence["kind"], "dpi": 96,
                     "source": evidence["source"], "pdf": evidence["pdf"],
                     "regions": evidence["regions"], "assets": assets,
                     "limitation": "영역 안의 그림과 겹친 글자·다른 내용도 비교하지 않음"}


def validate_linked_image_regions(trees: list[Path], regions: list[dict[str, object]]) -> None:
    """실제 출력 쪽의 그림 상자가 제외 증거와 같을 때만 마스크한다."""
    by_page = {page_num(path): path for path in trees}
    for entry in regions:
        page = entry["page"]
        if page not in by_page:
            continue  # 선택 페이지에 없는 제외 영역은 적용하지 않는다.
        match = re.fullmatch(r"section(\d+)/para(\d+)/control(\d+)", entry["control"])
        if not match:
            raise ValueError(f"p{page}: 그림 컨트롤 주소 형식 오류")
        if int(match.group(1)) != 0:
            raise ValueError(f"p{page}: 렌더 트리에서 첫 구역 이외의 컨트롤을 확인할 수 없습니다")
        para, control = int(match.group(2)), int(match.group(3))
        matches = []
        def visit(node):
            if node.get("type") == "Image" and node.get("pi") == para and node.get("ci") == control:
                matches.append(node)
            for child in node.get("children", []):
                visit(child)
        visit(json.loads(by_page[page].read_text(encoding="utf-8")))
        if len(matches) != 1:
            raise ValueError(f"p{page}: 연결 그림 컨트롤을 하나로 확인할 수 없습니다")
        box = matches[0]["bbox"]
        rect = [math.floor(box["x"]), math.floor(box["y"]),
                math.ceil(box["x"] + box["w"]), math.ceil(box["y"] + box["h"])]
        if rect != entry["rect_px"]:
            raise ValueError(f"p{page}: 연결 그림 렌더 상자가 제외 영역과 다릅니다")


def silhouette_png_pairs(
    rhwp_dir: Path, pdf_dir: Path, selected_pages: list[int] | None
) -> list[tuple[int, Path, Path]]:
    """기존 래스터의 쪽 번호 누락·중복을 묵인하거나 작은 쪽수에 맞춰 자르지 않는다."""
    def indexed(directory: Path) -> dict[int, Path]:
        result = {}
        for path in sorted(directory.glob("*.png")):
            page = page_num(path)
            if page in result:
                raise SystemExit(f"중복 raster 쪽 번호: {directory} p{page}")
            result[page] = path
        return result

    rhwp = indexed(rhwp_dir)
    pdf = indexed(pdf_dir)
    requested = selected_pages or sorted(set(rhwp) | set(pdf))
    missing = [page for page in requested if page not in rhwp or page not in pdf]
    if missing:
        raise SystemExit(f"실루엣 입력 쪽 누락: {missing}; rhwp={len(rhwp)}, pdf={len(pdf)}")
    return [(page, rhwp[page], pdf[page]) for page in requested]


def custom_targets_from_args(args: argparse.Namespace) -> list[Target]:
    targets: list[Target] = []
    if args.hwp or args.pdf:
        if not args.hwp or not args.pdf:
            raise SystemExit("--hwp와 --pdf는 함께 지정해야 합니다.")
        key = args.key or Path(args.hwp).stem
        targets.append(Target(safe_target_key(key), Path(args.hwp), Path(args.pdf)))

    for item in args.file_target or []:
        key, document_path, pdf_path = item
        targets.append(Target(safe_target_key(key), Path(document_path), Path(pdf_path)))
    return dedupe_target_keys(targets)


def linked_image_records(root: Path, paths: list[Path]) -> list[dict[str, str]]:
    """WASM에 공급할 연결 그림의 실제 바이트와 고유 파일명을 고정한다."""
    records = []
    names = set()
    for path in paths:
        requested = resolve_input_path(root, path)
        name = requested.name
        source = requested.resolve()
        if not source.is_file():
            raise SystemExit(f"연결 그림 파일이 없습니다: {source}")
        if name.casefold() in names:
            raise SystemExit(f"연결 그림 파일명이 중복됩니다: {name}")
        names.add(name.casefold())
        records.append({"name": name, "path": str(source), "sha256": sha256_file(source)})
    return records


def dedupe_target_keys(targets: list[Target]) -> list[Target]:
    counts: dict[str, int] = {}
    deduped: list[Target] = []
    for target in targets:
        key = safe_target_key(target.key)
        counts[key] = counts.get(key, 0) + 1
        if counts[key] > 1:
            key = f"{key}-{counts[key]}"
        deduped.append(Target(key, target.hwp, target.pdf))
    return deduped


def required_handbook_gate(root: Path, out_root: Path, rhwp_bin: str, workers: int,
                           font_paths: list[Path],
                           font_environment: Path | None = None) -> dict[str, object]:
    """요청 시 편람을 별도로 Native 전쪽 출력해 정본 보호 TSV와 비교한다."""
    try:
        from scripts import visual_sweep_handbook as handbook
        from scripts.visual_sweep_resume import render_silhouette_resumable
    except ModuleNotFoundError:
        import visual_sweep_handbook as handbook
        from visual_sweep_resume import render_silhouette_resumable

    started = time.monotonic()
    report_path = out_root / "required-handbook-8153-gate.json"
    report_path.parent.mkdir(parents=True, exist_ok=True)
    manifest = None
    try:
        ensure_tools("native-skia")
        ensure_default_rhwp_binary_is_current(root, rhwp_bin)
        if font_environment is not None:
            font_environment = resolve_input_path(root, font_environment)
        fonts = list(font_paths or default_sweep_font_paths())
        webfonts = handbook.supply_webfonts(
            root, root / "output/pr-review/handbook-8153-webfont-cache", font_paths=fonts)
        fonts.extend(Path(item["native_path"]).parent for item in webfonts)
        manifest = render_silhouette_resumable(
            sys.modules[__name__], root,
            Target("required-handbook-8153-native", handbook.DOC, handbook.PDF),
            out_root, rhwp_bin, 96, DEFAULT_PIXEL_DIFF_THRESHOLD, None,
            resume=False, svg_rasterizer="webfont", wasm_pkg=None,
            font_environment=font_environment, observed_font_receipt=None, embed_fonts=None,
            font_paths=fonts, font_mismatch_evidence=None, excluded_regions=None,
            exclusion_evidence=None, linked_images=[], compat="2024",
            page_workers=workers, rasterizer="png",
        )
        report = handbook.compare(root, manifest, dpi=96)
        report["webfont_fallback"] = webfonts
        report["manifest"] = str(out_root / "required-handbook-8153-native" / "silhouette_manifest.json")
    except (Exception, SystemExit) as error:
        report = {"status": "re_review_required", "reason": "handbook_execution_failed",
                  "error": str(error)}
    report["elapsed_seconds"] = round(time.monotonic() - started, 3)
    write_json_atomic(report_path, report)
    if manifest is None:
        manifest = {"key": "required-handbook-8153-native", "run_state": "failed",
                    "pr_review_gate": {"status": "re_review_required"}}
    manifest["accepted_handbook_quality"] = report
    if report["status"] != "passed":
        manifest["pr_review_gate"] = {
            **manifest.get("pr_review_gate", {}), "status": "re_review_required",
            "reason": "필수 편람 Native 기준 하락 또는 검증 실패",
        }
    handbook_manifest = out_root / "required-handbook-8153-native" / "silhouette_manifest.json"
    write_json_atomic(handbook_manifest, manifest)
    update_root_summary(out_root, manifest)
    print(f"필수 편람 Native 전쪽 검사: {report_path} ({report['elapsed_seconds']}초)", flush=True)
    return report


def enforce_required_handbook(root: Path, out_root: Path, rhwp_bin: str, workers: int,
                              font_paths: list[Path],
                              font_environment: Path | None = None) -> None:
    result = required_handbook_gate(root, out_root, rhwp_bin, workers, font_paths,
                                   font_environment=font_environment)
    if result["status"] != "passed":
        raise SystemExit("PR 검토 보류: 필수 편람 Native 전쪽 검사에서 하락 또는 검증 실패")


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument(
        "--target",
        action="append",
        choices=[*TARGETS.keys(), "all"],
        help=(
            "검증할 preset target입니다. 여러 번 지정할 수 있습니다. "
            "기본 대상이 비어 있으면 --file-target으로 입력과 기준 PDF를 지정해야 합니다."
        ),
    )
    parser.add_argument(
        "--silhouette-only", action="store_true",
        help="overlay·compare·review PNG 및 상세 분석을 생략하고 같은2px 실루엣 보조값만 TSV로 저장합니다.",
    )
    parser.add_argument(
        "--handbook-gate", action="store_true",
        help="행정업무운영 편람 HWPX를 Native 383쪽 전수 검사하고 정본 보호 TSV와 비교합니다.",
    )
    parser.add_argument(
        "--png-pair", nargs=2, type=Path, metavar=("RHWP_PNG_DIR", "PDF_PNG_DIR"),
        help="--silhouette-only에서 기존 raster 두 디렉터리를 비교합니다. 원문 재출력 없이 입력 해시를 기록합니다.",
    )
    parser.add_argument("--linked-image-exclusions", type=Path,
                        help="실루엣 전용: 원본·PDF 해시와 연결 그림의 96dpi 제외 영역 JSON")
    parser.add_argument("--out", default="output/task1274")
    parser.add_argument("--rasterizer", choices=("png", "svg"), default="png",
                        help="기본 png는 Native Skia/fresh WASM Canvas에서 직접 출력합니다. svg는 벡터 진단 경로입니다.")
    parser.add_argument("--page-workers", type=int, default=4, metavar="N",
                        help="PNG 내보내기·SVG 내장 글꼴 검사·TSV 계산의 쪽 작업자 수. 기본4, 1은 순차 실행. WASM/SVG 캡처 작업자는 Chrome 하나와 탭 하나를 재사용합니다.")
    parser.add_argument(
        "--rhwp-bin",
        default=DEFAULT_RHWP_BIN,
        help=(
            "SVG와 render tree를 내보낼 rhwp 실행 파일입니다. 기본값은 현재 검토 전용 "
            f"빌드 산출물인 {DEFAULT_RHWP_BIN}입니다."
        ),
    )
    parser.add_argument("--dpi", type=int, default=96)
    parser.add_argument(
        "--compat", choices=("2022", "2024"), default="2022",
        help="기준 PDF의 실제 한컴 조판 세대. 2020 Print는 2022, 2024 Print는 2024로 명시하며 원문에서 자동 추정하지 않습니다.",
    )
    parser.add_argument("--embed-fonts", nargs="?", const="full", choices=("full",), help="진단 SVG에 원본 폰트를 전체 임베딩합니다. Unicode cmap 검사 후 캡처하며 공개 증적은 PNG로 보존합니다.")
    parser.add_argument("--font-path", type=Path, action="append", default=[], help="검증용 폰트 경로. --embed-fonts와 함께 사용하며 파일 hash를 기록합니다.")
    parser.add_argument("--font-environment", type=Path, help="조판/출력에 공통 적용할 명시적 폰트 환경 JSON")
    parser.add_argument("--print-bmp-full-color", action="store_true", help="직접 PNG에서 32비트 BI_RGB의 원본 색을 유지")
    parser.add_argument("--print-jpeg-full-color", action="store_true", help="직접 PNG에서 JPEG 그림의 원본 색을 유지")
    parser.add_argument("--print-png-full-color", action="store_true", help="직접 PNG에서 불투명 PNG의 원본 색을 유지")
    parser.add_argument("--print-job-context", type=Path, help="한컴 Print와 같은 파일명·현지 인쇄 시각을 기록한 JSON")
    parser.add_argument("--observed-font-receipt", type=Path, help="같은 입력·사용자 환경의 Native export-png JSON에 기록된 실제 대체 글꼴 관측 (WASM PNG 전용)")
    parser.add_argument(
        "--font-mismatch-evidence",
        type=Path,
        help=(
            "글꼴 공급으로 해결 불가능하고 배치·쪽수가 일치한다는 검토 증거 UTF-8 JSON입니다. "
            "확인한 페이지의 90%% 실루엣 gate만 예외 처리하며, 경로와 SHA-256을 manifest에 남깁니다."
        ),
    )
    parser.add_argument(
        "--wasm-pkg", type=Path,
        help="새 WASM web package를 Chrome에서 실행해 SVG와 render tree를 비교합니다. rhwp CLI는 글꼴 별칭과 note-shape만 제공합니다.",
    )
    parser.add_argument(
        "--linked-image", type=Path, action="append", default=[],
        help="WASM 직접 PNG에 공급할 원본 연결 그림 파일입니다. 필요한 파일마다 반복 지정합니다.",
    )
    parser.add_argument(
        "--svg-rasterizer",
        choices=("webfont", "rsvg"),
        default="webfont",
        help=(
            "SVG rasterizer입니다. 기본 webfont는 Chrome과 Studio 공통 웹폰트 규칙을 사용하고, "
            "rsvg는 외부 웹폰트 없이 기존 librsvg 경로를 사용합니다."
        ),
    )
    parser.add_argument(
        "--resume",
        action="store_true",
        help=(
            "동일 HWP/PDF hash·Git HEAD·rhwp binary·DPI·diff threshold provenance의 "
            "기존 checkpoint를 재사용합니다. 기본 실행은 target output을 새로 만듭니다."
        ),
    )
    parser.add_argument(
        "--page",
        action="append",
        type=int,
        help="비교할 1-based 페이지 번호입니다. 여러 번 지정할 수 있습니다.",
    )
    parser.add_argument(
        "--pages",
        action="append",
        help="비교할 1-based 페이지 목록/범위입니다. 예: 22 또는 43-46 또는 1,3,5-7",
    )
    parser.add_argument("--key", help="--hwp/--pdf로 넘긴 단일 외부 파일 target 이름입니다.")
    parser.add_argument("--hwp", help="임의 HWP/HWPX 파일 경로입니다. 절대 경로와 상대 경로를 모두 허용합니다.")
    parser.add_argument("--pdf", help="임의 기준 PDF 파일 경로입니다. 절대 경로와 상대 경로를 모두 허용합니다.")
    parser.add_argument(
        "--file-target",
        action="append",
        nargs=3,
        metavar=("KEY", "DOC", "PDF"),
        help="임의 파일 target을 추가합니다. 여러 번 지정할 수 있습니다.",
    )
    parser.add_argument(
        "--pixel-diff-threshold",
        type=int,
        default=DEFAULT_PIXEL_DIFF_THRESHOLD,
        help=(
            "PNG overlay diff에서 차이 픽셀로 볼 RGB 채널 최대 차이 임계값입니다 "
            f"(기본값: {DEFAULT_PIXEL_DIFF_THRESHOLD})."
        ),
    )
    args = parser.parse_args()
    if args.print_bmp_full_color and (args.rasterizer != "png" or args.png_pair):
        parser.error("--print-bmp-full-color는 원본을 직접 PNG로 출력하는 경로에서 사용합니다.")
    if args.print_jpeg_full_color and (args.rasterizer != "png" or args.png_pair):
        parser.error("--print-jpeg-full-color는 원본을 직접 PNG로 출력하는 경로에서 사용합니다.")
    if args.print_png_full_color and (args.rasterizer != "png" or args.png_pair):
        parser.error("--print-png-full-color는 원본을 직접 PNG로 출력하는 경로에서 사용합니다.")
    if args.page_workers < 1:
        parser.error("--page-workers는 양의 정수여야 합니다.")
    if not 0 <= args.pixel_diff_threshold <= 255:
        raise SystemExit("--pixel-diff-threshold는 0 이상 255 이하로 지정해야 합니다.")
    selected_pages = parse_page_selection(args.page, args.pages)

    if args.silhouette_only and args.font_mismatch_evidence:
        parser.error("TSV는 원 점수를 유지합니다. 글꼴 예외 증거는 재검토 후 일반 PNG 모드에 지정하세요.")
    if args.linked_image_exclusions and not args.silhouette_only:
        parser.error("--linked-image-exclusions는 --silhouette-only와 함께 사용합니다.")
    if args.linked_image and (args.wasm_pkg is None or args.rasterizer != "png"):
        parser.error("--linked-image는 --wasm-pkg와 직접 PNG 경로에서 사용합니다.")
    if args.png_pair:
        if not args.silhouette_only:
            parser.error("--png-pair는 --silhouette-only와 함께 사용합니다.")
        if args.target or args.hwp or args.pdf or args.file_target or args.wasm_pkg or args.linked_image or args.print_job_context:
            parser.error("--png-pair와 원문 export 입력은 함께 사용하지 않습니다.")
        pairs = silhouette_png_pairs(*args.png_pair, selected_pages)
        exclusions, evidence = (load_linked_image_exclusions(args.linked_image_exclusions)
                                if args.linked_image_exclusions else ({}, None))
        manifest = write_silhouette_tsv(pairs, Path(args.out), args.key or "png-pair", workers=args.page_workers,
                                        excluded_regions=exclusions, exclusion_evidence=evidence,
                                        resume=args.resume)
        if manifest["pr_review_gate"]["status"] == "re_review_required":
            raise SystemExit("실루엣 보조값 90% 미만: TSV를 확인하고 직접 검토하세요.")
        if args.handbook_gate:
            enforce_required_handbook(Path.cwd(), Path(args.out), args.rhwp_bin,
                                      args.page_workers, args.font_path,
                                      font_environment=args.font_environment)
        return

    if args.handbook_gate and not (args.target or args.hwp or args.pdf or args.file_target):
        enforce_required_handbook(Path.cwd(), Path(args.out), args.rhwp_bin,
                                  args.page_workers, args.font_path,
                                  font_environment=args.font_environment)
        return

    custom_targets = custom_targets_from_args(args)
    if not TARGETS and not custom_targets:
        parser.error("기본 검증 대상이 없습니다. --file-target KEY DOC PDF로 원본과 기준 PDF를 지정하세요.")
    root = Path.cwd()
    if args.wasm_pkg is not None:
        args.wasm_pkg = resolve_input_path(root, args.wasm_pkg)
        wasm_package_provenance(root, args.wasm_pkg)
    ensure_tools(args.svg_rasterizer if args.rasterizer == "svg" else
                 ("webfont" if args.wasm_pkg else "native-skia"))
    ensure_default_rhwp_binary_is_current(root, args.rhwp_bin)
    requested_targets = args.target
    if requested_targets and "all" in requested_targets:
        selected = list(TARGETS.values())
    elif requested_targets:
        selected = [TARGETS[target_key] for target_key in requested_targets]
    elif custom_targets:
        selected = []
    else:
        selected = list(TARGETS.values())
    selected = dedupe_target_keys([*selected, *custom_targets])
    if any(safe_target_key(target.key) == "required-handbook-8153-native" for target in selected):
        parser.error("required-handbook-8153-native은 필수 편람 검사의 예약 대상 이름입니다.")
    exclusions, evidence = (load_linked_image_exclusions(args.linked_image_exclusions)
                            if args.linked_image_exclusions else ({}, None))
    if evidence is not None and len(selected) != 1:
        parser.error("연결 그림 제외 증거는 정확히 하나의 원본·PDF 대상에만 적용합니다.")
    if args.linked_image and len(selected) != 1:
        parser.error("연결 그림 공급은 정확히 하나의 원본 대상에만 적용합니다.")
    if args.print_job_context and len(selected) != 1:
        parser.error("인쇄 작업 정보는 정확히 하나의 원본 대상에만 적용합니다.")
    image_records = linked_image_records(root, args.linked_image)
    if image_records and evidence is not None and evidence.get("assets"):
        parser.error("--linked-image와 제외 증거의 별도 그림 공급은 함께 지정하지 않습니다.")
    out_root = root / args.out
    out_root.mkdir(parents=True, exist_ok=True)
    if args.silhouette_only:
        try:
            from scripts.visual_sweep_resume import prepare_target_plan
        except ModuleNotFoundError:
            from visual_sweep_resume import prepare_target_plan
        prepare_target_plan(
            sys.modules[__name__], root, out_root, selected, selected_pages,
            resume=args.resume, rhwp_bin=args.rhwp_bin, dpi=args.dpi,
            compat=args.compat, rasterizer=args.rasterizer, wasm_pkg=args.wasm_pkg,
            linked_images=image_records,
            print_job_context=args.print_job_context,
            print_bmp_full_color=args.print_bmp_full_color,
            print_jpeg_full_color=args.print_jpeg_full_color,
            print_png_full_color=args.print_png_full_color,
        )
    re_review_targets: list[str] = []
    for target in selected:
        if args.silhouette_only:
            try:
                from scripts.visual_sweep_resume import render_silhouette_resumable
            except ModuleNotFoundError:
                from visual_sweep_resume import render_silhouette_resumable
            def render(*args, **kwargs):
                return render_silhouette_resumable(sys.modules[__name__], *args, **kwargs)
        else:
            render = render_target
        options = dict(
            svg_rasterizer=args.svg_rasterizer,
            wasm_pkg=args.wasm_pkg,
            font_environment=args.font_environment,
            print_job_context=args.print_job_context,
            print_bmp_full_color=args.print_bmp_full_color,
            print_jpeg_full_color=args.print_jpeg_full_color,
            print_png_full_color=args.print_png_full_color,
            observed_font_receipt=args.observed_font_receipt,
            embed_fonts=args.embed_fonts,
            font_paths=args.font_path,
            font_mismatch_evidence=args.font_mismatch_evidence,
            excluded_regions=exclusions,
            exclusion_evidence=evidence,
            linked_images=image_records,
            compat=args.compat,
            page_workers=args.page_workers,
            rasterizer=args.rasterizer,
        )
        if not args.silhouette_only:
            options['silhouette_only'] = False
        target_resume = args.resume
        if args.silhouette_only and target_resume:
            target_base = out_root / safe_target_key(target.key)
            target_checkpoint = target_base / "silhouette-checkpoint.json"
            if not target_checkpoint.exists():
                if target_base.exists() and any(target_base.iterdir()):
                    raise SystemExit(f"완료되지 않은 실루엣 대상에 체크포인트가 없습니다: {target_base}")
                target_resume = False
        manifest = render(
            root,
            target,
            out_root,
            args.rhwp_bin,
            args.dpi,
            args.pixel_diff_threshold,
            selected_pages,
            resume=target_resume,
            **options,
        )
        gate = manifest.get("pr_review_gate")
        if isinstance(gate, dict) and gate.get("status") == "re_review_required":
            re_review_targets.append(f"{target.key} ({review_gate_reason(gate)})")
    summary_path = out_root / "summary.json"
    print(f"summary: {summary_path}")
    if re_review_targets:
        raise SystemExit(
            "PR 검토 보류. "
            "작성자 branch에서 PDF/overlay 원인을 수정하고 Native/fresh WASM TSV·review PNG를 재산출하세요: " + "; ".join(re_review_targets)
        )
    if args.handbook_gate:
        enforce_required_handbook(root, out_root, args.rhwp_bin, args.page_workers, args.font_path,
                                  font_environment=args.font_environment)


if __name__ == "__main__":
    main()
