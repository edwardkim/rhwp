//! 관계형·고정형. 표 둘레에서 쪽 경계가 한/글과 달라지던 다섯 원인 (#10737~#10741).
//! 주석 갱신: 2026-12-24 15:23 KST (새 파일)
//! 측정: 2026-12-24, 한/글 2020 Print PDF와 96 DPI `silhouette_raw_match_percent`(색상 경계
//! 보정 전 2px 실루엣)로 비교했다. 아래는 `Native 최저 / fresh WASM 최저`이고 전체 쪽수는 모두 같다.
//! - #10737 `approval-page-break-tail` 5쪽: 100.00 / 100.00 (수정 전 Native 6쪽, 최저 0.00)
//! - #10738 `approval-heading-before-table` 4쪽: 99.96 / 99.82 (수정 전 Native 5쪽, 최저 95.03)
//! - #10739 `press-single-row-rowbreak` 6쪽: 99.24 / 99.47 (수정 전 Native 8쪽, 최저 0.74)
//! - #10740 `press-line-break-before-shape` 9쪽: 99.90 / 99.80 (수정 전 Native 10쪽, 최저 4.92)
//! - #10741 `county-tax-forms` 19쪽: 99.21 / 98.95 (수정 전 Native 20쪽, 최저 0.08)
//!
//! 증거: `mydocs/pr/assets/issue_10737/{native,wasm,base}/`.
//!
//! #10737~#10740 견본은 10k 오라클 문서(36395236, 36425171, 156673578, 156579477)의 글을 중립
//! 문자로, 그림을 같은 크기의 단색으로 바꾼 파생본이다. 문단·표·글자모양 속성과 저장 줄은 원본
//! 그대로다. #10740 견본은 머리 그림 하나의 자르기도 없앴다. #10741은 원본(10416119, 조례 별지
//! 서식)이다. 기준 PDF는 각 견본을 한/글 2020(11.0.0.9172)으로 Print한 것이다.
//!
//! 기대값은 인쇄본의 쪽 소속과 저장 줄 좌표에서 정했다. 변형본 세 가지도 한/글 2020으로 Print해
//! 쪽수를 확인했다: 빈 문단에 글자를 넣어도 5쪽, 다음 문단의 쪽 나누기를 지워도 6쪽, 개행 줄에
//! 글자를 넣어도 9쪽이다.
#![cfg(not(target_arch = "wasm32"))]

use std::io::{Cursor, Read, Write};

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

const HU: f64 = 96.0 / 7200.0;
const BREAK_TAIL: &str = "samples/issue10737/approval-page-break-tail.hwpx";
const HEADING: &str = "samples/issue10738/approval-heading-before-table.hwpx";
const SINGLE_ROW: &str = "samples/issue10739/press-single-row-rowbreak.hwpx";
const LINE_BREAK: &str = "samples/issue10740/press-line-break-before-shape.hwpx";
const TAX_FORMS: &str = "samples/issue10741/county-tax-forms.hwp";

fn bytes(sample: &str) -> Vec<u8> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(sample);
    std::fs::read(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

fn load(sample: &str) -> DocumentCore {
    DocumentCore::from_bytes(&bytes(sample)).expect("문서 로드")
}

/// 첫 구역 XML에서 `from`을 정확히 한 번씩 바꾼 변형 문서.
fn edited(sample: &str, edits: &[(&str, &str)]) -> DocumentCore {
    let mut input = zip::ZipArchive::new(Cursor::new(bytes(sample))).expect("HWPX zip");
    let mut output = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for index in 0..input.len() {
        let mut entry = input.by_index(index).expect("entry");
        let name = entry.name().expect("HWPX ZIP 엔트리 이름").to_string();
        let mut data = Vec::new();
        entry.read_to_end(&mut data).expect("entry data");
        if name == "Contents/section0.xml" {
            let mut xml = String::from_utf8(data).expect("UTF-8");
            for (from, to) in edits {
                assert_eq!(xml.matches(from).count(), 1, "바꿀 곳은 하나다: {from}");
                xml = xml.replace(from, to);
            }
            data = xml.into_bytes();
        }
        output
            .start_file(name, zip::write::SimpleFileOptions::default())
            .expect("start file");
        output.write_all(&data).expect("write");
    }
    DocumentCore::from_bytes(&output.finish().expect("finish").into_inner()).expect("문서 로드")
}

/// 쪽에 놓인 항목의 문단 번호를 순서대로, 연속 중복 없이.
fn paras(core: &DocumentCore, page: u32) -> Vec<u64> {
    fn walk(value: &serde_json::Value, out: &mut Vec<u64>) {
        match value {
            serde_json::Value::Object(map) => {
                if map.contains_key("kind") {
                    if let Some(para) = map.get("paraIndex").and_then(|v| v.as_u64()) {
                        out.push(para);
                        return;
                    }
                }
                map.values().for_each(|v| walk(v, out));
            }
            serde_json::Value::Array(items) => items.iter().for_each(|v| walk(v, out)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    walk(&core.dump_page_items_json(Some(page)), &mut out);
    assert!(!out.is_empty(), "{}쪽에 본문 항목이 없다", page + 1);
    out.dedup();
    out
}

type Boxes = Vec<(usize, f64, f64)>;

/// 표 밖 본문 글줄과 본문 표의 (문단, 위끝, 아래끝).
fn boxes(core: &DocumentCore, page: u32) -> (Boxes, Boxes) {
    fn walk(node: &RenderNode, lines: &mut Boxes, tables: &mut Boxes) {
        let frame = (node.bbox.y, node.bbox.y + node.bbox.height);
        match &node.node_type {
            RenderNodeType::Table(table) => {
                if let Some(para) = table.para_index {
                    tables.push((para, frame.0, frame.1));
                }
                return;
            }
            RenderNodeType::TextLine(line) => {
                if let Some(para) = line.para_index {
                    lines.push((para, frame.0, frame.1));
                }
            }
            _ => {}
        }
        for child in &node.children {
            walk(child, lines, tables);
        }
    }
    let tree = core.build_page_render_tree(page).expect("render tree");
    let (mut lines, mut tables) = (Vec::new(), Vec::new());
    walk(&tree.root, &mut lines, &mut tables);
    (lines, tables)
}

fn of(boxes: &Boxes, para: usize) -> (f64, f64) {
    let found = boxes.iter().find(|b| b.0 == para);
    let (_, top, bottom) = found.unwrap_or_else(|| panic!("문단 {para} 없음: {boxes:?}"));
    (*top, *bottom)
}

#[test]
fn paragraph_before_page_break_stays_on_its_stored_page() {
    let core = load(BREAK_TAIL);
    assert_eq!(core.page_count(), 5, "한/글 2020 Print 전체 쪽수");
    // 한/글 4쪽은 문단 13의 뒷부분부터 쪽 나누기 앞의 문단 16까지, 5쪽은 문단 17부터다.
    assert_eq!(paras(&core, 3), [13, 14, 15, 16]);
    assert_eq!(paras(&core, 4).first(), Some(&17));
}

#[test]
fn text_in_the_paragraph_before_page_break_does_not_move_it() {
    let blank =
        r#"<hp:run charPrIDRef="1"/><hp:linesegarray><hp:lineseg textpos="0" vertpos="58872""#;
    let text = r#"<hp:run charPrIDRef="1"><hp:t>가가가가</hp:t></hp:run><hp:linesegarray><hp:lineseg textpos="0" vertpos="58872""#;
    let core = edited(BREAK_TAIL, &[(blank, text)]);
    assert_eq!(core.page_count(), 5, "변형본의 한/글 2020 Print 전체 쪽수");
    assert_eq!(paras(&core, 3).last(), Some(&16));
    // 글줄은 앞 문단 아래, 쪽 안에 남는다.
    let (lines, _) = boxes(&core, 3);
    assert!(of(&lines, 16).0 >= of(&lines, 15).1, "{lines:?}");
}

#[test]
fn heading_and_its_table_start_the_next_page_together() {
    let core = load(HEADING);
    assert_eq!(core.page_count(), 4, "한/글 2020 Print 전체 쪽수");
    let owned = paras(&core, 3);
    assert_eq!(
        owned.first(),
        Some(&16),
        "제목 문단이 4쪽을 연다: {owned:?}"
    );
    assert!(!paras(&core, 2).contains(&16), "3쪽에는 제목이 남지 않는다");

    let (lines, tables) = boxes(&core, 3);
    let (heading, gap, table) = (of(&lines, 16), of(&lines, 17), of(&tables, 16));
    let after = of(&lines, 18);
    // 제목 → 표 위 틈의 줄 → 표 → 다음 문단. 저장 줄 70448 → 71636 → 85571 의 순서다.
    assert!(heading.0 < gap.0 && gap.1 <= table.0 && table.1 <= after.0);
    let stored = f64::from(85571 - 70448) * HU;
    let step = after.0 - heading.0;
    assert!(
        (step - stored).abs() <= 1.0,
        "표 높이는 한 번만 든다: {step:.2}, 저장 {stored:.2}"
    );
}

#[test]
fn single_row_table_shares_the_page_with_its_title_table() {
    let core = load(SINGLE_ROW);
    assert_eq!(core.page_count(), 6, "한/글 2020 Print 전체 쪽수");
    for (page, title, body) in [(3, 35, 36), (4, 37, 38)] {
        assert_eq!(paras(&core, page), [title, body], "{}쪽", page + 1);
        let (_, tables) = boxes(&core, page);
        assert!(of(&tables, title as usize).1 <= of(&tables, body as usize).0);
    }
}

#[test]
fn removing_the_page_break_after_the_single_row_table_keeps_the_pages() {
    let broken = r#"pageBreak="1" columnBreak="0" merged="0"><hp:run charPrIDRef="65"><hp:tbl id="1744392465""#;
    let core = edited(
        SINGLE_ROW,
        &[(
            broken,
            &broken.replace(r#"pageBreak="1""#, r#"pageBreak="0""#),
        )],
    );
    assert_eq!(core.page_count(), 6, "변형본의 한/글 2020 Print 전체 쪽수");
    assert_eq!(paras(&core, 3), [35, 36]);
    assert_eq!(paras(&core, 4), [37, 38]);
}

/// 문단 27의 다음 문단 28은 저장 줄 42131 − 20585 만큼 아래, 같은 쪽에 놓인다.
fn assert_break_row_flow(core: &DocumentCore) {
    assert_eq!(core.page_count(), 9, "한/글 2020 Print 전체 쪽수");
    assert_eq!(paras(core, 2), [23, 24, 25, 26, 27, 28]);
    let (lines, tables) = boxes(core, 2);
    let step = of(&tables, 28).0 - of(&lines, 26).0;
    let stored = f64::from(42131 - 18785) * HU;
    // 첫 줄은 상자(1600)가 글자(1500)보다 높지만 다음 줄은 글자 높이로 나아간다. 표 28의 바깥 여백은 0이다.
    assert!(
        (step - stored).abs() <= 0.5,
        "문단 26→28 간격 {step:.2}, 저장 줄 {stored:.2}"
    );
}

#[test]
fn stored_break_row_before_inline_table_is_one_line() {
    let core = load(LINE_BREAK);
    assert_break_row_flow(&core);

    // 2쪽: 도형 띠는 문단 20 뒤에서 한 번만 든다. 저장 줄 9050 − 0.
    let (lines, tables) = boxes(&core, 1);
    let step = of(&lines, 21).0 - of(&tables, 19).1;
    let stored = f64::from(9050 - 4262) * HU;
    assert!(
        (step - stored).abs() <= 4.0,
        "문단 19→21 간격 {step:.2}, 저장 줄 {stored:.2}"
    );
}

#[test]
fn text_before_the_break_keeps_the_same_rows() {
    let core = edited(
        LINE_BREAK,
        &[
            (
                r#"<hp:run charPrIDRef="52"><hp:t><hp:lineBreak/></hp:t></hp:run><hp:run charPrIDRef="12"><hp:tbl"#,
                r#"<hp:run charPrIDRef="52"><hp:t>가<hp:lineBreak/></hp:t></hp:run><hp:run charPrIDRef="12"><hp:tbl"#,
            ),
            (
                r#"textpos="23" vertpos="25857""#,
                r#"textpos="24" vertpos="25857""#,
            ),
            (
                r#"textpos="32" vertpos="36859""#,
                r#"textpos="33" vertpos="36859""#,
            ),
            (
                r#"textpos="33" vertpos="39579""#,
                r#"textpos="34" vertpos="39579""#,
            ),
        ],
    );
    assert_break_row_flow(&core);
}

#[test]
fn seal_over_the_name_table_does_not_push_the_last_row() {
    let core = load(TAX_FORMS);
    assert_eq!(core.page_count(), 19, "한/글 2020 Print 전체 쪽수");
    // 별지 13호 표(문단 25)는 18쪽에서 끝나고 문단 26이 뒤따른다. 19쪽은 다음 서식이다.
    assert_eq!(paras(&core, 17), [25, 26]);
    assert_eq!(paras(&core, 18).first(), Some(&27));
    let (lines, tables) = boxes(&core, 17);
    assert!(of(&tables, 25).1 <= of(&lines, 26).0 + 0.5);
}
