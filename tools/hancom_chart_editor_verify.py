"""#5447 한컴 편집창 판독과 #5652의 단일 차트 표본을 대조한다.

사람이 판독한 표는 범주·X 열과 제목 행을 포함한다. 화면을 다시 캡처하거나 OCR로
판독하지 않는다. Studio 저장본은 로컬 실측 당시의 해시와 판독을 대조한다.
"""
from __future__ import annotations

import hashlib
import io
import json
import re
import zipfile
import zlib
from pathlib import Path
from xml.etree import ElementTree as ET


def require(ok: bool, reason: str) -> None:
    if not ok:
        raise ValueError(reason)


def checked_bytes(path: Path, expected: str) -> bytes:
    data = path.read_bytes()
    require(hashlib.sha256(data).hexdigest() == expected, f"{path}: SHA-256 불일치")
    return data


def chart_xml(path: Path) -> bytes:
    """표본에는 차트 OLE가 하나 있다. HWPX는 별도 차트 파트도 같아야 한다."""
    try:
        import olefile
    except ImportError as exc:
        raise SystemExit("편집기 대조에는 olefile이 필요합니다 (pip install olefile).") from exc

    part = None
    if path.suffix == ".hwpx":
        with zipfile.ZipFile(path) as package:
            parts = [k for k in package.namelist() if k.startswith("Chart/") and k.endswith(".xml")]
            objects = [k for k in package.namelist() if k.startswith("BinData/") and k.lower().endswith(".ole")]
            require(len(parts) == len(objects) == 1, "단일 차트 파트와 OLE가 필요하다")
            part = package.read(parts[0])
            obj = package.read(objects[0])
    else:
        with olefile.OleFileIO(path) as hwp:
            objects = [k for k in hwp.listdir() if k[0] == "BinData" and k[-1].lower().endswith(".ole")]
            require(len(objects) == 1, "단일 차트 OLE가 필요하다")
            obj = hwp.openstream(objects[0]).read()
            if hwp.openstream("FileHeader").read(37)[36] & 1:
                obj = zlib.decompress(obj, -15)

    # HWP의 OLE 데이터 앞에는 길이 필드가 붙는다.
    with olefile.OleFileIO(io.BytesIO(obj[4:])) as ole:
        xml = ole.openstream("OOXMLChartContents").read()
    require(part is None or xml == part, "HWPX 차트 파트와 OLE의 내용이 다르다")
    return xml


def points(series: ET.Element, field: str) -> list[str]:
    cache = series.find("{*}" + field)
    if cache is None:
        raise ValueError(f"{field} 누락")
    count = cache.find(".//{*}ptCount")
    pts = cache.findall(".//{*}pt")
    require(bool(pts) and count is not None and count.get("val") == str(len(pts)), f"{field} 점 개수 오류")
    values = []
    for index, pt in enumerate(pts):
        require(pt.get("idx") == str(index), f"{field} 점 번호 오류")
        value = pt.findtext("{*}v")
        if not value:
            raise ValueError(f"{field} 점 값 누락")
        values.append(value)
    return values


def data_grid(xml: bytes) -> list[list[str]]:
    """유효한 캐시의 점을 읽는다. 원래의 c:f 끝 주소로 데이터를 자르지 않는다."""
    labels = None
    header = [""]
    columns = []
    for series in ET.fromstring(xml).findall(".//{*}ser"):
        scatter = series.find("{*}xVal") is not None
        x = points(series, "xVal" if scatter else "cat")
        y = points(series, "yVal" if scatter else "val")
        name, = points(series, "tx")
        require(labels is None or labels == x, "계열 사이의 범주나 X 값이 다르다")
        require(len(x) == len(y), "범주와 데이터 행 수가 다르다")
        labels = x
        header.append(name)
        columns.append(y)
    if not labels:
        raise ValueError("계열이 없다")
    return [header] + [list(row) for row in zip(labels, *columns)]


def verify_editor(manifest: dict, root: Path, studio_dir: Path | None = None) -> tuple[int, int]:
    require(manifest["issue"] == 5652, "--editor는 samples/issue5652/MANIFEST.json에 적용한다")
    ref = manifest["editor_evidence"]
    observations = json.loads(checked_bytes(root / ref["path"], ref["sha256"]))
    directory = root / observations["directory"]
    screens = observations["screens"]
    used = set()
    studio_count = 0
    for entry in manifest["entries"]:
        name = entry["name"]
        observation = entry["editor_observation"]
        try:
            xml = chart_xml(root / entry["original_path"])
            digest = hashlib.sha256(xml).hexdigest()
            require(digest == observation["chart_sha256"], "차트 XML 해시 불일치")
            grid = data_grid(xml)
            require(observation["rows"] == len(grid) - 1, "데이터 행 수 불일치")
            require(observation["series"] == len(grid[0]) - 1, "계열 수 불일치")
            views = [observation["screen"]]
            if entry["role"] in ("variant", "conversion"):
                studio = observation["studio"]
                source = Path(entry["source_sample"])
                if entry["role"] == "variant":
                    source = source.with_suffix("." + entry["format"])
                require(source.as_posix() == studio["source"], "Studio 입력 경로 불일치")
                checked_bytes(root / source, studio["source_sha256"])
                for cycle in ("saved", "resaved"):
                    require(bool(re.fullmatch("[0-9a-f]{64}", studio[cycle + "_sha256"])),
                            "Studio 저장본 해시 기록 누락")
                    if studio_dir:
                        saved = studio_dir / cycle / name
                        checked_bytes(saved, studio[cycle + "_sha256"])
                        require(chart_xml(saved) == xml, f"{cycle} 차트 XML 불일치")
                require(studio["chart_sha256"] == studio["resaved_chart_sha256"] == digest,
                        "Studio 저장·재저장 차트 XML 기록 불일치")
                views.append(studio["screen"])
                studio_count += 1
            for filename in views:
                screen = screens[filename]
                if filename not in used:
                    checked_bytes(directory / filename, screen["sha256"])
                    used.add(filename)
                require(screen["grid"] == grid, f"{filename} 편집창의 표제·데이터 불일치")
        except (KeyError, ValueError, TypeError, OSError, ET.ParseError, zipfile.BadZipFile, zlib.error) as exc:
            raise ValueError(f"{name}: {exc}") from exc

    require(used == set(screens), "연결되지 않은 편집 화면이 있다")
    require(len(manifest["entries"]) == 32 and studio_count == 25, "편집기 관측 수 불일치")
    return len(manifest["entries"]), studio_count
