//! 관계형 — HWPX 저장에서 미기입 누름틀 안내문 잔재를 여럿 되살려도 뒤따르는 누름틀의 시작·끝 표시는
//! 제 글자 사이에 남는다.
//! 주석 갱신: 2026-12-08 (새 파일)
//!
//! 입력: `samples/hwpx/form-01.hwpx` 의 누름틀 문단을 「가 [누름틀] 가 [누름틀] 가 [누름틀] 끝」으로 바꾼 것.
//! 세 누름틀 모두 본문이 안내문 「여기에 입력」(6 UTF-16)과 같은 미기입(`dirty=0`) 상태라 적재 정규화가
//! 값을 비우고 잔재로 남긴다. 저장은 잔재를 run 으로 되살려 직렬화 축이 IR 축보다 6씩 앞서는데, 문자
//! 루프가 IR 위치와 직렬화 위치를 견줘 잔재가 한 갭(8)을 넘게 쌓인 셋째 누름틀의 시작 표시가 「끝」 뒤로
//! 밀렸다. 한컴 문서 마당 「주간 업무 보고」(날짜 누름틀 여섯 개)에서 다섯째부터 깨졌다.
//! 기대값은 원본을 읽은 IR 이다(저장→적재 고정점). 시각 출력과 무관한 저장 계약 검사다.
#![cfg(not(target_arch = "wasm32"))]

use std::io::{Read, Write};

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;

const SAMPLE: &str = "samples/hwpx/form-01.hwpx";

fn field(i: usize) -> String {
    let id = 2_110_609_883 + i;
    format!(
        r#"<hp:run charPrIDRef="1"><hp:t>가 </hp:t><hp:ctrl><hp:fieldBegin id="{id}" type="CLICK_HERE" name="f{i}" editable="1" dirty="0" zorder="-1" fieldid="627272811"><hp:parameters cnt="3" name=""><hp:integerParam name="Prop">9</hp:integerParam><hp:stringParam name="Command" xml:space="preserve">Clickhere:set:48:Direction:wstring:6:여기에 입력 HelpState:wstring:0:  </hp:stringParam><hp:stringParam name="Direction">여기에 입력</hp:stringParam></hp:parameters></hp:fieldBegin></hp:ctrl></hp:run><hp:run charPrIDRef="6"><hp:t>여기에 입력</hp:t></hp:run><hp:run charPrIDRef="1"><hp:ctrl><hp:fieldEnd beginIDRef="{id}" fieldid="627272811"/></hp:ctrl></hp:run>"#
    )
}

/// 샘플의 누름틀 문단 본문을 안내문 누름틀 세 개로 바꾼 HWPX.
fn three_guide_fields() -> Vec<u8> {
    let bytes = std::fs::read(SAMPLE).expect("sample");
    let mut src = zip::ZipArchive::new(std::io::Cursor::new(bytes)).expect("zip 열기");
    let mut out = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for i in 0..src.len() {
        let mut entry = src.by_index(i).expect("zip 엔트리");
        let name = entry.name().expect("ZIP 엔트리 이름").to_string();
        if name != "Contents/section0.xml" {
            out.raw_copy_file(entry).expect("raw copy");
            continue;
        }
        let mut xml = String::new();
        entry.read_to_string(&mut xml).expect("section XML");
        let at = xml.find("myMsg01").expect("샘플 누름틀");
        let start = xml[..at].rfind("<hp:run ").expect("누름틀 첫 run");
        let end = xml[at..].find("<hp:linesegarray>").expect("문단 줄 배치") + at;
        let body = (0..3).map(field).collect::<String>()
            + r#"<hp:run charPrIDRef="1"><hp:t>끝</hp:t></hp:run>"#;
        let patched = format!("{}{}{}", &xml[..start], body, &xml[end..]);
        out.start_file(name, zip::write::SimpleFileOptions::default())
            .expect("start_file");
        out.write_all(patched.as_bytes()).expect("write section");
    }
    out.finish().expect("finish").into_inner()
}

/// (문단 글, 누름틀 범위, 컨트롤 글 위치, 누름틀별 안내문 잔재)
type Contract = (String, Vec<(usize, usize)>, Vec<usize>, Vec<Option<String>>);

fn contract(core: &DocumentCore) -> Contract {
    let paragraph = core.document().sections[0]
        .paragraphs
        .iter()
        .find(|p| p.text.starts_with("가 "))
        .expect("누름틀 문단");
    (
        paragraph.text.clone(),
        paragraph
            .field_ranges
            .iter()
            .map(|range| (range.start_char_idx, range.end_char_idx))
            .collect(),
        paragraph.control_text_positions(),
        paragraph
            .controls
            .iter()
            .filter_map(|control| match control {
                Control::Field(field) => Some(field.guide_residue.as_ref().map(|r| r.text.clone())),
                _ => None,
            })
            .collect(),
    )
}

#[test]
fn hwpx_export_keeps_field_markers_after_several_restored_guide_residues() {
    let original = DocumentCore::from_bytes(&three_guide_fields()).expect("open hwpx");
    let before = contract(&original);
    assert_eq!(before.0, "가 가 가 끝", "안내문은 적재에서 값에서 빠진다");
    assert_eq!(
        before.3,
        vec![Some("여기에 입력".to_string()); 3],
        "세 누름틀 모두 안내문 잔재를 가진다"
    );
    let reopened = DocumentCore::from_bytes(&original.export_hwpx_native().expect("export hwpx"))
        .expect("reopen hwpx");
    assert_eq!(
        contract(&reopened),
        before,
        "HWPX 저장→적재 뒤 누름틀 문단 계약"
    );
}
