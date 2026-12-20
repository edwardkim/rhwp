//! 관계형·고정형: 아래 정렬 꼬리말은 저장 줄이 차지하는 아래끝(공백 줄 포함)으로 정렬되고(27쪽), 앞 쪽에서 넘어온 문단 흐름 뒤 위 캡션 RowBreak 표는 캡션을 앞 문단 다음 줄 자리에, 표를 캡션 상자 아래에 한 번만 두며(27쪽), 같은 문단에 앵커된 자리차지 그림 둘은 저장 gap 을 함께 열어 각자 문단 원점 + 자기 오프셋에 놓인다(66쪽)(관계형). 전체 쪽수 141쪽은 고정형이다.
//! 주석 갱신: 2026-12-21T08:09:49+09:00 (새 파일, 직전 파일 커밋 없음). devel 69604b1408 리베이스 뒤 같은 조건으로 다시 측정해 수치가 같다.
//! 측정: 2026-12-21, 96dpi, scripts/visual_sweep.py --silhouette-only 의 silhouette_raw_match_percent(2px 실루엣), 기준 PDF 는 한/글 2020 Print(pdf/issue10573/interim_report-2020.pdf, 전 141쪽).
//! 대상 쪽 Native / fresh WASM: 27쪽 100.00 / 100.00, 66쪽 99.96 / 99.96, (참고) 63쪽 96.40 / 96.39 — 63쪽은 원본 무손실 BMP 를 한컴 PDF 가 JPEG(DCTDecode)로 다시 부호화한 차이로, BMP 대 PDF 내장 JPEG 만 비교해도 실루엣 경계(최소 채널 232)를 넘는 픽셀이 24,664개이고 색상 경계 보정 뒤 99.99%다(배치 차이 없음).
//! 전 141쪽 최저: Native 96.40%(63쪽), fresh WASM 96.39%(63쪽), 63쪽 제외 양쪽 98.77%(62쪽). 수정 전 devel 69604b1408 Native 최저 62.00%(27쪽), 꼬리말 어긋남으로 거의 전 쪽 93~95%.
//! 측정 source: b52f807826(리베이스 전 78443a6857 과 TSV 바이트 동일). 증거: mydocs/pr/assets/issue_10573/{native,wasm,base-native}/interim_report_silhouette.tsv, png/review_*.png·overlay_*.png.
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

const SAMPLE: &str = "samples/issue10573/interim_report.hwp";
/// 독립 한컴 Print PDF 전체 쪽수.
const PDF_PAGES: u32 = 141;
/// 꼬리말·캡션 표가 함께 있는 27쪽(0 기반 26).
const CAPTION_PAGE: u32 = 26;
/// 위 캡션 RowBreak 표 문단과 그 앞 글 문단.
const TABLE_PARA: usize = 264;
const PREVIOUS_PARA: usize = 263;
/// 그림 둘이 함께 앵커된 66쪽(0 기반 65)의 문단.
const PICTURE_PAGE: u32 = 65;
const PICTURE_PARA: usize = 508;
/// 96dpi 에서 1HU 의 px.
const PX_PER_HU: f64 = 96.0 / 7200.0;

fn load() -> DocumentCore {
    let bytes = std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE))
        .expect("#10573 정식 원본 읽기");
    DocumentCore::from_bytes(&bytes).expect("문서 로드")
}

fn visit<'a>(node: &'a RenderNode, f: &mut dyn FnMut(&'a RenderNode)) {
    f(node);
    for child in &node.children {
        visit(child, f);
    }
}

/// 꼬리말 subList 의 아래 정렬은 저장 줄이 차지한 높이로 남은 칸을 정한다. 둘째 문단은
/// 글리프 없는 공백 줄(vpos 1352, lh 900)과 그 줄 기준 사각형 하나뿐이다. 수정 전에는
/// 그린 사각형 아래끝만 내용 높이로 재서 꼬리말 첫 줄이 저장 줄 높이로 정한 자리보다 위에 놓였다.
#[test]
fn bottom_aligned_footer_counts_blank_line_box() {
    let core = load();
    let footer = core.document().sections[0]
        .paragraphs
        .iter()
        .flat_map(|para| para.controls.iter())
        .find_map(|control| match control {
            Control::Footer(footer) => Some(footer),
            _ => None,
        })
        .expect("꼬리말");
    assert!(footer.text_height > 0, "저장 꼬리말 영역 높이");
    let first = footer.paragraphs[0].line_segs[0].vertical_pos;
    let last = footer
        .paragraphs
        .last()
        .and_then(|para| para.line_segs.last())
        .expect("꼬리말 끝 저장 줄");
    let extent = last.vertical_pos + last.line_height - first;
    let expected = f64::from(footer.text_height as i32 - extent) * PX_PER_HU;

    let tree = core
        .build_page_render_tree(CAPTION_PAGE)
        .expect("render tree");
    let mut area: Option<BoundingBox> = None;
    let mut first_line: Option<BoundingBox> = None;
    visit(&tree.root, &mut |node| {
        if matches!(node.node_type, RenderNodeType::Footer) && area.is_none() {
            area = Some(node.bbox);
            let mut lines = Vec::new();
            visit(node, &mut |child| {
                if matches!(child.node_type, RenderNodeType::TextLine(_)) {
                    lines.push(child.bbox);
                }
            });
            first_line = lines.into_iter().min_by(|a, b| a.y.total_cmp(&b.y));
        }
    });
    let (area, line) = (area.expect("꼬리말 노드"), first_line.expect("꼬리말 글줄"));
    let offset = line.y - area.y;
    assert!(
        (offset - expected).abs() <= 0.5,
        "꼬리말 첫 줄은 영역 위끝 + (영역 높이 − 저장 줄 점유 높이) {expected:.2}px 에 놓여야 한다: {offset:.2}px"
    );
}

/// 확정한 배치 상자 위끝은 위 캡션을 담는 상자의 위끝이다. 수정 전에는 조판이 그 위끝에
/// 캡션 높이를 미리 더해, 캡션과 표가 함께 24.7px(캡션 줄 + 캡션 간격) 아래에 그려졌다.
#[test]
fn top_caption_of_split_rowbreak_table_is_counted_once() {
    let core = load();
    let paragraphs = &core.document().sections[0].paragraphs;
    let previous_last = paragraphs[PREVIOUS_PARA]
        .line_segs
        .last()
        .expect("앞 문단 끝 저장 줄");
    let Control::Table(table) = &paragraphs[TABLE_PARA].controls[0] else {
        panic!("pi={TABLE_PARA} 는 표 문단이어야 한다");
    };
    let caption = table.caption.as_ref().expect("위 캡션");
    let caption_line = &caption.paragraphs[0].line_segs[0];

    let tree = core
        .build_page_render_tree(CAPTION_PAGE)
        .expect("render tree");
    let mut previous: Option<BoundingBox> = None;
    let mut caption_box: Option<BoundingBox> = None;
    let mut table_box: Option<BoundingBox> = None;
    visit(&tree.root, &mut |node| match &node.node_type {
        RenderNodeType::TextLine(line) => {
            if line
                .caption_owner
                .as_ref()
                .is_some_and(|owner| owner.para_idx == TABLE_PARA)
            {
                caption_box.get_or_insert(node.bbox);
            } else if line.caption_owner.is_none() && line.para_index == Some(PREVIOUS_PARA) {
                previous = Some(match previous {
                    Some(p) if p.y >= node.bbox.y => p,
                    _ => node.bbox,
                });
            }
        }
        RenderNodeType::Table(t)
            if t.cell_context.is_none() && t.para_index == Some(TABLE_PARA) =>
        {
            table_box.get_or_insert(node.bbox);
        }
        _ => {}
    });
    let previous = previous.expect("27쪽의 앞 문단 끝 글줄");
    let caption_box = caption_box.expect("27쪽의 위 캡션 글줄");
    let table_box = table_box.expect("27쪽의 표 조각");

    let next_line =
        previous.y + f64::from(previous_last.line_height + previous_last.line_spacing) * PX_PER_HU;
    assert!(
        (caption_box.y - next_line).abs() <= 0.5,
        "위 캡션은 앞 문단 다음 줄 자리 {next_line:.2}px 에서 시작해야 한다: {:.2}px",
        caption_box.y
    );
    let table_top = caption_box.y
        + f64::from(caption_line.line_height + i32::from(caption.spacing)) * PX_PER_HU;
    assert!(
        (table_box.y - table_top).abs() <= 0.5,
        "표는 캡션 줄 + 캡션 간격 아래 {table_top:.2}px 에 한 번만 내려가야 한다: {:.2}px",
        table_box.y
    );
}

/// 저장 줄은 `문단 원점 + 가장 큰 띠` 에 있다. 띠가 짧은 그림까지 그 줄 윗변에 바닥 맞추면
/// 두 그림의 높이 차(547HU, 7.2px)만큼 내려간다. 두 그림 모두 문단 기준 세로 오프셋이 0 이하라
/// 위끝은 같은 문단 원점이어야 하며, 큰 그림의 아래끝은 저장 줄 흐름을 닫는다.
#[test]
fn coanchored_topbottom_pictures_share_paragraph_origin() {
    let core = load();
    let tree = core
        .build_page_render_tree(PICTURE_PAGE)
        .expect("render tree");
    let mut images: Vec<BoundingBox> = Vec::new();
    let mut next_line: Option<BoundingBox> = None;
    visit(&tree.root, &mut |node| match &node.node_type {
        RenderNodeType::Image(image) if image.para_index == Some(PICTURE_PARA) => {
            images.push(node.bbox);
        }
        RenderNodeType::TextLine(line) if line.para_index == Some(PICTURE_PARA + 2) => {
            next_line.get_or_insert(node.bbox);
        }
        _ => {}
    });
    assert_eq!(
        images.len(),
        2,
        "pi={PICTURE_PARA} 의 그림 둘이 66쪽에 있어야 한다"
    );
    let (a, b) = (images[0], images[1]);
    assert!(
        (a.y - b.y).abs() <= 0.5,
        "함께 앵커된 그림의 위끝은 같은 문단 원점이어야 한다: {:.2} / {:.2}",
        a.y,
        b.y
    );
    let tallest_bottom = (a.y + a.height).max(b.y + b.height);
    let next_line = next_line.expect("그림 뒤 본문 글줄");
    assert!(
        next_line.y >= tallest_bottom - 0.5,
        "그림 뒤 본문은 큰 그림 아래끝 뒤에서 시작해야 한다: 본문 {:.2}, 그림 아래 {tallest_bottom:.2}",
        next_line.y
    );
}

/// 독립 한컴 Print PDF 와 전체 쪽수가 같다.
#[test]
fn page_count_matches_independent_print() {
    assert_eq!(load().page_count(), PDF_PAGES);
}
