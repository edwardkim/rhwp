//! 관계형. 머리말 문단 기준 음수 세로 오프셋 표·글상자(#10486)의 위끝을 머리말 원점·저장 오프셋·저장 줄 vpos 관계로 검사한다.
//! 주석 갱신: 2026-12-18 14:50 KST(Asia/Seoul). 측정: 2026-12-18, `scripts/visual_sweep.py --silhouette-only --dpi 96`
//! 의 `silhouette_raw_match_percent`, 기준은 한컴 2020 Print PDF(`pdf/issue10486/`), 글꼴은 KoPub·한/글 글꼴 공급.
//! - `cheongju-taxi-p29-30.hwp`(청주시 택시총량제 보고서 29~30쪽 발췌, 3쪽, 시험은 3쪽 머리말):
//!   3쪽 Native 99.03·WASM 99.02, 두 경로 최저 Native 99.03·WASM 99.02. 수정 전 3쪽 Native 84.34.
//! - 반례 `samples/exam_science.hwp`(4쪽, 기준 `pdf/exam_science-2020.pdf`, 시험은 2쪽 짝수 머리말):
//!   2쪽 Native 99.38·WASM 99.37, 두 경로 최저 Native 98.89·WASM 98.95. 수정 전후 출력 동일.
//! - 원본 173쪽: Native 90% 미만 121쪽 → 8쪽(최저 Native 68.59·WASM 69.57). 98% 미만 27쪽은 미설치 HY헤드라인 계열(PDF `HaanYHeadL`·`HaanYHeadM`)·Monotype Corsiva 글꼴 차이로, 괘선·문단 위치는 일치.
//!
//! 증거: `mydocs/pr/assets/issue_10486/`(native·wasm `*_silhouette.tsv`, 대표 PNG).

use std::path::Path;

use rhwp::{
    renderer::render_tree::{RenderNode, RenderNodeType},
    DocumentCore,
};

const DPI: f64 = 96.0;

fn px(hu: i32) -> f64 {
    f64::from(hu) * DPI / 7200.0
}

fn header(core: &DocumentCore, page: u32) -> RenderNode {
    let tree = core.build_page_render_tree(page).unwrap();
    fn find(node: &RenderNode) -> Option<&RenderNode> {
        if matches!(node.node_type, RenderNodeType::Header) {
            return Some(node);
        }
        node.children.iter().find_map(find)
    }
    find(&tree.root).expect("머리말").clone()
}

#[test]
fn header_negative_para_offsets_follow_stored_origin_and_anchor_line() {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("samples/issue10486/cheongju-taxi-p29-30.hwp");
    let core = DocumentCore::from_bytes(&std::fs::read(path).expect("#10486 재현물")).unwrap();
    // 한컴 2020 Print 와 같은 3쪽.
    assert_eq!(core.page_count(), 3);

    // 3쪽 홀수 머리말 문단 0 의 저장 값. 머리말 원점은 구역 위 여백 5668HU 다.
    //   표: 자리차지·문단 기준·위 정렬·쪽 영역 안으로 제한 꺼짐, 오프셋 −1008, 바깥 위·아래 141, 높이 3788
    //   같은 문단 글 앞 글상자 둘: 오프셋 −3336(`chapter`), −6534(장 번호), 제한 꺼짐
    //   저장 줄 vpos 3062 = −1008 + 141 + 3788 + 141 (표가 앵커 줄을 민 띠)
    // 한컴 2020 Print: 표 아래 띠 셀 89.98px(= 표 위끝 64.0 + 첫 행), `chapter` 상자 71.76px.
    let origin = px(5668);
    let header = header(&core, 2);

    let table = header
        .children
        .iter()
        .find(|node| matches!(node.node_type, RenderNodeType::Table(_)))
        .expect("머리말 표");
    let expected_table_top = origin + px(-1008 + 141);
    assert!(
        (table.bbox.y - expected_table_top).abs() <= 0.5,
        "표 위끝 {:.2} 는 머리말 원점 + 오프셋 + 바깥 위 여백 {:.2} 이다(틀 위로 올라간다)",
        table.bbox.y,
        expected_table_top
    );
    assert!(
        table.bbox.y < origin,
        "제한 꺼진 음수 오프셋 표는 머리말 틀 위로 올라간다"
    );

    // 앵커 줄 위끝 = 원점 + 저장 줄 vpos. 문단 기준 오프셋은 그 자리에서 잰다.
    let anchor_line = origin + px(3062);
    let mut boxes: Vec<&RenderNode> = header
        .children
        .iter()
        .filter(|node| !matches!(node.node_type, RenderNodeType::Table(_)))
        .collect();
    boxes.sort_by(|a, b| a.bbox.height.total_cmp(&b.bbox.height));
    assert_eq!(boxes.len(), 2, "머리말 문단의 글 앞 글상자 둘");
    let (chapter, number) = (boxes[0], boxes[1]);
    for (node, offset, name) in [(chapter, -3336, "chapter"), (number, -6534, "장 번호")] {
        let expected = anchor_line + px(offset);
        assert!(
            (node.bbox.y - expected).abs() <= 0.5,
            "{name} 상자 위끝 {:.2} 는 앵커 줄 위끝 + 오프셋 {:.2} 이다",
            node.bbox.y,
            expected
        );
    }
    // 장 번호(z-order 238)는 `chapter` 글상자(z-order 237) 위에 칠한다 — 한컴 2020 Print 는
    // 장 번호 글리프 전체를 회색 `chapter` 상자 위에 그린다.
    let paint_index = |target: &RenderNode| {
        header
            .children
            .iter()
            .position(|node| std::ptr::eq(node, target))
            .unwrap()
    };
    assert!(
        paint_index(number) > paint_index(chapter),
        "장 번호가 chapter 상자 위"
    );
    // 장 번호는 머리말 표 아래로 내려가지 않는다(수정 전에는 머리말 원점에 눌려 표 아래 본문 쪽에 걸렸다).
    assert!(number.bbox.y + number.bbox.height < table.bbox.y + table.bbox.height);
}

#[test]
fn restricted_shape_under_pushed_anchor_line_stays_at_paragraph_top() {
    // 반례: samples/exam_science.hwp 짝수 머리말(2쪽). 자리차지 표(오프셋 0, 높이 3685)가
    // 앵커 줄을 vpos 3685 로 밀고, 같은 문단 글 앞 글상자는 '쪽 영역 안으로 제한'이 켜진
    // 오프셋 −3685 다. 앵커 줄 위끝 + 오프셋 = 문단 원점이므로 한컴 2020 Print
    // (pdf/exam_science-2020.pdf 2쪽)는 상자를 표 위끝(83.1px)과 같은 자리에 둔다.
    // 앵커 줄 거리를 접지 않고 제한 클램프를 걸면 상자가 표 아래(132.3px)로 내려간다.
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("samples/exam_science.hwp");
    let core = DocumentCore::from_bytes(&std::fs::read(path).expect("exam_science")).unwrap();
    let header = header(&core, 1);
    let table = header
        .children
        .iter()
        .find(|node| matches!(node.node_type, RenderNodeType::Table(_)))
        .expect("머리말 표");
    let boxes: Vec<&RenderNode> = header
        .children
        .iter()
        .filter(|node| !matches!(node.node_type, RenderNodeType::Table(_)))
        .collect();
    assert_eq!(boxes.len(), 1, "짝수 머리말의 글 앞 글상자 하나");
    assert!(
        (boxes[0].bbox.y - table.bbox.y).abs() <= 0.5,
        "제한된 상자 위끝 {:.2} 는 문단 원점(표 위끝 {:.2})에 머문다",
        boxes[0].bbox.y,
        table.bbox.y
    );
}

#[test]
fn page_and_paper_anchored_shapes_keep_the_header_frame_origin() {
    use rhwp::model::{
        control::Control,
        shape::{VertAlign, VertRelTo},
    };

    let bytes = std::fs::read(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("samples/issue10486/cheongju-taxi-p29-30.hwp"),
    )
    .unwrap();

    // 같은 실물의 IR에서 글상자 기준만 바꾸어 문단의 자리차지 띠가 독립 기준에
    // 전파되지 않는 모델 관계를 확인한다. 가공 문서의 절대 PDF 좌표 고정 검사가 아니다.
    for reference in [VertRelTo::Page, VertRelTo::Paper] {
        let mut core = DocumentCore::from_bytes(&bytes).unwrap();
        let mut document = core.document().clone();
        let mut changed = 0;
        for section in &mut document.sections {
            for paragraph in &mut section.paragraphs {
                for control in &mut paragraph.controls {
                    let Control::Header(header) = control else {
                        continue;
                    };
                    for paragraph in &mut header.paragraphs {
                        if !paragraph
                            .controls
                            .iter()
                            .any(|control| matches!(control, Control::Table(_)))
                        {
                            continue;
                        }
                        let chapter = paragraph
                            .controls
                            .iter_mut()
                            .filter_map(|control| match control {
                                Control::Shape(shape) if !shape.common().treat_as_char => {
                                    Some(shape)
                                }
                                _ => None,
                            })
                            .min_by_key(|shape| shape.common().height);
                        if let Some(chapter) = chapter {
                            let common = chapter.common_mut();
                            common.vert_rel_to = reference;
                            common.vert_align = VertAlign::Top;
                            common.vertical_offset = 0;
                            changed += 1;
                        }
                    }
                }
            }
        }
        assert!(changed > 0, "대상 머리말 글상자");
        core.set_document(document);
        let header = header(&core, 2);
        let chapter = header
            .children
            .iter()
            .filter(|node| !matches!(node.node_type, RenderNodeType::Table(_)))
            .min_by(|a, b| a.bbox.height.total_cmp(&b.bbox.height))
            .expect("머리말 글상자");
        assert!(
            (chapter.bbox.y - header.bbox.y).abs() <= 0.5,
            "{reference:?} 기준 글상자는 이동한 문단 줄과 독립적으로 머리말 틀에서 시작한다"
        );
    }
}
