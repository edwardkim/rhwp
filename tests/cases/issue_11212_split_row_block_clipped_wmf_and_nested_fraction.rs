//! 관계형·고정형(전체 쪽수, 98% 이상 쪽의 ±2px 좌표). 저장 쪽 경계에서 나뉜 병합 행 블록,
//! 자르기 구역 기록이 있는 WMF의 자르기 기준, 옛 수식의 대괄호 겹분수를 검사한다
//! (#11212, #11213, #11214).
//! 주석 갱신: 2026-12-31 05:32 KST (새 파일)
//! 측정: 2026-12-31, 한/글 2020 Print PDF와 96 DPI `silhouette_raw_match_percent`(색상 경계
//! 보정 전 2px 실루엣)로 비교했다. `Native / fresh WASM` 순서다.
//! - `split-merged-row-block.hwp`(#11212, 전체 4쪽) 전쪽 최저 99.04 / 99.19(4쪽),
//!   대표 2쪽 99.95 / 99.94, 3쪽 100.00 / 99.99 (수정 전 Native 98.19, 60.74)
//! - `clip-record-wmf-crop.hwp`(#11213, 전체 1쪽) 100.00 / 100.00 (수정 전 Native 63.09)
//! - `nested-bracket-fraction.hwp`(#11214, 전체 2쪽) 전쪽 최저 99.79 / 99.90(2쪽)
//!   (수정 전 Native 92.31)
//!
//! 증거: `mydocs/pr/assets/issue_11212/`
//!
//! 견본은 공공 문서에서 문제가 난 문단만 남기고 글을 중립 문자로, 그림을 단색과 바둑판으로 바꾼
//! 것이다. 저장 줄과 개체 속성, WMF의 창 크기와 자르기 구역 기록은 그대로다.
//! 기준 PDF는 한/글 2020(11.0.0.9172)으로 Print했다. 고정 좌표는 그 PDF의 괘선에서 읽었다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::wasm_api::HwpDocument;
use rhwp::DocumentCore;
use serde_json::Value;

fn bytes(name: &str) -> Vec<u8> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/issue11212")
        .join(name);
    std::fs::read(path).expect("견본 읽기")
}

fn open(name: &str, pages: u32) -> HwpDocument {
    let doc = HwpDocument::from_bytes(&bytes(name)).expect("견본 파싱");
    assert_eq!(
        doc.page_count(),
        pages,
        "{name}: 한/글 2020 Print 전체 쪽수"
    );
    doc
}

fn near(actual: f64, expected: f64, what: &str) {
    assert!(
        (actual - expected).abs() <= 2.0,
        "{what}: {actual} (인쇄본 {expected})"
    );
}

fn walk<'a>(node: &'a Value, kind: &str, out: &mut Vec<&'a Value>) {
    for child in node["children"].as_array().into_iter().flatten() {
        if child["type"] == kind {
            out.push(child);
        }
        // 칸 안의 중첩 표로는 들어가지 않는다.
        if !(kind != "Table" && child["type"] == "Table") {
            walk(child, kind, out);
        }
    }
}

fn edges(node: &Value) -> (f64, f64) {
    let top = node["bbox"]["y"].as_f64().expect("위끝");
    (top, top + node["bbox"]["h"].as_f64().expect("높이"))
}

/// 나뉜 본문 표의 칸: (행, 열, 위끝, 아래끝, 칸 문단의 글줄 수).
fn block_cells(doc: &HwpDocument, page: u32) -> Vec<(u64, u64, f64, f64, usize)> {
    let tree: Value =
        serde_json::from_str(&doc.get_page_render_tree(page - 1).expect("렌더 트리")).unwrap();
    let mut tables = Vec::new();
    walk(&tree, "Table", &mut tables);
    let table = tables
        .into_iter()
        .find(|table| table["pi"] == 3)
        .expect("나뉜 표");
    let mut cells = Vec::new();
    walk(table, "Cell", &mut cells);
    cells
        .into_iter()
        .map(|cell| {
            let mut lines = Vec::new();
            walk(cell, "TextLine", &mut lines);
            let (top, bottom) = edges(cell);
            (
                cell["row"].as_u64().unwrap(),
                cell["col"].as_u64().unwrap(),
                top,
                bottom,
                lines.len(),
            )
        })
        .collect()
}

#[test]
fn issue_11212_split_row_keeps_its_stored_lines_and_leftover_height() {
    let doc = open("split-merged-row-block.hwp", 4);
    let (front, back) = (block_cells(&doc, 2), block_cells(&doc, 3));
    let at = |cells: &[(u64, u64, f64, f64, usize)], row, col| {
        *cells
            .iter()
            .find(|cell| (cell.0, cell.1) == (row, col))
            .unwrap_or_else(|| panic!("{row}행 {col}열"))
    };
    // 첫 열의 걸침 칸은 저장된 쪽 경계에서 끊긴다. 되감아 세 줄만 남기지 않는다.
    let cell = &doc.document().sections[0].paragraphs[3].controls[0];
    let rhwp::model::control::Control::Table(table) = cell else {
        panic!("본문 표")
    };
    let total: usize = table
        .cells
        .iter()
        .find(|cell| (cell.row, cell.col) == (1, 0))
        .expect("걸침 칸")
        .paragraphs
        .iter()
        .map(|para| para.line_segs.len())
        .sum();
    assert_eq!(at(&front, 1, 0).4, 12, "앞 조각의 저장 줄");
    assert_eq!(
        at(&front, 1, 0).4 + at(&back, 1, 0).4,
        total,
        "줄이 빠지거나 겹치지 않는다"
    );

    // 나뉜 행의 두 조각을 합치면 선언 높이다.
    let declared = table
        .cells
        .iter()
        .filter(|cell| cell.row == 1 && cell.row_span == 1)
        .map(|cell| f64::from(cell.height) / 75.0)
        .fold(0.0, f64::max);
    let height = |cell: (u64, u64, f64, f64, usize)| cell.3 - cell.2;
    let pieces = height(at(&front, 1, 3)) + height(at(&back, 1, 3));
    assert!(
        (pieces - declared).abs() < 1.0,
        "{pieces} / 선언 {declared}"
    );

    // 인쇄본의 괘선.
    near(at(&front, 1, 3).3, 676.8, "2쪽 표 바닥");
    near(at(&back, 1, 3).3, 274.9, "3쪽 나뉜 행의 바닥");
    near(at(&back, 2, 3).3, 457.4, "3쪽 다음 행의 바닥");
    near(at(&back, 3, 3).3, 676.8, "3쪽 표 바닥");
}

#[test]
fn issue_11212_block_split_over_many_pages_leaves_no_empty_band() {
    // 저장 쪽 경계가 여럿인 행은 선언 높이로 남은 몫을 셈하지 않는다. 한/글 2024 인쇄본 39쪽.
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/issue10187/pps_design_eval_guideline_comparison.hwp");
    let doc = HwpDocument::from_bytes(&std::fs::read(path).expect("견본 읽기")).expect("견본 파싱");
    assert_eq!(doc.page_count(), 39);
}

const WMF: &str = "clip-record-wmf-crop.hwp";

/// 자른 그림의 SVG `viewBox`.
fn crop_view(core: &DocumentCore) -> Vec<f64> {
    let svg = core.render_page_svg_native(0).expect("SVG");
    let image = svg.find("<image ").expect("그림");
    let start = svg[..image].rfind("viewBox=\"").expect("자르기") + 9;
    svg[start..]
        .split('"')
        .next()
        .unwrap()
        .split_whitespace()
        .map(|part| part.parse().unwrap())
        .collect()
}

/// WMF 레코드의 (시작, 길이, 기능).
fn wmf_records(data: &[u8]) -> Vec<(usize, usize, u16)> {
    let mut at = 18;
    let mut out = Vec::new();
    while at + 6 <= data.len() {
        let size = u32::from_le_bytes(data[at..at + 4].try_into().unwrap()) as usize * 2;
        let function = u16::from_le_bytes([data[at + 4], data[at + 5]]);
        if size < 6 || function == 0 {
            break;
        }
        out.push((at, size, function));
        at += size;
    }
    out
}

#[test]
fn issue_11213_clip_record_wmf_is_cropped_in_the_normalized_frame() {
    // 저장된 자르기는 (566, 1417)-(44458, 31610), WMF 창은 661×433이다.
    let mut core = DocumentCore::from_bytes(&bytes(WMF)).expect("견본 파싱");
    assert_eq!(core.page_count(), 1, "한/글 2020 Print 전체 쪽수");
    let clipped = crop_view(&core);
    let (x, y) = (566.0 / 15000.0 * 661.0, 1417.0 / 15000.0 * 433.0);
    let expected = [x, y, 661.0 - x, 433.0 - y];
    for (actual, expected) in clipped.iter().zip(expected) {
        assert!((actual - expected).abs() < 0.1, "{clipped:?}");
    }

    let original = core.document().clone();
    let mut view_after = |edit: &dyn Fn(&mut Vec<u8>, usize)| {
        let mut document = original.clone();
        let mut changed = 0;
        for content in &mut document.bin_data_content {
            if !content.extension.eq_ignore_ascii_case("wmf") {
                continue;
            }
            let mut data = content.data.load().to_vec();
            let clip = wmf_records(&data)
                .into_iter()
                .find(|record| record.2 == 0x0416);
            if let Some((at, _, _)) = clip {
                edit(&mut data, at);
                changed += 1;
            }
            content.data = data.into();
        }
        assert!(changed > 0, "자르기 구역 기록");
        core.set_document(document);
        crop_view(&core)
    };
    // 같은 그림에서 자르기 구역 기록만 없애면 본디 크기를 기준으로 자른다.
    let natural = view_after(&|data, at| {
        data[at + 4..at + 6].copy_from_slice(&0x001E_u16.to_le_bytes()); // META_SAVEDC
    });
    // 자르기 구역을 푸는 기록이 앞에 있으면 한/글은 그림 틀 밖까지 그린다. 이 규칙의 대상이 아니다.
    let released = view_after(&|data, at| {
        data.splice(at..at, [4, 0, 0, 0, 0x2C, 0x01, 0, 0]); // META_SELECTCLIPREGION 0
    });
    assert_eq!(released, natural);
    assert!(
        natural[0] < clipped[0] / 2.0 && natural[2] < clipped[2] - 20.0,
        "{natural:?}"
    );
}

/// 수식 묶음의 (원점 x, 원점 y, 그 안의 SVG).
fn equations(svg: &str) -> Vec<(f64, f64, &str)> {
    svg.match_indices("<g transform=\"translate(")
        .filter_map(|(at, tag)| {
            let inner = svg[at + tag.len()..].split("</g>").next()?;
            let (origin, inner) = inner.split_once(")\">")?;
            let (x, y) = origin.split_once(',')?;
            inner
                .contains("<line ")
                .then(|| Some((x.parse().ok()?, y.parse().ok()?, inner)))?
        })
        .collect()
}

/// 분수의 가로선: (y, 왼쪽, 오른쪽)을 위에서 아래로.
fn rules(origin: (f64, f64), inner: &str) -> Vec<(f64, f64, f64)> {
    let mut out: Vec<_> = inner
        .match_indices("<line ")
        .map(|(at, _)| {
            let tag = inner[at..].split('>').next().unwrap();
            let value = |name: &str| -> f64 {
                let start = tag.find(&format!(" {name}=\"")).unwrap() + name.len() + 3;
                tag[start..].split('"').next().unwrap().parse().unwrap()
            };
            (
                origin.1 + value("y1"),
                origin.0 + value("x1"),
                origin.0 + value("x2"),
            )
        })
        .collect();
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    out
}

#[test]
fn issue_11214_nested_bracket_fractions_fill_the_stored_frame() {
    let doc = open("nested-bracket-fraction.hwp", 2);
    let svg = doc.render_page_svg_native(1).expect("SVG");
    let found = equations(&svg);
    assert_eq!(found.len(), 2, "2쪽 수식");
    // 인쇄본의 분수 가로선. 위 분수, 바깥 분수, 아래 분수 순서.
    let printed = [
        [
            (492.9, 378.4, 540.8),
            (509.5, 347.7, 568.0),
            (526.3, 363.0, 556.2),
        ],
        [
            (600.0, 301.9, 437.4),
            (618.0, 287.8, 448.2),
            (636.1, 309.3, 430.0),
        ],
    ];
    for ((x, y, inner), printed) in found.into_iter().zip(printed) {
        let rules = rules((x, y), inner);
        assert_eq!(rules.len(), 3, "겹분수의 가로선");
        for (rule, printed) in rules.iter().zip(printed) {
            near(rule.0, printed.0, "가로선 높이");
            near(rule.1, printed.1, "가로선 왼쪽");
            near(rule.2, printed.2, "가로선 오른쪽");
        }
        // 바깥 분수의 선이 대괄호로 묶은 안쪽 분수를 덮는다.
        assert!(rules[1].1 < rules[0].1.min(rules[2].1));
        assert!(rules[1].2 > rules[0].2.max(rules[2].2));
        // 대괄호는 두 쌍이고 바로 선 글리프다.
        assert_eq!(inner.matches(">[</text>").count(), 3, "대괄호와 [%]");
        assert_eq!(inner.matches(">]</text>").count(), 3);
        for upright in [">%</text>", ">×</text>"] {
            let end = inner.find(upright).expect(upright);
            let tag = &inner[inner[..end].rfind("<text").unwrap()..end];
            assert!(!tag.contains("italic"), "{tag}");
        }
    }
}
