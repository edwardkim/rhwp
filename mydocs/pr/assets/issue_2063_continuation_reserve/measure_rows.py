#!/usr/bin/env python3
"""한/글 Print PDF 의 쪽별 가로 괘선 y 좌표(쪽 위에서 pt)를 뽑는다.

표 셀 테두리는 PDF 경로 개체로 들어 있다. 높이 0.6pt 미만·너비 20pt 초과인 경로를
가로 괘선으로 보고 y 를 소수 둘째 자리로 모은다. 머리행 3개(괘선 4개)를 반복하는 표에서
`괘선 수 - 4` 가 그 쪽의 데이터 행 수다.

    venv/bin/python measure_rows.py <pdf> [쪽 ...]   # 쪽을 주지 않으면 전체
"""
import ctypes
import json
import sys

import pypdfium2 as pdfium
import pypdfium2.raw as raw


def _segment_points(obj):
    """경로 개체의 세그먼트 끝점을 쪽 좌표로 돌려준다(MOVETO 로 끊긴 하위 경로 단위)."""
    matrix = obj.get_matrix()
    a, b, c, d, e, f = matrix.get()
    x, y = ctypes.c_float(), ctypes.c_float()
    paths, current = [], []
    for i in range(raw.FPDFPath_CountSegments(obj.raw)):
        seg = raw.FPDFPath_GetPathSegment(obj.raw, i)
        raw.FPDFPathSegment_GetPoint(seg, ctypes.byref(x), ctypes.byref(y))
        point = (a * x.value + c * y.value + e, b * x.value + d * y.value + f)
        if raw.FPDFPathSegment_GetType(seg) == raw.FPDF_SEGMENT_MOVETO and current:
            paths.append(current)
            current = []
        current.append(point)
    if current:
        paths.append(current)
    return paths


def horizontal_rules(page):
    height = page.get_height()
    ys = set()
    for obj in page.get_objects(max_depth=8):
        if obj.type != raw.FPDF_PAGEOBJ_PATH:
            continue
        for points in _segment_points(obj):
            xs = [p[0] for p in points]
            yv = [p[1] for p in points]
            if max(yv) - min(yv) < 0.6 and max(xs) - min(xs) > 20:
                ys.add(round(height - (max(yv) + min(yv)) / 2, 2))
    return sorted(ys)


def main():
    pdf = pdfium.PdfDocument(sys.argv[1])
    pages = [int(p) for p in sys.argv[2:]] or range(1, len(pdf) + 1)
    print(json.dumps({str(n): horizontal_rules(pdf[n - 1]) for n in pages}))


if __name__ == "__main__":
    main()
