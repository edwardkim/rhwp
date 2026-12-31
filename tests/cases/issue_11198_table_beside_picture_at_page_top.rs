//! 검사 유형: 고정형. 그림을 넣은 문서에서 다음 쪽 맨 위로 넘어간 표가 제 문단의 위 간격만큼 내려와 있는지 본다.
//! 주석 갱신 2026-12-31T06:00:00+09:00. 새 파일.
//! 기대값은 그림을 넣어 저장한 파일을 한글 2024로 인쇄한 표 윗선 자리이고, 2px 안에서 맞아야 한다.

use rhwp::wasm_api::HwpDocument;

/// `page`쪽(0부터)에서 가장 위에 있는 표의 윗변(px).
fn first_table_top(doc: &HwpDocument, page: u32) -> f64 {
    fn walk(node: &serde_json::Value, tops: &mut Vec<f64>) {
        if node["type"] == "Table" {
            tops.push(node["bbox"]["y"].as_f64().unwrap());
        }
        for child in node["children"].as_array().into_iter().flatten() {
            walk(child, tops);
        }
    }
    let tree = doc.get_page_render_tree(page).unwrap();
    let mut tops = Vec::new();
    walk(&serde_json::from_str(&tree).unwrap(), &mut tops);
    tops.into_iter().min_by(f64::total_cmp).expect("표가 없음")
}

#[test]
fn a_table_that_opens_the_next_page_keeps_its_spacing_after_a_picture_is_inserted() {
    for (name, printed) in [
        (
            "issue8503/1190000-200700045-nearfit-table-indent.hwp",
            128.0,
        ),
        ("policy-research-review/differentiation-review.hwp", 134.0),
        ("issue8981/overlap_spacer_paragraph_bands.hwp", 128.0),
    ] {
        let path = format!("{}/samples/{name}", env!("CARGO_MANIFEST_DIR"));
        let mut doc = HwpDocument::from_bytes(&std::fs::read(path).unwrap()).unwrap();
        doc.insert_picture_native(
            0,
            0,
            1,
            &[],
            include_bytes!("../../assets/logo/logo-16.png"),
            3000,
            1500,
            16,
            16,
            "png",
            "",
            Some(9000),
            Some(40000),
        )
        .unwrap();
        let hwp = doc.export_hwp_with_adapter_snapshot().unwrap();
        let hwpx = doc.export_hwpx_native().unwrap();
        let hwp = HwpDocument::from_bytes(&hwp).unwrap();
        let hwpx = HwpDocument::from_bytes(&hwpx).unwrap();
        for (screen, doc) in [
            ("편집 화면", &doc),
            ("HWP 다시 열기", &hwp),
            ("HWPX 다시 열기", &hwpx),
        ] {
            assert_eq!(doc.page_count(), 2, "{name} {screen}");
            let top = first_table_top(doc, 1);
            assert!(
                (top - printed).abs() < 2.0,
                "{name} {screen}: 한글 {printed}, 화면 {top}"
            );
        }
    }
}
