//! 관계형·고정형. 칸 첫머리의 단 정의는 글줄을 만들지 않는다 (#10681).
//! 주석 갱신: 2026-12-23 15:45 KST (새 파일)
//! 측정: 2026-12-23, 한/글 2020 Print PDF와 96 DPI `silhouette_raw_match_percent`(색상 경계
//! 보정 전 2px 실루엣)로 비교했다. WASM에는 Native와 같은 함초롬 글꼴 프로그램을 공급했다.
//! 전체 2쪽 일치. Native 100.00·100.00, fresh WASM 100.00·100.00.
//! 수정 전 Native는 97.98·76.97이다.
//! 증거: `mydocs/pr/assets/issue_10681/{native,wasm}/approval-column-def-table_silhouette.tsv`.
//!
//! 입력 `samples/issue10681/approval-column-def-table.hwpx`는 10k 오라클 36457113 결재문서
//! (한컴오피스 2020 저장, 2쪽)의 글을 중립 문자로, 그림을 단색으로 바꾼 파생본이다. 문단·표·글자모양
//! 속성과 저장 줄은 원본 그대로다. 기준 `pdf/issue10681/approval-column-def-table-2020.pdf`는 이
//! 파생본을 한/글 2020(11.0.0.9172)으로 Print한 것이다(2쪽).
//!
//! 문단 12는 저장 줄이 없고, 바깥 표 첫 칸 문단은 `[단 정의][글자처럼 취급 표]`로 시작한다.
//! 기대값은 이웃 문단의 저장 줄에서 정한다: 문단 13 vpos 66099 − 문단 12 자리 48564 = 17535 HU
//! = 표 선언 높이 16292 + 바깥 아래 여백 283 + 줄간격 960. 수정 전에는 단 정의를 9pt·160% 글줄
//! (1440 HU)로 더 세어 문단 16이 2쪽으로 넘어갔다.
#![cfg(not(target_arch = "wasm32"))]

use std::io::{Cursor, Read, Write};

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

const SAMPLE: &str = "samples/issue10681/approval-column-def-table.hwpx";
const HU: f64 = 96.0 / 7200.0;
const COLUMN_DEF: &str = r#"<hp:ctrl><hp:colPr id="" type="NEWSPAPER" layout="LEFT" colCount="1" sameSz="1" sameGap="0"/></hp:ctrl>"#;

fn bytes() -> Vec<u8> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE);
    std::fs::read(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

/// 본문 XML만 고친 파생 문서.
fn edited(edit: impl Fn(&str) -> String) -> DocumentCore {
    let mut input = zip::ZipArchive::new(Cursor::new(bytes())).expect("HWPX zip");
    let mut output = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for index in 0..input.len() {
        let mut entry = input.by_index(index).expect("entry");
        let name = entry.name().expect("HWPX ZIP 엔트리 이름").to_string();
        let mut data = Vec::new();
        entry.read_to_end(&mut data).expect("entry data");
        if name == "Contents/section0.xml" {
            let xml = String::from_utf8(data).expect("UTF-8");
            let next = edit(&xml);
            assert_ne!(next, xml, "본문 XML을 고치지 못했다");
            data = next.into_bytes();
        }
        output
            .start_file(name, zip::write::SimpleFileOptions::default())
            .expect("start file");
        output.write_all(&data).expect("write");
    }
    DocumentCore::from_bytes(&output.finish().expect("finish").into_inner()).expect("문서 로드")
}

/// 표 밖 글줄의 (문단, 위끝)과 본문 표의 (문단, 위끝, 높이).
fn page(core: &DocumentCore, index: u32) -> (Vec<(usize, f64)>, Vec<(usize, f64, f64)>) {
    fn walk(node: &RenderNode, lines: &mut Vec<(usize, f64)>, tables: &mut Vec<(usize, f64, f64)>) {
        match &node.node_type {
            RenderNodeType::Table(table) => {
                if let Some(para) = table.para_index {
                    tables.push((para, node.bbox.y, node.bbox.height));
                }
                return;
            }
            RenderNodeType::TextLine(line) => {
                if let Some(para) = line.para_index {
                    lines.push((para, node.bbox.y));
                }
            }
            _ => {}
        }
        for child in &node.children {
            walk(child, lines, tables);
        }
    }
    let tree = core.build_page_render_tree(index).expect("render tree");
    let (mut lines, mut tables) = (Vec::new(), Vec::new());
    walk(&tree.root, &mut lines, &mut tables);
    (lines, tables)
}

fn first_line(lines: &[(usize, f64)], para: usize) -> f64 {
    lines
        .iter()
        .find(|line| line.0 == para)
        .unwrap_or_else(|| panic!("문단 {para} 글줄 없음: {lines:?}"))
        .1
}

#[test]
fn column_definition_before_inline_table_adds_no_text_line() {
    let core = DocumentCore::from_bytes(&bytes()).expect("문서 로드");
    assert_eq!(core.page_count(), 2, "한/글 2020 Print 전체 쪽수");
    let (lines, tables) = page(&core, 0);

    // 문단 11(저장 vpos 46404)에서 문단 13(66099)까지는 표 한 줄만 든다.
    let step = first_line(&lines, 13) - first_line(&lines, 11);
    let expected = f64::from(66099 - 46404) * HU;
    assert!(
        (step - expected).abs() <= 1.0,
        "문단 11→13 간격 {step:.2}, 저장 줄 {expected:.2}"
    );
    let table = tables.iter().find(|t| t.0 == 12).expect("문단 12 표");
    assert!(
        table.1 + table.2 <= first_line(&lines, 13),
        "문단 13은 표 아래에서 시작한다: {table:?}"
    );

    // 한/글 1쪽의 마지막 줄은 문단 16이고, 2쪽은 문단 17부터다.
    assert_eq!(lines.last().map(|l| l.0), Some(16), "1쪽 마지막 문단");
    let (next, _) = page(&core, 1);
    assert_eq!(next.first().map(|l| l.0), Some(17), "2쪽 첫 문단");
}

#[test]
fn removing_the_column_definition_keeps_the_same_flow() {
    // 단 정의는 줄 내용이 아니므로 지워도 뒤 문단의 자리가 같다.
    let with = DocumentCore::from_bytes(&bytes()).expect("문서 로드");
    let without = edited(|xml| {
        let table = xml.find(r#"width="43649""#).expect("안쪽 표");
        let head = xml[..table].rfind(COLUMN_DEF).expect("칸 첫머리 단 정의");
        format!("{}{}", &xml[..head], &xml[head + COLUMN_DEF.len()..])
    });
    let (a, b) = (page(&with, 0).0, page(&without, 0).0);
    assert_eq!(a.len(), b.len(), "1쪽 글줄 수");
    for (left, right) in a.iter().zip(&b) {
        assert_eq!(left.0, right.0, "문단 순서");
        assert!((left.1 - right.1).abs() <= 0.1, "{left:?} / {right:?}");
    }
}

#[test]
fn bookmark_before_inline_table_still_owns_its_line() {
    // 반례: 책갈피는 줄 내용인 제어 문자다. 뒤 표가 남은 폭에 들지 않으면 글줄 하나를 갖는다.
    // 이 변형본의 한/글 2020 Print는 안쪽 표가 19px(9pt·160% = 1440 HU) 내려간다. rhwp는 수정
    // 전후 모두 1600 HU로 2.1px 더 내려가는 차이가 남아 있어, 여기서는 줄의 존재만 지킨다.
    let core = edited(|xml| {
        let table = xml.find(r#"width="43649""#).expect("안쪽 표");
        let head = xml[..table].rfind(COLUMN_DEF).expect("칸 첫머리 단 정의");
        format!(
            r#"{}<hp:ctrl><hp:bookmark name="a"/></hp:ctrl>{}"#,
            &xml[..head],
            &xml[head + COLUMN_DEF.len()..]
        )
    });
    let (lines, _) = page(&core, 0);
    let step = first_line(&lines, 13) - first_line(&lines, 11);
    let without_line = f64::from(66099 - 46404) * HU;
    assert!(
        step >= without_line + 900.0 * HU,
        "책갈피의 9pt 글줄이 남는다: {step:.2}, 줄 없는 간격 {without_line:.2}"
    );
}
