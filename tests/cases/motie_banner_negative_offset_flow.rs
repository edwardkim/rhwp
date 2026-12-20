//! 관계형·고정형(쪽수와 저장 LINE_SEG 상대 거리): 음수 세로 오프셋 머리 배너의 흐름 예약.
//! 주석 갱신 2026-12-13 18:36:26 KST (직전 변경 6bf6cb90a72 2026-12-13 15:20:06 +0900)
//! 한컴 2020 독립 Print와 96 DPI로 렌더링한 2px 실루엣 원값을 비교했다.
//! - 156793345 (한컴 PDF와 같은 쪽 번호)
//!   2026-12-13 18:22 KST Native Skia 1쪽 99.98%, 전체 4쪽 최저 99.91%.
//!   `mydocs/pr/assets/motie-banner-negative-offset/head/native/345_silhouette.tsv`
//!   2026-12-13 18:29 KST fresh WASM Canvas2D 1쪽 99.97%, 전체 4쪽 최저 99.91%.
//!   `mydocs/pr/assets/motie-banner-negative-offset/head/wasm/345_silhouette.tsv`
//! - 156793375 (한컴 PDF와 같은 쪽 번호)
//!   2026-12-13 18:22 KST Native Skia 1쪽 99.74%, 전체 3쪽 최저 99.74%.
//!   `mydocs/pr/assets/motie-banner-negative-offset/head/native/375_silhouette.tsv`
//!   2026-12-13 18:30 KST fresh WASM Canvas2D 1쪽 99.73%, 전체 3쪽 최저 99.73%.
//!   `mydocs/pr/assets/motie-banner-negative-offset/head/wasm/375_silhouette.tsv`
//!
//! 2026-12 산업통상부 보도자료는 첫 문단에 '2027 국민예산' 배너 그림을 둔다. 그림은
//! 글자처럼 취급하지 않는 문단 기준 자리차지(TopAndBottom) · 위쪽 정렬 · 쪽 영역 안으로
//! 제한 꺼짐이고, 세로 오프셋이 음수라 문단 위끝보다 위(쪽 위 여백)에 그려진다. 한/글은
//! 문단 위끝 아래로 들어온 띠(`오프셋 + 높이 + 아래 여백`)만 본문 흐름에 예약한다.
//! 수정 전 rhwp 는 띠 아래끝이 문단 위끝보다 아래이기만 하면(156793375) 또는 빈 host 문단이면
//! 위끝 위에 통째로 있어도(156793345) 그림 **전체 높이**를 흐름에 더해 첫 쪽이 넘쳤다.
//!
//! 입력은 2026-12-11 정책브리핑 원본이다. 한컴 2020 11.0.0.9172에서
//! Hancom PDF 1.3.0.550으로 직접 인쇄했다. 기대값은 저장 LINE_SEG로 정한다.
//!
//! - `samples/motie-banner-negative-offset/156793375-banner-intrudes-anchor.hwpx`
//!   (SHA-256 `d06d816f47ff4b604449580ef872921634f081cbdb365f387ea68d54ad069c2c`) ↔
//!   `pdf/motie-banner-negative-offset/156793375-banner-intrudes-anchor-2020.pdf` (3쪽).
//!   문단 0: 그림 ci2 오프셋 −5668 · 높이 6074, TAC 1×3 표 ci3(바깥 위 여백 285),
//!   저장 줄 vpos 406 = −5668 + 6074. 수정 전 표가 그림 높이 6074 만큼 밀려 문단 9 의 둘째 이후
//!   줄이 2쪽으로 넘어갔다.
//! - `samples/motie-banner-negative-offset/156793345-banner-above-empty-host.hwpx`
//!   (SHA-256 `5e98ea9632c55c16e26c38631ee31ca7960b4f6b8670a9526df763cf29063b0e`) ↔
//!   `pdf/motie-banner-negative-offset/156793345-banner-above-empty-host-2020.pdf` (4쪽).
//!   빈 문단 0 에 그림 ci2 만(오프셋 −7085 · 높이 6877, 띠 끝 −208), 문단 1 vpos 300,
//!   문단 2 vpos 4149. 수정 전 문단 2 이후가 6877 만큼 밀려 5쪽이 되었다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use rhwp::DocumentCore;

const DPI: f64 = 96.0;
const TOL_PX: f64 = 1.0;

fn hu(value: i32) -> f64 {
    f64::from(value) * DPI / 7200.0
}

#[derive(Default)]
struct PageObjects {
    /// (문단, 컨트롤, 위끝, 아래끝)
    images: Vec<(usize, usize, f64, f64)>,
    tables: Vec<(usize, usize, f64, f64)>,
    /// 본문 줄의 (문단, 줄)
    lines: Vec<(usize, u32)>,
}

fn collect(node: &RenderNode, out: &mut PageObjects) {
    collect_in(node, out, false);
}

/// `nested`: 표 셀·글상자 안. 그 안의 줄은 셀 문단 번호를 달고 있어 본문 줄에서 뺀다.
fn collect_in(node: &RenderNode, out: &mut PageObjects, nested: bool) {
    let (top, bottom) = (node.bbox.y, node.bbox.y + node.bbox.height);
    match &node.node_type {
        RenderNodeType::Image(image) => {
            if let (Some(p), Some(c)) = (image.para_index, image.control_index) {
                out.images.push((p, c, top, bottom));
            }
        }
        RenderNodeType::Table(table) => {
            if let (Some(p), Some(c)) = (table.para_index, table.control_index) {
                out.tables.push((p, c, top, bottom));
            }
        }
        RenderNodeType::TextLine(line) if !nested => {
            if let (Some(p), Some(l)) = (line.para_index, line.line_index) {
                out.lines.push((p, l));
            }
        }
        // 머리말·꼬리말·바탕쪽 문단 번호는 본문과 겹치므로 본문만 모은다.
        RenderNodeType::Header | RenderNodeType::Footer | RenderNodeType::MasterPage => return,
        _ => {}
    }
    let nested = nested
        || matches!(
            node.node_type,
            RenderNodeType::Table(_) | RenderNodeType::TextBox | RenderNodeType::Group(_)
        );
    for child in &node.children {
        collect_in(child, out, nested);
    }
}

fn load(sample: &str, pages: u32) -> DocumentCore {
    let bytes = std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(sample))
        .expect("korea.kr 보도자료 원본");
    let core = DocumentCore::from_bytes(&bytes).expect("원본 배치");
    assert_eq!(
        core.page_count(),
        pages,
        "{sample}: 배포처 한컴 PDF 전체 쪽수"
    );
    core
}

fn page(core: &DocumentCore, index: u32) -> PageObjects {
    let tree = core
        .build_page_render_tree(index)
        .unwrap_or_else(|e| panic!("{}쪽 render tree: {e:?}", index + 1));
    let mut out = PageObjects::default();
    collect(&tree.root, &mut out);
    out
}

fn top_of(items: &[(usize, usize, f64, f64)], para: usize, ctrl: usize, kind: &str) -> (f64, f64) {
    items
        .iter()
        .find(|(p, c, _, _)| (*p, *c) == (para, ctrl))
        .map(|(_, _, top, bottom)| (*top, *bottom))
        .unwrap_or_else(|| panic!("{kind} 문단 {para} 컨트롤 {ctrl} 가 1쪽에 없다"))
}

/// 156793375: 배너가 문단 위끝 아래로 406 HU 만 들어오므로 같은 문단의 TAC 표는 배너 원점에서
/// `5668 + 406 + 285` 아래에 놓이고, 첫 쪽이 한/글처럼 문단 9 의 마지막 줄까지 담는다.
#[test]
fn intruding_negative_offset_banner_reserves_only_its_part_below_anchor() {
    let sample = "samples/motie-banner-negative-offset/156793375-banner-intrudes-anchor.hwpx";
    let core = load(sample, 3);
    let first = page(&core, 0);

    let (banner_top, banner_bottom) = top_of(&first.images, 0, 2, "배너 그림");
    let (table_top, _) = top_of(&first.tables, 0, 3, "머리 표");
    // 그림 원점은 문단 위끝 − 5668, 표는 저장 줄 vpos 406 + 바깥 위 여백 285.
    let expected = hu(5668 + 406 + 285);
    assert!(
        (table_top - banner_top - expected).abs() <= TOL_PX,
        "{sample}: 머리 표는 배너 위끝에서 {expected:.2}px 아래(저장 vpos 406)여야 한다: \
         배너 {banner_top:.2}, 표 {table_top:.2}"
    );
    assert!(
        banner_bottom <= table_top + TOL_PX,
        "{sample}: 배너 아래끝 {banner_bottom:.2} 이 표 위끝 {table_top:.2} 를 넘지 않는다"
    );

    // 같은 쪽 3×3 표(문단 7, 저장 vpos 44597)는 머리 표와 저장 거리 그대로 떨어진다.
    let (summary_top, _) = top_of(&first.tables, 7, 0, "개요 표");
    let expected_gap = hu(44597 - 406);
    assert!(
        (summary_top - table_top - expected_gap).abs() <= TOL_PX,
        "{sample}: 개요 표와 머리 표 사이 {:.2}px, 저장 {expected_gap:.2}px",
        summary_top - table_top
    );

    // 한/글은 문단 9(저장 5줄)를 1쪽에서 끝내고 2쪽을 문단 10 으로 시작한다.
    let para9_first_page: Vec<u32> = first
        .lines
        .iter()
        .filter(|(p, _)| *p == 9)
        .map(|(_, l)| *l)
        .collect();
    assert_eq!(
        para9_first_page,
        vec![0, 1, 2, 3, 4],
        "{sample}: 문단 9 의 다섯 줄 모두 1쪽에 있어야 한다"
    );
    let second = page(&core, 1);
    assert!(
        second.lines.iter().all(|(p, _)| *p >= 10),
        "{sample}: 2쪽은 문단 10 부터 시작한다: {:?}",
        second.lines.first()
    );
}

/// 156793345: 빈 문단 0 의 배너는 띠 끝이 문단 위끝보다 208 HU 위라 흐름을 밀지 않는다.
/// 다음 두 머리 표는 저장 vpos 300 · 4149 의 거리를 유지하고 문서는 4쪽이다.
#[test]
fn negative_offset_banner_above_empty_host_does_not_push_following_flow() {
    let sample = "samples/motie-banner-negative-offset/156793345-banner-above-empty-host.hwpx";
    let core = load(sample, 4);
    let first = page(&core, 0);

    let (_, banner_bottom) = top_of(&first.images, 0, 2, "배너 그림");
    let (header_top, _) = top_of(&first.tables, 1, 0, "머리 표");
    let (date_top, _) = top_of(&first.tables, 2, 0, "보도 일시 표");
    assert!(
        banner_bottom <= header_top + TOL_PX,
        "{sample}: 배너 아래끝 {banner_bottom:.2} 이 머리 표 위끝 {header_top:.2} 를 넘지 않는다"
    );
    let expected_gap = hu(4149 - 300);
    assert!(
        (date_top - header_top - expected_gap).abs() <= TOL_PX,
        "{sample}: 보도 일시 표는 머리 표에서 저장 거리 {expected_gap:.2}px 아래여야 한다: \
         실제 {:.2}px",
        date_top - header_top
    );
}
