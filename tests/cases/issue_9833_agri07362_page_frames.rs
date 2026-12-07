//! 관계형: 쪽 소속과 원본 저장 줄·표 상자의 관계만 검사한다(절대 좌표 고정 없음).
//! 주석 갱신: 2026-12-07T11:37:31+09:00 (새 파일).
//! 측정 2026-12-07, 후보 = devel `eada9623a7` + #9833 변경(조판 head `a9a533362a`), 한/글 2020
//! Print(`pdf/issue9833/agri_vocational_07362-2020.pdf`, 609쪽)와 compat 2022·96 DPI 2px raw
//! 실루엣으로 비교했다. 대상 쪽 Native/fresh WASM: 153쪽 100.00%/100.00%, 209쪽 100.00%/100.00%,
//! 210쪽 100.00%/99.99%, 381쪽 99.90%/99.90%, 481쪽 99.99%/99.99%, 499쪽 99.99%/99.99%,
//! 500쪽 100.00%/100.00%, 516쪽 100.00%/100.00%. 전 609쪽 최저 Native 97.28%, fresh WASM 97.32%
//! (둘 다 538쪽).
//! 수정 전(devel `b120fedb4f` 기준 Native): 153쪽 97.42%, 209쪽 96.97%, 210쪽 64.14%, 381쪽 65.61%,
//! 481쪽 82.27%, 499쪽 66.86%, 500쪽 82.70%, 516쪽 58.98%.
//! 근거는 `mydocs/pr/assets/issue_9833/candidate/agri_vocational_07362_{native,wasm}_silhouette.tsv`.
use rhwp::model::control::Control;
use rhwp::model::paragraph::Paragraph;
use rhwp::model::table::Table;
use rhwp::renderer::hwpunit_to_px;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use rhwp::DocumentCore;

const SAMPLE: &str = "samples/issue9833/agri_vocational_07362.hwp";
const SECTION: usize = 7;
const DPI: f64 = 96.0;

fn load() -> DocumentCore {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE);
    DocumentCore::from_bytes(&std::fs::read(path).expect("표본 입력")).expect("표본 파싱")
}

/// 본문 위끝과, 표 칸 밖(본문 흐름)에 놓인 노드들.
fn flow_nodes(node: &RenderNode, body_top: &mut Option<f64>, out: &mut Vec<RenderNode>) {
    match &node.node_type {
        RenderNodeType::Body { .. } => *body_top = Some(node.bbox.y),
        RenderNodeType::TextLine(_) => out.push(node.clone()),
        RenderNodeType::Table(_) => {
            out.push(node.clone());
            return;
        }
        _ => {}
    }
    for child in &node.children {
        flow_nodes(child, body_top, out);
    }
}

struct Page {
    print_page: u32,
    body_top: f64,
    nodes: Vec<RenderNode>,
}

fn page(core: &DocumentCore, print_page: u32) -> Page {
    let root = core
        .build_page_render_tree(print_page - 1)
        .expect("쪽 렌더 트리")
        .root;
    let mut body_top = None;
    let mut nodes = Vec::new();
    flow_nodes(&root, &mut body_top, &mut nodes);
    Page {
        print_page,
        body_top: body_top.expect("본문 영역"),
        nodes,
    }
}

impl Page {
    fn first_line(&self, para: usize) -> Option<&RenderNode> {
        self.nodes.iter().find(|node| {
            matches!(&node.node_type, RenderNodeType::TextLine(line)
                if line.section_index == Some(SECTION)
                    && line.para_index == Some(para)
                    && line.line_index == Some(0))
        })
    }

    fn table(&self, para: usize) -> Option<&RenderNode> {
        self.nodes.iter().find(|node| {
            matches!(&node.node_type, RenderNodeType::Table(table)
                if table.section_index == Some(SECTION) && table.para_index == Some(para))
        })
    }

    /// 문단의 첫 저장 줄은 이 쪽 본문 위끝 + 저장 vpos 에 놓인다.
    fn assert_first_line_at_stored_vpos(&self, core: &DocumentCore, para: usize) {
        let stored = core.document().sections[SECTION].paragraphs[para].line_segs[0].vertical_pos;
        let line = self.first_line(para).unwrap_or_else(|| {
            panic!(
                "문단 {para} 의 첫 줄은 한/글 Print {}쪽에 있어야 한다",
                self.print_page
            )
        });
        let expected = self.body_top + hwpunit_to_px(stored, DPI);
        assert!(
            (line.bbox.y - expected).abs() <= 0.5,
            "{}쪽 문단 {para} 첫 줄 위끝 {:.2} 은 본문 위끝 + 저장 vpos {stored}HU = {expected:.2} 이어야 한다",
            self.print_page,
            line.bbox.y
        );
    }
}

fn sole_table(para: &Paragraph) -> &Table {
    para.controls
        .iter()
        .find_map(|control| match control {
            Control::Table(table) => Some(table.as_ref()),
            _ => None,
        })
        .expect("문단의 표")
}

#[test]
fn pushed_host_tables_start_where_the_stored_ladder_places_their_outer_box() {
    // 빈 host 의 저장 줄이 표 바깥 상자 아래로 밀린 사다리: host vpos − 표 높이 − 바깥 아래 여백이
    // 표 위끝의 저장 위치다. 앞 문단 글줄과의 거리로 견준다(세로 오프셋 0·양수·음수 표본).
    // 516쪽 문단 4119(오프셋 0), 500쪽 문단 3894(오프셋 408), 499쪽 문단 3869(오프셋 −2946).
    let core = load();
    let paragraphs = &core.document().sections[SECTION].paragraphs;
    for (print_page, para) in [(516u32, 4119usize), (500, 3894), (499, 3869)] {
        let host = &paragraphs[para];
        let table = sole_table(host);
        let previous = paragraphs[para - 1]
            .line_segs
            .last()
            .expect("앞 문단 저장 줄");
        let stored_gap = host.line_segs[0].vertical_pos
            - table.common.height as i32
            - i32::from(table.outer_margin_bottom)
            - previous.vertical_pos;
        assert!(
            stored_gap >= previous.line_height + previous.line_spacing,
            "문단 {para}: host 줄은 앞 문단 끝 뒤의 표 바깥 상자 아래로 밀려 저장됐다"
        );

        let page = page(&core, print_page);
        let line = page.first_line(para - 1).unwrap_or_else(|| {
            panic!(
                "문단 {} 의 글줄은 한/글 Print {print_page}쪽에 있어야 한다",
                para - 1
            )
        });
        let table_node = page.table(para).unwrap_or_else(|| {
            panic!("문단 {para} 의 표는 한/글 Print {print_page}쪽에 있어야 한다")
        });
        let expected = line.bbox.y + hwpunit_to_px(stored_gap, DPI);
        assert!(
            (table_node.bbox.y - expected).abs() <= 0.5,
            "{print_page}쪽 문단 {para} 표 위끝 {:.2} 은 앞 글줄 + 저장 간격 {stored_gap}HU = {expected:.2} 이어야 한다",
            table_node.bbox.y
        );
    }
}

#[test]
fn captioned_tac_table_line_leaves_the_page_opening_paragraph_on_the_next_page() {
    // 문단 1309 의 캡션 붙은 TAC 표 줄(lh 54260 = 표 + 여백 + 캡션)은 209쪽을 혼자 소유하고,
    // vpos 0 으로 새 쪽을 여는 문단 1310 은 210쪽 본문 위끝에서 시작한다.
    let core = load();
    let table_page = page(&core, 209);
    assert!(
        table_page.table(1309).is_some(),
        "문단 1309 의 표는 209쪽에 있다"
    );
    assert!(
        table_page.first_line(1310).is_none(),
        "문단 1310 은 209쪽에 끼어들지 않는다"
    );
    page(&core, 210).assert_first_line_at_stored_vpos(&core, 1310);
}

#[test]
fn paragraphs_after_closed_table_frames_keep_their_stored_line_origin() {
    // 표 뒤 문단의 첫 줄은 같은 쪽 저장 사다리가 적은 vpos 에 놓인다.
    // 381쪽 문단 3225: 되감긴 TAC 표 줄(문단 3224, lh 24968 + ls 880) 뒤 25848.
    // 481쪽 문단 3758: 위 캡션 표 host(문단 3757, 27430) 끝 + 문단 앞 간격 400 = 29702.
    // 153쪽 문단 844: 분할 표 꼬리 조각 뒤 host 줄(문단 843, 32564) + 300 + 120 + 200 = 33184.
    let core = load();
    for (print_page, table_para, para) in [
        (381u32, 3224usize, 3225usize),
        (481, 3757, 3758),
        (153, 843, 844),
    ] {
        let page = page(&core, print_page);
        assert!(
            page.table(table_para).is_some(),
            "문단 {table_para} 의 표는 한/글 Print {print_page}쪽에 있어야 한다"
        );
        page.assert_first_line_at_stored_vpos(&core, para);
    }
}
