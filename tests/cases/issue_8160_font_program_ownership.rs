//! #8160: sample16 전용 회귀. 이전 등록: tests/cases/issue_7445_original_font_program_ownership.rs
use rhwp::DocumentCore;
use serde_json::Value;

fn sample16_layer_ops<'a>(value: &'a Value, kind: &str, prefix: &str, out: &mut Vec<&'a Value>) {
    match value {
        Value::Object(object) => {
            if value["type"] == kind
                && value["source"]["stableSourceKey"]
                    .as_str()
                    .is_some_and(|key| key.starts_with(prefix))
            {
                out.push(value);
            }
            for child in object.values() {
                sample16_layer_ops(child, kind, prefix, out);
            }
        }
        Value::Array(array) => {
            for child in array {
                sample16_layer_ops(child, kind, prefix, out);
            }
        }
        _ => {}
    }
}

fn sample16_assert_tab_owner(label: &str) {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let bytes = std::fs::read(root.join("samples/hwp3-sample16-hwp5.hwp")).unwrap();
    let source_document = rhwp::wasm_api::HwpDocument::from_bytes(&bytes).unwrap();
    let mut core = DocumentCore::from_bytes(&bytes).unwrap();
    core.set_hangul2024_compat(true);
    let (pi, text) = core.document().sections[0]
        .paragraphs
        .iter()
        .enumerate()
        .find(|(_, p)| p.text.contains(label) && p.text.contains('\t'))
        .map(|(i, p)| (i, p.text.clone()))
        .unwrap();
    let layer: Value = serde_json::from_str(
        &core
            .get_page_layer_tree_with_options_native(
                1,
                rhwp::paint::RenderProfile::Print,
                rhwp::paint::LayerJsonOptions {
                    omit_image_bytes: true,
                    omit_font_bytes: true,
                },
            )
            .unwrap(),
    )
    .unwrap();
    let prefix = format!("section:0/para:{pi}/char:");
    let mut texts = vec![];
    let mut leaders = vec![];
    sample16_layer_ops(&layer, "textRun", &prefix, &mut texts);
    sample16_layer_ops(&layer, "tabLeader", &prefix, &mut leaders);
    assert_eq!(
        texts
            .iter()
            .map(|op| op["text"].as_str().unwrap())
            .collect::<String>(),
        text,
        "원문 순서·누락·중복"
    );
    assert_eq!(
        leaders.len(),
        text.chars().filter(|&c| c == '\t').count(),
        "탭 하나의 리더가 도형 앞뒤에 중복되지 않음"
    );
    for leader in leaders {
        let owner: Vec<_> = texts
            .iter()
            .filter(|op| op["source"]["stableSourceKey"] == leader["source"]["stableSourceKey"])
            .collect();
        assert_eq!(owner.len(), 1);
        assert!(
            owner[0]["text"].as_str().unwrap().contains('\t'),
            "탭이 없는 앞 조각은 리더를 그리지 않음"
        );
        let source_start: usize = owner[0]["source"]["stableSourceKey"]
            .as_str()
            .unwrap()
            .strip_prefix(&prefix)
            .unwrap()
            .parse()
            .unwrap();
        let tab_local = owner[0]["text"]
            .as_str()
            .unwrap()
            .chars()
            .position(|c| c == '\t')
            .unwrap();
        // TextRun의 시작은 인라인 개체 한 칸을 포함하는 논리 캐럿 주소다.
        // 같은 원본의 공개 변환 계약으로 원문 scalar 주소에 대응시킨다.
        let source_tab = source_document
            .logical_to_text_offset(0, pi as u32, (source_start + tab_local) as u32)
            .unwrap() as usize;
        assert_eq!(text.chars().nth(source_tab), Some('\t'));
        let scalar_start = source_document
            .logical_to_text_offset(0, pi as u32, source_start as u32)
            .unwrap() as usize;
        let owned = owner[0]["text"].as_str().unwrap();
        assert_eq!(
            text.chars()
                .skip(scalar_start)
                .take(owned.chars().count())
                .collect::<String>(),
            owned,
            "논리 주소가 같은 원본 텍스트 조각을 가리킴"
        );
        let number = texts.last().unwrap();
        for span in leader["leaders"].as_array().unwrap() {
            assert!(
                leader["bbox"]["x"].as_f64().unwrap() + span["endX"].as_f64().unwrap()
                    <= number["bbox"]["x"].as_f64().unwrap(),
                "리더는 뒤 쪽번호를 침범하지 않음"
            );
        }
    }
    assert_eq!(core.document().sections[0].paragraphs[pi].text, text);
}

#[test]
fn issue_8160_sample16_inline_object_fragments_keep_each_leader_with_its_source_tab() {
    sample16_assert_tab_owner("추진목적");
}

#[test]
fn issue_8160_sample16_ordinary_tab_keeps_its_single_source_owner() {
    sample16_assert_tab_owner("추진방향");
}

#[test]
fn issue_8160_sample16_legacy_bold_heading_preserves_content_and_independent_completed_page_origin()
{
    // 독립 Print p19 /T4의 기준선과 뒤 글자. 최종 양쪽 raw98% 자격은 stage5에 기록한다.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut core = DocumentCore::from_bytes(
        &std::fs::read(root.join("samples/hwp3-sample16-hwp5.hwp")).unwrap(),
    )
    .unwrap();
    core.set_hangul2024_compat(true);
    let (pi, text) = core.document().sections[0]
        .paragraphs
        .iter()
        .enumerate()
        .find(|(_, p)| p.text.starts_with("3. 원격지 재해복구센터") && p.text.contains("Disaster"))
        .map(|(i, p)| (i, p.text.clone()))
        .unwrap();
    let layer: Value = serde_json::from_str(
        &core
            .get_page_layer_tree_with_options_native(
                18,
                rhwp::paint::RenderProfile::Print,
                rhwp::paint::LayerJsonOptions {
                    omit_image_bytes: true,
                    omit_font_bytes: true,
                },
            )
            .unwrap(),
    )
    .unwrap();
    let prefix = format!("section:0/para:{pi}/char:");
    let mut ops = vec![];
    sample16_layer_ops(&layer, "textRun", &prefix, &mut ops);
    assert_eq!(
        ops.iter()
            .map(|op| op["text"].as_str().unwrap())
            .collect::<String>(),
        text
    );
    let tail = text.chars().position(|c| c == '터').unwrap();
    let head = text.chars().position(|c| c == '재').unwrap();
    let mut origins = vec![];
    let mut head_origin = None;
    let mut head_font_size = None;
    for op in ops {
        let start: usize = op["source"]["stableSourceKey"]
            .as_str()
            .unwrap()
            .strip_prefix(&prefix)
            .unwrap()
            .parse()
            .unwrap();
        for cluster in op["clusters"].as_array().unwrap() {
            let local = cluster["textRangeUtf16"]["start"].as_u64().unwrap() as usize;
            if start + local == head {
                head_origin = Some(
                    op["placement"]["runToPage"]["e"].as_f64().unwrap()
                        + cluster["origin"]["x"].as_f64().unwrap(),
                );
                head_font_size = op["style"]["fontSize"]
                    .as_f64()
                    .or_else(|| op["fontSize"].as_f64());
            }
            if start + local == tail {
                assert_eq!(op["text"].as_str().unwrap().chars().nth(local), Some('터'));
                origins.push((
                    op["placement"]["runToPage"]["e"].as_f64().unwrap()
                        + cluster["origin"]["x"].as_f64().unwrap(),
                    op["placement"]["runToPage"]["f"].as_f64().unwrap()
                        + cluster["origin"]["y"].as_f64().unwrap(),
                ));
            }
        }
    }
    assert_eq!(origins.len(), 1);
    // 한/글 2024 Print p19(`pdf/hwp3-sample16-hwp5-2024-hwp-2024.pdf` 등 64쪽 판본 모두):
    // 굵은 휴먼명조 「재해복구센터」 138.36–234.36pt = 글자마다 16pt(1em). 굵은 한글에
    // 5% 전진을 더하지 않으므로 '재' → '터' 다섯 글자 = 5em 이다.
    let head_origin = head_origin.expect("'재' 원점");
    let em = head_font_size.expect("'재' 글자 크기");
    assert!(
        (origins[0].0 - head_origin - 5.0 * em).abs() <= 0.5,
        "굵은 휴먼명조 한글은 1em 전진: '재' {head_origin}, '터' {:?}, em {em}",
        origins[0]
    );
    assert!((origins[0].1 - 636.1599934895834).abs() <= 2.0);
    assert_eq!(core.document().sections[0].paragraphs[pi].text, text);
}
