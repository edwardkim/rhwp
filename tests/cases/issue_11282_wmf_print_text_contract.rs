//! 관계형(글꼴 요청별 글자 폭의 비)·고정형(글자 행렬의 한컴 2020 PDF `cm`·`Tm` 값).
//! 주석 갱신: 2027-01-01 10:16 KST
//!
//! 측정일 2027-01-01, `scripts/visual_sweep.py --silhouette-only --compat 2022 --dpi 96`,
//! 판정값 `silhouette_raw_match_percent`. 기준은 한컴 2020 Print 다.
//! 수정 전은 devel edf99d4958 Native 다. 값은 수정 전 / Native / fresh WASM.
//!
//! - `samples/issue11282/wmf-font-pitch-independent.hwpx`
//!   ↔ `pdf/issue11282/wmf-font-pitch-independent-2020.pdf`(2쪽):
//!   1쪽 91.54/100.00/100.00, 2쪽 82.53/100.00/100.00,
//!   전쪽 최저 82.53/100.00/100.00.
//! - `samples/issue11282/wmf-font-family-independent.hwpx`
//!   ↔ `pdf/issue11282/wmf-font-family-independent-2020.pdf`(2쪽):
//!   1쪽 91.67/100.00/100.00, 2쪽 81.92/100.00/100.00,
//!   전쪽 최저 81.92/100.00/100.00.
//! - `samples/issue11282/wmf-polygon-outline-independent.hwpx`
//!   ↔ `pdf/issue11282/wmf-polygon-outline-independent-2020.pdf`(2쪽):
//!   1쪽 93.46/100.00/100.00, 2쪽 83.02/100.00/100.00,
//!   전쪽 최저 83.02/100.00/100.00.
//! - `samples/issue11282/wmf-header-outline-independent.hwpx`
//!   ↔ `pdf/issue11282/wmf-header-outline-independent-2020.pdf`(1쪽):
//!   1쪽 91.68/100.00/100.00,
//!   전쪽 최저 91.68/100.00/100.00.
//! - `samples/issue11282/wmf-script-run-independent.hwpx`
//!   ↔ `pdf/issue11282/wmf-script-run-independent-2020.pdf`(2쪽):
//!   1쪽 87.41/100.00/100.00, 2쪽 96.20/100.00/100.00,
//!   전쪽 최저 87.41/100.00/100.00.
//!
//! 증거: `mydocs/pr/assets/issue_11282/{base,native,wasm}/<문서>_silhouette.tsv`
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use base64::Engine;
use resvg::usvg;
use rhwp::{paint::RenderProfile, renderer::native_webfonts::decode_font, DocumentCore};

/// 인쇄용 WMF 한 장의 글자들. 원본 레코드 순서다.
struct Text {
    /// 한컴 PDF `cm`의 가로·세로 배율과 원점.
    matrix: [f64; 4],
    /// 글자 순서로 늘어놓은 윤곽마다의 왼쪽 끝(논리 단위).
    lefts: Vec<f64>,
}

fn contour_lefts(group: &usvg::Group) -> Vec<f64> {
    let mut lefts = Vec::new();
    for node in group.children() {
        match node {
            usvg::Node::Group(group) => lefts.extend(contour_lefts(group)),
            usvg::Node::Path(path) => {
                let data = path.data().clone().transform(path.abs_transform()).unwrap();
                for segment in data.segments() {
                    use usvg::tiny_skia_path::PathSegment::{
                        Close, CubicTo, LineTo, MoveTo, QuadTo,
                    };
                    match segment {
                        MoveTo(point) => lefts.push(f64::from(point.x)),
                        LineTo(point) | QuadTo(_, point) | CubicTo(_, _, point) => {
                            let left = lefts.last_mut().unwrap();
                            *left = left.min(f64::from(point.x));
                        }
                        Close => {}
                    }
                }
            }
            _ => {}
        }
    }
    lefts
}

/// 원본 폭으로 놓은 같은 글과 견준 윤곽별 이동량.
fn shifts(text: &Text, source: &Text) -> Vec<f64> {
    assert_eq!(text.lefts.len(), source.lefts.len());
    text.lefts
        .iter()
        .zip(&source.lefts)
        .map(|(left, source)| left - source)
        .collect()
}

/// 「가나다 라1마」에서 앞 묶음 「가나다 라」만 전진을 다시 세고, 「1」과 「마」는 묶음이
/// 바뀌므로 원본 자리에서 시작한다.
fn assert_advances(shifts: &[f64], rescaled: bool, wider: bool, label: &str) {
    if !rescaled {
        assert!(shifts.iter().all(|shift| shift.abs() < 0.01), "{label}");
        return;
    }
    // 「라」의 이동이 가장 크다. 크기 100의 인쇄본 조정값 합은 1쪽 -415, 2쪽 +230이다.
    let furthest = shifts.iter().copied().fold(0.0_f64, |most, shift| {
        if shift.abs() > most.abs() {
            shift
        } else {
            most
        }
    });
    assert_eq!(furthest > 0.0, wider, "{label}");
    assert!(furthest.abs() > 5.0, "{label}");
    assert!(shifts[0].abs() < 0.01, "첫 글자 {label}");
    assert!(shifts.last().unwrap().abs() < 0.01, "끝 묶음 {label}");
}

/// 모든 글꼴 요청에 같은 고정폭 글꼴을 공급한다. 설치 글꼴에 기대지 않는다.
fn print_texts(sample: &str, page: u32) -> Vec<Text> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/issue11282")
        .join(sample);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let mut core = DocumentCore::from_bytes(&bytes).expect("open");
    core.set_hangul2024_compat(false);
    let font = decode_font(include_bytes!("../../assets/fonts/D2Coding-Regular.woff2")).unwrap();
    for family in ["굴림체", "바탕체", "바탕", "돋움"] {
        core.register_metafile_font_native(family, &font, 0)
            .unwrap();
    }
    let svg = core
        .render_page_svg_layer_with_profile_native(page, RenderProfile::Print)
        .unwrap();
    let document = roxmltree::Document::parse(&svg).unwrap();
    let prefix = "data:image/svg+xml;base64,";
    let payloads: Vec<String> = document
        .descendants()
        .filter_map(|node| {
            node.attribute("href")
                .or_else(|| node.attribute(("http://www.w3.org/1999/xlink", "href")))?
                .strip_prefix(prefix)
        })
        .map(|data| {
            String::from_utf8(
                base64::engine::general_purpose::STANDARD
                    .decode(data)
                    .unwrap(),
            )
            .unwrap()
        })
        .collect();
    assert_eq!(payloads.len(), 1, "{sample} {page}: 쪽마다 WMF 한 장");
    let payload = &payloads[0];
    let document = roxmltree::Document::parse(payload).unwrap();
    document
        .descendants()
        .filter_map(|node| {
            let marker: Vec<f64> = node
                .attribute("data-rhwp-print-wmf-text")?
                .split(' ')
                .map(|value| value.parse().unwrap())
                .collect();
            let outline = format!(
                "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"9000\" height=\"9000\">{}</svg>",
                &payload[node.range()]
            );
            let tree = usvg::Tree::from_str(&outline, &usvg::Options::default()).unwrap();
            Some(Text {
                matrix: marker[1..5].try_into().unwrap(),
                lefts: contour_lefts(tree.root()),
            })
        })
        .collect()
}

/// 가로 배율이 세로보다 작은 1쪽과 큰 2쪽에서 글꼴 요청만 바꾼 같은 글을 견준다.
/// 한컴 2020 Print의 `TJ` 조정값은 `PitchAndFamily` 0x31에서만 배율에 따라 바뀐다.
#[test]
fn only_a_modern_fixed_pitch_request_rescales_the_source_advances() {
    // 견본의 요청 순서. 각 요청은 보통과 굵게 두 줄이고 크기 100과 150에서 되풀이한다.
    let requests = [0x31, 0x10, 0x31, 0x10, 0x11, 0x10];
    for (page, wider) in [(0, true), (1, false)] {
        let texts = print_texts("wmf-font-pitch-independent.hwpx", page);
        assert_eq!(texts.len(), requests.len() * 4);
        for (size, block) in texts.chunks(requests.len() * 2).enumerate() {
            for weight in 0..2 {
                // 줄마다 원점과 원본 Dx가 같으므로 원본 폭을 쓰는 0x10 줄과 바로 견준다.
                let source = &block[2 + weight];
                for (index, pitch) in requests.iter().enumerate() {
                    let shifts = shifts(&block[index * 2 + weight], source);
                    let label = format!("{page} {size} {weight} {pitch:#x}: {shifts:?}");
                    assert_advances(&shifts, *pitch == 0x31, wider, &label);
                }
            }
        }
    }

    // 고정폭 요청이나 FF_MODERN 가운데 하나만 있으면 원본 Dx를 그대로 쓴다.
    let requests = [0x30, 0x32, 0x01, 0x21, 0x11, 0x31, 0x31];
    for (page, wider) in [(0, true), (1, false)] {
        let texts = print_texts("wmf-font-family-independent.hwpx", page);
        assert_eq!(texts.len(), requests.len() * 2);
        for block in texts.chunks(requests.len()) {
            for (text, pitch) in block.iter().zip(requests) {
                let shifts = shifts(text, &block[0]);
                let label = format!("{page} {pitch:#x}: {shifts:?}");
                assert_advances(&shifts, pitch == 0x31, wider, &label);
            }
        }
    }
}

/// 견본의 글. `|`는 한컴 2020 인쇄본에서 `Tm`이 새로 시작하는 자리다.
const SCRIPT_RUNS: [&[&str]; 2] = [
    &[
        "가나다 라|1|마",
        "가 |A |나",
        "가|(|나|)|다",
        "가|, |나|.",
        "가|~|나|·|다",
        "가|:1",
        "A1|가|1B",
        "12|월 |3|일",
        "가|①②|나",
        "가|「|나|」|다",
        "A. |가",
        "Ⅰ. |가",
        "國|가|年",
        "アア|가",
        "α|가|β",
        "가  나",
        "가  |1",
        " 가",
        " A|가",
        "가 |-|나",
        "가ㄴ나",
        "㈜가",
        "㉠가",
        "㉠|1",
        "㎡|가",
        "ㄱ |1",
        "AB12CD",
        "12-34 (A)",
        "A~B",
        "A·B",
        "αA",
    ],
    &[
        "A|國|B",
        "國.年",
        "國 年",
        "國1|가",
        "國1|①",
        "國|A1",
        "國 |A",
        "1國",
        "1①2",
        "①②|A",
        "①1|가",
        "①|「1",
        "1「2",
        "A|「|B|」",
        "「|國|」",
        "。|A",
        "アあ|國",
        "ア|國1",
        "ア1",
        "1㎡",
        "㎡1",
        "㎡|①",
        "國|ア",
        "※ 1",
        "±1",
        "→1",
        "1.5%",
        "+1-2=3",
        "1 2 3",
        "國,年",
        "1,234",
    ],
];

/// 문자 종류가 바뀌면 글자 묶음이 원본 자리에서 다시 시작하고, 묶음 안에서만 다시 센 전진이 쌓인다.
#[test]
fn rescaled_advances_restart_where_the_script_changes() {
    for (page, lines) in SCRIPT_RUNS.iter().enumerate() {
        let texts = print_texts("wmf-script-run-independent.hwpx", page as u32);
        // 왼쪽 단은 0x31, 오른쪽 단은 원본 폭을 그대로 쓰는 0x10 요청이다.
        assert_eq!(texts.len(), lines.len() * 2);
        let (rescaled, sources) = texts.split_at(lines.len());
        for ((line, text), source) in lines.iter().zip(rescaled).zip(sources) {
            let shifts = shifts(text, source);
            let mut left = 2500.0;
            for (index, ch) in line.chars().filter(|ch| *ch != '|').enumerate() {
                let width = if ch.is_ascii() { 53 } else { 103 } + index % 3;
                let cell = left - 3.0..left + width as f64 - 3.0;
                let boundary = line_starts_at(line, index);
                if let Some(at) = source.lefts.iter().position(|x| cell.contains(x)) {
                    let shift = shifts[at] + 2400.0;
                    assert_eq!(
                        shift.abs() < 0.01,
                        boundary,
                        "{page} {line} {index}: {shift}"
                    );
                } else {
                    assert_eq!(ch, ' ', "{page} {line} {index}");
                }
                left += width as f64;
            }
        }
    }
}

/// `|` 바로 뒤의 글자인가.
fn line_starts_at(line: &str, index: usize) -> bool {
    line.split('|')
        .scan(0, |end, run| {
            let start = *end;
            *end += run.chars().count();
            Some(start)
        })
        .any(|start| start == index)
}

/// 테두리가 있는 다각형·사각형 개체 뒤의 글자 행렬은 소수 셋째 자리다. 직선, 타원과 테두리
/// 없는 사각형 뒤에서는 여섯째 자리다. 기대값은 한컴 2020 Print의 `cm` 값이다.
#[test]
fn a_document_polygon_outline_shortens_the_following_text_matrix() {
    for (sample, page, expected) in [
        // 직선, 채우기만 있는 사각형, 타원 뒤
        (
            "wmf-polygon-outline-independent.hwpx",
            0,
            [0.070275, 0.079905, 50.013103, 791.014709],
        ),
        // 다각형 뒤
        (
            "wmf-polygon-outline-independent.hwpx",
            1,
            [0.094, 0.080, 50.013, 791.015],
        ),
        // 머리말의 사각형 뒤
        (
            "wmf-header-outline-independent.hwpx",
            0,
            [0.070, 0.080, 50.013, 791.015],
        ),
    ] {
        let texts = print_texts(sample, page);
        assert_eq!(texts.len(), 24, "{sample} {page}");
        // 원점은 1/100 px 문서 좌표를 거치므로 0.00005 pt까지 같다고 본다. 셋째 자리와
        // 여섯째 자리 표기의 차이(0.0001 pt 이상)는 구별된다.
        for text in texts {
            for (actual, expected) in text.matrix.iter().zip(expected) {
                assert!(
                    (actual - expected).abs() < 5e-5,
                    "{sample} {page}: {:?}",
                    text.matrix
                );
            }
        }
    }
}
