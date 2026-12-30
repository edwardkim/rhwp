//! 검사 유형: 관계형. 편집한 문서에서도 자기 글줄 위에 저장된 자리차지 그림이 제자리에 있는지 본다.
//! 주석 갱신 2026-12-30T23:20:00+09:00. 새 파일.
//! 연 화면의 그림 자리는 저장소에 있는 한글 2020 인쇄본과 1px 안에서 같다.

use rhwp::wasm_api::HwpDocument;

fn open(name: &str) -> HwpDocument {
    let path = format!("{}/samples/{name}", env!("CARGO_MANIFEST_DIR"));
    HwpDocument::from_bytes(&std::fs::read(path).unwrap()).unwrap()
}

/// 쪽마다 놓인 그림의 위쪽과 아래쪽 자리(px).
fn pictures(doc: &HwpDocument) -> Vec<(u32, f64, f64)> {
    (0..doc.page_count())
        .flat_map(|page| {
            let layout = doc.get_page_control_layout_native(page).unwrap();
            let layout: serde_json::Value = serde_json::from_str(&layout).unwrap();
            let controls = layout["controls"].as_array().unwrap().clone();
            controls
                .into_iter()
                .filter(|control| control["type"] == "image")
                .map(move |control| {
                    let top = control["y"].as_f64().unwrap();
                    (page + 1, top, top + control["h"].as_f64().unwrap())
                })
        })
        .collect()
}

/// 글자를 넣었다 지우면 문서는 그대로이므로 그림도 연 화면과 같은 자리에 있어야 한다. 조판은 그림 높이만큼
/// 글줄을 내려 두므로, 그림을 글줄 자리에 그리면 아래의 설명 글을 덮는다.
#[test]
fn picture_stays_above_its_caption_after_typing_and_deleting_a_letter() {
    let mut doc = open("issue10404/donghae-report-p17-22.hwp");
    let opened = pictures(&doc);
    assert!(
        opened.iter().any(|&(page, top, bottom)| page == 3
            && (top - 153.0).abs() < 1.0
            && (bottom - 808.0).abs() < 1.0),
        "한글 2020 인쇄본의 3쪽 그림: {opened:?}"
    );
    doc.insert_text_native(0, 12, 0, "가").unwrap();
    doc.delete_text_native(0, 12, 0, 1).unwrap();
    let edited = pictures(&doc);
    assert_eq!(edited.len(), opened.len());
    for (before, after) in opened.iter().zip(&edited) {
        assert_eq!(before.0, after.0, "그림의 쪽");
        assert!(
            (before.1 - after.1).abs() < 0.5,
            "{before:?} 자리에서 {after:?} 자리로 옮겨졌다"
        );
    }
}
