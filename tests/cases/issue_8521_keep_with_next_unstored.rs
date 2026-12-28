//! 2026-12-29T02:53:07+09:00 관계형 2단 검사 추가. 직전 변경 2026-12-17T01:57:44+09:00 (e78036c277f66eafd3864088f77ecaaac9cc4405).
//! 독립 합성 입력 samples/issue8521/columns-*.hwp·hwpx와 pdf/issue8521/columns-*-2020.pdf.
//! 한글 2020 Hancom PDF에서 보호 설정에 따른 제목의 단과 본문 순서를 확인했다.
//! 한글 2020 한 쪽씩 네 문서, 96 dpi·2px 이웃 raw 실루엣 Native와 fresh WASM 모두 100.00%.
//! mydocs/pr/assets/integration_11074_11075_20261229/columns/all.tsv 참고.
//! 관계형: 저장 줄 위치가 없는 문단의 「다음 문단과 함께」(keep_with_next) — 제목과 다음 문단의
//! 첫 단위가 같은 쪽에 놓인다.
//!
//! 입력: 마크다운에서 생성한 HWPX(줄 위치 `linesegarray` 를 지운 문서)를 발췌·익명화한
//! `samples/issue8521/keep_with_next_unstored.hwpx`. 제목 문단(문단 모양 27)이 keepWithNext=1 이다.
//! 기준은 같은 파일의 한/글 2020(11.0.0.9172) PDF `pdf/issue8521/keep_with_next_unstored-2020.pdf`(5쪽).
//!
//! 한/글: 문단 12 「가. 추진 배경」은 2쪽 첫 줄(뒤 글 문단 13 과 함께), 문단 20 「가. 단계별 수행 내용」은
//! 3쪽 첫 줄(뒤의 나누지 않는 표 문단 21 과 함께)이다. 문단 16 「나. 추진 목표」와 표 문단 17 은 남은
//! 자리에 함께 들어가므로 넘기지 않는다. 수정 전 rhwp 는 문단 12·20 을 앞 쪽 끝에 홀로 남겼다.

use rhwp::document_core::DocumentCore;

const FIXTURE: &str = "samples/issue8521/keep_with_next_unstored.hwpx";
/// 한/글 2020 PDF 의 전체 쪽수.
const PRINT_PAGE_COUNT: u32 = 5;

fn core() -> DocumentCore {
    let bytes = std::fs::read(FIXTURE).unwrap_or_else(|error| panic!("{FIXTURE}: {error}"));
    DocumentCore::from_bytes(&bytes).expect("fixture 를 연다")
}

/// 문단이 처음 놓인 쪽(0 기준).
fn page_of(core: &DocumentCore, para: usize) -> u64 {
    let json = core
        .get_page_of_position_native(0, para)
        .unwrap_or_else(|error| panic!("문단 {para} 의 쪽: {error:?}"));
    let value: serde_json::Value = serde_json::from_str(&json).expect("쪽 JSON");
    value["page"].as_u64().expect("쪽 번호")
}

#[test]
fn fixture_has_unstored_keep_with_next_headings() {
    let core = core();
    let paragraphs = &core.document().sections[0].paragraphs;
    for heading in [12, 16, 20, 22] {
        let para = &paragraphs[heading];
        assert!(
            para.line_segs.is_empty()
                || para.line_segs.iter().all(|seg| seg.tag & 0x8000_0000 != 0),
            "문단 {heading} 은 저장 줄 위치가 없어야 한다"
        );
    }
}

#[test]
fn keep_with_next_heading_moves_with_following_unit() {
    let core = core();
    assert_eq!(core.page_count(), PRINT_PAGE_COUNT);
    // 한/글과 같은 쪽: 제목이 다음 문단과 함께 다음 쪽 첫머리로 간다.
    assert_eq!(page_of(&core, 12), 1, "「가. 추진 배경」은 2쪽");
    assert_eq!(page_of(&core, 20), 2, "「가. 단계별 수행 내용」은 3쪽");
    for heading in [12, 16, 20, 22] {
        assert_eq!(
            page_of(&core, heading),
            page_of(&core, heading + 1),
            "문단 {heading} 은 다음 문단과 같은 쪽에 있어야 한다"
        );
    }
}

#[test]
fn keep_with_next_heading_stays_when_following_unit_fits() {
    let core = core();
    // 「나. 추진 목표」와 그 표는 1쪽 남은 자리에 함께 들어간다.
    assert_eq!(page_of(&core, 16), 1);
    assert_eq!(page_of(&core, 17), 1);
}

#[test]
fn unstored_heading_and_successor_share_the_second_column_only_when_requested() {
    use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

    fn collect(node: &RenderNode, positions: &mut [Vec<(f64, f64)>; 3]) {
        if let RenderNodeType::TextLine(line) = &node.node_type {
            if let Some(index @ 39..=41) = line.para_index {
                positions[index - 39].push((node.bbox.x, node.bbox.y));
            }
        }
        for child in &node.children {
            collect(child, positions);
        }
    }

    for format in ["hwp", "hwpx"] {
        for policy in ["free", "keep"] {
            let name = format!("columns-{policy}-{format}.{format}");
            let bytes = std::fs::read(format!("samples/issue8521/{name}")).unwrap();
            let core = DocumentCore::from_bytes(&bytes).unwrap();
            let doc = core.document();
            let heading = &doc.sections[0].paragraphs[40];
            assert_eq!(
                doc.doc_info.para_shapes[heading.para_shape_id as usize].attr1 & (1 << 17) != 0,
                policy == "keep",
                "{name}"
            );
            let mut lines = [Vec::new(), Vec::new(), Vec::new()];
            collect(&core.build_page_render_tree(0).unwrap().root, &mut lines);
            let [previous, heading, following] = lines.map(|line| {
                let [point] = line.as_slice() else {
                    panic!("{name}에서 각 문단은 첫 쪽에 한 줄씩 있어야 한다. {line:?}");
                };
                *point
            });
            assert!(previous.0 < following.0, "{name}");
            if policy == "keep" {
                assert_eq!(heading.0, following.0, "{name}");
                assert!(heading.1 < following.1, "{name}");
            } else {
                assert_eq!(heading.0, previous.0, "{name}");
                assert!(previous.1 < heading.1, "{name}");
            }
        }
    }
}
