//! 고정형·관계형 저장·조판 회귀. 편집하지 않은 표의 저장 높이와 쪽수, 표 시작 위치, 워드 호환 문서의
//! 칸 높이·줄 상자·기준선을 검사한다.
//! 주석 갱신 2026-12-25 11:38 KST. 쪽수와 저장 높이는 한글 2020 인쇄본과 원본 저장값이고, 줄 높이와
//! 기준선은 원본 줄 정보다. 절대 화면 좌표는 고정하지 않고 칸·앞줄과의 거리만 검사한다.
//! 측정 2026-12-25, 96 DPI, 색상 경계 보정 전 2px 실루엣(`silhouette_raw_match_percent`), 한글 2020
//! Print PDF `pdf/docs1271/<문서>-2020.pdf`와 전쪽 대조(Native / fresh WASM):
//! - 20618283 전체 2쪽: 1쪽 99.67% / 99.68%, 2쪽 99.61% / 99.45%
//! - 22012409 전체 1쪽: 99.17% / 99.10%
//! - 3106121 전체 1쪽: 100.00% / 99.96%
//! - 3211645 전체 1쪽: 100.00% / 100.00%
//! - `pdf/docs1290/`의 22012403 전체 1쪽: 2020 95.01% / 95.05%, 2024 95.52% / 95.80%
//! - `pdf/docs1290/`의 22012513 전체 1쪽: 2020 99.57% / 99.63%, 2024 99.68% / 99.69%
//!
//! 증거는 `mydocs/pr/assets/docs1271/`에 있다. `grow3-after.hwpx`로 만든 중첩 표는 저장 높이만
//! 검사하므로 시각 측정 대상이 아니다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::model::control::Control;
use rhwp::model::table::Table;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use rhwp::DocumentCore;
use std::io::{Cursor, Read, Write};

/// 문서, 저장된 표 높이, 한글 2020 인쇄 쪽수.
const DOCUMENTS: [(&str, u32, u32); 4] = [
    ("20618283", 62_708, 2),
    ("22012409", 71_954, 1),
    ("3106121", 64_479, 1),
    ("3211645", 62_218, 1),
];

/// 칸 글이 넘쳐 한글이 표 높이를 11748로 적은 3행 표.
const GROWN: &[u8] = include_bytes!("../fixtures/hancom_table_grow/grow3-after.hwpx");

fn open(name: &str) -> DocumentCore {
    let bytes = std::fs::read(format!("samples/docs1271/{name}.hwpx")).unwrap();
    DocumentCore::from_bytes(&bytes).unwrap()
}

/// 본문에서 첫 표의 (문단, 컨트롤, 표).
fn first_table(core: &DocumentCore) -> (usize, usize, &Table) {
    core.document().sections[0]
        .paragraphs
        .iter()
        .enumerate()
        .find_map(|(pi, para)| {
            para.controls
                .iter()
                .enumerate()
                .find_map(|(ci, control)| match control {
                    Control::Table(table) => Some((pi, ci, table.as_ref())),
                    _ => None,
                })
        })
        .expect("본문 표")
}

fn page_texts(core: &DocumentCore) -> Vec<String> {
    (0..core.page_count())
        .map(|page| {
            core.extract_page_text_native(page)
                .unwrap()
                .split_whitespace()
                .collect()
        })
        .collect()
}

/// 한글 2020은 줄 정보가 있는 세 문서를 편집 없이 다시 저장해도 표 높이를 그대로 적는다. rhwp가
/// 열면서 다시 나눈 칸 줄은 편집이 아니므로 표 높이와 쪽 소속이 저장을 거듭해도 같아야 한다.
#[test]
fn docs1271_unedited_save_keeps_table_height_and_pages() {
    for (name, height, pages) in DOCUMENTS {
        let mut core = open(name);
        let texts = page_texts(&core);
        for round in 0..2 {
            assert_eq!(first_table(&core).2.common.height, height, "{name} {round}");
            assert_eq!(core.page_count(), pages, "{name} {round}");
            assert_eq!(page_texts(&core), texts, "{name} {round}");
            let hwp = core.export_hwp_with_adapter_snapshot().unwrap();
            let hwp = DocumentCore::from_bytes(&hwp).unwrap();
            assert_eq!(first_table(&hwp).2.common.height, height, "{name} HWP");
            assert_eq!(hwp.page_count(), pages, "{name} HWP");
            core = DocumentCore::from_bytes(&core.export_hwpx_native().unwrap()).unwrap();
        }
    }
}

/// 열 때 줄을 다시 나눈 표라도 이 세션에서 칸 글을 늘리면 늘어난 높이를 적는다.
#[test]
fn docs1271_edited_cell_still_grows_the_saved_height() {
    for (name, height, _) in DOCUMENTS {
        let mut core = open(name);
        let (pi, ci, table) = first_table(&core);
        let cell = table.cells.len() - 1;
        let text = "늘어난 내용 ".repeat(120);
        core.insert_text_in_cell_native(0, pi, ci, cell, 0, 0, &text)
            .unwrap();
        let saved = DocumentCore::from_bytes(&core.export_hwpx_native().unwrap()).unwrap();
        let grown = first_table(&saved).2.common.height;
        assert!(grown > height, "{name}: {height} -> {grown}");
    }
}

/// 칸 안의 표도 같다. 줄 정보가 없고 저장 높이가 행 합보다 작은 자식 표를 열어 그대로 저장하면
/// 높이를 지키고, 그 칸을 편집하면 늘어난 높이를 적는다.
#[test]
fn docs1271_nested_table_height_follows_only_edits() {
    const STALE: u32 = 8_502;
    let seed = DocumentCore::from_bytes(GROWN).unwrap();
    let ci = first_table(&seed).1;
    let mut model = seed.document().clone();
    let host = &mut model.sections[0].paragraphs[0];
    let Control::Table(mut child) = host.controls[ci].clone() else {
        unreachable!()
    };
    child.common.treat_as_char = true;
    child.common.height = STALE;
    for cell in &mut child.cells {
        for para in &mut cell.paragraphs {
            para.line_segs.clear();
        }
    }
    let mut parent = Table {
        row_count: 1,
        col_count: 1,
        cells: vec![rhwp::model::table::Cell {
            col_span: 1,
            row_span: 1,
            width: child.common.width,
            height: STALE,
            paragraphs: vec![rhwp::model::paragraph::Paragraph {
                char_count: 9,
                controls: vec![Control::Table(child.clone())],
                has_para_text: true,
                ..Default::default()
            }],
            ..Default::default()
        }],
        ..Default::default()
    };
    parent.common = child.common.clone();
    parent.common.instance_id = child.common.instance_id.wrapping_add(1);
    parent.rebuild_grid();
    host.controls[ci] = Control::Table(Box::new(parent));
    host.line_segs.clear();
    model.sections[0].raw_stream = None;
    let mut writer = DocumentCore::new_empty();
    writer.set_document(model);
    let source = writer.export_hwpx_native().unwrap();

    let nested = |bytes: &[u8]| {
        let core = DocumentCore::from_bytes(bytes).unwrap();
        let Control::Table(child) = &first_table(&core).2.cells[0].paragraphs[0].controls[0] else {
            panic!("자식 표")
        };
        child.common.height
    };
    assert_eq!(nested(&source), STALE, "입력");

    let mut core = DocumentCore::from_bytes(&source).unwrap();
    assert_eq!(nested(&core.export_hwpx_native().unwrap()), STALE, "무편집");
    let ci = first_table(&core).1;
    core.insert_text_in_cell_by_path(0, 0, &[(ci, 0, 0), (0, 1, 0)], 0, "더 적은 글")
        .unwrap();
    let grown = nested(&core.export_hwpx_native().unwrap());
    assert!(grown > STALE, "편집: {grown}");
}

/// 20618283의 표는 저장 높이(62708)만 보면 한 쪽에 들지만 행 합은 한 쪽을 넘는다. 한글 2020은
/// 제목 바로 아래에서 표를 시작해 "바) 재난수습 홍보반" 행 뒤에서 나눈다.
#[test]
fn docs1271_table_taller_than_a_page_starts_below_its_title() {
    let pages = page_texts(&open("20618283"));
    let [first, second] = pages.as_slice() else {
        panic!("쪽수 {}", pages.len())
    };
    let order: Vec<_> = ["1.편성기준", "구청장", "홍보담당관"]
        .iter()
        .map(|text| {
            first
                .find(text)
                .unwrap_or_else(|| panic!("1쪽 {text}: {first}"))
        })
        .collect();
    assert!(order.is_sorted(), "{order:?}");
    for text in ["생활안전과", "비고(근무방법)", "2.사회재난비상단계"] {
        assert!(second.contains(text), "2쪽 {text}: {second}");
        assert!(!first.contains(text), "1쪽에 {text}");
    }
    assert!(!second.contains("홍보담당관"));
}

fn section_xml(hwpx: &[u8]) -> String {
    let mut xml = String::new();
    zip::ZipArchive::new(Cursor::new(hwpx))
        .unwrap()
        .by_name("Contents/section0.xml")
        .unwrap()
        .read_to_string(&mut xml)
        .unwrap();
    xml
}

/// 한글이 저장한 정상 줄은 열 때 버리지 않는다. 상대크기 94% 글의 줄 높이는 기준 크기 그대로이고,
/// 워드 호환 문서의 줄 높이는 글꼴 테두리라 글자 크기보다 크다. 둘 다 옛 글자 크기의 흔적이 아니다.
#[test]
fn docs1271_valid_stored_cell_lines_survive_opening() {
    for name in ["22012409", "3106121", "3211645"] {
        let source = std::fs::read(format!("samples/docs1271/{name}.hwpx")).unwrap();
        let saved = open(name).export_hwpx_native().unwrap();
        let count = |bytes: &[u8]| section_xml(bytes).matches("<hp:linesegarray>").count();
        assert_eq!(count(&saved), count(&source), "{name}");
    }
}

/// 첫 쪽에서 `text`를 담은 가장 안쪽 칸의 높이와, 그 글줄이 칸 안에 있는지.
fn cell_of(node: &RenderNode, text: &str) -> Option<(f64, bool)> {
    if let Some(found) = node.children.iter().find_map(|child| cell_of(child, text)) {
        return Some(found);
    }
    if !matches!(node.node_type, RenderNodeType::TableCell(_)) {
        return None;
    }
    let line = node.children.iter().find(|line| {
        matches!(line.node_type, RenderNodeType::TextLine(_)) && line_text(line).contains(text)
    })?;
    let bottom = node.bbox.y + node.bbox.height;
    Some((
        node.bbox.height,
        line.bbox.y + line.bbox.height <= bottom + 0.5,
    ))
}

fn line_text(node: &RenderNode) -> String {
    let own = match &node.node_type {
        RenderNodeType::TextRun(run) => run.text.clone(),
        _ => String::new(),
    };
    node.children.iter().map(line_text).fold(own, |a, b| a + &b)
}

/// 22012409는 MS 워드 호환 문서다. 한글 2020은 이런 문서의 칸 높이에 마지막 줄의 줄 간격
/// (-312)을 넣고, 같은 문서의 호환 대상만 한글로 바꾸면 넣지 않는다(인쇄 행 1536/1848 HU).
#[test]
fn docs1271_word_compatible_rows_include_the_last_line_spacing() {
    let word = std::fs::read("samples/docs1271/22012409.hwpx").unwrap();
    let mut input = zip::ZipArchive::new(Cursor::new(&word)).unwrap();
    let mut output = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for index in 0..input.len() {
        let mut entry = input.by_index(index).unwrap();
        let name = entry.name().expect("HWPX ZIP 엔트리 이름").to_string();
        let mut data = Vec::new();
        entry.read_to_end(&mut data).unwrap();
        if name == "Contents/header.xml" {
            let xml = String::from_utf8(data).unwrap();
            assert_eq!(xml.matches("targetProgram=\"MS_WORD\"").count(), 1);
            data = xml
                .replace("targetProgram=\"MS_WORD\"", "targetProgram=\"HWP201X\"")
                .into_bytes();
        }
        output
            .start_file(name, zip::write::SimpleFileOptions::default())
            .unwrap();
        output.write_all(&data).unwrap();
    }
    let hangul = output.finish().unwrap().into_inner();

    let row = |bytes: &[u8]| {
        let core = DocumentCore::from_bytes(bytes).unwrap();
        (0..core.page_count())
            .find_map(|page| {
                cell_of(
                    &core.build_page_render_tree(page).unwrap().root,
                    "인수․합병사유",
                )
            })
            .expect("인수․합병사유 칸")
            .0
    };
    let difference = (row(&hangul) - row(&word)) * 75.0;
    assert!((difference - 312.0).abs() < 2.0, "{difference}");

    let core = open("22012409");
    let page = core.build_page_render_tree(0).unwrap();
    let (_, inside) = cell_of(&page.root, "확보를 증명하는 서류").expect("마지막 줄");
    assert!(inside, "마지막 줄이 칸을 벗어난다");
}

/// 첫 쪽에서 `text`로 시작하는 글줄의 (위치, 높이 안 기준선). 단위는 HU.
fn line_of(node: &RenderNode, text: &str) -> Option<(f64, f64)> {
    if matches!(node.node_type, RenderNodeType::TextLine(_)) {
        let baseline = node.children.iter().find_map(|run| match &run.node_type {
            RenderNodeType::TextRun(run) => Some(run.baseline),
            _ => None,
        })?;
        return line_text(node)
            .trim_start()
            .starts_with(text)
            .then_some((node.bbox.y * 75.0, baseline * 75.0));
    }
    node.children.iter().find_map(|child| line_of(child, text))
}

/// 같은 워드 호환 원문에서 마지막 기호를 뺀 인쇄본과 원본의 시작점이 같다.
/// 가운데 정렬의 기준 폭만 바뀌며 원본의 닫는 괄호와 물결표는 그대로 그린다.
#[test]
fn docs1290_word_center_uses_the_text_before_the_last_punctuation() {
    fn line_extent(node: &RenderNode, suffix: &str) -> Option<(f64, f64)> {
        if matches!(node.node_type, RenderNodeType::TextLine(_))
            && line_text(node).trim_end().ends_with(suffix)
        {
            let mut runs = node.children.iter().filter(|run| {
                matches!(&run.node_type, RenderNodeType::TextRun(text) if !text.text.is_empty())
            });
            let first = runs.next()?;
            let last = runs.next_back().unwrap_or(first);
            return Some((first.bbox.x, last.bbox.x + last.bbox.width));
        }
        node.children
            .iter()
            .find_map(|child| line_extent(child, suffix))
    }

    let input = std::fs::read("samples/docs1290/22012403.hwpx").unwrap();
    let mut core = DocumentCore::from_bytes(&input).unwrap();
    let mut changed = core.document().clone();
    let paragraphs = &mut changed.sections[0].paragraphs;
    let title = paragraphs
        .iter_mut()
        .find(|p| p.text.ends_with("관련)"))
        .unwrap();
    title.delete_text_at(title.text.chars().count() - 1, 1);
    let table = paragraphs
        .iter_mut()
        .flat_map(|p| &mut p.controls)
        .find_map(|control| match control {
            Control::Table(table) => Some(table),
            _ => None,
        })
        .unwrap();
    for cell in &mut table.cells {
        for p in &mut cell.paragraphs {
            if p.text.ends_with(" ~") {
                p.delete_text_at(p.text.chars().count() - 2, 2);
            }
        }
    }
    let mut trimmed = DocumentCore::new_empty();
    trimmed.set_document(changed);
    for modern in [false, true] {
        core.set_hangul2024_compat(modern);
        trimmed.set_hangul2024_compat(modern);
        let original = core.build_page_render_tree(0).unwrap();
        let plain = trimmed.build_page_render_tree(0).unwrap();
        for (with, without) in [("관련)", "관련"), ("04 : 00 ~", "04 : 00")] {
            let (x, right) = line_extent(&original.root, with).expect(with);
            let (plain_x, plain_right) = line_extent(&plain.root, without).expect(without);
            assert!((x - plain_x).abs() < 0.1, "{with}: {x} {plain_x}");
            assert!(right > plain_right, "{with}: {right} {plain_right}");
        }
    }
}

/// 저장된 줄은 줄 간격 100%에서도, 워드 호환 문서에서도 저장된 상자와 기준선을 쓴다. 간격 0은
/// 어떤 줄 높이에서도 나오므로 1561을 글자 크기 1200으로 되돌릴 근거가 아니다.
#[test]
fn docs1271_stored_line_boxes_keep_their_height_and_baseline() {
    let core = open("22012409");
    let page = core.build_page_render_tree(0).unwrap();
    let near = |actual: f64, stored: f64| (actual - stored).abs() < 2.0;

    // 간격 100%: 줄 1561, 기준선 1211, 표의 안 여백 280.
    let (height, _) = cell_of(&page.root, "처리기간").expect("처리기간 칸");
    assert!(near(height * 75.0, 1561.0 + 280.0), "{height}");
    let (_, baseline) = line_of(&page.root, "처리기간").unwrap();
    assert!(near(baseline, 1211.0), "{baseline}");

    // 간격 80%: 기준선도 줄 상자와 같은 비율로 준다.
    let (_, baseline) = line_of(&page.root, "인수․합병사유").unwrap();
    assert!(near(baseline, 1211.0 * 0.8), "{baseline}");

    // 간격 110%: 같은 문단의 다음 줄은 1561 + 156 아래에 있다.
    let (first, _) = line_of(&page.root, "「전남광주통합특별시 농수산물").unwrap();
    let (second, _) = line_of(&page.root, "(도매시장법인·시장도매인").unwrap();
    assert!(near(second - first, 1717.0), "{first} {second}");
}

/// 워드 호환 문서의 칸은 줄 간격까지 채운 높이로 가운데를 맞춘다. 22012403의 칸은 줄 1691과 간격
/// 2196이 칸을 채우므로 가운데 맞춤이어도 글이 위 여백(141)에 붙는다. 본문 줄도 저장된 줄 높이로
/// 전진해, 22012513의 제목(1600)과 빈 줄 뒤에서 "확인자" 줄이 4160 아래에 온다.
#[test]
fn docs1271_word_compatible_lines_keep_their_stored_positions() {
    let sample = |name: &str| {
        let bytes = std::fs::read(format!("samples/docs1290/{name}.hwpx")).unwrap();
        let core = DocumentCore::from_bytes(&bytes).unwrap();
        core.build_page_render_tree(0).unwrap().root
    };
    fn cell_top(node: &RenderNode, text: &str) -> Option<f64> {
        node.children
            .iter()
            .find_map(|child| cell_top(child, text))
            .or_else(|| {
                (matches!(node.node_type, RenderNodeType::TableCell(_))
                    && line_text(node).contains(text))
                .then_some(node.bbox.y * 75.0)
            })
    }
    let page = sample("22012403");
    for text in ["경매개시 시각", "과일류", "채소류"] {
        let top = cell_top(&page, text).unwrap();
        let (line, _) = line_of(&page, text).unwrap();
        assert!((line - top - 141.0).abs() < 4.0, "{text}: {top} {line}");
    }
    let page = sample("22012513");
    let (title, _) = line_of(&page, "일 일").unwrap();
    let (next, _) = line_of(&page, "확인자").unwrap();
    assert!((next - title - 4160.0).abs() < 4.0, "{title} {next}");
}
