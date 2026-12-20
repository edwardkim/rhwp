//! 관계형·고정형: PDF 편집 우선 가져오기의 본문 위·아래 끝, 1단 단 정의 저장과 원본 쪽수.
//! 주석 갱신: 2026-12-04T17:42:09+09:00 (새 파일).
//! 측정일 2026-12-04, base `upstream/devel` `bf6a2bea11` + 이 파일과 함께 커밋한 src 변경(같은 작업 트리로 빌드).
//! 96 DPI, Native Skia/fresh WASM Canvas, `visual_sweep.py --silhouette-only`의
//! `silhouette_raw_match_percent`(색상 경계 보정 전 2px 내용 실루엣).
//! 입력: 아래 여섯 원본 PDF를 rhwp `import-pdf --layout editable`로 가져온 HWP. 각 1쪽.
//! 독립 기준 ① 그 HWP의 한/글 2024 Print(MCP `13.0.0.4225`, 각 1쪽),
//! ② 원본 PDF(`samples/issue7688/reference/*-2020.pdf`, 한/글 2020 출력, 각 1쪽).
//! 여섯 입력 모두 전체 1쪽, ①·② 모두 Native 100.00% / fresh WASM 100.00%(전쪽 최저 같음).
//! 수정 전(`bf6a2bea11`) 같은 가져오기는 rhwp 2쪽, 한/글 2024 Print 5쪽(글자마다 줄 바꿈)이었다.
//! 정식 증거: `mydocs/pr/assets/issue_8406/` 의 TSV·review PNG.
//! 쪽수 assertion(원본 1쪽)은 고정형, 본문 아래 끝·단 정의 bit·왕복 보존은 관계형이다.
//! 주석 갱신: 2026-12-04T22:44:40+09:00. 메인터너 보정의 단 간격 검사는 저장 필드 간 보존 관계를 확인한다.
//!
//! [#8406] 1쪽 원본이 편집 가져오기에서 2쪽이 되는 결함 세 갈래:
//! 1. 구역 첫 문단(구역·단 정의만 담은 기준 줄, 100HU)이 첫 쪽 첫 단 맨 위를 차지해 그 단의
//!    본문을 그만큼 밀었다. 아래 여백은 원본 글자 아래 끝으로 잡혀 있어 마지막 줄이 다음 쪽으로
//!    넘어갔다. 아래 끝을 계산할 때 그 밀린 높이를 더한다(위 여백은 그대로 — 단 맨 위 문단의 위
//!    간격은 적용되지 않아 위 여백을 올리면 기준 줄 없는 단·쪽이 함께 올라간다, #8220 7쪽).
//! 2. 한/글은 줄 바닥이 본문 아래 끝과 같은 줄을 다음 쪽으로 넘긴다(같은 저장본의 아래 여백만
//!    1HU 줄이면 한/글 2024 Print 1쪽). 본문 아래 끝은 가장 낮은 본문 줄 바닥보다 아래여야 한다.
//! 3. 1단 단 정의를 «너비 동일» bit(12) 없이 너비 동일 바이트 배치로 저장해, 한/글이 너비·간격
//!    쌍으로 읽고 단 너비를 0 으로 보아 글자 하나마다 줄을 바꿨다(같은 1쪽이 한/글 2024 Print
//!    5쪽). 한/글은 1단이어도 bit 12 가 꺼져 있으면 쌍으로 읽는다(한/글 2010 저장본
//!    `samples/issue5057/21484591-gimcheon-sewage-ordinance.hwp` 3구역의 1단 레코드가 쌍 배치).
#![cfg(feature = "pdf-import")]

use std::io::{Cursor, Read, Write};

use rhwp::model::control::Control;
use rhwp::model::page::ColumnDef;
use rhwp::parser::pdf::{PdfImportLayout, PdfImportOptions};
use rhwp::parser::{record::Record, tags::HWPTAG_CTRL_HEADER};
use rhwp::serializer::record_writer::write_records;
use rhwp::DocumentCore;

/// 한/글 2020 이 출력한 1쪽 원본들. 수정 전 편집 가져오기는 모두 2쪽이었다.
const SINGLE_PAGE_SOURCES: [&str; 6] = [
    "samples/issue7688/reference/short-2020.pdf",
    "samples/issue7688/reference/compound-2020.pdf",
    "samples/issue7688/reference/sizes-1-2020.pdf",
    "samples/issue7688/reference/sizes-2-2020.pdf",
    "samples/issue7688/reference/widths-2020.pdf",
    "samples/issue7688/reference/shape-group-2020.pdf",
];

fn import_editable(source: &str) -> DocumentCore {
    let bytes = std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(source))
        .unwrap_or_else(|e| panic!("{source}: {e}"));
    let options = PdfImportOptions {
        layout: PdfImportLayout::Editable,
        ..PdfImportOptions::default()
    };
    DocumentCore::from_pdf_bytes(&bytes, &options).unwrap_or_else(|e| panic!("{source}: {e:?}"))
}

#[test]
fn single_page_sources_keep_one_page_and_all_body_text() {
    for source in SINGLE_PAGE_SOURCES {
        let core = import_editable(source);
        assert_eq!(core.page_count(), 1, "{source}: 원본 PDF 는 1쪽");
    }
    // 내용 보존: short 원본의 오른쪽 설명 네 줄이 순서대로 본문 문단으로 남는다.
    let core = import_editable("samples/issue7688/reference/short-2020.pdf");
    let texts: Vec<String> = core.document().sections[0]
        .paragraphs
        .iter()
        .map(|p| p.text.trim().to_string())
        .filter(|t| !t.is_empty())
        .collect();
    assert_eq!(
        texts,
        [
            "item",
            "p a r a m e t e r array",
            "parameter set",
            "parameter set (sub set)"
        ],
        "본문 문단 순서·누락·중복"
    );
}

#[test]
fn body_rows_start_below_the_opener_and_end_above_the_body_bottom() {
    for source in SINGLE_PAGE_SOURCES {
        let core = import_editable(source);
        let section = &core.document().sections[0];
        let page = &section.section_def.page_def;
        let body_bottom = i64::from(page.height) - i64::from(page.margin_bottom);
        let top = i64::from(page.margin_top);
        let paragraphs = &section.paragraphs;
        // 구역 첫 문단은 텍스트 없는 기준 줄이고, 첫 본문 줄은 그 바로 아래에서 시작한다.
        let opener = &paragraphs[0];
        assert!(opener.text.is_empty(), "{source}: 구역 첫 문단은 기준 줄");
        let opener_row = &opener.line_segs[0];
        let first_body = paragraphs
            .iter()
            .skip(1)
            .find(|p| !p.text.trim().is_empty())
            .expect("본문 문단");
        assert_eq!(
            first_body.line_segs[0].vertical_pos,
            opener_row.vertical_pos + opener_row.line_height,
            "{source}: 첫 본문 줄은 기준 줄 바로 아래"
        );
        // 마지막 본문 줄 바닥은 본문 아래 끝보다 위에 있어야 한/글도 같은 쪽에 둔다.
        let last = paragraphs
            .iter()
            .rev()
            .find_map(|p| p.line_segs.last())
            .expect("마지막 줄");
        let last_bottom = top + i64::from(last.vertical_pos) + i64::from(last.line_height);
        assert!(
            last_bottom < body_bottom,
            "{source}: 마지막 줄 바닥 {last_bottom} HU 가 본문 아래 끝 {body_bottom} HU 보다 위여야 한다"
        );
    }
}

#[test]
fn saved_single_column_definition_marks_same_width() {
    let core = import_editable("samples/issue7688/reference/short-2020.pdf");
    let bytes = core.export_hwp_native().expect("HWP 저장");
    let reopened = DocumentCore::from_bytes(&bytes).expect("저장본 다시 열기");
    let column = reopened.document().sections[0]
        .paragraphs
        .iter()
        .flat_map(|p| p.controls.iter())
        .find_map(|c| match c {
            Control::ColumnDef(cd) => Some(cd.clone()),
            _ => None,
        })
        .expect("단 정의");
    assert_eq!(column.column_count, 1, "전제: 1단 원본");
    assert_ne!(
        column.raw_attr & (1 << 12),
        0,
        "1단 단 정의는 너비 동일 bit 와 너비 동일 바이트 배치를 함께 저장한다"
    );
    assert_eq!(reopened.page_count(), 1, "저장본을 다시 열어도 1쪽");
}

#[test]
fn single_column_pair_layout_round_trips() {
    // 한/글 2010 이 bit 12 를 끄고 너비·간격 쌍(w=32768, g=0)으로 저장한 1단 단 정의는 쌍으로
    // 읽어 같은 배치로 다시 쓴다. 쌍을 읽지 않으면 저장본은 bit 12 만 꺼진 너비 동일 배치가 된다.
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/issue5057/21484591-gimcheon-sewage-ordinance.hwp");
    let core = DocumentCore::from_bytes(&std::fs::read(path).unwrap()).unwrap();
    let pair_columns = |core: &DocumentCore| -> Vec<(u16, bool, Vec<i16>, u8)> {
        core.document()
            .sections
            .iter()
            .flat_map(|s| s.paragraphs.iter())
            .flat_map(|p| p.controls.iter())
            .filter_map(|c| match c {
                Control::ColumnDef(cd) if cd.column_count == 1 && !cd.same_width => Some((
                    cd.raw_attr,
                    cd.same_width,
                    cd.widths.clone(),
                    cd.separator_width,
                )),
                _ => None,
            })
            .collect()
    };
    let before = pair_columns(&core);
    assert_eq!(before.len(), 1, "전제: 3구역의 쌍 배치 1단 단 정의 하나");
    assert_eq!(before[0].2, vec![i16::MIN], "비례 너비 32768 (0x8000)");
    assert_eq!(before[0].3, 1, "쌍 뒤의 구분선 굵기 바이트");
    let reopened = DocumentCore::from_bytes(&core.export_hwp_native().unwrap()).unwrap();
    assert_eq!(
        pair_columns(&reopened),
        before,
        "저장 후에도 bit 12 와 쌍 배치 보존"
    );
}

fn first_column(core: &DocumentCore) -> &ColumnDef {
    core.document().sections[0]
        .paragraphs
        .iter()
        .flat_map(|paragraph| &paragraph.controls)
        .find_map(|control| match control {
            Control::ColumnDef(column) => Some(column),
            _ => None,
        })
        .expect("첫 구역의 단 정의")
}

#[test]
fn legacy_compact_single_column_preserves_spacing_after_edit_and_save() {
    let bytes =
        include_bytes!("../../mydocs/pr/assets/issue_8406/inputs/short-editable-before.hwp");
    let stream_path = "/BodyText/Section0";
    let mut container = cfb::CompoundFile::open(Cursor::new(bytes.to_vec())).unwrap();
    let mut compressed = Vec::new();
    container
        .open_stream(stream_path)
        .unwrap()
        .read_to_end(&mut compressed)
        .unwrap();
    let mut decoded = Vec::new();
    flate2::read::DeflateDecoder::new(compressed.as_slice())
        .read_to_end(&mut decoded)
        .unwrap();
    let mut records = Record::read_all(&decoded).unwrap();
    let column = records
        .iter_mut()
        .find(|record| record.tag_id == HWPTAG_CTRL_HEADER && record.data.starts_with(b"dloc"))
        .expect("이전 rhwp의 1단 정의");
    assert_eq!(
        column.data.len(),
        16,
        "컨트롤 ID 4바이트와 단 정의 12바이트"
    );
    assert_eq!(column.data[4..6], [4, 0], "1단, bit 12 off");
    column.data[6..8].copy_from_slice(&150_i16.to_le_bytes());
    let mut encoder =
        flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::default());
    encoder.write_all(&write_records(&records)).unwrap();
    container
        .create_stream(stream_path)
        .unwrap()
        .write_all(&encoder.finish().unwrap())
        .unwrap();

    let mut core = DocumentCore::from_bytes(&container.into_inner().into_inner()).unwrap();
    let column = first_column(&core);
    assert_eq!(column.spacing, 150);
    assert!(column.widths.is_empty());
    core.insert_text_native(0, 1, 0, "검토 ").unwrap();
    let reopened = DocumentCore::from_bytes(&core.export_hwp_native().unwrap()).unwrap();
    let column = first_column(&reopened);
    assert_eq!(column.column_count, 1);
    assert_eq!(column.spacing, 150);
    assert!(column.same_width);
    assert!(column.widths.is_empty());
}

#[test]
fn default_column_marker_uses_spacing_layout_when_saved() {
    let mut core = import_editable(SINGLE_PAGE_SOURCES[0]);
    core.set_column_def_native(0, 0, 0, false, 150).unwrap();
    let reopened = DocumentCore::from_bytes(&core.export_hwp_native().unwrap()).unwrap();
    let column = first_column(&reopened);
    assert_eq!(column.column_count, 0);
    assert_eq!(column.spacing, 150);
    assert!(column.widths.is_empty());
}

#[test]
fn mixed_positioned_grid_and_body_pages_reopen_to_the_source_page_count() {
    for (source, expected) in [
        ("samples/hwpx/hwpx-h-02.pdf", 9),
        ("samples/hwpx/form-002.pdf", 10),
        ("samples/synam-001.pdf", 35),
        ("samples/issue7688/reference/table-core-2020.pdf", 3),
    ] {
        let core = import_editable(source);
        assert_eq!(core.page_count(), expected, "{source}: edited layout");
        for saved in [
            core.export_hwp_native().unwrap(),
            core.export_hwpx_native().unwrap(),
        ] {
            let reopened = DocumentCore::from_bytes(&saved).unwrap();
            assert_eq!(reopened.page_count(), expected, "{source}: reopened layout");
        }
    }
}

#[test]
fn pdf_table_fields_do_not_become_document_columns() {
    let core = import_editable("samples/hwpx/hwpx-h-02.pdf");
    assert_eq!(core.page_count(), 9);
    for section in &core.document().sections {
        for control in section.paragraphs.iter().flat_map(|p| &p.controls) {
            if let Control::ColumnDef(columns) = control {
                assert!(
                    columns.column_count <= 1,
                    "numeric table fields are not body columns"
                );
            }
        }
    }
    assert!(
        core.document()
            .sections
            .iter()
            .any(|s| s.paragraphs.iter().any(|p| !p.text.trim().is_empty())),
        "ordinary prose remains editable body text"
    );
}

#[test]
fn pdf_known_postscript_faces_use_installed_family_names_and_weights() {
    let core = import_editable("samples/synam-001.pdf");
    let info = &core.document().doc_info;
    let names = &info.font_faces[0];
    for expected in ["맑은 고딕", "HY헤드라인M", "Wingdings", "휴먼명조"] {
        assert!(
            names.iter().any(|font| font.name == expected),
            "missing {expected}"
        );
    }
    for invalid in [
        "MalgunGothic",
        "MalgunGothicBold",
        "H2hdrM",
        "Wingdings-Regular",
        "ÈÞ¸Õ¸íÁ¶",
    ] {
        assert!(
            !names.iter().any(|font| font.name == invalid),
            "unresolved {invalid}"
        );
    }
    for bold in [false, true] {
        assert!(
            info.char_shapes.iter().any(|shape| shape.bold == bold
                && names
                    .get(shape.font_ids[0] as usize)
                    .is_some_and(|font| font.name == "맑은 고딕")),
            "missing Malgun Gothic weight {bold}"
        );
    }
}
