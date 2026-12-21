//! 관계형(제목 행 반복·행 소속·포함·순서) 및 고정형(쪽수). 문서 이슈 #1184.
//! 주석 갱신 2026-12-21T16:46:40+09:00
//! 2026-12-21 한컴 2024 Print pdf/aggregate-capacity/251926-2024.pdf 대조.
//! visual_sweep.py --silhouette-only, 96 DPI, 색상 경계 보정 전 2px 내용 실루엣
//! silhouette_raw_match_percent. 총 4쪽의 Native Skia 98.27%, 99.22%, 99.21%, 98.59%.
//! fresh WASM 98.37%, 99.28%, 99.27%, 98.65%. 전쪽 최저 Native 98.27%, fresh WASM 98.37%.
//! 근거 mydocs/verification/aggregate-capacity/native.tsv 및 mydocs/verification/aggregate-capacity/wasm.tsv.
//! 원본 첫 조각 높이 41,875 HU는 제목 행 4,235 HU와 본문 10행의 합이다.
//! 독립 인쇄본의 표지에는 표 조각이 없고 2~4쪽마다 제목 행의 등록번호 두 줄이 함께 나온다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use rhwp::DocumentCore;

fn tables<'a>(node: &'a RenderNode, out: &mut Vec<&'a RenderNode>) {
    if matches!(&node.node_type, RenderNodeType::Table(t) if t.para_index == Some(15)) {
        out.push(node);
        return;
    }
    for child in &node.children {
        tables(child, out);
    }
}

fn text(node: &RenderNode) -> String {
    if let RenderNodeType::TextRun(run) = &node.node_type {
        return run.text.split_whitespace().collect();
    }
    node.children.iter().map(text).collect()
}

#[test]
fn repeated_title_moves_off_cover_and_keeps_each_record_once() {
    let mut doc = DocumentCore::from_bytes(include_bytes!(
        "../../samples/aggregate-capacity/251926.hwp"
    ))
    .unwrap();
    doc.set_hangul2024_compat(true);
    assert_eq!(doc.page_count(), 4);
    for (page, expected) in [(0, 0..0), (1, 1..11), (2, 11..21), (3, 21..23)] {
        let tree = doc.build_page_render_tree(page).unwrap();
        let mut fragments = Vec::new();
        tables(&tree.root, &mut fragments);
        if page == 0 {
            assert!(fragments.is_empty(), "표지에 제목 행 조각이 남음");
            continue;
        }
        assert_eq!(fragments.len(), 1);
        let table = fragments[0];
        let mut serials = Vec::new();
        let mut header = Vec::new();
        let mut bottom = table.bbox.y;
        for cell in &table.children {
            let RenderNodeType::TableCell(tc) = &cell.node_type else {
                continue;
            };
            if tc.row == 0 {
                header.push((tc.col, text(cell)));
            }
            if tc.col == 0 {
                assert!(cell.bbox.y >= bottom - 1e-6, "첫 열의 행이 겹침");
                bottom = cell.bbox.y + cell.bbox.height;
                if tc.row > 0 && tc.row <= 22 {
                    assert_eq!(text(cell), tc.row.to_string());
                    serials.push(tc.row);
                }
            }
        }
        assert_eq!(header.len(), 9);
        assert_eq!(header[0], (0, "순번".to_owned()));
        assert_eq!(header[5], (6, "골재채취업등록번호".to_owned()));
        assert_eq!(serials, expected.collect::<Vec<u16>>());
        let contents = text(table);
        assert_eq!(contents.matches("총계").count(), usize::from(page == 3));
        assert_eq!(
            contents.matches("9,058,197").count(),
            usize::from(page == 3)
        );
    }
}
