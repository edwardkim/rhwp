//! 관계형·고정형 검사. 중첩 표의 여백·높이와 그림의 세로 정렬 및 전체 5쪽.
//! 재검증 2026-12-28T12:22:42+09:00. 직전 파일 커밋 c1bb2117b7 (2026-12-22T16:41:05+00:00).
//! 통합본 b8507951a5f에서 한컴 2020 Print와 비교했다. 2022 호환, PDFium 96 DPI,
//! 색 경계 보정 전 2px 실루엣의 전쪽 최저 일치율이다. 아래 단독 수정본과 구분한다.
//! institution-090 5쪽 · Native 97.69054%, fresh WASM 97.69558%.
//! 입력 HWPX 원본의 결과다. 파생 입력의 검사는 아래의 관계 검사를 참조한다.
//! 원문 TSV와 비교 이미지는 다음 링크에 있다.
//! https://github.com/seo-rii/rhwp/tree/1461869c508dfffafddd7ef65df3a2b2205454df/mydocs/pr/assets/issue_536/review-20261228/layout
//!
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
//! 그림 앞뒤 줄 검사 추가 2026-12-23T01:40:00+09:00. 직전 파일 변경 2026-12-23T00:37:50+09:00 (34c88bf208446eecd7697bdf88351dcc9672a8e9).
//! 위 인쇄 점수는 원본에 해당한다. 추가 검사는 그림 앞뒤 빈 줄에 글자를 넣은 파생 입력의 표 높이와
//! 글줄 위치를 원본과 대조하는 관계형이며, 그 입력의 한컴 출력과 일치한다는 증거가 아니다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::model::{control::Control, paragraph::Paragraph, table::Table};
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};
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

fn fixture_bytes() -> Vec<u8> {
    std::fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/institution-rendering/moe-admissions-prediction-2026.hwpx"
    ))
    .unwrap()
}

fn load(bytes: &[u8]) -> DocumentCore {
    let mut core = DocumentCore::from_bytes(bytes).unwrap();
    core.set_hangul2024_compat(false);
    core
}

/// 3쪽 표에서 안쪽 표를 담는 칸과, 안쪽 표에서 그림을 담은 마지막 행.
const HOST_ROW: u16 = 2;
const PICTURE_ROW: u16 = 2;
/// 저장 줄의 간격과 글자 크기로 다시 잰 간격은 줄마다 2 HU 차이다. 그림 앞뒤 두 간격에
/// 위 검사의 안쪽 표 높이 허용 오차(3 HU)를 더한 값이다.
const REMEASURED_GAPS_HU: i32 = 2 * 2 + 3;

fn third_page_inner_table(core: &DocumentCore) -> &Table {
    let outer = source_table(&core.document().sections[1].paragraphs[0]);
    let host = outer.cells.iter().find(|c| c.row == HOST_ROW).unwrap();
    source_table(&host.paragraphs[0])
}

struct ThirdPage {
    outer: BoundingBox,
    host_cell: BoundingBox,
    inner: BoundingBox,
    /// 그림 칸의 상자와 그 안의 글줄 상자들.
    picture_cells: Vec<(BoundingBox, Vec<BoundingBox>)>,
}

fn third_page(core: &DocumentCore) -> ThirdPage {
    let tree = core.build_page_render_tree(2).unwrap();
    let body = tree
        .root
        .children
        .iter()
        .find(|n| matches!(n.node_type, RenderNodeType::Body { .. }))
        .unwrap();
    let column = body
        .children
        .iter()
        .find(|n| matches!(n.node_type, RenderNodeType::Column(_)))
        .unwrap();
    let outer = only_table(column);
    let host_cell = outer
        .children
        .iter()
        .find(|n| matches!(&n.node_type, RenderNodeType::TableCell(c) if c.row == HOST_ROW))
        .expect("안쪽 표를 담는 셀");
    let inner = only_table(host_cell);
    let picture_cells = inner
        .children
        .iter()
        .filter(|n| matches!(&n.node_type, RenderNodeType::TableCell(c) if c.row == PICTURE_ROW))
        .map(|cell| {
            let lines = cell
                .children
                .iter()
                .filter(|n| matches!(n.node_type, RenderNodeType::TextLine(_)))
                .map(|line| line.bbox)
                .collect();
            (cell.bbox, lines)
        })
        .collect();
    ThirdPage {
        outer: outer.bbox,
        host_cell: host_cell.bbox,
        inner: inner.bbox,
        picture_cells,
    }
}

/// 안쪽 표는 바깥 칸 안에서 제 높이를 지키고, 그림 앞뒤 줄은 그림 칸 안에서 끝난다.
fn assert_picture_lines_fit(page: &ThirdPage, inner_height: i32, case: &str) {
    let hu = |px| px_to_hwpunit(px, DEFAULT_DPI);
    let bottom = |b: &BoundingBox| b.y + b.height;
    assert!(
        bottom(&page.inner) <= bottom(&page.host_cell),
        "{case}: 안쪽 표가 바깥 칸을 넘었다"
    );
    let height = hu(page.inner.height);
    assert!(
        (height - inner_height).abs() <= REMEASURED_GAPS_HU,
        "{case}: 안쪽 표 높이 {height} HU, 원본 {inner_height} HU"
    );
    assert_eq!(page.picture_cells.len(), 2);
    for (cell, lines) in &page.picture_cells {
        assert_eq!(lines.len(), 3, "{case}: 그림 줄과 앞뒤 줄");
        for line in lines {
            let excess = hu(bottom(line) - bottom(cell));
            assert!(
                excess <= REMEASURED_GAPS_HU,
                "{case}: 그림 앞뒤 줄이 칸 아래로 {excess} HU 넘었다"
            );
        }
    }
}

/// 그림 문단의 앞(`above`) 또는 뒤 빈 문단에 글자를 넣은 원본을 만든다.
/// 저장 줄과 그림은 그대로 두고 글자만 넣는다.
fn with_captions(bytes: &[u8], picture_heights: &[u32], above: bool) -> Vec<u8> {
    use std::io::{Cursor, Read, Write};

    let mut source = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
    let mut output = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for index in 0..source.len() {
        let mut entry = source.by_index(index).unwrap();
        let name = entry.name().unwrap().into_owned();
        let options =
            zip::write::SimpleFileOptions::default().compression_method(entry.compression());
        output.start_file(&name, options).unwrap();
        let mut content = Vec::new();
        entry.read_to_end(&mut content).unwrap();
        if name == "Contents/section1.xml" {
            let mut xml = String::from_utf8(content).unwrap();
            for height in picture_heights {
                let picture = xml.find(&format!("height=\"{height}\"")).unwrap();
                let run = if above {
                    let paragraph = xml[..picture].rfind("<hp:p ").unwrap();
                    xml[..paragraph].rfind("<hp:run ").unwrap()
                } else {
                    let paragraph = picture + xml[picture..].find("<hp:p ").unwrap();
                    paragraph + xml[paragraph..].find("<hp:run ").unwrap()
                };
                let close = run + xml[run..].find("/>").unwrap();
                assert!(!xml[run..close].contains('>'), "빈 줄의 글자 묶음");
                xml.replace_range(close..close + 2, "><hp:t>그림 설명</hp:t></hp:run>");
            }
            content = xml.into_bytes();
        }
        output.write_all(&content).unwrap();
    }
    output.finish().unwrap().into_inner()
}

/// 저장 줄 없는 그림의 앞뒤 줄에 글자가 있어도 행은 그 줄까지 담아야 한다. 그림 바닥만
/// 재면 바깥 표가 안쪽 표보다 낮아져 그림 설명이 칸 아래에서 잘린다.
#[test]
fn captions_around_unstored_inline_pictures_stay_inside_their_cells() {
    let bytes = fixture_bytes();
    let core = load(&bytes);
    let inner = third_page_inner_table(&core);
    let inner_height = inner.common.height as i32;
    let picture_heights: Vec<u32> = inner
        .cells
        .iter()
        .filter(|c| c.row == PICTURE_ROW)
        .map(|c| match c.paragraphs[1].controls.as_slice() {
            [Control::Picture(picture)] => {
                assert!(picture.common.treat_as_char);
                picture.common.height
            }
            _ => panic!("가운데 문단은 글자처럼 취급한 그림 하나여야 한다"),
        })
        .collect();
    assert_eq!(picture_heights.len(), 2);

    let blank = third_page(&core);
    assert_picture_lines_fit(&blank, inner_height, "빈 줄");
    for above in [true, false] {
        let case = if above { "앞 설명" } else { "뒤 설명" };
        let edited = load(&with_captions(&bytes, &picture_heights, above));
        let row = third_page_inner_table(&edited)
            .cells
            .iter()
            .filter(|c| c.row == PICTURE_ROW);
        for cell in row {
            let caption = &cell.paragraphs[if above { 0 } else { 2 }];
            assert_eq!(caption.text, "그림 설명");
            assert!(cell.paragraphs[1].line_segs.is_empty());
        }
        let page = third_page(&edited);
        assert_picture_lines_fit(&page, inner_height, case);
        // 설명은 빈 줄이 있던 저장 줄에 들어가므로 표 높이도 그대로다.
        let lost = px_to_hwpunit(blank.outer.height - page.outer.height, DEFAULT_DPI);
        assert!(
            lost.abs() <= REMEASURED_GAPS_HU,
            "{case}: 바깥 표 높이가 {lost} HU 달라졌다"
        );
    }
}

/// 그림 앞 빈 줄에 글자 하나를 넣어도 줄 수와 그림은 그대로다. 편집한 칸이라고 그림의
/// 전진을 버리면 바깥 표가 줄어 안쪽 표의 마지막 줄이 칸을 넘는다.
#[test]
fn typing_above_unstored_inline_picture_keeps_the_table_height() {
    let mut core = load(&fixture_bytes());
    let before = third_page(&core);
    let inner_height = third_page_inner_table(&core).common.height as i32;

    let table_control = |para: &Paragraph| {
        para.controls
            .iter()
            .position(|control| matches!(control, Control::Table(_)))
            .unwrap()
    };
    let outer_host = &core.document().sections[1].paragraphs[0];
    let outer_control = table_control(outer_host);
    let outer = source_table(outer_host);
    let outer_cell = outer.cells.iter().position(|c| c.row == HOST_ROW).unwrap();
    let inner_control = table_control(&outer.cells[outer_cell].paragraphs[0]);
    let picture_cell = third_page_inner_table(&core)
        .cells
        .iter()
        .position(|c| c.row == PICTURE_ROW && c.col == 0)
        .unwrap();
    core.insert_text_in_cell_by_path(
        1,
        0,
        &[
            (outer_control, outer_cell, 0),
            (inner_control, picture_cell, 0),
        ],
        0,
        "가",
    )
    .unwrap();
    assert_eq!(
        third_page_inner_table(&core).cells[picture_cell].paragraphs[0].text,
        "가"
    );

    let after = third_page(&core);
    assert_picture_lines_fit(&after, inner_height, "앞 줄 입력");
    let lost = px_to_hwpunit(before.outer.height - after.outer.height, DEFAULT_DPI);
    assert!(
        lost <= REMEASURED_GAPS_HU,
        "글자 하나로 바깥 표가 {lost} HU 줄었다"
    );
}
