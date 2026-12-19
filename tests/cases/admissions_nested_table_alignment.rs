//! 관계형·고정형 검사. 중첩 표의 여백·높이와 그림의 세로 정렬 및 전체 5쪽.
//! 주석 갱신 2026-12-19T22:21:09+09:00. 직전 파일 커밋 2026-12-13T07:26:38+09:00 (94f45ed07cd21f829e9a065938b90fcf26d15db8).
//! 이전 단독 수정본의 측정 완료일(KST) Native 2026-12-12, fresh WASM 2026-12-13.
//! PDFium 96 DPI 인쇄 비교. 색상 경계 보정 전 2px 실루엣 raw (`silhouette_raw_match_percent`).
//! `moe-admissions-prediction-2026.hwpx`, 한컴 2020 Print 기준, 2022 호환.
//! 3쪽 Native 99.99392% / fresh WASM 99.85577%.
//! 5쪽 Native 99.98573% / fresh WASM 99.98124%.
//! 전 5쪽 최저 Native 99.82867% / fresh WASM 99.42169%.
//! 당시 근거 `94f45ed07cd:mydocs/pr/assets/institution-090/metrics.json` 및 같은 폴더의 `native.tsv`, `wasm.tsv`, `images/moe-admissions-prediction-2026/`.
//! 입시예측 안내 자료의 가로 구역에서 첫 표와 이어진 표를 함께 검사한다.
//! 독립 한컴 2020 Print의 3·5쪽에는 잘리지 않은 안쪽 표와 두 그림이 있다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::model::{control::Control, paragraph::Paragraph, table::Table};
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use rhwp::renderer::{px_to_hwpunit, DEFAULT_DPI};
use rhwp::DocumentCore;

fn source_table(para: &Paragraph) -> &Table {
    para.controls
        .iter()
        .find_map(|control| match control {
            Control::Table(t) => Some(t.as_ref()),
            _ => None,
        })
        .expect("원본 표")
}

fn only_table(container: &RenderNode) -> &RenderNode {
    let mut tables = container
        .children
        .iter()
        .filter(|n| matches!(n.node_type, RenderNodeType::Table(_)));
    let table = tables.next().expect("표가 있어야 한다");
    assert!(tables.next().is_none(), "같은 위치에 중복된 표");
    table
}

#[test]
fn admissions_nested_tables_keep_their_host_spacing_and_centered_pictures() {
    let bytes = std::fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/institution-rendering/moe-admissions-prediction-2026.hwpx"
    ))
    .unwrap();
    let mut core = DocumentCore::from_bytes(&bytes).unwrap();
    core.set_hangul2024_compat(false);
    assert_eq!(core.page_count(), 5);
    let doc = core.document();
    let hu = |px| px_to_hwpunit(px, DEFAULT_DPI);
    let before = |para: &Paragraph| {
        let raw = doc.doc_info.para_shapes[para.para_shape_id as usize].spacing_before;
        assert_eq!(raw % 2, 0, "원본의 앞 간격은 글자 수가 아닌 길이 단위다");
        raw / 2
    };

    for (page, index, row) in [(2, 0, 2), (4, 1, 1)] {
        let tree = core.build_page_render_tree(page).unwrap();
        let column = tree
            .root
            .children
            .iter()
            .find(|n| matches!(n.node_type, RenderNodeType::Body { .. }))
            .unwrap()
            .children
            .iter()
            .find(|n| matches!(n.node_type, RenderNodeType::Column(_)))
            .unwrap();
        let outer = only_table(column);
        let parent = &doc.sections[1].paragraphs[index];
        let source = source_table(parent);
        let cell = outer.children.iter().find(|n| {
            matches!(&n.node_type, RenderNodeType::TableCell(c) if c.row == row && c.col == 0)
        }).expect("안쪽 표를 담는 셀");
        let source_cell = source
            .cells
            .iter()
            .find(|c| c.row == row && c.col == 0)
            .unwrap();
        let host = &source_cell.paragraphs[0];
        let child = source_table(host);
        let inner = only_table(cell);
        assert!(
            (hu(inner.bbox.height) - child.common.height as i32).abs() <= 3,
            "{}쪽 안쪽 표의 마지막 행이 잘렸다",
            page + 1
        );
        assert!(inner.bbox.y + inner.bbox.height <= cell.bbox.y + cell.bbox.height);

        let padding = source_cell.effective_padding(&source.padding);
        let inset = i32::from(padding.top) + before(host) + i32::from(child.outer_margin_top);
        let offset = hu(inner.bbox.y - cell.bbox.y) - inset;
        if page == 2 {
            let lead = before(parent) + i32::from(source.outer_margin_top);
            assert!(
                (hu(outer.bbox.y - column.bbox.y) - lead).abs() <= 1,
                "구역 첫 표가 문단 앞 간격을 잃었다"
            );
            assert!(
                (hu(outer.bbox.height) - source.common.height as i32).abs() <= 3,
                "부모 표에서 안쪽 표의 여백과 앞 간격이 빠졌다"
            );
            let bottom = hu(cell.bbox.y + cell.bbox.height - inner.bbox.y - inner.bbox.height);
            let expected = i32::from(padding.bottom) + i32::from(child.outer_margin_bottom);
            assert!(
                offset.abs() <= 3 && (bottom - expected).abs() <= 3,
                "단독 표의 위쪽 오차 {offset} HU, 아래 간격 {bottom} HU (기대 {expected} HU)"
            );
        } else {
            // 표 뒤의 빈 문단까지 저장된 끝에 맞추고, 남은 공간을 위아래로 나눈다.
            let last = source_cell
                .paragraphs
                .last()
                .unwrap()
                .line_segs
                .last()
                .unwrap();
            let slack = source_cell.height as i32
                - i32::from(padding.top)
                - i32::from(padding.bottom)
                - last.vertical_pos
                - last.line_height;
            assert!(
                slack > 0 && (2 * offset - slack).abs() < slack / 10,
                "이어진 셀에서 마지막 저장 줄까지의 여유를 가운데 정렬에 써야 한다"
            );
        }

        let mut pictures = 0;
        for picture_cell in inner
            .children
            .iter()
            .filter(|n| matches!(&n.node_type, RenderNodeType::TableCell(c) if c.row == 2))
        {
            let mut images = picture_cell
                .children
                .iter()
                .filter(|n| matches!(n.node_type, RenderNodeType::Image(_)));
            let image = images.next().expect("마지막 행의 그림");
            assert!(images.next().is_none());
            assert!(picture_cell.bbox.contains(&image.bbox));
            let above = image.bbox.y - picture_cell.bbox.y;
            let below = picture_cell.bbox.height - image.bbox.height - above;
            // 빈 줄의 저장 간격과 글자 크기로 다시 잰 간격은 2 HU 차이다.
            assert!(
                hu(above - below).abs() <= 3,
                "{}쪽 그림의 세로 정렬",
                page + 1
            );
            pictures += 1;
        }
        assert_eq!(pictures, 2);
    }
}
