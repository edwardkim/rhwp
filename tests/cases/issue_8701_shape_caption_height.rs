//! 관계형. 글자처럼 취급하는 도형의 위·아래 캡션과 그 간격이 줄 높이에 드는지 검사한다.
//! 주석 갱신 2026-12-24T06:19:32+09:00.
//! 기대값은 `samples/3-10월_교육_통합_2022.hwp`에 한컴이 저장한 줄 높이다(도형 + 간격 + 캡션 줄).
//! 같은 문단을 다시 조판한 줄이 저장 줄과 같은지, 합성 문서에서 캡션과 뒤 문단이 겹치지 않는지
//! 관계만 본다. 절대 좌표·쪽수를 고정하지 않으므로 이 파일의 한컴 PDF 대비 Native·fresh WASM raw
//! 시각 측정은 비해당이다. 조판 변경 자체의 전쪽 시각 검증은 PR 본문에 따로 적는다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::model::shape::{Caption, CaptionDirection};
use serde_json::Value;

const SAMPLE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/samples/3-10월_교육_통합_2022.hwp"
);
const SHAPE_CAPTION: usize = 65534;

fn caption(control: &Control) -> Option<&Caption> {
    let Control::Shape(shape) = control else {
        return None;
    };
    let caption = shape.drawing()?.caption.as_ref()?;
    shape.common().treat_as_char.then_some(caption)
}

fn line_height(core: &DocumentCore, paragraph: usize) -> i32 {
    let lines = &core.document().sections[0].paragraphs[paragraph].line_segs;
    assert_eq!(lines.len(), 1);
    lines[0].line_height
}

fn caption_height(caption: &Caption) -> i32 {
    let lines = caption.paragraphs.iter().flat_map(|para| &para.line_segs);
    let heights: i32 = lines.map(|line| line.line_height).sum();
    heights + i32::from(caption.spacing)
}

#[test]
fn recomposed_lines_match_the_ones_hancom_stored() {
    let bytes = std::fs::read(SAMPLE).unwrap();
    let mut core = DocumentCore::from_bytes(&bytes).unwrap();
    let paragraphs = core.document().sections[0].paragraphs.iter().enumerate();
    let hosts: Vec<usize> = paragraphs
        .filter(|(_, para)| {
            let caption = para.controls.iter().find_map(caption);
            caption.is_some_and(|caption| caption.direction == CaptionDirection::Top)
        })
        .map(|(paragraph, _)| paragraph)
        .collect();
    assert_eq!(hosts.len(), 2);
    for paragraph in hosts {
        let stored = line_height(&core, paragraph);
        // 글자를 넣었다 지워 같은 내용을 다시 조판한다.
        core.insert_text_native(0, paragraph, 0, "가").unwrap();
        core.delete_text_native(0, paragraph, 0, 1).unwrap();
        assert_eq!(line_height(&core, paragraph), stored, "문단 {paragraph}");
    }
}

#[test]
fn an_inline_shape_line_follows_its_caption() {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    let reply = core
        .create_shape_control_native(
            0,
            0,
            0,
            7200,
            3600,
            0,
            0,
            true,
            "InFrontOfText",
            "rectangle",
            false,
            false,
            &[],
        )
        .unwrap();
    let reply: Value = serde_json::from_str(&reply).unwrap();
    let index = |name: &str| reply[name].as_u64().unwrap() as usize;
    let (paragraph, control) = (index("paraIdx"), index("controlIdx"));
    let plain = line_height(&core, paragraph);
    let mut set_caption = |core: &mut DocumentCore, on: bool| {
        let properties = format!(r#"{{"hasCaption":{on}}}"#);
        core.set_shape_properties_native(0, paragraph, control, &properties)
            .unwrap();
    };
    let needed = |core: &DocumentCore| {
        let para = &core.document().sections[0].paragraphs[paragraph];
        3600 + caption_height(para.controls.iter().find_map(caption).unwrap())
    };

    set_caption(&mut core, true);
    let short = line_height(&core, paragraph);
    assert!(short >= needed(&core), "{short} < {}", needed(&core));
    let text = "설명을 길게 이어 쓴다. ".repeat(3);
    core.insert_text_in_cell_native(0, paragraph, control, SHAPE_CAPTION, 0, 0, &text)
        .unwrap();
    let long = line_height(&core, paragraph);
    assert!(long > short);
    assert!(long >= needed(&core), "{long} < {}", needed(&core));
    let save = |core: &DocumentCore, format| match format {
        "HWP" => core.export_hwp_native().unwrap(),
        _ => core.export_hwpx_native().unwrap(),
    };
    for format in ["HWP", "HWPX"] {
        // 저장하고 다시 열기를 두 번 되풀이한다.
        let saved = DocumentCore::from_bytes(&save(&core, format)).unwrap();
        let saved = DocumentCore::from_bytes(&save(&saved, format)).unwrap();
        assert_eq!(line_height(&saved, paragraph), long, "{format}");
    }
    set_caption(&mut core, false);
    assert_eq!(line_height(&core, paragraph), plain);
}
