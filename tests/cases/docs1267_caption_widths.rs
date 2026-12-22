//! 고정형·관계형 저장 회귀. HWPX 캡션 폭의 두 속성을 재저장 전후로 비교한다.
//! 주석 갱신 2026-12-22 20:45 KST. 3063721의 원본 XML과 부호 없는 저장 표기가 근거다.
//! 2026-12-22 Native render-diff 최대 변위 873.81px → 0px. 인쇄 좌표를 고정하지 않는다.
use rhwp::DocumentCore;
use std::io::{Cursor, Read};

fn caption_widths(bytes: &[u8]) -> (u32, u32) {
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
    let mut xml = String::new();
    archive
        .by_name("Contents/section0.xml")
        .unwrap()
        .read_to_string(&mut xml)
        .unwrap();
    let mut reader = quick_xml::Reader::from_str(&xml);
    loop {
        match reader.read_event().unwrap() {
            quick_xml::events::Event::Start(tag) if tag.local_name().as_ref() == "caption" => {
                let value = |name: &str| {
                    let attr = tag.try_get_attribute(name).unwrap().unwrap();
                    attr.value.parse::<u32>().unwrap()
                };
                return (value("width"), value("lastWidth"));
            }
            quick_xml::events::Event::Eof => panic!("표 캡션이 누락됐다"),
            _ => {}
        }
    }
}

#[test]
fn docs1267_caption_widths_survive_edit_and_reopen() {
    // 원본 width=-65536과 lastWidth=4294901760은 같은 비트열이다.
    // 구버전이 이미 0으로 저장한 lastWidth는 임의로 복원하지 않는다.
    for (name, expected) in [
        ("3063721", (0xffff_0000, 0xffff_0000)),
        ("3063721-develop", (0xffff_0000, 0)),
        ("3210825", (8504, 45166)),
        ("2798457", (8504, 39595)),
        ("2757411", (8504, 47901)),
    ] {
        let bytes = std::fs::read(format!("samples/docs1267/{name}.hwpx")).unwrap();
        let mut doc = DocumentCore::from_bytes(&bytes).unwrap();
        doc.insert_text_native(0, 0, 0, "확인").unwrap();
        for _ in 0..2 {
            let saved = doc.export_hwpx_native().unwrap();
            assert_eq!(caption_widths(&saved), expected, "{name}");
            doc = DocumentCore::from_bytes(&saved).unwrap();
            assert!(doc.document().sections[0].paragraphs[0]
                .text
                .contains("확인"));
        }
    }
}
