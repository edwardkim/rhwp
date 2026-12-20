//! [Issue #10079] 한/글 밖에서 `Contents/section0.xml` 의 글만 고친 HWPX 를 다시 저장해도, 문단 길이를 넘는
//! `hp:lineseg` 의 `textpos` 는 저장본에 남지 않는다.
//!
//! 글을 줄이면서 줄나눔 캐시(`hp:linesegarray`)는 그대로 둔 파일이 실제로 돈다. 한컴 뷰어는 "다음 줄은
//! 61번째 글자에서 시작"을 그보다 짧은 문단에서 해소하지 못해 그런 파일을 열지 않는다. 줄이 한 줄뿐인
//! 문단(`textpos="0"`)은 글이 얼마나 줄어도 안전하고, 줄이 둘 이상인 문단만 걸린다.
//! HWP→HWPX 저장 경로는 #5563 이 막았다. 이 시험은 HWPX→HWPX 경로, 곧 파서가 문단 길이를
//! `char_count` 로 다시 셈한 문서를 저장하는 경로를 같은 계약으로 고정한다.
//!
//! 입력은 새 이진 자산 없이 시험 시점에 합성한다 — 공개 편집 API 로 만든 문서를 HWPX 로 저장하고,
//! 그 `section0.xml` 에 낡은 줄 배열을 직접 끼워 넣는다(#3707 과 같은 방식).

use std::io::{Cursor, Read, Write};

use rhwp::document_core::DocumentCore;

const TEXT: &str = "EDITED";

fn lineseg(textpos: u32) -> String {
    format!(
        r#"<hp:lineseg textpos="{textpos}" vertpos="0" vertsize="1000" textheight="1000" baseline="850" spacing="600" horzpos="0" horzsize="42520" flags="393216"/>"#
    )
}

fn section_xml(hwpx: &[u8]) -> String {
    let mut zip = zip::ZipArchive::new(Cursor::new(hwpx)).expect("hwpx zip");
    let mut xml = String::new();
    zip.by_name("Contents/section0.xml")
        .expect("section0")
        .read_to_string(&mut xml)
        .unwrap();
    xml
}

/// `TEXT` 문단의 줄 배열을 `textpos` 목록으로 바꿔 HWPX 로 다시 묶는다.
fn with_line_array(hwpx: &[u8], textpos: &[u32]) -> Vec<u8> {
    let mut input = zip::ZipArchive::new(Cursor::new(hwpx)).unwrap();
    let mut output = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for i in 0..input.len() {
        let mut entry = input.by_index(i).unwrap();
        let mut bytes = Vec::new();
        entry.read_to_end(&mut bytes).unwrap();
        if entry.name().expect("ZIP 엔트리 이름") == "Contents/section0.xml" {
            let xml = String::from_utf8(bytes).unwrap();
            let text_at = xml.find(TEXT).expect("본문 글");
            let para_end = text_at + xml[text_at..].find("</hp:p>").expect("문단 끝");
            let array = format!(
                "<hp:linesegarray>{}</hp:linesegarray>",
                textpos.iter().map(|&p| lineseg(p)).collect::<String>()
            );
            let (from, to) = match xml[text_at..para_end].find("<hp:linesegarray>") {
                Some(start) => {
                    let end = xml[text_at..para_end]
                        .find("</hp:linesegarray>")
                        .expect("줄 배열 끝")
                        + "</hp:linesegarray>".len();
                    (text_at + start, text_at + end)
                }
                None => (para_end, para_end),
            };
            bytes = format!("{}{array}{}", &xml[..from], &xml[to..]).into_bytes();
        }
        output
            .start_file(
                entry.name().expect("ZIP 엔트리 이름"),
                zip::write::SimpleFileOptions::default().compression_method(entry.compression()),
            )
            .unwrap();
        output.write_all(&bytes).unwrap();
    }
    output.finish().unwrap().into_inner()
}

/// 글 `TEXT` 한 문단을 HWPX 로 저장한 뒤 줄 배열을 `textpos` 로 바꾸고, 다시 열어 HWPX 로 저장한
/// 본문 XML.
fn resaved_section(textpos: &[u32]) -> String {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core.insert_text_native(0, 0, 0, TEXT).unwrap();
    let saved = core.export_hwpx_native().unwrap();

    let edited = with_line_array(&saved, textpos);
    let reopened = DocumentCore::from_bytes(&edited).unwrap();
    section_xml(&reopened.export_hwpx_native().unwrap())
}

/// 글이 줄어 문단 길이를 넘게 된 줄은 다시 저장할 때 버려지고, 범위 안의 앞 줄은 남는다.
#[test]
fn line_beyond_shortened_paragraph_is_not_resaved() {
    let xml = resaved_section(&[0, 61]);

    assert!(xml.contains(TEXT), "글은 그대로 남아야 함: {xml}");
    assert!(
        !xml.contains(r#"textpos="61""#),
        "문단 길이를 넘는 줄이 저장되면 한컴 뷰어가 열지 못함: {xml}"
    );
}

/// 줄 나눔이 글 안에서 끝나는 정상 캐시는 건드리지 않는다.
#[test]
fn line_inside_paragraph_is_resaved() {
    let xml = resaved_section(&[0, 3]);

    assert!(
        xml.contains(r#"textpos="3""#),
        "범위 안의 둘째 줄은 남아야 함: {xml}"
    );
}
