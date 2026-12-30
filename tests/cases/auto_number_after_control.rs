//! 다른 컨트롤 바로 뒤 자동 번호는 HWP 로 저장해도 자기 자리표 글자에 남는다.
//! 주석 갱신 2026-12-30T20:38:14+09:00. 직전 파일 변경 2026-12-30T20:31:02+09:00 20c5e523c266b9de622e0a1324558464712c04cd.
//! 고정형·관계형. #9566 한글 2020 조직도 인쇄 2쪽의 행 간격과 후속 표 경계를 96 DPI에서 ±1px로 검사한다.
//!
//! `앞[각주][번호]뒤` 를 HWP 로 저장해 다시 열면 `앞 뒤 ` 가 된다. 번호 자리표가 그냥 공백
//! 글자로 써지고 번호는 문단 끝에 붙는다. 구역 첫 문단 맨 앞 번호도 구역·단 정의 뒤라 같다.

#![cfg(not(target_arch = "wasm32"))]

use std::io::{Cursor, Read, Write};

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::model::paragraph::Paragraph;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

/// 본문 자동 번호 컨트롤. 문단 글에는 자리표 공백 한 글자로 들어간다.
const AUTO_NUMBER: &str = concat!(
    r#"<hp:ctrl><hp:autoNum num="1" numType="PAGE"><hp:autoNumFormat type="DIGIT" "#,
    r#"userChar="" prefixChar="" suffixChar="" supscript="0"/></hp:autoNum></hp:ctrl>"#
);

/// 문단의 글과, 각주·미주·그림·자동 번호의 (종류, 글자 위치).
type Content = (String, Vec<(&'static str, usize)>);

fn content(p: &Paragraph) -> Content {
    let controls = p
        .controls
        .iter()
        .zip(p.control_text_positions())
        .filter_map(|(control, at)| {
            Some(match control {
                Control::Footnote(_) => ("각주", at),
                Control::Endnote(_) => ("미주", at),
                Control::Picture(_) => ("그림", at),
                Control::AutoNumber(_) => ("번호", at),
                _ => return None,
            })
        });
    (p.text.clone(), controls.collect())
}

fn page_field_owners(node: &RenderNode, para: usize, owners: &mut Vec<Option<usize>>) {
    if let RenderNodeType::TextRun(run) = &node.node_type {
        if run.para_index == Some(para) && run.display_text.as_deref() == Some("1") {
            owners.push(run.char_start);
        }
    }
    for child in &node.children {
        page_field_owners(child, para, owners);
    }
}

/// HWPX 로 저장한 본문 XML 을 고쳐 다시 연다.
fn rewrite_section(core: &DocumentCore, edit: impl Fn(&str) -> String) -> DocumentCore {
    let bytes = core.export_hwpx_native().unwrap();
    let mut input = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
    let mut output = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for i in 0..input.len() {
        let mut entry = input.by_index(i).unwrap();
        let mut data = Vec::new();
        entry.read_to_end(&mut data).unwrap();
        if entry.name().expect("HWPX ZIP 엔트리 이름") == "Contents/section0.xml" {
            let xml = String::from_utf8(data).unwrap();
            let edited = edit(&xml);
            assert_ne!(edited, xml, "본문 XML 을 고치지 못했다");
            data = edited.into_bytes();
        }
        output
            .start_file(
                entry.name().expect("HWPX ZIP 엔트리 이름"),
                zip::write::SimpleFileOptions::default().compression_method(entry.compression()),
            )
            .unwrap();
        output.write_all(&data).unwrap();
    }
    DocumentCore::from_bytes(&output.finish().unwrap().into_inner()).unwrap()
}

/// 본문 문단 `para` 가 `want` 인지 편집 중 문서와, HWP·HWPX 로 저장했다 다시 연 문서에서 본다.
fn check(broken: &mut Vec<String>, label: &str, core: &DocumentCore, para: usize, want: &Content) {
    // HWPX 출처는 Studio의 exportHwp와 같은 어댑터 스냅숏 경로로 저장한다.
    // 내부 직렬화 직접 호출은 HWPX→HWP 포맷 정규화를 수행하지 않는다.
    let hwp = DocumentCore::from_bytes(&core.export_hwp_with_adapter_snapshot().unwrap()).unwrap();
    let hwpx = DocumentCore::from_bytes(&core.export_hwpx_native().unwrap()).unwrap();
    for (state, doc) in [("편집 중", core), ("HWP 저장", &hwp), ("HWPX 저장", &hwpx)] {
        let got = content(&doc.document().sections[0].paragraphs[para]);
        if &got != want {
            broken.push(format!("{label} → {state}: {got:?}"));
        }
        // 모델 컨트롤 보존만으로 최종 paint의 번호 표시를 보장할 수 없다.
        // 독립 한컴 Print는 앞[참조번호][자동번호]뒤 / 1첫 문단을 표시한다.
        let svg = doc
            .render_page_svg_native(0)
            .unwrap_or_else(|error| panic!("{label} → {state}: {error}"));
        let mut rest = svg.as_str();
        let mut visible = String::new();
        while let Some(start) = rest.find("<text ") {
            rest = &rest[start..];
            let end = rest.find('>').unwrap();
            let close = rest.find("</text>").unwrap();
            visible.extend(
                rest[end + 1..close]
                    .chars()
                    .filter(|ch| !ch.is_whitespace()),
            );
            rest = &rest[close + 7..];
        }
        let expected = match label {
            "각주" | "미주" => "앞1)1뒤",
            "그림" => "앞1뒤",
            _ => "1첫문단",
        };
        if !visible.contains(expected) {
            broken.push(format!(
                "{label} → {state}: 실제 paint {visible:?}에 {expected:?} 없음"
            ));
        }
        let mut owners = Vec::new();
        page_field_owners(
            &doc.build_page_render_tree(0).unwrap().root,
            para,
            &mut owners,
        );
        let expected_owner = want.1.iter().find(|(kind, _)| *kind == "번호").unwrap().1;
        let paragraph = &doc.document().sections[0].paragraphs[para];
        let number_index = paragraph
            .controls
            .iter()
            .position(|control| matches!(control, Control::AutoNumber(_)))
            .expect("번호 제어");
        let logical_owner = paragraph.logical_control_positions()[number_index];
        if owners != [Some(logical_owner)] {
            broken.push(format!(
                "{label} → {state}: 표시 필드의 논리 소속 {owners:?}, 원문 자리표 {expected_owner}, 논리 기대 {logical_owner}"
            ));
        }
    }
}

/// "첫 문단" 뒤에 "앞뒤" 문단을 둔 문서.
fn two_paragraphs() -> DocumentCore {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core.insert_text_native(0, 0, 0, "첫 문단").unwrap();
    core.split_paragraph_native(0, 0, 4, None).unwrap();
    core.insert_text_native(0, 1, 0, "앞뒤").unwrap();
    core
}

#[test]
fn auto_number_right_after_object_keeps_its_placeholder() {
    let picture = |core: &mut DocumentCore| {
        let png = std::fs::read(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/logo/logo-16.png"
        ))
        .unwrap();
        let result = core
            .insert_picture_native(
                0,
                1,
                1,
                &[],
                &png,
                1200,
                1200,
                16,
                16,
                "png",
                "그림",
                None,
                None,
            )
            .unwrap();
        let result: serde_json::Value = serde_json::from_str(&result).unwrap();
        let control = result["controlIdx"].as_u64().unwrap() as usize;
        core.set_picture_properties_native(0, 1, control, r#"{"treatAsChar":true}"#)
            .unwrap();
    };
    let cases: [(&str, &str, &dyn Fn(&mut DocumentCore)); 3] = [
        ("각주", "</hp:footNote></hp:ctrl>", &|core| {
            core.insert_footnote_native(0, 1, 1).unwrap();
        }),
        ("미주", "</hp:endNote></hp:ctrl>", &|core| {
            core.insert_endnote_native(0, 1, 1).unwrap();
        }),
        ("그림", "</hp:pic>", &picture),
    ];

    let mut broken = Vec::new();
    for (kind, object_end, put) in cases {
        // "앞[개체][번호]뒤": 번호는 개체 바로 뒤 자리표 공백에 있다.
        let mut core = two_paragraphs();
        put(&mut core);
        let core = rewrite_section(&core, |xml| {
            xml.replacen(object_end, &format!("{object_end}{AUTO_NUMBER}"), 1)
        });
        let want = ("앞 뒤".to_string(), vec![(kind, 1), ("번호", 1)]);
        check(&mut broken, kind, &core, 1, &want);
    }
    assert!(
        broken.is_empty(),
        "개체 바로 뒤 자동 번호가 자리표 글자를 잃은 경우: {broken:#?}"
    );
}

#[test]
fn auto_number_opening_section_keeps_its_placeholder() {
    // 구역 첫 문단 " 첫 문단": 번호 자리표 앞 갭에 구역·단 정의가 있다.
    let core = rewrite_section(&two_paragraphs(), |xml| {
        xml.replacen(
            "<hp:t>첫 문단</hp:t>",
            &format!("{AUTO_NUMBER}<hp:t>첫 문단</hp:t>"),
            1,
        )
    });
    let mut broken = Vec::new();
    let want = (" 첫 문단".to_string(), vec![("번호", 0)]);
    check(&mut broken, "구역 첫 문단", &core, 0, &want);
    assert!(
        broken.is_empty(),
        "구역·단 정의 뒤 자동 번호가 자리표 글자를 잃은 경우: {broken:#?}"
    );
}

#[test]
fn only_displayed_numbers_own_a_character_between_real_spaces() {
    use rhwp::parser::{body_text::parse_paragraph, record::Record, tags};

    for (code, id, text, offsets) in [
        (
            0x12_u16,
            tags::CTRL_AUTO_NUMBER,
            "앞   뒤",
            vec![0, 1, 2, 10, 11],
        ),
        (0x12, tags::CTRL_NEW_NUMBER, "앞  뒤", vec![0, 1, 10, 11]),
        (0x15, tags::CTRL_NEW_NUMBER, "앞  뒤", vec![0, 1, 10, 11]),
    ] {
        let mut data: Vec<u8> = "앞 ".encode_utf16().flat_map(u16::to_le_bytes).collect();
        data.extend(code.to_le_bytes());
        data.extend(id.to_le_bytes());
        data.extend([0; 8]);
        data.extend(code.to_le_bytes());
        data.extend(" 뒤\r".encode_utf16().flat_map(u16::to_le_bytes));
        let record = |tag_id, level, data: Vec<u8>| Record {
            tag_id,
            level,
            size: data.len() as u32,
            data,
        };
        let mut header = vec![0; 22];
        header[..4].copy_from_slice(&((data.len() / 2) as u32).to_le_bytes());
        header[4..8].copy_from_slice(&(1_u32 << code).to_le_bytes());
        let mut control = id.to_le_bytes().to_vec();
        control.resize(if id == tags::CTRL_NEW_NUMBER { 10 } else { 16 }, 0);
        let para = parse_paragraph(&[
            record(tags::HWPTAG_PARA_HEADER, 0, header),
            record(tags::HWPTAG_PARA_TEXT, 1, data),
            record(tags::HWPTAG_CTRL_HEADER, 1, control),
        ])
        .unwrap();
        assert_eq!(para.text, text, "{code:#x} {id:#x}");
        assert_eq!(para.char_offsets, offsets);
        assert_eq!(para.control_text_positions(), [2]);
    }
}

#[test]
fn new_page_number_after_title_table_does_not_write_an_extra_space() {
    use rhwp::model::control::AutoNumberType;

    let mut doc =
        DocumentCore::from_bytes(include_bytes!("../../samples/multi-table-001.hwp")).unwrap();
    // 원본 PARA_TEXT는 표, 새 번호, 문단 끝이다. 다른 문단을 편집해 구역을 다시 저장한다.
    doc.set_cell_properties_native(0, 19, 0, 11, r#"{"paddingTop":2400}"#)
        .unwrap();
    for bytes in [
        doc.export_hwp_native().unwrap(),
        doc.export_hwpx_native().unwrap(),
    ] {
        let reopened = DocumentCore::from_bytes(&bytes).unwrap();
        let title = &reopened.document().sections[0].paragraphs[17];
        assert_eq!(title.text, "");
        assert!(title.char_offsets.is_empty());
        assert!(
            matches!(title.controls.as_slice(), [Control::Table(_), Control::NewNumber(n)]
            if n.number_type == AutoNumberType::Page && n.number == 1)
        );
        assert_eq!(title.control_text_positions(), [0, 0]);
    }
}

/// #9566의 조직도 대조본. 한글 2020 인쇄 2쪽의 장관→차관 첫 글자
/// 간격은 보통 46.6px, 좁은 칸 73.3px(96 DPI)이다.
#[test]
fn sparse_rowspan_retains_host_height_and_expands_for_wrapped_text() {
    fn top(node: &RenderNode, text: &str) -> Option<f64> {
        if matches!(&node.node_type, RenderNodeType::TextRun(run) if run.text == text) {
            return Some(node.bbox.y);
        }
        node.children.iter().find_map(|child| top(child, text))
    }
    fn bounds(node: &RenderNode, rows: u16) -> Option<(f64, f64)> {
        if matches!(&node.node_type, RenderNodeType::Table(table) if table.row_count == rows) {
            return Some((node.bbox.y, node.bbox.y + node.bbox.height));
        }
        node.children.iter().find_map(|child| bounds(child, rows))
    }
    // 한컴 2020 PDF에서 잰 다음 표의 위쪽 경계. 칸의 여백 2400 HU는 32px을 더 쓴다.
    for (name, expected, next_y) in [
        ("105-edited-no-phantom", 46.6, 338.7),
        ("122-nested-wide-no-phantom", 46.6, 338.7),
        ("122-nested-narrow-no-phantom", 73.3, 365.4),
        ("candidate-cell11-top", 46.6, 370.7),
        ("candidate-cell88-bottom", 78.6, 370.7),
        // 기존 저장본에는 실제 공백이 들어 있다. 20pt × 120% = 24pt(32px).
        ("base-body", 46.6, 370.7),
        ("122-nested-narrow-print", 73.3, 397.4),
        ("122-cell11-top-print", 46.6, 402.7),
        ("candidate-body", 46.6, 338.7),
    ] {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("mydocs/pr/assets/issue_9566/new-number/inputs")
            .join(format!("{name}.hwpx"));
        let doc = DocumentCore::from_bytes(&std::fs::read(path).unwrap()).unwrap();
        let tree = doc.build_page_render_tree(1).unwrap();
        if name == "base-body" || name == "candidate-body" {
            let (start, _) = bounds(&tree.root, 1).unwrap();
            let expected_start = if name == "base-body" { 107.6 } else { 75.6 };
            assert!((start - expected_start).abs() <= 1.0, "{name}: {start}");
            assert_eq!(doc.page_count(), 2);
        }
        if name == "122-cell11-top-print" {
            assert_eq!(doc.page_count(), 3);
        }
        let gap = top(&tree.root, "차관").unwrap() - top(&tree.root, "장관").unwrap();
        let (_, end) = bounds(&tree.root, 24).unwrap();
        let (next, _) = bounds(&tree.root, 10).unwrap();
        assert!(end <= next, "{name}: {end} > {next}");
        assert!((next - next_y).abs() <= 1.0, "{name}: {next}");
        assert!((gap - expected).abs() <= 1.0, "{name}: {gap}");
    }
}
