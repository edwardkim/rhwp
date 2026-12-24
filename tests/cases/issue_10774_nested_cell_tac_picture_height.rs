//! 관계형·고정형 회귀. 저장 줄 없는 중첩 표 칸의 글자처럼 취급(TAC) 그림·도형 높이,
//! 줄바꿈 leading 및 분할 표 배치(#10774).
//! 주석 갱신: 2026-12-24T21:25:00+09:00.
//!
//! 재현 문서 `samples/issue10774/nested_tac_picture_followed_by_text.hwpx` (1쪽, 함초롬바탕 10pt,
//! 줄간격 160%): 바깥 1×1 표 안에 세 중첩 표를 둔다.
//! - `[표 1]` (`row_span = 1`, 선언 높이 2850HU, 저장 줄 없음): 안내 문단 + TAC 그림(18000×11250HU)
//!   + 4줄 후속 설명 문단
//! - `[표 2]` (`[표 1]` 바로 아래 표): `[표 1]` 아래 경계와 겹치지 않아야 함
//! - `[표 3]` (2×2, 왼쪽 열 `row_span = 2`, 선언 높이 2000HU/행, 저장 줄 없음): 폭을 넘어 2줄로 감기는
//!   TAC 그림 2장(8400×4200HU) + 후속 설명 문단
//!
//! 참고 기준 PDF: `pdf/issue10774/nested_tac_picture_followed_by_text-hwpx-2022.pdf`
//! (한컴 2022 12.0.0.535 / Hancom PDF 1.3.0.545, 1쪽, `--compat 2022` 96 DPI).
//! 쪽수는 1쪽 고정(고정형)이며, 표·셀 포함·순서·누락/중복 없음·줄바꿈 간격을 관계형으로 검증한다.
//!
//! 수정 전에는 중첩 표의 `height_measurer`가 저장 줄 없는 TAC 그림 문단을 400HU(5.33px)로 계산해
//! `[표 1]` 후속 문단이 셀 아래 테두리를 뚫고 `[표 2]`와 겹쳤고, `[표 3]`의 둘째 그림과 후속 문단도
//! 셀 밖으로 넘쳤다. 또한 줄간격이 100%를 넘는 문단에서 줄바꿈된 TAC 그림 줄 사이 `leading`이
//! `table_layout`·`table_partial`·`cell_units`에서 어긋났다.
#![cfg(not(target_arch = "wasm32"))]

use std::io::{Cursor, Read, Write};
use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType, TableCellNode};

const FIXTURE: &str = "samples/issue10774/nested_tac_picture_followed_by_text.hwpx";
const TOL_PX: f64 = 1.5;

const T1_INTRO_NORM: &str =
    "[표1]저장줄이없는칸에서글자처럼취급한그림아래에후속설명문단이이어지는경우입니다.";
const T1_FOOTNOTE_NORM: &str = "*주:이후속문단은글자처럼취급한그림바로아래에놓입니다.칸높이가그림과후속문단을모두감싸지못하면아래테두리밖으로넘쳐다음표와겹치게됩니다.세줄이상으로길어질때겹침이뚜렷하게드러납니다.";
const T2_TEXT_NORM: &str = "[표2]앞표의아래경계와겹치지않고독립된위치에놓여야하는다음표입니다.";
const T3_LEFT_TEXT_NORM: &str = "두줄로감긴그림아래후속문단";
const T3_RIGHT_R0_NORM: &str = "[표3]오른쪽1행(병합칸2행걸침검증)";
const T3_RIGHT_R1_NORM: &str = "[표3]오른쪽2행(행높이가왼쪽병합칸내용에맞춰자라야함)";
const DOC_END_NORM: &str = "[문서끝]표3아래본문문단도표와겹치지않고정상위치에놓여야합니다.";

#[derive(Debug, Clone, Copy)]
struct Rect {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
}

impl Rect {
    fn from_node(node: &RenderNode) -> Self {
        Self {
            x: node.bbox.x,
            y: node.bbox.y,
            w: node.bbox.width,
            h: node.bbox.height,
        }
    }

    fn right(&self) -> f64 {
        self.x + self.w
    }

    fn bottom(&self) -> f64 {
        self.y + self.h
    }

    fn contains(&self, inner: Rect, tol: f64) -> bool {
        inner.x >= self.x - tol
            && inner.right() <= self.right() + tol
            && inner.y >= self.y - tol
            && inner.bottom() <= self.bottom() + tol
    }
}

fn normalize_text(text: &str) -> String {
    text.split_whitespace().collect()
}

fn collect_tables<'a>(node: &'a RenderNode, out: &mut Vec<&'a RenderNode>) {
    if matches!(node.node_type, RenderNodeType::Table(_)) {
        out.push(node);
    }
    for child in &node.children {
        collect_tables(child, out);
    }
}

fn direct_cells<'a>(table: &'a RenderNode) -> Vec<(&'a TableCellNode, Rect, &'a RenderNode)> {
    fn walk<'a>(node: &'a RenderNode, out: &mut Vec<(&'a TableCellNode, Rect, &'a RenderNode)>) {
        for child in &node.children {
            match &child.node_type {
                RenderNodeType::TableCell(tc) => {
                    out.push((tc, Rect::from_node(child), child));
                }
                RenderNodeType::Table(_) => {}
                _ => walk(child, out),
            }
        }
    }
    let mut out = Vec::new();
    walk(table, &mut out);
    out
}

fn collect_direct_images(cell: &RenderNode, out: &mut Vec<Rect>) {
    for child in &cell.children {
        match &child.node_type {
            RenderNodeType::Table(_) => {}
            RenderNodeType::Image(_) => out.push(Rect::from_node(child)),
            _ => collect_direct_images(child, out),
        }
    }
}

fn collect_direct_rectangles(cell: &RenderNode, out: &mut Vec<Rect>) {
    for child in &cell.children {
        match &child.node_type {
            RenderNodeType::Table(_) => {}
            RenderNodeType::Rectangle(_) => out.push(Rect::from_node(child)),
            _ => collect_direct_rectangles(child, out),
        }
    }
}

fn collect_direct_text_runs(node: &RenderNode, out: &mut Vec<(String, Rect)>) {
    for child in &node.children {
        match &child.node_type {
            RenderNodeType::Table(_) => {}
            RenderNodeType::TextRun(run) => {
                if !run.text.trim().is_empty() {
                    out.push((run.text.clone(), Rect::from_node(child)));
                }
            }
            _ => collect_direct_text_runs(child, out),
        }
    }
}

fn joined_normalized_text(runs: &[(String, Rect)]) -> String {
    let mut combined = String::new();
    for (text, _) in runs {
        combined.push_str(&normalize_text(text));
    }
    combined
}

fn table_normalized_text(table: &RenderNode) -> String {
    let mut combined = String::new();
    for (_, _, cell) in direct_cells(table) {
        let mut runs = Vec::new();
        collect_direct_text_runs(cell, &mut runs);
        combined.push_str(&joined_normalized_text(&runs));
    }
    combined
}

fn find_cell<'a>(
    table: &'a RenderNode,
    col: u16,
    row: u16,
    label: &str,
    table_name: &str,
) -> (&'a TableCellNode, Rect, &'a RenderNode) {
    direct_cells(table)
        .into_iter()
        .find(|(tc, _, _)| tc.col == col && tc.row == row)
        .unwrap_or_else(|| panic!("{label}: {table_name} 셀 ({col},{row}) 누락"))
}

fn assert_layout_relations(core: &DocumentCore, label: &str) {
    assert_eq!(core.page_count(), 1, "{label}: 1쪽 문서여야 함");
    let tree = core.build_page_render_tree(0).expect("page 0 render tree");

    let mut tables = Vec::new();
    collect_tables(&tree.root, &mut tables);
    assert_eq!(
        tables.len(),
        4,
        "{label}: 바깥 표 1 + 중첩 표 3이어야 함 (실제 {})",
        tables.len()
    );

    let outer = tables[0];
    let outer_rect = Rect::from_node(outer);
    let (_, outer_cell_rect, _) = find_cell(outer, 0, 0, label, "바깥 표");

    let inner_tables = &tables[1..];
    let tbl1 = inner_tables
        .iter()
        .copied()
        .find(|t| table_normalized_text(t).starts_with("[표1]"))
        .unwrap_or_else(|| panic!("{label}: [표 1] 누락"));
    let tbl2 = inner_tables
        .iter()
        .copied()
        .find(|t| table_normalized_text(t).starts_with("[표2]"))
        .unwrap_or_else(|| panic!("{label}: [표 2] 누락"));
    let tbl3 = inner_tables
        .iter()
        .copied()
        .find(|t| table_normalized_text(t).contains("[표3]"))
        .unwrap_or_else(|| panic!("{label}: [표 3] 누락"));

    let t1_rect = Rect::from_node(tbl1);
    let t2_rect = Rect::from_node(tbl2);
    let t3_rect = Rect::from_node(tbl3);

    // 바깥 표와 바깥 셀이 세 중첩 표를 양축(x·y) 모두에서 감싸야 한다.
    for (name, rect) in [
        ("[표 1]", t1_rect),
        ("[표 2]", t2_rect),
        ("[표 3]", t3_rect),
    ] {
        assert!(
            outer_rect.contains(rect, TOL_PX) && outer_cell_rect.contains(rect, TOL_PX),
            "{label}: {name}({rect:?})이 바깥 표({outer_rect:?})/셀({outer_cell_rect:?}) 안에 포함되어야 함"
        );
    }

    // 1) [표 1]: 그림 1장 + 앞 안내 문단 + 뒤 후속 4줄 전체 보존(누락·중복 없음) + 양축 포함 + [표 2] 비겹침.
    let (_, t1_cell_rect, t1_cell) = find_cell(tbl1, 0, 0, label, "[표 1]");
    let mut t1_imgs = Vec::new();
    collect_direct_images(t1_cell, &mut t1_imgs);
    assert_eq!(t1_imgs.len(), 1, "{label}: [표 1] 셀 직접 그림 1장");
    let t1_img = t1_imgs[0];
    assert!(
        t1_cell_rect.contains(t1_img, TOL_PX),
        "{label}: [표 1] 그림({t1_img:?})이 셀({t1_cell_rect:?}) 안에 포함되어야 함"
    );

    let mut t1_runs = Vec::new();
    collect_direct_text_runs(t1_cell, &mut t1_runs);
    assert_eq!(
        joined_normalized_text(&t1_runs),
        format!("{T1_INTRO_NORM}{T1_FOOTNOTE_NORM}"),
        "{label}: [표 1] 본문 전체가 누락·중복 없이 보존되어야 함"
    );
    let mut t1_above = Vec::new();
    let mut t1_below = Vec::new();
    for (text, rect) in &t1_runs {
        assert!(
            t1_cell_rect.contains(*rect, TOL_PX),
            "{label}: [표 1] 텍스트 '{text}'({rect:?})가 셀({t1_cell_rect:?}) 안에 포함되어야 함"
        );
        if rect.bottom() <= t1_img.y + 1.0 {
            t1_above.push((text.clone(), *rect));
        } else {
            assert!(
                rect.y >= t1_img.bottom() + 4.0,
                "{label}: [표 1] 후속 텍스트 '{text}'가 그림 아래(leading 포함)에 놓여야 함: img_bot={:.2}, text_y={:.2}",
                t1_img.bottom(),
                rect.y
            );
            t1_below.push((text.clone(), *rect));
        }
    }
    assert_eq!(
        joined_normalized_text(&t1_above),
        T1_INTRO_NORM,
        "{label}: [표 1] 안내 문단이 그림 위에 온전히 놓여야 함"
    );
    assert_eq!(
        joined_normalized_text(&t1_below),
        T1_FOOTNOTE_NORM,
        "{label}: [표 1] 후속 설명 문단 전체가 그림 아래에 누락·중복 없이 놓여야 함"
    );
    assert!(
        t2_rect.y >= t1_rect.bottom() - 0.5,
        "{label}: [표 2]가 [표 1] 아래에 겹치지 않고 배치되어야 함: tbl1_bot={:.2}, tbl2_y={:.2}",
        t1_rect.bottom(),
        t2_rect.y
    );

    // 2) [표 2]: 내용 보존 및 그림 없음.
    let (_, t2_cell_rect, t2_cell) = find_cell(tbl2, 0, 0, label, "[표 2]");
    let mut t2_imgs = Vec::new();
    collect_direct_images(t2_cell, &mut t2_imgs);
    assert!(t2_imgs.is_empty(), "{label}: [표 2]에 그림이 없어야 함");
    let mut t2_runs = Vec::new();
    collect_direct_text_runs(t2_cell, &mut t2_runs);
    assert_eq!(
        joined_normalized_text(&t2_runs),
        T2_TEXT_NORM,
        "{label}: [표 2] 본문이 보존되어야 함"
    );
    for (text, rect) in &t2_runs {
        assert!(
            t2_cell_rect.contains(*rect, TOL_PX),
            "{label}: [표 2] 텍스트 '{text}'({rect:?})가 셀({t2_cell_rect:?}) 안에 포함되어야 함"
        );
    }

    // 3) [표 3]: 왼쪽 병합 셀(0,0, row_span=2)에 2줄 감긴 그림 2장 + leading 8px + 후속 문단 소속·양축 포함.
    let (t3_left_tc, t3_left_rect, t3_left_cell) = find_cell(tbl3, 0, 0, label, "[표 3]");
    assert_eq!(t3_left_tc.row_span, 2, "{label}: [표 3] 왼쪽 칸은 2행 병합");
    let mut t3_left_imgs = Vec::new();
    collect_direct_images(t3_left_cell, &mut t3_left_imgs);
    assert_eq!(
        t3_left_imgs.len(),
        2,
        "{label}: [표 3] 왼쪽 병합 셀에 직접 속한 그림이 2장이어야 함"
    );
    t3_left_imgs.sort_by(|a, b| a.y.total_cmp(&b.y).then(a.x.total_cmp(&b.x)));
    for (idx, img) in t3_left_imgs.iter().enumerate() {
        assert!(
            t3_left_rect.contains(*img, TOL_PX),
            "{label}: [표 3] 그림 {idx}({img:?})가 왼쪽 병합 셀({t3_left_rect:?}) 안에 포함되어야 함"
        );
    }
    let img_gap = t3_left_imgs[1].y - t3_left_imgs[0].bottom();
    assert!(
        (img_gap - 8.0).abs() <= TOL_PX,
        "{label}: 160% 줄간격 10pt 문단의 줄바꿈 그림 간격은 약 8.0px여야 함 (실제 {img_gap:.2}px)"
    );

    let mut t3_left_runs = Vec::new();
    collect_direct_text_runs(t3_left_cell, &mut t3_left_runs);
    assert_eq!(
        joined_normalized_text(&t3_left_runs),
        T3_LEFT_TEXT_NORM,
        "{label}: [표 3] 왼쪽 셀 후속 문단이 누락·중복 없이 보존되어야 함"
    );
    t3_left_runs.sort_by(|a, b| a.1.y.total_cmp(&b.1.y).then(a.1.x.total_cmp(&b.1.x)));
    let tail_gap = t3_left_runs[0].1.y - t3_left_imgs[1].bottom();
    assert!(
        (tail_gap - 8.0).abs() <= TOL_PX,
        "{label}: 둘째 그림과 후속 문단 사이 간격도 약 8.0px여야 함 (실제 {tail_gap:.2}px)"
    );
    for (text, rect) in &t3_left_runs {
        assert!(
            t3_left_rect.contains(*rect, TOL_PX),
            "{label}: [표 3] 왼쪽 셀 텍스트 '{text}'({rect:?})가 셀({t3_left_rect:?}) 안에 포함되어야 함"
        );
    }

    // 오른쪽 1·2행 셀은 그림이 없고 각자 텍스트를 양축 포함해야 한다.
    for (row, expected) in [(0u16, T3_RIGHT_R0_NORM), (1u16, T3_RIGHT_R1_NORM)] {
        let (_, r_rect, r_cell) = find_cell(tbl3, 1, row, label, "[표 3]");
        let mut r_imgs = Vec::new();
        collect_direct_images(r_cell, &mut r_imgs);
        assert!(
            r_imgs.is_empty(),
            "{label}: [표 3] 오른쪽 (1,{row}) 셀에는 그림이 없어야 함"
        );
        let mut r_runs = Vec::new();
        collect_direct_text_runs(r_cell, &mut r_runs);
        assert_eq!(
            joined_normalized_text(&r_runs),
            expected,
            "{label}: [표 3] 오른쪽 (1,{row}) 셀 본문 보존"
        );
        for (text, rect) in &r_runs {
            assert!(
                r_rect.contains(*rect, TOL_PX),
                "{label}: [표 3] 오른쪽 (1,{row}) 텍스트 '{text}'({rect:?}) 셀 포함"
            );
        }
    }

    assert!(
        t3_rect.y >= t2_rect.bottom() - 0.5,
        "{label}: [표 3]이 [표 2] 아래에 배치되어야 함: tbl2_bot={:.2}, tbl3_y={:.2}",
        t2_rect.bottom(),
        t3_rect.y
    );

    // 4) 바깥 표 아래 본문 문단 보존 및 순서.
    let mut top_runs = Vec::new();
    collect_direct_text_runs(&tree.root, &mut top_runs);
    let below_outer: Vec<(String, Rect)> = top_runs
        .into_iter()
        .filter(|(_, r)| r.y >= outer_rect.bottom() - 0.5)
        .collect();
    assert_eq!(
        joined_normalized_text(&below_outer),
        DOC_END_NORM,
        "{label}: [문서 끝] 문단이 바깥 표 아래에 온전히 배치되어야 함 (outer_bot={:.2})",
        outer_rect.bottom()
    );
}

fn mutate_hwpx_xml(
    base_bytes: &[u8],
    mut mutate_header: impl FnMut(String) -> String,
    mut mutate_section: impl FnMut(String) -> String,
) -> Vec<u8> {
    let mut zin = zip::ZipArchive::new(Cursor::new(base_bytes)).expect("open base hwpx zip");
    let mut out = Cursor::new(Vec::new());
    {
        let mut zout = zip::ZipWriter::new(&mut out);
        for idx in 0..zin.len() {
            let mut file = zin.by_index(idx).expect("zip entry");
            let name = file.name().expect("zip entry name").into_owned();
            let method = file.compression();
            let mut data = Vec::new();
            file.read_to_end(&mut data).expect("read zip entry");
            let updated = if name == "Contents/header.xml" {
                let s = String::from_utf8(data).expect("header utf8");
                mutate_header(s).into_bytes()
            } else if name == "Contents/section0.xml" {
                let s = String::from_utf8(data).expect("section utf8");
                mutate_section(s).into_bytes()
            } else {
                data
            };
            let opts = zip::write::SimpleFileOptions::default().compression_method(method);
            zout.start_file(name, opts).expect("start file");
            zout.write_all(&updated).expect("write file");
        }
        zout.finish().expect("finish zip");
    }
    out.into_inner()
}

#[test]
fn issue_10774_nested_cell_tac_pictures_preserve_height_and_wrapped_leading() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(FIXTURE);
    let bytes = std::fs::read(&path).expect("read issue 10774 fixture");
    let core = DocumentCore::from_bytes(&bytes).expect("open issue 10774 hwpx");
    assert_layout_relations(&core, "hwpx-initial");

    // HWPX 저장 → 재열기 → 재저장 → 재열기 반복 저장에서도 포함·순서·겹침 없음이 유지된다.
    let hwpx_1 = core.export_hwpx_native().expect("export hwpx 1");
    let reopened_hwpx_1 = DocumentCore::from_bytes(&hwpx_1).expect("reopen hwpx 1");
    assert_layout_relations(&reopened_hwpx_1, "hwpx-roundtrip-1");

    let hwpx_2 = reopened_hwpx_1.export_hwpx_native().expect("export hwpx 2");
    let reopened_hwpx_2 = DocumentCore::from_bytes(&hwpx_2).expect("reopen hwpx 2");
    assert_layout_relations(&reopened_hwpx_2, "hwpx-roundtrip-2");

    // HWP5 변환·재열기·재저장 경로에서도 동일하게 유지된다.
    let hwp_1 = core.export_hwp_native().expect("export hwp 1");
    let reopened_hwp_1 = DocumentCore::from_bytes(&hwp_1).expect("reopen hwp 1");
    assert_layout_relations(&reopened_hwp_1, "hwp-roundtrip-1");

    let hwp_2 = reopened_hwp_1.export_hwp_native().expect("export hwp 2");
    let reopened_hwp_2 = DocumentCore::from_bytes(&hwp_2).expect("reopen hwp 2");
    assert_layout_relations(&reopened_hwp_2, "hwp-roundtrip-2");
}

#[test]
fn issue_10774_tac_same_line_negative_leading_mixed_shape_and_split_table() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(FIXTURE);
    let base_bytes = std::fs::read(&path).expect("read issue 10774 fixture");

    // 기준(wrapped 2줄) [표 3] 높이 측정
    let base_core = DocumentCore::from_bytes(&base_bytes).expect("open base");
    let base_tree = base_core.build_page_render_tree(0).expect("base tree");
    let mut base_tables = Vec::new();
    collect_tables(&base_tree.root, &mut base_tables);
    let base_t3 = base_tables[1..]
        .iter()
        .copied()
        .find(|t| table_normalized_text(t).contains("[표3]"))
        .expect("base tbl3");
    let base_t3_h = base_t3.bbox.height;

    // 1) 같은 줄 배치(B1): [표 3] 왼쪽 칸 폭을 13000 → 20000HU로 넓혀 두 그림(각 8400HU)을 한 줄에 수용.
    //    cell_units / height_measurer가 그림 두 장 높이를 중복 합산하지 않고 1줄 높이로 수렴해야 한다.
    let same_line_bytes = mutate_hwpx_xml(
        &base_bytes,
        |h| h,
        |s| {
            s.replacen(
                r#"<hp:cellSz width="13000" height="4000"/>"#,
                r#"<hp:cellSz width="20000" height="4000"/>"#,
                1,
            )
            .replace(
                r#"<hp:cellSz width="23000" height="2000"/>"#,
                r#"<hp:cellSz width="16000" height="2000"/>"#,
            )
        },
    );
    let same_core = DocumentCore::from_bytes(&same_line_bytes).expect("open same-line");
    assert_eq!(same_core.page_count(), 1, "same-line: 1쪽");
    let same_tree = same_core.build_page_render_tree(0).expect("same-line tree");
    let mut same_tables = Vec::new();
    collect_tables(&same_tree.root, &mut same_tables);
    let same_t3 = same_tables[1..]
        .iter()
        .copied()
        .find(|t| table_normalized_text(t).contains("[표3]"))
        .expect("same-line tbl3");
    let (_, same_left_rect, same_left_cell) = find_cell(same_t3, 0, 0, "same-line", "[표 3]");
    let mut same_imgs = Vec::new();
    collect_direct_images(same_left_cell, &mut same_imgs);
    assert_eq!(same_imgs.len(), 2, "same-line: 왼쪽 셀 그림 2장");
    same_imgs.sort_by(|a, b| a.x.total_cmp(&b.x));
    assert!(
        (same_imgs[1].y - same_imgs[0].y).abs() <= 1.0
            && same_imgs[1].x >= same_imgs[0].right() - 0.5,
        "same-line: 두 그림이 같은 줄에 나란히 놓여야 함: {same_imgs:?}"
    );
    assert!(
        same_left_rect.contains(same_imgs[0], TOL_PX)
            && same_left_rect.contains(same_imgs[1], TOL_PX),
        "same-line: 두 그림이 셀 안에 포함되어야 함"
    );
    assert!(
        same_t3.bbox.height + 40.0 < base_t3_h,
        "same-line: 1줄 수용 시 2줄 감김보다 약 1줄+leading(64px) 작아야 함: same={:.2}, wrapped={:.2}",
        same_t3.bbox.height,
        base_t3_h
    );

    // 2) 음수 leading(I3): 줄간격 50%(10pt → -6.67px) + 작은 그림(높이 300HU = 4px) 2줄 감김.
    //    높이 음수화나 둘째 그림의 위쪽 역전(img1.y < img0.y)이 없어야 한다.
    let neg_ls_bytes = mutate_hwpx_xml(
        &base_bytes,
        |h| {
            h.replace(
                r#"<hh:lineSpacing type="PERCENT" value="160" unit="HWPUNIT"/>"#,
                r#"<hh:lineSpacing type="PERCENT" value="50" unit="HWPUNIT"/>"#,
            )
        },
        |s| {
            s.replace(r#"height="4200""#, r#"height="300""#)
                .replace(r#"centerY="2100""#, r#"centerY="150""#)
                .replace(r#"y="4200""#, r#"y="300""#)
        },
    );
    let neg_core = DocumentCore::from_bytes(&neg_ls_bytes).expect("open neg-ls");
    assert_eq!(neg_core.page_count(), 1, "neg-ls: 1쪽");
    let neg_tree = neg_core.build_page_render_tree(0).expect("neg-ls tree");
    let mut neg_tables = Vec::new();
    collect_tables(&neg_tree.root, &mut neg_tables);
    let neg_t3 = neg_tables[1..]
        .iter()
        .copied()
        .find(|t| table_normalized_text(t).contains("[표3]"))
        .expect("neg-ls tbl3");
    let (_, neg_left_rect, neg_left_cell) = find_cell(neg_t3, 0, 0, "neg-ls", "[표 3]");
    let mut neg_imgs = Vec::new();
    collect_direct_images(neg_left_cell, &mut neg_imgs);
    assert_eq!(neg_imgs.len(), 2, "neg-ls: 그림 2장");
    assert!(
        neg_imgs[1].y >= neg_imgs[0].y - 0.1,
        "neg-ls: 둘째 그림이 첫 그림 위로 역전되면 안 됨: {:?}",
        neg_imgs
    );
    for img in &neg_imgs {
        assert!(
            neg_left_rect.contains(*img, TOL_PX),
            "neg-ls: 그림({img:?})이 셀({neg_left_rect:?}) 안에 포함되어야 함"
        );
    }
    let mut neg_runs = Vec::new();
    collect_direct_text_runs(neg_left_cell, &mut neg_runs);
    assert_eq!(
        joined_normalized_text(&neg_runs),
        T3_LEFT_TEXT_NORM,
        "neg-ls: 음수 leading에서도 후속 문단이 누락·중복 없이 보존되어야 함"
    );
    neg_runs.sort_by(|a, b| a.1.y.total_cmp(&b.1.y).then(a.1.x.total_cmp(&b.1.x)));
    assert!(
        neg_runs[0].1.y >= neg_imgs[0].bottom() - 0.5,
        "neg-ls: 후속 문단이 그림 위로 역전되면 안 됨: img_bot={:.2}, tail_y={:.2}",
        neg_imgs[0].bottom(),
        neg_runs[0].1.y
    );
    for (text, rect) in &neg_runs {
        assert!(
            neg_left_rect.contains(*rect, TOL_PX),
            "neg-ls: 후속 텍스트 '{text}'({rect:?})가 셀({neg_left_rect:?}) 안에 포함되어야 함"
        );
    }

    // 3) 혼합 TAC 그림 + TAC 도형(I1): [표 3] 둘째 그림을 같은 크기의 TAC <hp:rect>로 교체.
    //    도형도 unstored_tac_rows/tops를 소비해 2번째 줄(leading 8px 아래)에 놓이고 셀 안에 포함되어야 한다.
    let tac_rect_xml = concat!(
        r#"<hp:rect id="4003" zOrder="5" numberingType="PICTURE" textWrap="TOP_AND_BOTTOM" textFlow="BOTH_SIDES" lock="0" dropcapstyle="None" href="" groupLevel="0" instid="104003" ratio="0">"#,
        r#"<hp:offset x="0" y="0"/><hp:orgSz width="8400" height="4200"/><hp:curSz width="8400" height="4200"/>"#,
        r#"<hp:flip horizontal="0" vertical="0"/><hp:rotationInfo angle="0" centerX="4200" centerY="2100" rotateimage="1"/>"#,
        r#"<hp:renderingInfo><hc:transMatrix e1="1" e2="0" e3="0" e4="0" e5="1" e6="0"/><hc:scaMatrix e1="1" e2="0" e3="0" e4="0" e5="1" e6="0"/><hc:rotMatrix e1="1" e2="0" e3="0" e4="0" e5="1" e6="0"/></hp:renderingInfo>"#,
        r##"<hp:lineShape color="#1F4E79" width="32" style="SOLID" endCap="FLAT" headStyle="NORMAL" tailStyle="NORMAL" headfill="1" tailfill="1" headSz="SMALL_SMALL" tailSz="SMALL_SMALL" outlineStyle="NORMAL" alpha="0"/>"##,
        r##"<hc:fillBrush><hc:winBrush faceColor="#D9E8F7" hatchColor="#000000" alpha="0"/></hc:fillBrush>"##,
        r##"<hp:shadow type="NONE" color="#B2B2B2" offsetX="0" offsetY="0" alpha="0"/>"##,
        r#"<hp:pt0 x="0" y="0"/><hp:pt1 x="8400" y="0"/><hp:pt2 x="8400" y="4200"/><hp:pt3 x="0" y="4200"/>"#,
        r#"<hp:sz width="8400" widthRelTo="ABSOLUTE" height="4200" heightRelTo="ABSOLUTE" protect="0"/>"#,
        r#"<hp:pos treatAsChar="1" affectLSpacing="0" flowWithText="1" allowOverlap="0" holdAnchorAndSO="0" vertRelTo="PARA" horzRelTo="COLUMN" vertAlign="TOP" horzAlign="LEFT" vertOffset="0" horzOffset="0"/>"#,
        r#"<hp:outMargin left="0" right="0" top="0" bottom="0"/></hp:rect>"#
    );
    let mixed_shape_bytes = mutate_hwpx_xml(
        &base_bytes,
        |h| h,
        |s| {
            let start = s.find(r#"<hp:pic id="4003""#).expect("pic 4003 start");
            let end_rel = s[start..].find("</hp:pic>").expect("pic 4003 end");
            let end = start + end_rel + "</hp:pic>".len();
            format!("{}{}{}", &s[..start], tac_rect_xml, &s[end..])
        },
    );
    let mixed_core = DocumentCore::from_bytes(&mixed_shape_bytes).expect("open mixed-shape");
    assert_eq!(mixed_core.page_count(), 1, "mixed-shape: 1쪽");
    let mixed_tree = mixed_core.build_page_render_tree(0).expect("mixed tree");
    let mut mixed_tables = Vec::new();
    collect_tables(&mixed_tree.root, &mut mixed_tables);
    let mixed_t3 = mixed_tables[1..]
        .iter()
        .copied()
        .find(|t| table_normalized_text(t).contains("[표3]"))
        .expect("mixed tbl3");
    let (_, mixed_left_rect, mixed_left_cell) = find_cell(mixed_t3, 0, 0, "mixed-shape", "[표 3]");
    let mut mixed_imgs = Vec::new();
    let mut mixed_rects = Vec::new();
    collect_direct_images(mixed_left_cell, &mut mixed_imgs);
    collect_direct_rectangles(mixed_left_cell, &mut mixed_rects);
    assert_eq!(mixed_imgs.len(), 1, "mixed-shape: 그림 1장");
    assert_eq!(mixed_rects.len(), 1, "mixed-shape: TAC 도형 1개");
    let pic_r = mixed_imgs[0];
    let shape_r = mixed_rects[0];
    let mixed_gap = shape_r.y - pic_r.bottom();
    assert!(
        (mixed_gap - 8.0).abs() <= TOL_PX,
        "mixed-shape: TAC 도형이 둘째 줄(leading≈8px 아래)로 감겨야 함 (실제 {mixed_gap:.2}px)"
    );
    assert!(
        mixed_left_rect.contains(pic_r, TOL_PX) && mixed_left_rect.contains(shape_r, TOL_PX),
        "mixed-shape: 그림({pic_r:?})과 도형({shape_r:?}) 모두 왼쪽 셀({mixed_left_rect:?}) 안에 포함되어야 함"
    );

    // 4) 분할 표(partial table, I2·I5): 블록 `pageBreak="CELL"`(`treatAsChar="0"`) 표가 1→2쪽으로
    //    행 분할되어 `table_partial` 경로(`page_fragment = true`)로 그려질 때, 가운데 정렬에서도
    //    첫 줄·둘째 줄 정렬이 일치하고, 전체 페이지에 걸쳐 그림·본문이 누락·중복 없이 보존되어야 한다.
    let split_bytes = mutate_hwpx_xml(
        &base_bytes,
        |h| {
            h.replacen(
                r#"<hh:align horizontal="JUSTIFY" vertical="BASELINE"/>"#,
                r#"<hh:align horizontal="CENTER" vertical="BASELINE"/>"#,
                1,
            )
        },
        |s| {
            let p3020_start = s.find(r#"<hp:p id="3020""#).expect("p 3020");
            let p3021_end = s[p3020_start..]
                .find(r#"후속 문단</hp:t></hp:run></hp:p>"#)
                .expect("p 3021 end");
            let wrapped_cell_paras =
                &s[p3020_start..p3020_start + p3021_end + "후속 문단</hp:t></hp:run></hp:p>".len()];
            let filler_paras: String = (0..48)
                .map(|i| {
                    format!(
                        r#"<hp:p id="{}" paraPrIDRef="0" styleIDRef="0" pageBreak="0" columnBreak="0" merged="0"><hp:run charPrIDRef="0"><hp:t>분할 유도 줄 {i}</hp:t></hp:run></hp:p>"#,
                        8300 + i
                    )
                })
                .collect();
            let split_tbl = format!(
                concat!(
                    r#"<hp:p id="8001" paraPrIDRef="0" styleIDRef="0" pageBreak="0" columnBreak="0" merged="0"><hp:run charPrIDRef="0">"#,
                    r#"<hp:tbl id="8100" zOrder="1" numberingType="TABLE" textWrap="TOP_AND_BOTTOM" textFlow="BOTH_SIDES" lock="0" dropcapstyle="None" pageBreak="CELL" repeatHeader="0" rowCnt="1" colCnt="1" cellSpacing="0" borderFillIDRef="3" noAdjust="0">"#,
                    r#"<hp:sz width="13000" widthRelTo="ABSOLUTE" height="4000" heightRelTo="ABSOLUTE" protect="0"/>"#,
                    r#"<hp:pos treatAsChar="0" affectLSpacing="0" flowWithText="1" allowOverlap="0" holdAnchorAndSO="0" vertRelTo="PARA" horzRelTo="COLUMN" vertAlign="TOP" horzAlign="LEFT" vertOffset="0" horzOffset="0"/>"#,
                    r#"<hp:outMargin left="0" right="0" top="0" bottom="0"/><hp:inMargin left="510" right="510" top="141" bottom="141"/>"#,
                    r#"<hp:tr><hp:tc name="" header="0" hasMargin="0" protect="0" editable="0" dirty="0" borderFillIDRef="3">"#,
                    r#"<hp:subList id="8201" textDirection="HORIZONTAL" lineWrap="BREAK" vertAlign="TOP" linkListIDRef="0" linkListNextIDRef="0" textWidth="0" textHeight="0" hasTextRef="0" hasNumRef="0">"#,
                    "{}{}",
                    r#"</hp:subList><hp:cellAddr colAddr="0" rowAddr="0"/><hp:cellSpan colSpan="1" rowSpan="1"/><hp:cellSz width="13000" height="4000"/><hp:cellMargin left="510" right="510" top="141" bottom="141"/></hp:tc></hp:tr>"#,
                    r#"</hp:tbl><hp:t/></hp:run></hp:p>"#
                ),
                filler_paras, wrapped_cell_paras
            );
            let outer_start = s.find(r#"<hp:p id="1002""#).expect("p 1002");
            let doc_end_start = s.find(r#"<hp:p id="1005""#).expect("p 1005");
            format!("{}{}{}", &s[..outer_start], split_tbl, &s[doc_end_start..])
        },
    );
    let split_core = DocumentCore::from_bytes(&split_bytes).expect("open split-table");
    assert_eq!(
        split_core.page_count(),
        2,
        "split-table: 불필요한 빈 페이지 없이 정확히 2쪽이어야 함 (실제 {})",
        split_core.page_count()
    );
    let mut total_split_images = 0usize;
    let mut split_cell_text_all = String::new();
    let mut split_doc_end_pages = Vec::new();
    let mut found_partial_wrapped = false;
    let last_split_page = split_core.page_count() - 1;
    for page in 0..split_core.page_count() {
        let tree = split_core.build_page_render_tree(page).expect("split page");
        let mut tables = Vec::new();
        collect_tables(&tree.root, &mut tables);
        let mut page_has_content = false;
        let mut top_runs = Vec::new();
        collect_direct_text_runs(&tree.root, &mut top_runs);
        let max_tbl_bottom = tables
            .iter()
            .map(|t| Rect::from_node(t).bottom())
            .fold(0.0f64, f64::max);
        if !top_runs.is_empty() {
            page_has_content = true;
            let top_norm = joined_normalized_text(&top_runs);
            let occurrences = top_norm.matches(DOC_END_NORM).count();
            for _ in 0..occurrences {
                split_doc_end_pages.push(page);
            }
            if page == last_split_page {
                let below_tbl: Vec<(String, Rect)> = top_runs
                    .iter()
                    .filter(|(_, r)| r.y >= max_tbl_bottom - 0.5)
                    .cloned()
                    .collect();
                assert_eq!(
                    joined_normalized_text(&below_tbl),
                    DOC_END_NORM,
                    "split-table: [문서 끝] 문단이 마지막 쪽 표 아래에 정확히 한 번 배치되어야 함"
                );
            }
        }
        for tbl in tables {
            for (tc, cell_rect, cell_node) in direct_cells(tbl) {
                let mut runs = Vec::new();
                collect_direct_text_runs(cell_node, &mut runs);
                if !runs.is_empty() {
                    page_has_content = true;
                    split_cell_text_all.push_str(&joined_normalized_text(&runs));
                }
                let mut imgs = Vec::new();
                collect_direct_images(cell_node, &mut imgs);
                total_split_images += imgs.len();
                if !imgs.is_empty() {
                    page_has_content = true;
                }
                if imgs.len() == 2 {
                    imgs.sort_by(|a, b| a.y.total_cmp(&b.y).then(a.x.total_cmp(&b.x)));
                    assert!(
                        tc.page_fragment,
                        "split-table: 분할 표 경로(page_fragment=true)로 그려져야 함"
                    );
                    let gap = imgs[1].y - imgs[0].bottom();
                    assert!(
                        (gap - 8.0).abs() <= TOL_PX,
                        "split-table: partial 표 경로의 줄바꿈 그림 간격도 약 8.0px여야 함 (실제 {gap:.2}px)"
                    );
                    // CENTER 정렬에서 첫 줄과 둘째 줄의 같은 폭 그림은 같은 x에 정렬되어야 한다(I2).
                    assert!(
                        (imgs[0].x - imgs[1].x).abs() <= TOL_PX,
                        "split-table: CENTER 정렬 시 1·2줄 그림 x가 일치해야 함: img0={:.2}, img1={:.2}",
                        imgs[0].x,
                        imgs[1].x
                    );
                    assert!(
                        imgs[0].x > cell_rect.x + 15.0,
                        "split-table: CENTER 정렬 시 첫 줄 그림도 가운데로 이동해야 함: cell_x={:.2}, img0_x={:.2}",
                        cell_rect.x,
                        imgs[0].x
                    );
                    assert!(
                        cell_rect.contains(imgs[0], TOL_PX) && cell_rect.contains(imgs[1], TOL_PX),
                        "split-table: partial 표 경로의 두 그림({imgs:?})이 셀({cell_rect:?}) 안에 포함되어야 함"
                    );
                    let tail_runs: Vec<(String, Rect)> = runs
                        .iter()
                        .filter(|(_, r)| r.y >= imgs[1].bottom() - 0.5)
                        .cloned()
                        .collect();
                    assert_eq!(
                        joined_normalized_text(&tail_runs),
                        T3_LEFT_TEXT_NORM,
                        "split-table: 분할 셀에서 둘째 그림 아래 후속 문단이 온전히 배치되어야 함"
                    );
                    found_partial_wrapped = true;
                }
            }
        }
        assert!(page_has_content, "split-table: 페이지 {page}가 비어 있음");
    }
    assert!(
        found_partial_wrapped,
        "split-table: partial 표 경로에서 2줄 감긴 그림 칸을 찾지 못함"
    );
    assert_eq!(
        total_split_images, 2,
        "split-table: 전 페이지 합산 그림은 정확히 2장(중복·누락 없음)이어야 함"
    );
    let expected_split_cell_text: String = (0..48)
        .map(|i| format!("분할유도줄{i}"))
        .collect::<String>()
        + T3_LEFT_TEXT_NORM;
    assert_eq!(
        split_cell_text_all, expected_split_cell_text,
        "split-table: 48개 선행 줄과 후속 문단이 전 페이지에 걸쳐 누락·중복 없이 순서대로 보존되어야 함"
    );
    assert_eq!(
        split_doc_end_pages,
        vec![last_split_page],
        "split-table: [문서 끝] 본문 문단이 마지막 쪽에만 정확히 한 번 출현해야 함"
    );

    // 5) 그림 바깥 여백(outMargin, I4) 및 비점유 메타데이터(Bookmark, I1) 대조군:
    //    같은 줄 두 그림에 좌우 300HU(4px)·상하 150HU(2px) 여백을 부여하면 잉크 원점과
    //    그림 사이 간격(300+300HU=8px)이 점유 폭과 일치해야 하고, Bookmark가 함께 있어도
    //    2줄 줄바꿈이 유지되어야 한다.
    let margin_bytes = mutate_hwpx_xml(
        &base_bytes,
        |h| h,
        |s| {
            let widened = s
                .replacen(
                    r#"<hp:cellSz width="13000" height="4000"/>"#,
                    r#"<hp:cellSz width="22000" height="4000"/>"#,
                    1,
                )
                .replace(
                    r#"<hp:cellSz width="23000" height="2000"/>"#,
                    r#"<hp:cellSz width="14000" height="2000"/>"#,
                );
            let p3020_start = widened.find(r#"<hp:p id="3020""#).expect("margin p3020");
            let p3020_end = widened[p3020_start..]
                .find("</hp:p>")
                .expect("margin p3020 end")
                + p3020_start
                + "</hp:p>".len();
            let p3020_with_margin = widened[p3020_start..p3020_end].replace(
                r#"<hp:outMargin left="0" right="0" top="0" bottom="0"/>"#,
                r#"<hp:outMargin left="300" right="300" top="150" bottom="150"/>"#,
            );
            format!(
                "{}{}{}",
                &widened[..p3020_start],
                p3020_with_margin,
                &widened[p3020_end..]
            )
        },
    );
    let margin_core = DocumentCore::from_bytes(&margin_bytes).expect("open outMargin");
    let margin_tree = margin_core.build_page_render_tree(0).expect("margin tree");
    let mut margin_tables = Vec::new();
    collect_tables(&margin_tree.root, &mut margin_tables);
    let margin_t3 = margin_tables[1..]
        .iter()
        .copied()
        .find(|t| table_normalized_text(t).contains("[표3]"))
        .expect("margin tbl3");
    let (_, margin_left_rect, margin_left_cell) = find_cell(margin_t3, 0, 0, "outMargin", "[표 3]");
    let mut margin_imgs = Vec::new();
    collect_direct_images(margin_left_cell, &mut margin_imgs);
    assert_eq!(margin_imgs.len(), 2, "outMargin: 그림 2장");
    margin_imgs.sort_by(|a, b| a.x.total_cmp(&b.x));
    let inter_margin_gap = margin_imgs[1].x - margin_imgs[0].right();
    assert!(
        (inter_margin_gap - 8.0).abs() <= TOL_PX,
        "outMargin: 두 그림 사이 좌우 여백 합(300+300HU=8px)이 잉크 배치에 반영되어야 함 (실제 {inter_margin_gap:.2}px)"
    );
    assert!(
        margin_left_rect.contains(margin_imgs[0], TOL_PX)
            && margin_left_rect.contains(margin_imgs[1], TOL_PX),
        "outMargin: 두 그림이 셀 안에 포함되어야 함"
    );

    let bookmark_bytes = mutate_hwpx_xml(
        &base_bytes,
        |h| h,
        |s| {
            let p3020_start = s.find(r#"<hp:p id="3020""#).expect("bm p3020");
            let insert_at = s[p3020_start..]
                .find(r#"<hp:run charPrIDRef="0">"#)
                .expect("bm run")
                + p3020_start;
            let bm_run = r#"<hp:run charPrIDRef="0"><hp:ctrl><hp:bookmark name="bm_10774"/></hp:ctrl></hp:run>"#;
            format!("{}{}{}", &s[..insert_at], bm_run, &s[insert_at..])
        },
    );
    let bm_core = DocumentCore::from_bytes(&bookmark_bytes).expect("open bookmark");
    assert_layout_relations(&bm_core, "bookmark-sibling");
}
