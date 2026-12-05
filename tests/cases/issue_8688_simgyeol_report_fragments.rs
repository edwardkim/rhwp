//! 관계형·고정형(쪽수): 쪽을 나눈 1×1 표 조각 상자가 각주 영역을 덮지 않고 이어받는 조각은 내용에 맞춰 닫히는지, 표 아래 호스트 글줄까지 넣어 셀 각주의 쪽을 정하는지, 빈 문단 줄을 민 그림이 칸 내용 위끝에서 시작하는지, 전체 쪽수가 독립 PDF 와 같은지 검사한다.
//! 주석 갱신: 2026-12-05 15:40 (Asia/Seoul). 새 파일이며 직전 파일 커밋은 없다.
//! 측정: 2026-12-05, `scripts/visual_sweep.py --silhouette-only --dpi 96 --compat 2024 --print-bmp-full-color`의
//! 2px raw 실루엣(`silhouette_raw_match_percent`), 기준은 한/글 2024 Print PDF 132쪽, 후보 source bd9d75d9b4.
//! 전체 132쪽 중 Native 최저 92.34%·fresh WASM 최저 92.32%(둘 다 109쪽)이며, 98% 미만 102·105·107·108·109쪽은
//! 문서 지정 나눔고딕을 한/글 Print가 Haansoft Batang으로 대체한 글꼴 차이 쪽이다.
//! 검사 쪽 Native/fresh WASM: 16·17쪽 100.00/100.00, 36쪽 99.33/99.33, 97쪽 99.91/99.91,
//! 98~101쪽(그림 행 조각) 100.00/100.00, 106쪽 99.23/99.27, 132쪽(쪽 번호) 100.00/100.00.
//! 증거: mydocs/pr/assets/issue_8688/ 의 native·wasm silhouette.tsv와 대표 review PNG.
//! 독립 절대 px 좌표를 고정하지 않는다. 설치 글꼴을 가정하지 않는다.

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::renderer::hwpunit_to_px;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

const SOURCE: &str = "samples/issue8688/1079930-202300001_simgyeol_report.hwp";
/// 한/글 2024 Print `pdf/issue8688/1079930-202300001_simgyeol_report-2024.pdf` 쪽수.
const PDF_PAGES: u32 = 132;
const SECTION: usize = 1;
/// 셀 안 여백 141HU(위·아래)를 96 DPI px 로 옮긴 값.
const CELL_PAD_PX: f64 = 141.0 * 96.0 / 7200.0;

fn open() -> DocumentCore {
    DocumentCore::from_bytes(&std::fs::read(SOURCE).expect("기준 입력")).expect("기준 문서 열기")
}

fn text_of(node: &RenderNode, out: &mut String) {
    if let RenderNodeType::TextRun(run) = &node.node_type {
        out.push_str(&run.text);
    }
    for child in &node.children {
        text_of(child, out);
    }
}

/// 본문 표(셀 안 표 제외) 노드.
fn host_table(node: &RenderNode, para: usize) -> Option<&RenderNode> {
    if let RenderNodeType::Table(table) = &node.node_type {
        if table.section_index == Some(SECTION)
            && table.para_index == Some(para)
            && table.cell_context.is_none()
        {
            return Some(node);
        }
    }
    node.children
        .iter()
        .find_map(|child| host_table(child, para))
}

fn find_kind<'a>(
    node: &'a RenderNode,
    pick: &dyn Fn(&RenderNode) -> bool,
) -> Option<&'a RenderNode> {
    if pick(node) {
        return Some(node);
    }
    node.children
        .iter()
        .find_map(|child| find_kind(child, pick))
}

/// 글줄 상자와 그 글을 문서 순서대로 모은다.
fn text_lines(node: &RenderNode, out: &mut Vec<(BoundingBox, String)>) {
    if matches!(node.node_type, RenderNodeType::TextLine(_)) {
        let mut text = String::new();
        text_of(node, &mut text);
        if !text.trim().is_empty() {
            out.push((node.bbox, text.trim().to_string()));
        }
        return;
    }
    for child in &node.children {
        text_lines(child, out);
    }
}

fn footnote_area(node: &RenderNode) -> Option<(BoundingBox, Vec<String>)> {
    if matches!(node.node_type, RenderNodeType::FootnoteArea) {
        let mut lines = Vec::new();
        text_lines(node, &mut lines);
        return Some((node.bbox, lines.into_iter().map(|(_, text)| text).collect()));
    }
    node.children.iter().find_map(footnote_area)
}

fn footnote_pages(core: &DocumentCore, needle: &str) -> Vec<u32> {
    (0..core.page_count())
        .filter(|&page| {
            let tree = core.build_page_render_tree(page).expect("쪽 배치");
            footnote_area(&tree.root)
                .is_some_and(|(_, lines)| lines.iter().any(|line| line.contains(needle)))
        })
        .collect()
}

/// 한/글 Print 36쪽은 각주 번호를 포함한 표 제목 전체를 가운데에 둔다.
#[test]
fn centered_caption_includes_its_footnote_reference_in_the_line_width() {
    let core = open();
    let tree = core.build_page_render_tree(35).expect("36쪽 배치");
    let line = find_kind(&tree.root, &|node| {
        matches!(node.node_type, RenderNodeType::TextLine(_))
            && node.children.iter().any(|child| {
                matches!(&child.node_type, RenderNodeType::TextRun(run)
                    if run.text.contains("조치유형별 시정실적"))
            })
    })
    .expect("각주가 있는 표 제목 줄");

    let first = line.children.first().expect("제목 시작");
    let last = line.children.last().expect("제목 끝");
    let marker = line
        .children
        .iter()
        .find(|node| matches!(node.node_type, RenderNodeType::FootnoteMarker(_)))
        .expect("제목의 각주 번호");
    assert!(marker.bbox.x > first.bbox.x && marker.bbox.x < last.bbox.x);
    let left = first.bbox.x - line.bbox.x;
    let right = line.bbox.x + line.bbox.width - (last.bbox.x + last.bbox.width);
    assert!(left > 0.0 && right > 0.0);
    assert!(
        (left - right).abs() < marker.bbox.width / 8.0,
        "각주 번호까지 포함한 양쪽 여백은 같아야 한다: 왼쪽 {left}, 오른쪽 {right}"
    );
}

/// 한/글 2024 Print 42·43쪽의 두 화살표는 원본 글꼴에 폭 표가 없을 때도 전각으로 전진한다.
#[test]
fn arrows_keep_a_full_em_for_centering_when_original_metrics_are_missing() {
    let core = open();
    let mut count = 0;
    for page in [41, 42] {
        let trace = core
            .get_font_decision_trace_native(page, r#"{"maxCharacters":4096}"#)
            .expect("42·43쪽 글꼴 결정 기록");
        let trace: serde_json::Value = serde_json::from_str(&trace).expect("결정 기록 JSON");
        for record in trace["records"].as_array().expect("글자 목록") {
            if !matches!(
                record["source"]["codePoint"].as_u64(),
                Some(0xF0034 | 0xF0036)
            ) {
                continue;
            }
            let id = record["source"]["charShapeId"].as_u64().expect("글자 모양") as usize;
            let em = core.document().doc_info.char_shapes[id].base_size;
            assert_eq!(record["layoutMetric"]["baseAdvanceHwpunit"], em);
            count += 1;
        }
    }
    assert!(count >= 19, "두 쪽에 원본 화살표가 19개 이상 있다");
}

/// 107쪽의 세 이어점은 원본 나눔고딕의 cmap에 없다. 독립 Print는 HBATANG이 공급한다.
#[test]
fn nanum_gothic_hyphenation_points_use_the_print_supplier_advance() {
    let core = open();
    let trace = core
        .get_font_decision_trace_native(106, r#"{"maxCharacters":4096}"#)
        .expect("107쪽 글꼴 결정 기록");
    let trace: serde_json::Value = serde_json::from_str(&trace).expect("결정 기록 JSON");
    let mut count = 0;
    for record in trace["records"].as_array().expect("글자 목록") {
        if record["source"]["codePoint"] != 0x2027 || record["document"]["face"] != "나눔고딕" {
            continue;
        }
        let id = record["source"]["charShapeId"].as_u64().expect("글자 모양") as usize;
        let em = f64::from(core.document().doc_info.char_shapes[id].base_size);
        let decision = &record["layoutMetric"];
        assert_eq!(decision["widthSource"], "metricGlyphFallback");
        assert_eq!(decision["aliasResolvedFace"], "Haansoft Batang");
        let advance = decision["baseAdvanceHwpunit"].as_f64().expect("글자 전진");
        assert!((advance - em * 178.0 / 1024.0).abs() <= 1.0);
        count += 1;
    }
    assert_eq!(count, 3);
}

/// 3쪽에 걸친 [표 1] 심사불개시 사유(pi=82, 1×1, 칸 세로 가운데 정렬, 저장 칸 높이 966px).
/// 한/글: 16쪽 조각은 각주 9) 영역 위에서 닫히고, 17쪽 조각은 위 여백 바로 아래에서
/// 시작해 마지막 줄 아래 여백에서 닫힌다(가운데 정렬 빈 띠 없음).
#[test]
fn split_single_cell_fragments_stay_above_footnotes_and_fit_content() {
    let core = open();
    assert_eq!(core.page_count(), PDF_PAGES, "독립 Print 와 같은 쪽수");
    let pages: Vec<u32> = (0..core.page_count())
        .filter(|&page| {
            let tree = core.build_page_render_tree(page).expect("쪽 배치");
            host_table(&tree.root, 82).is_some()
        })
        .collect();
    assert_eq!(pages.len(), 3, "표 1 은 세 조각: {pages:?}");
    let mut all_lines = Vec::new();
    for (index, &page) in pages.iter().enumerate() {
        let tree = core.build_page_render_tree(page).expect("쪽 배치");
        let table = host_table(&tree.root, 82).expect("표 조각");
        let mut lines = Vec::new();
        text_lines(table, &mut lines);
        assert!(!lines.is_empty(), "{page}쪽 조각에 칸 글줄이 있다");
        let bottom = table.bbox.y + table.bbox.height;
        for (line, text) in &lines {
            assert!(
                line.y + 0.5 >= table.bbox.y && line.y + line.height <= bottom + 0.5,
                "{page}쪽 「{text}」 줄이 조각 상자 안: line={line:?} table={:?}",
                table.bbox
            );
        }
        if let Some((area, _)) = footnote_area(&tree.root) {
            assert!(
                area.y + 0.5 >= bottom,
                "{page}쪽 표 조각이 각주 영역을 덮는다: area={area:?} table={:?}",
                table.bbox
            );
        }
        // 가운데 정렬 칸이라도 앞 조각이 이미 저장 칸 높이를 쓴 이어받기 조각은 쪽 아래로
        // 늘리지 않는다. 첫 줄은 위 여백 바로 아래, 상자는 마지막 줄 아래 여백에서 닫힌다.
        if index == 1 {
            let (first, _) = &lines[0];
            let (last, _) = lines.last().expect("마지막 줄");
            assert!(
                first.y - table.bbox.y <= CELL_PAD_PX + 0.5,
                "{page}쪽 이어받기 조각 첫 줄이 위 여백 바로 아래: first={first:?} table={:?}",
                table.bbox
            );
            assert!(
                bottom - (last.y + last.height) <= CELL_PAD_PX + 0.5,
                "{page}쪽 이어받기 조각은 마지막 줄에서 닫힌다: last={last:?} table={:?}",
                table.bbox
            );
        }
        all_lines.extend(lines.into_iter().map(|(_, text)| text));
    }
    // 세 조각의 칸 글줄은 원본 순서대로 누락·중복 없이 이어진다.
    for needle in [
        "제20조(심사절차를",
        "1. 공정거래법 제2조제1호",
        "3. 공정거래법 제80조제4항",
        "34. 기타 공정거래법",
        "35. 위원회 소관의",
    ] {
        assert_eq!(
            all_lines
                .iter()
                .filter(|line| line.starts_with(needle))
                .count(),
            1,
            "「{needle}」 줄은 한 번만"
        );
    }
    let order: Vec<usize> = [
        "제20조(심사절차를",
        "3. 공정거래법 제80조제4항",
        "35. 위원회 소관의",
    ]
    .iter()
    .map(|needle| {
        all_lines
            .iter()
            .position(|line| line.starts_with(needle))
            .expect("줄")
    })
    .collect();
    assert!(
        order.windows(2).all(|pair| pair[0] < pair[1]),
        "줄 순서: {order:?}"
    );
}

/// 95쪽(103번째 쪽) 비교표(pi=943, 글자처럼 취급 아님)의 셀 각주 89)·90)·91).
/// 표 아래에는 빈 호스트 글줄이 저장돼 있고(줄 위 = 표 아래 끝), 각주 영역은 그 줄 바닥 아래에만
/// 놓인다. 한/글: 89) 만 표 쪽, 90)·91) 은 다음 쪽 각주 영역 맨 위.
#[test]
fn table_cell_footnotes_count_the_host_line_below_the_table() {
    let core = open();
    assert_eq!(core.page_count(), PDF_PAGES, "독립 Print 와 같은 쪽수");
    let table_page = (0..core.page_count())
        .find(|&page| {
            let tree = core.build_page_render_tree(page).expect("쪽 배치");
            host_table(&tree.root, 943).is_some()
        })
        .expect("각주 참조를 가진 표");
    assert_eq!(
        footnote_pages(&core, "전 부처의 이해관계를"),
        vec![table_page],
        "89) 는 표 쪽 각주 영역에 한 번"
    );
    assert_eq!(
        footnote_pages(&core, "한눈에 보는 국회 정무위원회"),
        vec![table_page + 1],
        "90) 은 다음 쪽 각주 영역에 한 번"
    );
    assert_eq!(
        footnote_pages(&core, "외부경력직이"),
        vec![table_page + 1],
        "91) 은 다음 쪽 각주 영역에 한 번"
    );
    let tree = core
        .build_page_render_tree(table_page + 1)
        .expect("쪽 배치");
    let (_, lines) = footnote_area(&tree.root).expect("다음 쪽 각주 영역");
    let first90 = lines
        .iter()
        .position(|line| line.contains("한눈에 보는 국회 정무위원회"));
    let first91 = lines.iter().position(|line| line.contains("외부경력직이"));
    assert!(
        matches!((first90, first91), (Some(0), Some(b)) if b > 0),
        "다음 쪽 각주는 90) 부터 번호 순서: {lines:?}"
    );
}

/// 90쪽(97번째 쪽) CNIL 조직도(pi=923, 1×1 칸 세로 가운데 정렬). 칸 문단은 빈 문단이고
/// 자리차지 그림이 첫 줄을 그림 높이만큼 아래로 밀었다(줄 vpos 43285HU = 그림 높이).
/// 칸 안 높이는 그림 + 밀린 줄과 같아 정렬 여유가 없으므로 그림은 칸 내용 위끝에서 시작한다.
#[test]
fn picture_that_pushed_its_line_starts_at_cell_content_top() {
    let core = open();
    let (tree, table) = (0..core.page_count())
        .find_map(|page| {
            let tree = core.build_page_render_tree(page).expect("쪽 배치");
            let table = host_table(&tree.root, 923)?.bbox;
            Some((tree, table))
        })
        .expect("조직도 표");
    let host = host_table(&tree.root, 923).expect("조직도 표");
    let cell = find_kind(host, &|node| {
        matches!(node.node_type, RenderNodeType::TableCell(_))
    })
    .expect("칸")
    .bbox;
    let image = find_kind(host, &|node| {
        matches!(node.node_type, RenderNodeType::Image(_))
    })
    .expect("그림")
    .bbox;
    assert!(
        (image.y - (cell.y + CELL_PAD_PX)).abs() <= 0.5,
        "그림이 칸 내용 위끝에서 시작: image={image:?} cell={cell:?}"
    );
    assert!(
        image.y + image.height <= table.y + table.height + 0.5,
        "그림이 표 안: image={image:?} table={table:?}"
    );
}

/// 27쪽(34번째 쪽) 마지막 문단 pi=276 의 끝 줄에 각주 22) 참조가 있고, 다음 문단 pi=277 은
/// 저장 vpos 0 의 빈 문단(다음 쪽 시작)이다. 22) 를 이 쪽에 더하면 각주 영역이 마지막 본문 줄을
/// 덮는다. 한/글: 19)~21) 만 이 쪽, 22) 는 다음 쪽 각주 영역 맨 위.
#[test]
fn final_marker_footnote_moves_to_page_started_by_empty_paragraph() {
    let core = open();
    // 같은 출처 각주가 다른 쪽에도 다시 나오므로, 22) 참조가 든 pi=276 끝 줄의 본문으로 쪽을 찾는다.
    let page = (0..core.page_count())
        .find(|&page| {
            let tree = core.build_page_render_tree(page).expect("쪽 배치");
            let mut lines = Vec::new();
            text_lines(&tree.root, &mut lines);
            lines.iter().any(|(_, text)| {
                text.replace(' ', "")
                    .contains("판사제도의취지를우리식으로수용한")
            })
        })
        .expect("22) 참조 줄");
    let note22 = footnote_pages(&core, "공정거래위원회 40년사, 278");
    assert!(
        note22.contains(&(page + 1)) && !note22.contains(&page),
        "22) 는 참조 쪽이 아니라 다음 쪽 각주 영역에: {page} / {note22:?}"
    );
    let tree = core.build_page_render_tree(page).expect("쪽 배치");
    let (area, notes) = footnote_area(&tree.root).expect("각주 영역");
    let body = find_kind(&tree.root, &|node| {
        matches!(node.node_type, RenderNodeType::Body { .. })
    })
    .expect("본문");
    let mut lines = Vec::new();
    text_lines(body, &mut lines);
    let body_bottom = lines
        .iter()
        .filter(|(line, _)| line.y < area.y + area.height)
        .map(|(line, _)| line.y + line.height)
        .fold(f64::MIN, f64::max);
    assert!(
        area.y + 0.5 >= body_bottom,
        "{page}쪽 각주 영역이 본문 줄을 덮는다: area={area:?} body_bottom={body_bottom} notes={notes:?}"
    );
    let tree = core.build_page_render_tree(page + 1).expect("쪽 배치");
    let (_, next_notes) = footnote_area(&tree.root).expect("다음 쪽 각주 영역");
    assert!(
        next_notes
            .first()
            .is_some_and(|line| line.contains("공정거래위원회 40년사, 278")),
        "다음 쪽 각주는 22) 부터: {next_notes:?}"
    );
}

/// 99쪽(106번째 쪽) 비교표(pi=954, 15×5, 쪽나눔 CellBreak, 바깥 여백 141HU)의 이어받는 끝 조각.
/// 한/글: 조각은 본문 위 + 바깥 위 여백에서 시작하고, 뒤 문단(pi=955·956 빈 줄, pi=957 「* 심사관은」)
/// 은 조각 아래 + 바깥 아래 여백에서 시작한다(pi=955 저장 vpos 41894 = 141 + 조각 + 141).
/// 호스트 「Ⅲ. 조사」 문단의 아래 간격(2000HU)은 앵커 쪽 글줄의 몫이라 이 끝에 다시 넣지 않는다.
#[test]
fn cellbreak_continuation_reopens_outer_margins() {
    let core = open();
    const OUTER_PX: f64 = 141.0 * 96.0 / 7200.0;
    /// 빈 문단 한 줄의 전진(줄 높이 1100 + 줄 간격 880HU).
    const EMPTY_LINE_PX: f64 = 1980.0 * 96.0 / 7200.0;
    let pages: Vec<u32> = (0..core.page_count())
        .filter(|&page| {
            let tree = core.build_page_render_tree(page).expect("쪽 배치");
            host_table(&tree.root, 954).is_some()
        })
        .collect();
    assert_eq!(pages.len(), 2, "비교표는 두 조각: {pages:?}");
    let tree = core.build_page_render_tree(pages[1]).expect("쪽 배치");
    let table = host_table(&tree.root, 954).expect("끝 조각").bbox;
    let body = find_kind(&tree.root, &|node| {
        matches!(node.node_type, RenderNodeType::Body { .. })
    })
    .expect("본문")
    .bbox;
    assert!(
        (table.y - (body.y + OUTER_PX)).abs() <= 0.5,
        "끝 조각은 본문 위 + 바깥 위 여백에서 시작: table={table:?} body={body:?}"
    );
    let mut lines = Vec::new();
    text_lines(&tree.root, &mut lines);
    let (next, _) = lines
        .iter()
        .find(|(_, text)| text.starts_with("* 심사관은"))
        .expect("뒤 문단 첫 줄");
    let expected = table.y + table.height + OUTER_PX + 2.0 * EMPTY_LINE_PX;
    assert!(
        (next.y - expected).abs() <= 0.5,
        "뒤 문단은 조각 아래 + 바깥 아래 여백 + 빈 줄 둘: line={next:?} expected={expected}"
    );
}

/// 독립 Print의 괘선은 저장 호스트 줄과 표 높이에서 계산한 바깥 상자 안쪽에 있다.
/// 77쪽의 음수 오프셋과 102쪽의 쪽 번호 위치 제어를 포함한다.
#[test]
fn pushed_table_hosts_paint_inside_their_stored_outer_box() {
    let core = open();
    for (page, pi, ci) in [(77, 704, 0), (102, 943, 1)] {
        let para = &core.document().sections[SECTION].paragraphs[pi];
        let Control::Table(table) = &para.controls[ci] else {
            panic!("표가 있어야 한다: {page}쪽");
        };
        let tree = core.build_page_render_tree(page - 1).expect("쪽 배치");
        let body = find_kind(&tree.root, &|node| {
            matches!(node.node_type, RenderNodeType::Body { .. })
        })
        .expect("본문");
        let painted = host_table(body, pi).expect("본문 표").bbox;
        let outer_bottom = para.line_segs[0].vertical_pos;
        let expected = body.bbox.y
            + hwpunit_to_px(
                outer_bottom - table.common.height as i32 - i32::from(table.outer_margin_bottom),
                96.0,
            );
        assert!(
            (painted.y - expected).abs() <= 0.5,
            "{page}쪽 표 위변: 실제 {}, 원본 바깥 상자가 가리키는 위치 {expected}",
            painted.y,
        );
    }
}

/// 한/글 Print 105쪽의 첫 조각은 「Ⅲ. 조사」 문단 기준 오프셋과 위 여백을 함께 쓴다.
#[test]
fn cellbreak_opening_uses_outer_top_after_visible_host_text() {
    let core = open();
    let doc = core.document();
    let para = &doc.sections[SECTION].paragraphs[954];
    let Control::Table(table) = &para.controls[0] else {
        panic!("비교표가 있어야 한다");
    };
    let tree = core.build_page_render_tree(104).expect("105쪽 배치");
    let body = find_kind(&tree.root, &|node| {
        matches!(node.node_type, RenderNodeType::Body { .. })
    })
    .expect("본문");
    let painted = host_table(body, 954).expect("첫 조각").bbox;
    let before = doc.doc_info.para_shapes[para.para_shape_id as usize].spacing_before / 2;
    let expected = body.bbox.y
        + hwpunit_to_px(
            para.line_segs[0].vertical_pos - before
                + table.common.vertical_offset as i32
                + i32::from(table.outer_margin_top),
            96.0,
        );
    assert!(
        (painted.y - expected).abs() <= 0.5,
        "첫 조각 위변: 실제 {}, 원본 오프셋·여백 기준 {expected}",
        painted.y,
    );
}

/// 108쪽의 저장 첫 조각 안에서 유일한 글줄을 위아래 가운데에 둔다.
#[test]
fn saved_one_line_opening_centers_its_visible_content() {
    let core = open();
    let tree = core.build_page_render_tree(107).expect("108쪽 배치");
    let opening = host_table(&tree.root, 972).expect("첫 조각");
    let cell = find_kind(opening, &|node| {
        matches!(node.node_type, RenderNodeType::TableCell(_))
    })
    .expect("첫 조각의 칸");
    let mut lines = Vec::new();
    text_lines(cell, &mut lines);
    let [(line, text)] = lines.as_slice() else {
        panic!("첫 조각은 글줄 하나만 소유한다: {lines:?}");
    };
    assert!(text.contains("경쟁심판담당관"));
    let top = line.y - cell.bbox.y;
    let bottom = cell.bbox.y + cell.bbox.height - line.y - line.height;
    assert!((top - bottom).abs() <= 0.5, "위 {top}, 아래 {bottom}");
}

/// 꼬리말 자동 쪽 번호는 한/글 2024 에서 바탕글(11pt 휴먼명조)이다. 기준선은 아래쪽 여백 선
/// (용지 84186HU - 아래 여백 4252HU)에서 휴먼명조 Win 하강 100/512em 위다(HMKMM.TTF OS/2).
#[test]
fn page_number_baseline_uses_humanmyeongjo_win_descent() {
    let mut core = open();
    core.set_hangul2024_compat(true);
    let tree = core.build_page_render_tree(PDF_PAGES - 1).expect("쪽 배치");
    let footer_runs: Vec<(f64, f64, String)> = {
        fn collect(node: &RenderNode, in_footer: bool, out: &mut Vec<(f64, f64, String)>) {
            let in_footer = in_footer || matches!(node.node_type, RenderNodeType::Footer);
            if let RenderNodeType::TextRun(run) = &node.node_type {
                if in_footer && run.text.chars().any(|ch| ch.is_ascii_digit()) {
                    out.push((
                        node.bbox.y + run.baseline,
                        run.style.font_size,
                        run.text.clone(),
                    ));
                }
            }
            for child in &node.children {
                collect(child, in_footer, out);
            }
        }
        let mut out = Vec::new();
        collect(&tree.root, false, &mut out);
        out
    };
    assert!(!footer_runs.is_empty(), "쪽 번호 숫자 런");
    let margin_line = f64::from(84186 - 4252) * 96.0 / 7200.0;
    for (baseline, size, text) in footer_runs {
        let expected = margin_line - size * 100.0 / 512.0;
        assert!(
            (baseline - expected).abs() <= 0.5,
            "「{text}」 기준선 {baseline} != {expected} (크기 {size})"
        );
    }
}

fn cells_of<'a>(node: &'a RenderNode, out: &mut Vec<(&'a RenderNode, u16)>) {
    if let RenderNodeType::TableCell(cell) = &node.node_type {
        out.push((node, cell.row));
        return;
    }
    for child in &node.children {
        cells_of(child, out);
    }
}

fn images_of(node: &RenderNode, out: &mut Vec<BoundingBox>) {
    if matches!(node.node_type, RenderNodeType::Image(_)) {
        out.push(node.bbox);
    }
    for child in &node.children {
        images_of(child, out);
    }
}

/// 98~101쪽 3×1 사진 표(pi=936, 쪽 나눔 «셀 단위», 각 칸 = 빈 문단 하나 + 문단 기준
/// 자리차지 그림, 저장 줄 1100HU·폭 40932HU). 한/글 2024 Print: 각 행의 그림이 남은 공간에
/// 들지 않으면 그림만 다음 쪽으로 가고 그 행의 빈 글줄은 현재 쪽 끝 띠에 남는다(98쪽
/// 630→648, 99쪽 662→681, 100쪽 734→752). 다음 쪽 조각은 위 여백 + 그림 전체 + 아래 여백이다.
#[test]
fn picture_rows_leave_their_line_band_and_open_the_next_fragment_with_the_whole_picture() {
    let core = open();
    assert_eq!(core.page_count(), PDF_PAGES, "독립 Print 와 같은 쪽수");
    let source = core.document().sections[SECTION].paragraphs[936]
        .controls
        .iter()
        .find_map(|control| match control {
            rhwp::model::control::Control::Table(table) => Some(table),
            _ => None,
        })
        .expect("사진 표 원본");
    let picture_heights: Vec<f64> = (0..3u16)
        .map(|row| {
            let cell = source
                .cells
                .iter()
                .find(|cell| cell.row == row)
                .expect("행 칸");
            cell.paragraphs
                .iter()
                .flat_map(|para| para.controls.iter())
                .find_map(|control| match control {
                    rhwp::model::control::Control::Picture(picture) => {
                        Some(picture.common.height as f64 * 96.0 / 7200.0)
                    }
                    _ => None,
                })
                .expect("칸 그림")
        })
        .collect();
    let pages: Vec<u32> = (0..core.page_count())
        .filter(|&page| {
            let tree = core.build_page_render_tree(page).expect("쪽 배치");
            host_table(&tree.root, 936).is_some()
        })
        .collect();
    assert_eq!(pages.len(), 4, "사진 표는 네 조각: {pages:?}");
    assert!(
        pages.windows(2).all(|pair| pair[1] == pair[0] + 1),
        "연속 쪽: {pages:?}"
    );
    for (index, &page) in pages.iter().enumerate() {
        let tree = core.build_page_render_tree(page).expect("쪽 배치");
        let table = host_table(&tree.root, 936).expect("표 조각");
        let mut cells = Vec::new();
        cells_of(table, &mut cells);
        let rows: Vec<u16> = cells.iter().map(|(_, row)| *row).collect();
        // 조각 k 는 (k-1)행의 그림과 k행의 띠를 가진다. 첫 조각은 0행 띠만, 끝 조각은 2행 그림만.
        let expected_rows: Vec<u16> = match index {
            0 => vec![0],
            1 => vec![0, 1],
            2 => vec![1, 2],
            _ => vec![2],
        };
        assert_eq!(rows, expected_rows, "{page}쪽 조각의 행");
        for (position, (cell, row)) in cells.iter().enumerate() {
            let mut images = Vec::new();
            images_of(cell, &mut images);
            let picture_fragment = index > 0 && position == 0;
            if !picture_fragment {
                assert!(
                    images.is_empty(),
                    "{page}쪽 {row}행 띠에는 그림이 없다(다음 쪽으로 이월)"
                );
                continue;
            }
            assert_eq!(images.len(), 1, "{page}쪽 {row}행 그림은 한 번");
            let image = images[0];
            let expected = picture_heights[*row as usize];
            assert!(
                (image.height - expected).abs() <= 1.0,
                "{page}쪽 {row}행 그림 크기 = 원본: image={image:?} 원본 {expected}"
            );
            assert!(
                (image.y - (cell.bbox.y + CELL_PAD_PX)).abs() <= 0.5,
                "{page}쪽 {row}행 그림이 조각 위 여백 바로 아래: image={image:?} cell={:?}",
                cell.bbox
            );
            assert!(
                (cell.bbox.height - (expected + 2.0 * CELL_PAD_PX)).abs() <= 1.0,
                "{page}쪽 {row}행 그림 조각 = 위 여백 + 그림 + 아래 여백: cell={:?} 그림 {expected}",
                cell.bbox
            );
        }
        if index < 3 {
            let (band, row) = cells.last().expect("띠 칸");
            let next_picture = {
                let next = core
                    .build_page_render_tree(pages[index + 1])
                    .expect("다음 쪽");
                let next_table = host_table(&next.root, 936).expect("다음 조각");
                let mut next_cells = Vec::new();
                cells_of(next_table, &mut next_cells);
                next_cells[0].0.bbox
            };
            assert!(
                band.bbox.height > 0.5 && band.bbox.height + 0.5 < next_picture.height,
                "{page}쪽 {row}행은 그림 앞 글줄 띠만 남긴다: band={:?} next={next_picture:?}",
                band.bbox
            );
            assert!(
                table.bbox.y + table.bbox.height <= band.bbox.y + band.bbox.height + 0.5,
                "{page}쪽 띠가 조각의 끝: band={:?} table={:?}",
                band.bbox,
                table.bbox
            );
        }
    }
}
