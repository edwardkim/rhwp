#!/usr/bin/env python3
"""합성 문서의 한/글 Print 괘선에서 이어지는 조각 끝 여유 R 의 범위를 구한다.

표 i 는 3i+1 쪽에서 시작하고 3i+2 쪽이 이어지는 조각이다. 그 쪽 마지막 괘선 아래에
남은 높이(받은 행 → R 이하)와 다음 행까지 받았다면 남았을 높이(거절 → R 초과)로
R = 본문 아래 끝 - (아래 괘선 + 바깥 아래 여백) 의 범위를 좁힌다.

    venv/bin/python analyze_reserve.py <measure_rows.json> <cases.json> [묶음 열쇠]
"""
import json
import sys

PAGE_H_PT = 210 / 25.4 * 72          # 용지 A4 가로(높이 210mm)
BODY_BOTTOM_PT = PAGE_H_PT - (10 + 4.2) / 25.4 * 72   # 아래 여백 10mm + 꼬리말 4.2mm
PDF_SCALE = PAGE_H_PT / 595.0         # Hancom PDF MediaBox 높이 595pt


def main():
    rules = json.load(open(sys.argv[1]))
    cases = json.load(open(sys.argv[2]))
    key = sys.argv[3] if len(sys.argv) > 3 else 'outer_bottom_hu'
    ranges = {}
    for case in cases:
        lines = [y * PDF_SCALE for y in rules[str(3 * case['table'] + 2)]]
        step = (lines[-1] - lines[4]) / (len(lines) - 5)
        outer = case['outer_bottom_hu'] / 100
        accepted = BODY_BOTTOM_PT - (lines[-1] + outer)
        rejected = accepted - step
        group = json.dumps(case.get(key))
        lo, hi = ranges.get(group, (float('-inf'), float('inf')))
        ranges[group] = (max(lo, rejected), min(hi, accepted))
    for group, (lo, hi) in ranges.items():
        print(f'{key}={group}: R in ({lo:.3f}, {hi:.3f}] pt')


if __name__ == '__main__':
    main()
