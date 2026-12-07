//! 관계형·고정형: DOCX 내보내기 계약 — 원본 IR 과 DOCX 파트의 관계(구역·표·각주·줄 간격),
//! 그리고 원본 BinData·개체 수로 정해지는 content-loss 보고 건수(고정형)를 검사한다.
//! 주석 갱신: 2026-12-07 UTC. 새 파일이라 직전 파일 변경 커밋은 없다.
//! 시각 측정: 해당 없음. 조판·렌더링 경로를 바꾸지 않으며 DOCX 의 줄·쪽 나눔은 Word 가 다시 계산한다.
//! 기대값 근거: 원본 HWP/HWPX 의 구역 정의(PageDef)·셀 높이·BinData 바이트 서명과 개체 종류.
//! 구현의 계산값을 재인용하지 않고 원본 IR 과 산출 DOCX XML 을 각각 읽어 대조한다.
#![cfg(not(target_arch = "wasm32"))]

use std::io::Read;

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::model::header_footer::Header;
use rhwp::model::paragraph::Paragraph;
use rhwp::model::style::LineSpacingType;
use rhwp::serializer::{ContentLossCode, ContentLossReport, SerializedFormat};

fn load(name: &str) -> DocumentCore {
    let path = format!("{}/samples/{name}", env!("CARGO_MANIFEST_DIR"));
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("샘플 {path}: {e}"));
    DocumentCore::from_bytes(&bytes).expect("샘플 파싱")
}

fn export(core: &DocumentCore) -> (Vec<u8>, ContentLossReport) {
    core.export_docx_with_report_native()
        .expect("DOCX 내보내기")
        .into_parts()
}

fn part(docx: &[u8], name: &str) -> Option<String> {
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(docx)).expect("DOCX 는 ZIP");
    let mut entry = zip.by_name(name).ok()?;
    let mut xml = String::new();
    entry.read_to_string(&mut xml).expect("UTF-8 XML");
    Some(xml)
}

fn part_names(docx: &[u8]) -> Vec<String> {
    let zip = zip::ZipArchive::new(std::io::Cursor::new(docx)).expect("DOCX 는 ZIP");
    zip.file_names()
        .filter_map(|n| n.ok().map(|n| n.to_string()))
        .collect()
}

fn count_paths(report: &ContentLossReport, needle: &str) -> usize {
    report
        .losses()
        .iter()
        .filter(|l| l.path.contains(needle))
        .count()
}

fn collect_table_text(table: &docx_rs::Table, out: &mut String) {
    for docx_rs::TableChild::TableRow(row) in &table.rows {
        for docx_rs::TableRowChild::TableCell(cell) in &row.cells {
            for content in &cell.children {
                match content {
                    docx_rs::TableCellContent::Paragraph(p) => out.push_str(&p.raw_text()),
                    docx_rs::TableCellContent::Table(t) => collect_table_text(t, out),
                    _ => {}
                }
            }
        }
    }
}

/// 실물 HWP(표 포함)를 내보내고 docx-rs 리더로 다시 읽어 패키지·본문 문구·표 보존을 확인한다.
/// 독립 기준: 같은 원본의 한컴 텍스트 추출본(samples/…업무계획.txt) 문구.
#[test]
fn real_hwp_exports_readable_docx_with_text_and_tables() {
    let (docx, report) = export(&load("2022년 국립국어원 업무계획.hwp"));
    assert!(docx.starts_with(b"PK"), "DOCX 는 ZIP 패키지");
    let read = docx_rs::read_docx(&docx).expect("내보낸 DOCX 를 다시 읽을 수 있어야 한다");
    let mut text = String::new();
    let mut tables = 0usize;
    for child in &read.document.children {
        match child {
            docx_rs::DocumentChild::Paragraph(p) => text.push_str(&p.raw_text()),
            docx_rs::DocumentChild::Table(t) => {
                tables += 1;
                collect_table_text(t, &mut text);
            }
            _ => {}
        }
    }
    for phrase in ["2021년 평가", "지속적 국어 말뭉치 구축"] {
        assert!(text.contains(phrase), "본문 문구 누락: {phrase}");
    }
    assert!(tables > 0, "원본 표가 DOCX 표로 옮겨져야 한다");

    // 대조군: 글과 표만 있는 문서는 수식·그림 손실이 없고 보고서 형식은 docx 다.
    assert_eq!(report.output_format(), SerializedFormat::Docx);
    let json: serde_json::Value = serde_json::from_str(&report.to_json()).unwrap();
    assert_eq!(json["outputFormat"], "docx");
    assert_eq!(count_paths(&report, "수식"), 0, "{:?}", report.losses());
    assert_eq!(count_paths(&report, "그림("), 0, "{:?}", report.losses());
}

/// 독립 기준: 원본 구역 정의. 2026_oss_rst.hwp 는 1구역 세로, 2구역 가로다.
#[test]
fn every_section_keeps_its_own_page_setup() {
    let core = load("2026_oss_rst.hwp");
    let sections = &core.document().sections;
    assert_eq!(sections.len(), 2);
    assert!(!sections[0].section_def.page_def.landscape);
    assert!(sections[1].section_def.page_def.landscape);

    let xml = part(&export(&core).0, "word/document.xml").expect("document.xml");
    let sect_prs: Vec<&str> = xml.split("<w:sectPr").skip(1).collect();
    assert_eq!(
        sect_prs.len(),
        sections.len(),
        "HWP 구역마다 DOCX 구역 하나"
    );
    let landscape = |sp: &str| {
        sp.split("</w:sectPr>")
            .next()
            .unwrap()
            .contains("w:orient=\"landscape\"")
    };
    assert!(!landscape(sect_prs[0]), "1구역은 세로");
    assert!(landscape(sect_prs[1]), "2구역은 가로");
    // 구역 나누기가 새 쪽을 시작하므로 쪽 나눔을 겹쳐 빈 쪽을 만들지 않는다.
    let second = sect_prs[0].split("</w:sectPr>").nth(1).unwrap_or("");
    let first_para = second.split("</w:p>").next().unwrap_or("");
    assert!(
        !first_para.contains("w:pageBreakBefore"),
        "2구역 첫 문단에 중복 쪽 나눔 없음"
    );
}

/// 행 높이는 셀 높이에서 온다(`row_sizes` 는 행별 셀 개수라 높이로 쓰면 0~수 twip 이 된다).
/// 독립 기준: 원본의 행 병합 없는 셀 높이 최솟값(HWPUNIT → twip = ×1440/7200).
#[test]
fn table_rows_use_cell_heights() {
    let core = load("2022년 국립국어원 업무계획.hwp");
    let min_cell_twip = core
        .document()
        .sections
        .iter()
        .flat_map(|s| &s.paragraphs)
        .flat_map(|p| &p.controls)
        .filter_map(|c| match c {
            Control::Table(t) => Some(t),
            _ => None,
        })
        .flat_map(|t| &t.cells)
        .filter(|c| c.row_span <= 1 && c.height > 0)
        .map(|c| c.height as u64 * 1440 / 7200)
        .min()
        .expect("셀 높이");
    let xml = part(&export(&core).0, "word/document.xml").expect("document.xml");
    let heights: Vec<u64> = xml
        .split("<w:trHeight w:val=\"")
        .skip(1)
        .filter_map(|rest| rest.split('"').next()?.parse().ok())
        .collect();
    assert!(!heights.is_empty(), "행 높이가 실려야 한다");
    assert!(
        heights.iter().all(|h| *h + 1 >= min_cell_twip),
        "행 높이 {heights:?} < 셀 최소 {min_cell_twip}"
    );
}

/// OOXML 은 머리말 안의 각주 참조를 허용하지 않는다. 본문 각주는 유지하고, 머리말 안의
/// 각주는 빼되 빠진 내용으로 보고한다. 머리말의 글자는 남는다.
#[test]
fn footnotes_only_in_body_and_header_notes_are_reported() {
    let mut core = load("2022년 국립국어원 업무계획.hwp");
    let mut doc = core.document().clone();
    let mut note = rhwp::model::footnote::Footnote::default();
    note.paragraphs.push(Paragraph {
        text: "머리말 각주 본문".into(),
        ..Default::default()
    });
    let header_para = Paragraph {
        text: "머리말글자".into(),
        controls: vec![Control::Footnote(Box::new(note.clone()))],
        ..Default::default()
    };
    let header = Header {
        paragraphs: vec![header_para],
        ..Default::default()
    };
    let body_para = Paragraph {
        text: "본문각주문단".into(),
        controls: vec![Control::Footnote(Box::new(note))],
        ..Default::default()
    };
    let host = Paragraph {
        controls: vec![Control::Header(Box::new(header))],
        ..Default::default()
    };
    doc.sections[0].paragraphs.insert(0, body_para);
    doc.sections[0].paragraphs.insert(0, host);
    core.set_document(doc);

    let (docx, report) = export(&core);
    let body = part(&docx, "word/document.xml").expect("document.xml");
    assert!(body.contains("본문각주문단"));
    assert!(body.contains("footnoteReference"), "본문 각주 참조 유지");
    let headers: Vec<String> = part_names(&docx)
        .into_iter()
        .filter(|n| n.starts_with("word/header"))
        .filter_map(|n| part(&docx, &n))
        .collect();
    let header_xml = headers.concat();
    assert!(header_xml.contains("머리말글자"), "머리말 글자 유지");
    assert!(
        !header_xml.contains("footnoteReference"),
        "머리말 안 각주 참조 없음"
    );
    assert!(
        count_paths(&report, "각주") >= 1,
        "머리말 안 각주가 빠진 내용으로 보고돼야 한다: {:?}",
        report.losses()
    );
}

/// 본문 문단의 lineRule 목록. 쪽 나눔·구역 끝 표식 문단(1pt exact, `w:line="20"`)은 뺀다.
fn line_rules(xml: &str) -> Vec<String> {
    let attr = |el: &str, name: &str| -> Option<String> {
        let key = format!("{name}=\"");
        let rest = el.split(&key).nth(1)?;
        rest.split('"').next().map(String::from)
    };
    xml.split("<w:spacing ")
        .skip(1)
        .filter_map(|rest| rest.split("/>").next())
        .filter(|el| attr(el, "w:line").as_deref() != Some("20"))
        .filter_map(|el| attr(el, "w:lineRule"))
        .collect()
}

/// HWP 비율 줄 간격 100% 미만은 줄을 좁힌다. atLeast 로는 줄지 않으므로 exact 로 싣고,
/// 100% 이상은 atLeast 로 싣는다. 독립 기준: HWP 비율 줄 간격 정의와 OOXML lineRule 의미.
#[test]
fn percent_spacing_below_100_is_exact_and_above_is_at_least() {
    let with_spacing = |percent: i32| {
        let mut core = load("2022년 국립국어원 업무계획.hwp");
        let mut doc = core.document().clone();
        for ps in &mut doc.doc_info.para_shapes {
            ps.line_spacing_type = LineSpacingType::Percent;
            ps.line_spacing = percent;
            ps.line_spacing_v2 = percent as u32;
        }
        core.set_document(doc);
        part(&export(&core).0, "word/document.xml").expect("document.xml")
    };
    let narrow = with_spacing(80);
    assert!(
        line_rules(&narrow).iter().any(|r| r == "exact"),
        "80% 는 exact"
    );
    let wide = with_spacing(160);
    let rules = line_rules(&wide);
    assert!(!rules.is_empty());
    assert!(
        rules.iter().all(|r| r == "atLeast"),
        "160% 는 atLeast: {rules:?}"
    );
}

/// WMF·EMF 그림과 잘린 BMP 는 생략하되 형식을 밝혀 보고한다.
/// 독립 기준(고정형): wmf_fill_shapes.hwpx 의 BinData 서명 — WMF 5개(표준 3·배치 가능 2),
/// BMP 5개는 헤더의 파일 크기보다 짧게 2048바이트로 잘려 있다.
#[test]
fn wmf_and_truncated_bitmaps_are_reported_by_format() {
    let core = load("issue6469/wmf_fill_shapes.hwpx");
    let (docx, report) = export(&core);
    assert!(
        docx_rs::read_docx(&docx).is_ok(),
        "손실이 있어도 DOCX 는 열린다"
    );
    assert_eq!(
        count_paths(&report, "그림(WMF 형식은 변환할 수 없음)"),
        5,
        "{:?}",
        report.losses()
    );
    assert_eq!(
        count_paths(&report, "그림(BMP 데이터를 읽을 수 없음)"),
        5,
        "{:?}",
        report.losses()
    );
    for loss in report.losses() {
        assert_eq!(loss.code, ContentLossCode::ControlOmitted);
        assert!(
            loss.path.contains("구역 "),
            "위치(구역)가 붙어야 한다: {}",
            loss.path
        );
    }
}

/// EMF 그림은 EMR_HEADER 의 " EMF" 서명으로 알아보고 형식을 밝혀 보고한다.
#[test]
fn emf_pictures_are_reported_by_format() {
    let core = load("issue9419/kaf_appendix_2020.hwpx");
    let emf_in_source = core
        .document()
        .bin_data_content
        .iter()
        .filter(|bd| {
            let b = bd.data.load();
            b.len() >= 44 && b.starts_with(&[1, 0, 0, 0]) && &b[40..44] == b" EMF"
        })
        .count();
    assert!(emf_in_source > 0, "샘플에 EMF BinData 가 있어야 한다");
    let (_, report) = export(&core);
    assert!(
        count_paths(&report, "그림(EMF 형식은 변환할 수 없음)") >= 1,
        "{:?}",
        report.losses()
    );
}

#[test]
fn equations_are_reported_instead_of_silently_dropped() {
    let (docx, report) = export(&load("eq-01.hwp"));
    assert!(docx_rs::read_docx(&docx).is_ok());
    assert!(count_paths(&report, "수식") >= 1, "{:?}", report.losses());
}

#[test]
fn ole_objects_are_reported() {
    let (_, report) = export(&load("한셀OLE.hwp"));
    assert!(count_paths(&report, "OLE") >= 1, "{:?}", report.losses());
}
