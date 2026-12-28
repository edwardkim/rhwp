//! 관계형·고정형 렌더링 회귀. 보도자료 끝 연락처 표 아래 로고가 인쇄본과 같은 쪽·같은 자리에 한 번씩 놓이는지 검사한다.
//! 주석 갱신 2026-12-29 06:12 KST. 로고 좌표는 한글 2020 인쇄본의 그림 상자에서 읽었고, 표와의 순서와 개수는 관계 검사다.
//! 측정 2026-12-29, 96 DPI, 색상 경계 보정 전 2px 실루엣(`silhouette_raw_match_percent`), 한글 2020 Print PDF와
//! 전쪽 대조(Native / fresh WASM):
//! - `pdf/docs112/edcf_youth_supporters-2020.pdf`: 2쪽 100.00% / 100.00%, 전체 2쪽(PDF 2쪽), 전쪽 최저 100.00% / 100.00%
//! - `pdf/docs112/environmental_health_salus-2020.pdf`: 2쪽 100.00% / 100.00%, 전체 4쪽(PDF 4쪽), 전쪽 최저 99.95% / 100.00%
//! - `pdf/docs112/maritime_busan_event-2020.pdf`: 1쪽 99.96% / 99.95%, 전체 3쪽(PDF 3쪽), 전쪽 최저 99.96% / 99.95%
//! - `pdf/docs112/property_tax_july-2020.pdf`: 2쪽 99.97% / 100.00%, 전체 2쪽(PDF 2쪽), 전쪽 최저 99.97% / 100.00%
//! - `pdf/docs112/saemangeum_plan-2020.pdf`: 2쪽 100.00% / 100.00%, 전체 2쪽(PDF 2쪽), 전쪽 최저 99.99% / 99.99%
//! - `pdf/docs112/short_form_report-2020.pdf`: 6쪽 100.00% / 100.00%, 전체 11쪽(PDF 11쪽), 전쪽 최저 98.99% / 99.00%
//!
//! 증거는 `mydocs/pr/assets/docs112/`에 있다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};
use rhwp::DocumentCore;

struct Sample {
    path: &'static str,
    pages: u32,
    /// 로고가 있는 쪽(0부터).
    page: u32,
    /// 로고 위의 표가 달린 문단.
    table_para: usize,
    /// 한글 2020 인쇄본의 로고 왼쪽 위 모서리(96 DPI px), 왼쪽부터.
    logos: &'static [(f64, f64)],
}

const EDCF: Sample = Sample {
    path: "samples/docs112/edcf_youth_supporters.hwpx",
    pages: 2,
    page: 1,
    table_para: 17,
    logos: &[(75.5, 597.1)],
};
const SALUS: Sample = Sample {
    path: "samples/docs112/environmental_health_salus.hwpx",
    pages: 4,
    page: 1,
    table_para: 21,
    logos: &[(503.2, 476.3), (594.6, 467.6)],
};
const MARITIME: Sample = Sample {
    path: "samples/docs112/maritime_busan_event.hwpx",
    pages: 3,
    page: 0,
    table_para: 14,
    logos: &[(83.5, 1021.3), (193.8, 1010.7), (616.9, 1010.7)],
};
const PROPERTY_TAX: Sample = Sample {
    path: "samples/docs112/property_tax_july.hwpx",
    pages: 2,
    page: 1,
    table_para: 20,
    logos: &[(75.5, 802.6), (200.2, 787.5), (589.3, 793.9)],
};
const SAEMANGEUM: Sample = Sample {
    path: "samples/docs112/saemangeum_plan.hwp",
    pages: 2,
    page: 1,
    table_para: 18,
    logos: &[(141.7, 328.0), (233.0, 313.4), (591.8, 319.2)],
};
const SHORT_FORM: Sample = Sample {
    path: "samples/docs112/short_form_report.hwpx",
    pages: 11,
    page: 5,
    table_para: 75,
    logos: &[(500.5, 407.1), (591.8, 398.3)],
};

fn open(path: &str) -> DocumentCore {
    DocumentCore::from_bytes(&std::fs::read(path).unwrap()).unwrap()
}

fn boxes(
    core: &DocumentCore,
    page: u32,
    pick: impl Fn(&RenderNodeType) -> bool,
) -> Vec<BoundingBox> {
    fn walk(node: &RenderNode, pick: &dyn Fn(&RenderNodeType) -> bool, out: &mut Vec<BoundingBox>) {
        if pick(&node.node_type) {
            out.push(node.bbox.clone());
        }
        node.children
            .iter()
            .for_each(|child| walk(child, pick, out));
    }
    let mut out = Vec::new();
    walk(
        &core.build_page_render_tree(page).unwrap().root,
        &pick,
        &mut out,
    );
    out
}

/// 연락처 표 아래에 그려진 그림, 왼쪽부터.
fn logos_below_table(core: &DocumentCore, sample: &Sample) -> Vec<BoundingBox> {
    let table = boxes(
        core,
        sample.page,
        |node| matches!(node, RenderNodeType::Table(table) if table.para_index == Some(sample.table_para)),
    );
    assert_eq!(table.len(), 1, "{}: 표는 한 번 그린다", sample.path);
    let bottom = table[0].y + table[0].height;
    let mut images = boxes(core, sample.page, |node| {
        matches!(node, RenderNodeType::Image(_))
    });
    images.retain(|image| image.y >= bottom);
    images.sort_by(|a, b| a.x.total_cmp(&b.x));
    images
}

fn check(sample: &Sample) {
    let path = sample.path;
    let core = open(path);
    assert_eq!(core.page_count(), sample.pages, "{path}");
    let logos = logos_below_table(&core, sample);
    let at: Vec<_> = logos.iter().map(|logo| (logo.x, logo.y)).collect();
    assert_eq!(logos.len(), sample.logos.len(), "{path}: {at:?}");
    for ((x, y), (expected_x, expected_y)) in at.iter().zip(sample.logos) {
        assert!(
            (x - expected_x).abs() <= 2.0 && (y - expected_y).abs() <= 2.0,
            "{path}: {at:?} {:?}",
            sample.logos
        );
    }
}

/// #112: 자리차지 글상자가 밀어낸 줄에서 문단이 시작해도 글상자는 밀리기 전 자리에 놓인다.
#[test]
fn docs112_box_stays_above_the_first_line_it_pushed() {
    check(&SHORT_FORM);
}

/// #142: 글상자가 저장 틀보다 크게 그려져도 표 줄 바로 아래에서 시작하고, 안쪽 그림은 문단 위끝에 놓인다.
#[test]
fn docs112_box_grown_past_its_stored_frame_follows_the_table_line() {
    check(&EDCF);
}

/// #204: 자기 줄보다 아래에 놓인 표는 줄을 밀지 않아 뒤 문단이 표 위에 남는다.
#[test]
fn docs112_line_that_fits_above_the_table_stays_there() {
    check(&SAEMANGEUM);
}

/// #255: 글상자 안 떠 있는 그림은 바깥 여백 안쪽에 놓이고 뒤 그림의 줄 높이에 들지 않는다.
#[test]
fn docs112_floating_logo_does_not_push_inline_logos() {
    check(&MARITIME);
}

/// #257: 블록 표 줄 다음 줄에 달린 묶음 그림이 빠지지 않는다.
#[test]
fn docs112_group_after_a_block_table_line_is_drawn() {
    check(&PROPERTY_TAX);
}

/// #263: 자기 줄 아래에서 시작한 표는 글 앞 글상자의 기준을 내리지 않는다.
#[test]
fn docs112_table_below_its_line_does_not_lower_the_overlay() {
    check(&SALUS);
}

/// 반례: 뒤 문단의 줄이 표 위 빈자리보다 높으면 표 아래로 내려간다.
#[test]
fn docs112_line_too_tall_for_the_gap_goes_below_the_table() {
    let mut core = open(SAEMANGEUM.path);
    let before = logos_below_table(&core, &SAEMANGEUM)[0].y;
    let mut document = core.document().clone();
    // 표 위 빈자리는 11544 − 10080 = 1464HU 다.
    document.sections[0].paragraphs[19].line_segs[0].line_height = 1700;
    core.set_document(document);
    let after = logos_below_table(&core, &SAEMANGEUM)[0].y;
    assert!(after > before + 40.0, "{before} {after}");
}
