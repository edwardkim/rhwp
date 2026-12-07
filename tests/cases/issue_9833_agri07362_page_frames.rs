//! 관계형: 쪽 소속과 원본 저장 줄·표 상자의 관계만 검사한다(절대 좌표 고정 없음).
//! 주석 갱신: 2026-12-07T20:10:00+09:00 (직전 파일 변경 커밋 ff2ef7f88f, 2026-12-07T17:10:09+09:00).
//! 측정 2026-12-07, 후보 = devel `19e2784cb0` + #9833 변경(조판 head `ff2ef7f88f`), 한/글 2020
//! Print(`pdf/issue9833/agri_vocational_07362-2020.pdf`, 609쪽)와 compat 2022·96 DPI 2px raw
//! 실루엣으로 비교했다. 대상 쪽 Native/fresh WASM: 1쪽 98.99%/99.05%, 62쪽 100.00%/100.00%,
//! 63쪽 100.00%/100.00%, 153쪽 100.00%/100.00%, 209쪽 100.00%/100.00%, 210쪽 100.00%/99.99%,
//! 381쪽 99.90%/99.90%, 481쪽 99.99%/99.99%, 499쪽 99.99%/99.99%, 500쪽 100.00%/100.00%,
//! 516쪽 100.00%/100.00%. 전 609쪽 최저 Native 97.28%, fresh WASM 97.32%(둘 다 538쪽).
//! 수정 전(devel `19e2784cb0` Native, 610쪽이라 앞 577쪽만 측정됨): 1쪽 71.35%, 62쪽 80.88%,
//! 63쪽 14.15%, 153쪽 36.59%, 209쪽 30.82%, 210쪽 25.08%, 381쪽 36.15%, 481쪽 43.81%,
//! 499쪽 40.54%, 500쪽 36.73%, 516쪽 35.01%.
//! 근거는 `mydocs/pr/assets/issue_9833/candidate/agri_vocational_07362_{native,wasm}_silhouette.tsv`,
//! `mydocs/pr/assets/issue_9833/base/agri_vocational_07362_native_silhouette_p001-577.tsv` 와
//! `mydocs/pr/assets/issue_9833/images/agri07362_*` 의 1·62·63쪽 review·overlay PNG다.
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
fn empty_host_line_below_a_paper_anchored_table_band_occupies_its_stored_line() {
    // 1쪽 구역 0 문단 0 은 글자 없이 종이 기준 표만 담고, 빈 host 줄은 표 띠 아래에 저장돼 있다.
    // 다음 문단 첫 줄 vpos = host vpos + 줄 높이 + 줄간격이므로 host 줄은 자기 줄을 점유한다.
    // 이 걸음을 빠뜨리면 표지의 뒤 문단과 문단 5 의 TAC 표가 모두 위로 올라간다.
    let core = load();
    let paragraphs = &core.document().sections[0].paragraphs;
    let host = &paragraphs[0].line_segs[0];
    let host_end = host.vertical_pos + host.line_height + host.line_spacing;
    assert!(
        paragraphs[0].text.trim().is_empty() && !sole_table(&paragraphs[0]).common.treat_as_char
    );
    assert_eq!(
        paragraphs[1].line_segs[0].vertical_pos, host_end,
        "저장 사다리: 문단 1 첫 줄 = host 줄 끝"
    );

    let page = page(&core, 1);
    let at = |para: usize, table: bool| {
        page.nodes
            .iter()
            .find(|node| match &node.node_type {
                RenderNodeType::TextLine(line) if !table => {
                    line.section_index == Some(0)
                        && line.para_index == Some(para)
                        && line.line_index == Some(0)
                }
                RenderNodeType::Table(t) if table => {
                    t.section_index == Some(0) && t.para_index == Some(para)
                }
                _ => false,
            })
            .unwrap_or_else(|| panic!("구역 0 문단 {para} 는 1쪽에 있어야 한다"))
    };
    let band = at(0, true);
    let next = at(1, false);
    assert!(
        next.bbox.y >= band.bbox.y + band.bbox.height - 0.5,
        "문단 1 첫 줄 {:.2} 은 표 띠 아래끝 {:.2} 아래에 있다",
        next.bbox.y,
        band.bbox.y + band.bbox.height
    );
    let expected = page.body_top + hwpunit_to_px(host_end, DPI);
    assert!(
        (next.bbox.y - expected).abs() <= 0.5,
        "문단 1 첫 줄 위끝 {:.2} 은 본문 위끝 + host 줄 끝 {host_end}HU = {expected:.2} 이어야 한다",
        next.bbox.y
    );
    // 같은 사다리가 문단 5 의 TAC 표까지 이어진다: 저장 vpos 차 + 표 바깥 위 여백.
    let tac = sole_table(&paragraphs[5]);
    assert!(tac.common.treat_as_char);
    let ladder =
        paragraphs[5].line_segs[0].vertical_pos - host_end + i32::from(tac.outer_margin_top);
    let expected = next.bbox.y + hwpunit_to_px(ladder, DPI);
    let tac_node = at(5, true);
    assert!(
        (tac_node.bbox.y - expected).abs() <= 0.5,
        "문단 5 TAC 표 위끝 {:.2} 은 문단 1 첫 줄 + 저장 사다리 {ladder}HU = {expected:.2} 이어야 한다",
        tac_node.bbox.y
    );
}

#[test]
fn lane_paragraphs_beside_an_opening_square_table_fragment_keep_their_stored_lines() {
    // 문단 204 의 문단 기준 어울림(Square) 표는 62쪽 끝에서 나뉜다. 뒤 문단 205·206 의 저장 줄은
    // 「단 폭 − 표 폭」 안쪽 차선(sw 1606·2606)에서 host 줄 뒤로 이어지고, 문단 207 은 vpos 0 으로
    // 63쪽을 연다. 어울림 표는 흐름을 밀지 않으므로 205·206 은 첫 조각 옆 저장 줄에 놓인다.
    // 조각 아래에서 이으면 두 줄이 본문 아래끝 밖으로 나간다.
    let core = load();
    let paragraphs = &core.document().sections[SECTION].paragraphs;
    let table = sole_table(&paragraphs[204]);
    assert!(!table.common.treat_as_char && paragraphs[207].line_segs[0].vertical_pos == 0);
    // host 의 전폭 저장 줄(cs + sw)이 단 폭이다.
    let host_line = &paragraphs[204].line_segs[0];
    let lane = host_line.column_start + host_line.segment_width as i32 - table.common.width as i32;
    for para in [205usize, 206] {
        let line = &paragraphs[para].line_segs[0];
        assert!(
            line.segment_width as i32 <= lane
                && line.vertical_pos > paragraphs[para - 1].line_segs.last().unwrap().vertical_pos,
            "문단 {para}: 저장 줄은 host 줄 뒤로 이어지는 표 옆 차선이다"
        );
    }

    let opening = page(&core, 62);
    let fragment = opening
        .table(204)
        .expect("문단 204 표의 첫 조각은 62쪽에 있다");
    let fragment_bottom = fragment.bbox.y + fragment.bbox.height;
    for para in [205usize, 206] {
        opening.assert_first_line_at_stored_vpos(&core, para);
        let line = opening.first_line(para).unwrap();
        assert!(
            line.bbox.y < fragment_bottom,
            "문단 {para} 첫 줄 {:.2} 은 첫 조각 아래끝 {fragment_bottom:.2} 위(조각 옆)에 있다",
            line.bbox.y
        );
    }
    assert!(
        opening.first_line(207).is_none(),
        "문단 207 은 63쪽 위끝에서 시작한다"
    );
    page(&core, 63).assert_first_line_at_stored_vpos(&core, 207);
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
