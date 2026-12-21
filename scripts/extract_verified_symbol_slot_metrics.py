"""기호 슬롯 글자(#8136 `is_symbol_slot_char`) 중 폭 DB 가 수집하지 않은 글자의 cmap·hmtx 를 추출한다.

글꼴 바이트·윤곽은 복사하지 않는다. 한컴 2020·2024 Print 는 기호 슬롯 글꼴로 그리는 이 글자들을
그 글꼴의 hmtx 그대로(장치 격자 배율만 곱해) 전진시킨다(#8315). 전진폭 0 은 글리프가 없다는 뜻이다. 기존 DB 범위(`latin_ranges`)는 덮어쓰지 않는다.

  python scripts/extract_verified_symbol_slot_metrics.py \\
    --font C:/Windows/Fonts/batang.ttc#2 --metric-name Gungsuh --metric-em 1024 \\
    ... \\
    --rust-output src/renderer/font_metric_symbol_slot_chars.rs --evidence-output <json>

`#N` 은 TTC 안의 face 번호다. `--metric-name` 은 폭 DB 의 이름이고, SFNT family 와 다르면
`이름=family` 로 적는다(예: `HumanMyeongJo=휴먼명조`).
"""

import argparse
import hashlib
import json
from pathlib import Path

from fontTools.ttLib import TTCollection, TTFont

# `style_resolver::is_symbol_slot_char` 중 한컴 2020·2024 Print 가 같은 글꼴·전진으로 그린 글자.
# 삼각 글머리표(U+2023)는 저장 세대에 따른 기존 계약이 소유해 넣지 않는다.
# 글리프가 있어도 다른 글꼴이 그리는 글자의 공급 규칙은 `renderer/symbol_slot_supply.rs` 가 소유한다.
RANGES = [
    (0x0374, 0x0375), (0x037A, 0x037E), (0x0384, 0x038A), (0x038C, 0x038C), (0x038E, 0x03A1), (0x03A3, 0x03CE),
    (0x03D0, 0x0482), (0x048A, 0x04FF), (0x2010, 0x2014), (0x2016, 0x2017), (0x2020, 0x2021), (0x2030, 0x203A),
    (0x203C, 0x205E), (0x2070, 0x2071), (0x2074, 0x208E), (0x2090, 0x2094), (0x20A0, 0x20B5), (0x2100, 0x214E),
    (0x2153, 0x215F), (0x3200, 0x321E), (0x3220, 0x3230), (0x3233, 0x3238), (0x323A, 0x3243), (0x3251, 0x32A3),
    (0x32A9, 0x32CF), (0x3380, 0x33CC), (0x33CE, 0x33FF), (0xFE30, 0xFE4F), (0xFF61, 0xFF9F),
]
CODES = [c for a, b in RANGES for c in range(a, b + 1)]

# 수집한 SFNT 의 cmap 에는 없지만 한컴 2020·2024 Print 가 같은 이름의 프로그램으로 1em 을 찍는 글자.
# 인쇄 환경의 글꼴 판이 달라 결측으로 단정할 수 없으므로 수집하지 않은 글자(65535)로 남긴다.
UNSETTLED = {'HYHeadLine-Medium': (0x2013, 0x2014, 0x203E, 0x20A9, 0x20AC)}
UNSETTLED_WIDTH = 65535


def open_font(spec):
    path, _, index = spec.partition('#')
    path = Path(path)
    if path.suffix.lower() == '.ttc':
        return path, int(index or 0), TTCollection(str(path)).fonts[int(index or 0)]
    return path, 0, TTFont(str(path))


def read_font(spec, metric_name, metric_em):
    path, index, font = open_font(spec)
    families = sorted({r.toUnicode() for r in font['name'].names if r.nameID in (1, 16)})
    metric_name, _, family = metric_name.partition('=')
    if (family or metric_name) not in families:
        raise ValueError(f'{metric_name}: 메트릭 이름과 실제 SFNT family가 일치하지 않습니다 {families}')
    if font['head'].macStyle & 3:
        raise ValueError(f'{metric_name}: 정체 프로그램만 사용합니다')
    cmap = font.getBestCmap()
    em = font['head'].unitsPerEm
    present = [code in cmap and font.getGlyphID(cmap[code]) != 0 for code in CODES]
    widths = [
        (2 * font['hmtx'][cmap[code]][0] * metric_em + em) // (2 * em) if found else 0
        for code, found in zip(CODES, present)
    ]
    if any(not 0 <= w < UNSETTLED_WIDTH for w in widths):
        raise ValueError('정규화 전진폭이 u16 범위를 벗어납니다')
    for code in UNSETTLED.get(metric_name, ()):
        if present[CODES.index(code)]:
            raise ValueError(f'{metric_name}: U+{code:04X} 는 cmap 에 있어 미확정 글자가 아닙니다')
        widths[CODES.index(code)] = UNSETTLED_WIDTH
    if any(found and width == 0 for found, width in zip(present, widths)):
        raise ValueError('전진폭 0 글리프는 결측과 구분할 수 없습니다')
    return {
        'font_path': str(path), 'face_index': index,
        'font_sha256': hashlib.sha256(path.read_bytes()).hexdigest(),
        'families': families, 'em': em, 'metric_name': metric_name, 'metric_em': metric_em,
        'present': present, 'metric_widths': widths,
    }


def rust_array(name, typ, values, per_line):
    lines = [f'static {name}: [{typ}; {len(values)}] = [']
    for i in range(0, len(values), per_line):
        lines.append('    ' + ', '.join(values[i:i + per_line]) + ',')
    lines.append('];')
    return lines


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--font', action='append', required=True)
    ap.add_argument('--metric-name', action='append', required=True)
    ap.add_argument('--metric-em', action='append', type=int, required=True)
    ap.add_argument('--rust-output', required=True)
    ap.add_argument('--evidence-output', required=True)
    a = ap.parse_args()
    fonts = [read_font(f, n, e) for f, n, e in zip(a.font, a.metric_name, a.metric_em)]
    out = [
        '//! 확인한 SFNT 의 기호 슬롯 글자(#8136 `is_symbol_slot_char`) 중 폭 DB 밖 글자의 cmap·hmtx.',
        '//! 기존 범위의 메트릭은 덮어쓰지 않는다. scripts/extract_verified_symbol_slot_metrics.py 로 생성한다.',
        '//! 한컴 2020·2024 Print 는 이 글자들을 기호 슬롯 글꼴의 hmtx 그대로 전진시킨다(#8315).',
        '//! 전진폭 0 은 그 프로그램에 글리프가 없다는 뜻이다.',
        '//! 전진폭 65535 는 cmap 에 없지만 Print 가 같은 이름의 프로그램으로 그려 결측으로 단정하지 않은 글자다.',
        'use super::FontMetric;',
        '',
    ]
    out += rust_array('CODES', 'u16', [f'0x{c:04X}' for c in CODES], 12)
    for i, f in enumerate(fonts):
        out.append('')
        out.append(f"// {', '.join(f['families'])}; SHA-256 {f['font_sha256']}; face {f['face_index']}; "
                   f"원 프로그램 em {f['em']}; DB em {f['metric_em']}")
        out += rust_array(f'WIDTHS_{i}', 'u16', [str(w) for w in f['metric_widths']], 18)
    out += ['', 'pub(super) fn contains(ch: char) -> bool {',
            '    u16::try_from(ch as u32).is_ok_and(|code| CODES.binary_search(&code).is_ok())', '}', '',
            'pub(super) fn entry(metric: &FontMetric, ch: char) -> Option<(bool, u16)> {',
            '    let code = u16::try_from(ch as u32).ok()?;',
            '    let index = CODES.binary_search(&code).ok()?;',
            '    let widths = match (metric.name, metric.em_size, metric.bold, metric.italic) {']
    for i, f in enumerate(fonts):
        out.append(f"        (\"{f['metric_name']}\", {f['metric_em']}, false, false) => &WIDTHS_{i},")
    out += ['        _ => return None,', '    };', '    let width = widths[index];',
            '    (width != u16::MAX).then_some((width > 0, width))', '}', '',
            'pub(super) fn width(metric: &FontMetric, ch: char) -> Option<u16> {',
            '    entry(metric, ch).and_then(|(present, width)| present.then_some(width))', '}', '']
    Path(a.rust_output).write_text('\n'.join(out), encoding='utf-8', newline='\n')
    Path(a.evidence_output).write_text(json.dumps(
        [{k: v for k, v in f.items() if k not in ('present', 'metric_widths')} | {
            'present_count': sum(f['present'])} for f in fonts], ensure_ascii=False, indent=1), encoding='utf-8')
    for f in fonts:
        print(f['metric_name'], 'present', sum(f['present']), '/', len(CODES))


if __name__ == '__main__':
    main()
