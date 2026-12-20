//! 관계형·고정형: 원본 글꼴 프로그램과 기호의 소유 계약.
//! 추가 관계 검증 주석 갱신: 2026-11-15T17:38:44+09:00.
//! 직전 파일 변경: 411cb7a7e807abbea90c6ab6b6ca0c66b6c3ad71, 2026-11-15T13:50:29+09:00.
//! source 8ad1c5c08a의 독립 Print·PDFium·96dpi·2px raw: 중첩 표 전 17쪽
//! Native 최저 98.63%, 최적화 fresh WASM 최저 98.65%; 11쪽 99.67/99.63%, 14쪽 99.42/99.35%.
//! 실제 형식 공급·원문 유형·논리 전진·Print 프레임의 관계이며 페이지 좌표를 고정하지 않는다.
//! 근거: mydocs/pr/assets/jinho-von-choi-20261114/supplied-ttf-frame/README.md.
//! 이번 보정: 2026-11-04T16:04:21+09:00; Screen과 portable Print에서 기존 원점·소속 검사를 모두 유지한다.
//! 주석 갱신: 2026-11-15T13:51:00+09:00; 직전 파일 커밋: 2026-11-04T18:33:15+09:00 (96827b3accd98ad0b80f76260b42fba24eded504)
//! 2026-10-24 측정 raw(96dpi, PDFium, 2px): Native / fresh WASM(no-opt).
//! 일·생활균형 HWPX 4쪽 99.69% / 99.69%, 5쪽 99.98% / 99.98%; 전 6쪽 최저 98.95% / 98.94%.
//! 자산관리 HWPX 56쪽 99.98% / 99.98%; 전 60쪽 최저 96.08% / 96.08%.
//! 개인정보 HWPX 18·43쪽 각 100.00% / 100.00%; 전 66쪽 최저 96.57% / 96.57%.
//! 근거: mydocs/pr/assets/issue7445/completed-20261009/final-20261024/README.md.
//! sample11은 원본 글꼴 선언만 검사한다. 2026-10-19 raw(192dpi, pdftoppm, 2px):
//! 전 151쪽 최저 Native 90.06% / fresh WASM 90.07%; 해당 검사에 고정된 대상 쪽은 없다.
//! 근거: mydocs/pr/assets/issue7445/completed-20261009/regression-policy-20261015/sample11-current-20261019/README.md.
//! 수치는 각 증거의 당시 측정이며 현재 head를 재측정한 결과가 아니다.
//! 원본 글꼴 프로그램·기호 소유는 공개 글꼴 결정 API로 확인한다.
//! 전쪽 Native/fresh WASM 90%와 해당 쪽 98%·직접 판독을 마친 실물 경계는
//! 내용 관계와 독립±2CSSpx로 함께 보호한다. 근거: stage5 C75/C76 보고서.
//! 공백 폭 관계형 검사 주석 갱신: 2026-11-24T02:45:03+09:00.
//! 설치 글꼴 없이 같은 합성 글꼴의 양수·0 공백 전진을 대조한다. 공개 글꼴 결정 API의
//! 폭 선택 계약을 확인하는 합성 검사이므로 실물 페이지 일치율과 좌표는 적용하지 않는다.
//! 휴먼명조 HFT 굵은 한글 관계형 기대값 갱신: 2026-12-07T09:12:40+09:00.
//! 직전 파일 변경: 2775373d8cd73bc263c15010352355538d6be744, 2026-11-23T22:53:14+09:00.
//! HWP5 저장 HFT 휴먼명조의 굵은 한글은 일반 전진과 같다(1em). 공식 2024 기준
//! input-17-hwp3-sample16-hwp5-2024.pdf·MCP 2024/2020 Print 모두 2쪽 굵은 15pt
//! `사업개요`를 TrueType INPILL+휴먼명조로 15.0pt씩 전진한다. 1.05em(15.72/15.84pt)은
//! 기준 아닌 Type3 직접 인쇄본(lossless-2024, Creator Hwp 2024 13.0.0.3901)뿐이다.
//! worklife `국‧공립` 관계형 기대값 갱신: 2026-12-10T04:59:00+09:00.
//! 직전 파일 변경: 2f85af7e184d9003dc6027d7989ddff9b79e96f9, 2026-12-08T19:50:48+09:00.
//! #10151: 옛 기준 `pdf/planet-review-20260917/worklife_balance_index_156607916-2020.pdf`는
//! Creator `Hwp 2020 0.34.0.0`이라 공식 2020 profile이 아니다. 같은 원본의 MCP engine 2020
//! (Hwp 11.0.0.9172) Print `pdf/issue10151/worklife_balance_index_156607916-hancom2020.pdf`로
//! 기호 슬롯 한양신명조 `‧`의 공급자(Haansoft Batang)·전진(178/1024em)을 관계로 검사한다.
//! 측정 수치와 증거는 `mydocs/pr/assets/issue_10151/README.md`에 적는다.
//! HWP3 원 프로그램(native_program)의 굵기 전진은 별도 HWP3 근거로 유지한다.
//! 중첩 표 17쪽의 굵은 휴먼명조는 한컴 2020 인쇄본에서 약 1.048em, 2024 인쇄본에서
//! 1em으로 전진한다. 합성 문서에서 두 호환 모드와 TrueType 선택의 전진 관계를 검사한다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::{renderer::font_environment::FontEnvironment, DocumentCore};
use serde_json::Value;

fn core(face: &str, text: &str, symbol_face: Option<&str>) -> DocumentCore {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core.insert_text_native(0, 0, 0, text).unwrap();
    let mut document = core.document().clone();
    for fonts in &mut document.doc_info.font_faces {
        for font in fonts {
            font.name = face.into();
            font.alt_type = 1;
        }
    }
    if let Some(symbol) = symbol_face {
        for font in &mut document.doc_info.font_faces[5] {
            font.name = symbol.into();
        }
    }
    for style in &mut document.doc_info.char_shapes {
        style.base_size = 7500;
        style.ratios = [100; 7];
        style.spacings = [0; 7];
        style.relative_sizes = [100; 7];
    }
    core.set_document(document);
    core
}

fn record(core: &DocumentCore, character: &str) -> Value {
    let value: Value = serde_json::from_str(
        &core
            .get_font_decision_trace_native(0, r#"{"maxCharacters":100}"#)
            .unwrap(),
    )
    .unwrap();
    value["records"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["source"]["character"] == character)
        .expect("원본 글자 기록")
        .clone()
}

#[test]
fn zero_advance_in_selected_font_preserves_default_space() {
    use sha2::{Digest, Sha256};

    let font_bytes = include_bytes!("../fixtures/fonts/RHWPEquationCJKRegular.ttf");
    let face = ttf_parser::Face::parse(font_bytes, 0).unwrap();
    let glyph = face.glyph_index(' ').unwrap();
    assert!(face.glyph_hor_advance(glyph).unwrap() > 0);
    let table = face
        .raw_face()
        .table(ttf_parser::Tag::from_bytes(b"hmtx"))
        .unwrap();
    let offset = table.as_ptr() as usize - font_bytes.as_ptr() as usize + usize::from(glyph.0) * 4;
    let mut without_advance = font_bytes.to_vec();
    without_advance[offset..offset + 2].copy_from_slice(&0u16.to_be_bytes());
    let changed = ttf_parser::Face::parse(&without_advance, 0).unwrap();
    assert_eq!(changed.glyph_hor_advance(glyph), Some(0));

    let family = "RHWP Equation Contract";
    let mut document = core(family, "A A", None);
    let mut model = document.document().clone();
    for shape in &mut model.doc_info.char_shapes {
        shape.use_font_space = true;
    }
    document.set_document(model);
    let default_space = advance(&record(&document, " "));

    let prepare = |document: &mut DocumentCore, program: &[u8]| {
        let digest: String = Sha256::digest(program)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        let snapshot = serde_json::json!([{
            "query": family,
            "family": family,
            "programId": format!("sweep-{digest}"),
            "trueType": true,
        }]);
        let environment = FontEnvironment::from_available_programs(
            &document.document().doc_info,
            &snapshot.to_string(),
        )
        .unwrap()
        .expect("공급된 원본 글꼴 프로그램 선택");
        document.set_font_environment(Some(environment)).unwrap();
        assert!(document
            .prepare_native_otf_fonts_with(|request| {
                request
                    .family
                    .split(',')
                    .any(|name| name.trim() == family)
                    .then(|| (program.to_vec(), 0))
            })
            .unwrap());
    };
    prepare(&mut document, font_bytes);
    let positive = record(&document, " ");
    assert_eq!(positive["layoutMetric"]["widthSource"], "useFontSpace");
    assert!(advance(&positive) > 0.0 && advance(&positive) < default_space);

    prepare(&mut document, &without_advance);
    assert_eq!(advance(&record(&document, " ")), default_space);
}

#[test]
fn verified_ttf_program_selects_its_text_frame_without_reclassifying_source() {
    use rhwp::paint::{LayerNode, LayerNodeKind, PaintOp, RenderProfile};
    fn visit(node: &LayerNode, frames: &mut Vec<bool>) {
        match &node.kind {
            LayerNodeKind::Group { children, .. } => {
                for child in children {
                    visit(child, frames);
                }
            }
            LayerNodeKind::ClipRect { child, .. } | LayerNodeKind::ClipPath { child, .. } => {
                visit(child, frames);
            }
            LayerNodeKind::Leaf { ops } => {
                for op in ops {
                    if let PaintOp::TextRun {
                        run,
                        paint_transform,
                        ..
                    } = op
                    {
                        if run.text.chars().any(|c| matches!(c, '검' | '증')) {
                            frames.push(paint_transform.is_some());
                        }
                    }
                }
            }
        }
    }
    fn frames(core: &DocumentCore, after_fill: bool) -> Vec<bool> {
        let tree = if after_fill {
            use rhwp::renderer::render_tree::{
                BoundingBox, RectangleNode, RenderNode, RenderNodeType,
            };
            let mut render = core.build_page_render_tree(0).unwrap();
            render.root.children.insert(
                0,
                RenderNode::new(
                    u32::MAX,
                    RenderNodeType::Rectangle(RectangleNode {
                        control_index: Some(0),
                        ..RectangleNode::new(
                            0.0,
                            rhwp::renderer::ShapeStyle {
                                fill_color: Some(0),
                                ..Default::default()
                            },
                            None,
                        )
                    }),
                    BoundingBox::new(0.0, 0.0, 10.0, 10.0),
                ),
            );
            rhwp::paint::LayerBuilder::new(RenderProfile::Print).build(&render)
        } else {
            core.build_page_layer_tree_with_profile(0, RenderProfile::Print)
                .unwrap()
        };
        let mut frames = Vec::new();
        visit(&tree.root, &mut frames);
        assert!(!frames.is_empty(), "검증 본문을 실제 paint까지 발행한다");
        frames
    }
    // 글꼴 이름·유형 비트만으로 실제 프로그램의 인쇄 좌표를 확정하지 않는다.
    // 독립 Print에서 확인한 실제 원 primary의 명시 선택과 자연 프로그램 요청을 구분한다.
    let mut direct = core("Times New Roman", "검증", None);
    assert!(frames(&direct, false).iter().all(|frame| !frame));
    direct.set_font_environment(Some(FontEnvironment::from_json(
        r#"{"id":"verified-primary-ttf","substitutions":{"Times New Roman":"Times New Roman"},"trueTypeFaces":["Times New Roman"],"preserveSourceMetrics":true}"#
    ).unwrap())).unwrap();
    assert!(frames(&direct, false).iter().all(|frame| *frame));
    assert!(
        frames(&direct, true).iter().all(|frame| *frame),
        "확인한 원 primary의 TTF text 좌표는 fill 뒤에도 정밀 프레임을 보존"
    );
    let mut unknown = core("Times New Roman", "검증", None);
    let mut raw = unknown.document().clone();
    for face in raw.doc_info.font_faces.iter_mut().flatten() {
        face.alt_type = 0;
    }
    unknown.set_document(raw);
    assert!(frames(&unknown, false).iter().all(|frame| !frame));
    unknown.set_font_environment(Some(FontEnvironment::from_json(
        r#"{"id":"verified-session-ttf","substitutions":{"Times New Roman":"Times New Roman"},"trueTypeFaces":["Times New Roman"],"preserveSourceMetrics":true}"#
    ).unwrap())).unwrap();
    assert!(frames(&unknown, true).iter().all(|frame| *frame));
    assert!(
        unknown
            .document()
            .doc_info
            .font_faces
            .iter()
            .flatten()
            .all(|face| face.alt_type == 0),
        "세션 프로그램 선택은 원문 유형을 변경하지 않는다"
    );
    let mut original_hft = core("한양신명조", "검증", None);
    let mut original = original_hft.document().clone();
    for face in original.doc_info.font_faces.iter_mut().flatten() {
        face.alt_type = 2;
    }
    original_hft.set_document(original);
    assert!(frames(&original_hft, false).iter().all(|frame| *frame));
    assert!(
        frames(&original_hft, true).iter().all(|frame| !frame),
        "기존 Type 3 글리프의 채움 경계를 유지한다"
    );

    direct.set_font_environment(Some(FontEnvironment::from_json(
        r#"{"id":"explicit-natural-control","substitutions":{"Times New Roman":"Times New Roman"},"trueTypeFaces":["Times New Roman"],"preserveSourceMetrics":false}"#
    ).unwrap())).unwrap();
    assert!(frames(&direct, false).iter().all(|frame| !frame));
}

fn advance(record: &Value) -> f64 {
    record["layoutMetric"]["baseAdvanceHwpunit"]
        .as_f64()
        .unwrap()
}
#[test]
fn gulim_missing_point_publishes_the_measured_supplier_to_paint() {
    // 프로그램 cmap·독립 PDF 공급자 계약이며 법원 서식의 미달 배치를 고정하지 않는다.
    let mut program = core("굴림", "가․가", None);
    let original = program.export_hwp_native().unwrap();
    let dot = record(&program, "․");
    assert_eq!(dot["document"]["face"], "굴림");
    assert_eq!(
        dot["layoutName"]["cssFamilyChain"],
        serde_json::json!(["굴림", "Haansoft Dotum"]),
        "확인된 Gulim cmap 결측은 독립 Print의 측정 공급자에 연결"
    );
    let hangul = record(&program, "가");
    assert!(
        (advance(&dot) / advance(&hangul) - 178.0 / 1024.0).abs() <= 4.0 / advance(&hangul),
        "실제 HDOTUM 프로그램의 자연 전진을 유지"
    );
    program
        .set_font_environment(Some(
            FontEnvironment::from_json(
                r#"{"id":"caller-gulim-glyphs","substitutions":{},"glyphFallbacks":{"굴림":["HCR Dotum"]}}"#,
            )
            .unwrap(),
        ))
        .unwrap();
    assert_eq!(
        record(&program, "․")["layoutName"]["cssFamilyChain"],
        serde_json::json!(["굴림", "HCR Dotum"]),
        "호출자가 지정한 공급 체인은 기본 체인보다 우선"
    );
    assert_eq!(program.export_hwp_native().unwrap(), original);
}
#[test]
fn measured_original_glyph_survives_legacy_type1_display_fallback() {
    let fallback = core_with_palatino_program();
    // 독립2020 Print에서 Batang은 선택되지 않은 대체 후보로 남아 Type3이고,
    // Palatino 대체는 실제 CID TrueType으로 선택된다. 후보 존재와 선택을 구분한다.
    for alternate in [None, Some("Batang"), Some("Palatino Linotype")] {
        let mut program = core("HCI Poppy", "A/A·", None);
        let mut source = program.document().clone();
        for fonts in &mut source.doc_info.font_faces {
            for font in fonts {
                font.subst_font = alternate.map(|face| rhwp::model::style::SubstFont {
                    face: face.into(),
                    font_type: 1,
                    ..Default::default()
                });
            }
        }
        program.set_document(source);
        let original = program.export_hwpx_native().unwrap();
        let slash = record(&program, "/");
        if alternate == Some("Palatino Linotype") {
            assert_eq!(advance(&slash), advance(&record(&fallback, "/")));
            assert_ne!(
                slash["layoutMetric"]["widthSource"],
                "measuredOriginalGlyph"
            );
        } else {
            assert_eq!(
                slash["layoutMetric"]["widthSource"],
                "measuredOriginalGlyph"
            );
            // 원본/저장2022 Print의 동일 CharProc SHA, Widths605/1000em.
            // 기존4HU 장치 격자의 반 격자만 허용하며 전체 HFT 표를 승격하지 않는다.
            assert!((advance(&slash) - 7500.0 * 0.605).abs() <= 2.0);
        }
        assert_eq!(
            advance(&record(&program, "A")),
            advance(&record(&fallback, "A")),
            "미측정 글자는 표시 프로그램에 남는다:{alternate:?}/A"
        );
        let dot = record(&program, "·");
        if alternate == Some("Palatino Linotype") {
            assert_eq!(advance(&dot), advance(&record(&fallback, "·")));
            assert_ne!(dot["layoutMetric"]["widthSource"], "measuredOriginalGlyph");
        } else {
            // 80168 동일 원본의 독립 한컴2020 Print30쪽 Type3의 Widths는
            // 384/1000em이다. 전156쪽 Native/fresh WASM 검증 뒤 확인한
            // 이 개별 글리프만 원본 폭을 쓰며 A 등 전체 표로 확대하지 않는다.
            assert_eq!(dot["layoutMetric"]["widthSource"], "measuredOriginalGlyph");
            assert!((advance(&dot) - 7500.0 * 0.384).abs() <= 2.0);
        }
        assert_eq!(
            program.export_hwpx_native().unwrap(),
            original,
            "선택은 원본을 수정하지 않는다"
        );
    }
}

fn core_with_palatino_program() -> DocumentCore {
    core("Palatino Linotype", "A/A·", None)
}

#[test]
fn explicit_display_fallback_can_preserve_verified_poppy_advances() {
    // 관계형 검사. 한컴 2024 Print에서 굴림 하이픈은 HCI Poppy의 전진으로 찍혔다.
    let mut document = core("HCI Poppy", "A-A", None);
    let mut source = document.document().clone();
    for fonts in &mut source.doc_info.font_faces {
        for font in fonts {
            font.subst_font = Some(rhwp::model::style::SubstFont {
                face: "Palatino Linotype".into(),
                font_type: 1,
                ..Default::default()
            });
        }
    }
    document.set_document(source);
    let original = document.export_hwpx_native().unwrap();
    let declare_gulim = |document: &mut DocumentCore, preserve_source_metrics| {
        let profile = serde_json::json!({
            "id": "explicit-gulim-poppy-display",
            "substitutions": {"HCI Poppy": "Gulim"},
            "trueTypeFaces": ["Gulim"],
            "preserveSourceMetrics": preserve_source_metrics
        });
        document
            .set_font_environment(Some(
                FontEnvironment::from_json(&profile.to_string()).unwrap(),
            ))
            .unwrap();
    };

    declare_gulim(&mut document, true);
    let preserved = record(&document, "-");
    assert_eq!(preserved["document"]["altType"], 1);
    assert_eq!(preserved["layoutName"]["normalizedFace"], "Gulim");
    assert_eq!(preserved["layoutMetric"]["aliasResolvedFace"], "HCI Poppy");

    declare_gulim(&mut document, false);
    let natural = record(&document, "-");
    assert_eq!(natural["layoutName"]["normalizedFace"], "Gulim");
    assert_eq!(natural["layoutMetric"]["aliasResolvedFace"], "Gulim");
    assert!(advance(&preserved) < advance(&natural));
    assert_eq!(document.export_hwpx_native().unwrap(), original);
}

#[test]
fn explicit_true_type_program_keeps_its_own_slash_advance() {
    let mut core = core("HCI Poppy", "A/A·", None);
    let original = core.export_hwp_native().unwrap();
    core.set_font_environment(Some(FontEnvironment::from_json(
        r#"{"id":"verified-palatino-program","substitutions":{"HCI Poppy":"Palatino Linotype"},"trueTypeFaces":["Palatino Linotype"]}"#,
    ).unwrap())).unwrap();
    let slash = record(&core, "/");
    assert_eq!(
        advance(&slash),
        advance(&record(&core_with_palatino_program(), "/"))
    );
    assert_ne!(
        slash["layoutMetric"]["widthSource"],
        "measuredOriginalGlyph"
    );
    assert_eq!(
        core.export_hwp_native().unwrap(),
        original,
        "선택 환경은 원본을 수정하지 않음"
    );
}
#[test]
fn onepoint_uses_its_symbol_program_before_glyph_resolution() {
    let core = core("휴먼명조", "가․나", Some("한양신명조"));
    let dot = record(&core, "․");
    assert_eq!(
        dot["document"]["face"], "한양신명조",
        "독립 Type3의 원본 기호 슬롯"
    );
    assert!(
        (advance(&dot) - 7500.0).abs() <= 2.0,
        "독립 전각 프로그램 전진"
    );
}
#[test]
fn explicit_onepoint_provider_uses_its_own_advance() {
    let mut core = core("휴먼명조", "가․나", None);
    core.set_font_environment(Some(FontEnvironment::from_json(
        r#"{"id":"selected-provider","substitutions":{},"trueTypeFaces":["휴먼명조"],"glyphFallbacks":{"휴먼명조":["Haansoft Batang"]}}"#,
    ).unwrap())).unwrap();
    let dot = record(&core, "․");
    assert!(
        (advance(&dot) - 7500.0 * 178.0 / 1024.0).abs() <= 2.0,
        "명시 공급자의 자연 전진"
    );
    assert_ne!(dot["layoutMetric"]["widthSource"], "heuristicFullwidth");
}
#[test]
fn hyphenation_point_selects_the_symbol_slot_before_glyph_fallback() {
    // 한컴2020 Print의 교차 슬롯 probe: 한글=한컴바탕, 영문=한컴돋움,
    // 기호=함초롬돋움일 때 U+2027은 HCRDotum이다. 한글/영문 앞 모두 같다.
    for text in ["가‧나", "A‧B"] {
        let core = core("한컴바탕", text, Some("함초롬돋움"));
        let point = record(&core, "‧");
        assert_eq!(point["document"]["face"], "함초롬돋움");
        assert_eq!(point["document"]["languageSlot"], 5);
        // 표시 폴백 전에 source 슬롯을 결정하며 모델 문자열은 보존한다.
        assert_eq!(core.document().sections[0].paragraphs[0].text, text);
    }
}
#[test]
fn older_hwp5_nested_symbol_point_preserves_the_saved_half_em() {
    // 관계형 검사. 중첩 표 한컴 2020 Print 17쪽 T7의 반각과 다음 원점이 근거다.
    // 변경 후 재실측 점수는 통합 검토에 기록하며 이 검사는 절대 좌표를 사용하지 않는다.
    let core = DocumentCore::from_bytes(include_bytes!(
        "../../samples/basic/issue2007_nested_cell_pagination_42065.hwp"
    ))
    .unwrap();
    let metrics: Value = serde_json::from_str(
        &core
            .get_font_decision_trace_native(16, r#"{"maxCharacters":4096}"#)
            .unwrap(),
    )
    .unwrap();
    let dot = metrics["records"]
        .as_array()
        .unwrap()
        .iter()
        .find(|record| record["source"]["character"] == "‧")
        .unwrap();
    assert_eq!(dot["document"]["face"], "한양신명조");
    assert_eq!(dot["document"]["languageSlot"], 5);
    assert_eq!(advance(dot), 1500.0 * 0.5, "15pt 기호 슬롯의 원본 반각");
}

#[test]
fn worklife_symbol_point_preserves_source_and_independent_completed_page_position() {
    // C93 Native/fresh WASM 전6쪽90% 이상. 변경 경계인5쪽은 각각
    // raw99.93989/99.94147%,96DPI 직접 review/overlay 판독 완료.
    // 독립 Print T19의 원점292.641388/83.428825pt를96CSSpx로 환산한다.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut core = DocumentCore::from_bytes(
        &std::fs::read(root.join("samples/issue6145/worklife_balance_index_156607916.hwpx"))
            .unwrap(),
    )
    .unwrap();
    assert_eq!(core.page_count(), 6);
    let (pi, text) = core.document().sections[0]
        .paragraphs
        .iter()
        .enumerate()
        .find(|(_, p)| p.text.contains("모든 지역에서") && p.text.contains("국‧공립"))
        .map(|(i, p)| (i, p.text.clone()))
        .unwrap();
    let offset = text.chars().position(|c| c == '‧').unwrap();
    let tree = core.build_page_render_tree(4).unwrap();
    fn collect<'a>(
        n: &'a rhwp::renderer::render_tree::RenderNode,
        pi: usize,
        v: &mut Vec<&'a rhwp::renderer::render_tree::RenderNode>,
    ) {
        if matches!(&n.node_type, rhwp::renderer::render_tree::RenderNodeType::TextRun(r)
            if r.section_index==Some(0) && r.para_index==Some(pi))
        {
            v.push(n);
        }
        for c in &n.children {
            collect(c, pi, v);
        }
    }
    let mut nodes = vec![];
    collect(&tree.root, pi, &mut nodes);
    let rebuilt: String = nodes
        .iter()
        .map(|n| match &n.node_type {
            rhwp::renderer::render_tree::RenderNodeType::TextRun(r) => r.text.as_str(),
            _ => unreachable!(),
        })
        .collect();
    assert_eq!(rebuilt, text, "원문 순서·누락·중복 보호");
    let selected: Vec<_> = nodes
        .iter()
        .filter(|n| {
            matches!(&n.node_type,
        rhwp::renderer::render_tree::RenderNodeType::TextRun(r)
        if r.char_start==Some(offset) && r.text=="‧")
        })
        .collect();
    assert_eq!(selected.len(), 1);
    let next: Vec<_> = nodes
        .iter()
        .filter(|n| {
            matches!(&n.node_type,
        rhwp::renderer::render_tree::RenderNodeType::TextRun(r)
        if r.char_start==Some(offset+1) && r.text.starts_with('공'))
        })
        .collect();
    assert_eq!(next.len(), 1);
    assert!(
        selected[0].bbox.x + selected[0].bbox.width <= next[0].bbox.x + 0.01,
        "다음 본문의 앞에서 종료"
    );
    // [#10151] Windows 한컴 2020(Hwp 11.0.0.9172) 재출력은 이 15pt `‧`를 Haansoft Batang으로
    // 그리고 HBATANG hmtx 178/1024em만 전진한다(PDF 글자 원점 394.51→397.86, 3.35px).
    // 옛 기준의 Type3 0.5em(10px)과 그 출력에서 잰 고정 좌표는 공식 2020 profile이 아니어서
    // 버린다. 이 줄은 양쪽 정렬 여백 배분 차이로 수정 전후 모두 약 1px가 `‧` 뒤에 더 붙으므로
    // (수정 전 10.99px) 공급자 전진 범위(0.1em~0.25em)를 관계로 보호한다.
    let point_advance = next[0].bbox.x - selected[0].bbox.x;
    assert!(
        (20.0 * 0.1..=20.0 * 0.25).contains(&point_advance),
        "인쇄 공급자 전진: {point_advance}"
    );
    let layer: Value = serde_json::from_str(
        &core
            .get_page_layer_tree_with_options_native(
                4,
                rhwp::paint::RenderProfile::Print,
                rhwp::paint::LayerJsonOptions {
                    omit_image_bytes: true,
                    omit_font_bytes: true,
                },
            )
            .unwrap(),
    )
    .unwrap();
    fn find<'a>(v: &'a Value, key: &str, out: &mut Vec<&'a Value>) {
        match v {
            Value::Object(o) => {
                if v["type"] == "textRun" && v["source"]["stableSourceKey"] == key {
                    out.push(v)
                }
                for x in o.values() {
                    find(x, key, out)
                }
            }
            Value::Array(a) => {
                for x in a {
                    find(x, key, out)
                }
            }
            _ => {}
        }
    }
    let mut ops = vec![];
    find(
        &layer,
        &format!("section:0/para:{pi}/char:{offset}"),
        &mut ops,
    );
    assert_eq!(ops.len(), 1);
    let baseline = ops[0]["placement"]["runToPage"]["f"].as_f64().unwrap();
    assert!((baseline - 111.23843383789062).abs() <= 2.0);
    assert_eq!(core.document().sections[0].paragraphs[pi].text, text);
}
#[test]
fn original_hci_plus_keeps_its_independent_type3_advance() {
    // 일·생활균형 독립 Print 4/5쪽 T10: ToUnicode002B,
    // Widths605, FontMatrix.001. 표시 Palatino의 반각 폭을 원본 폭으로 쓰지 않는다.
    let program = core("HCI Poppy", "A+A", None);
    let plus = record(&program, "+");
    assert!(
        (advance(&plus) - 7500.0 * 0.605).abs() <= 2.0,
        "HCI 원본 +의 자연 전진: {}",
        advance(&plus)
    );
    assert_eq!(plus["layoutMetric"]["widthSource"], "measuredOriginalGlyph");
    assert_eq!(program.document().sections[0].paragraphs[0].text, "A+A");
}
#[test]
fn regular_hci_comparison_signs_keep_the_independent_program_and_ttf_boundary() {
    // 별도 ASCII95 ×6크기 한컴2020 Print: 일반 HCI Poppy의 <=>도
    // Type3 FontMatrix.001, CharProc d1/Widths605다. 굵은 표를 재인용하지 않는다.
    let mut program = core("HCI Poppy", "A<=>A", None);
    for ch in ["<", "=", ">"] {
        let decision = record(&program, ch);
        assert_eq!(
            decision["layoutMetric"]["widthSource"],
            "measuredOriginalGlyph"
        );
        assert!((advance(&decision) - 7500.0 * 0.605).abs() <= 2.0);
    }
    program.set_font_environment(Some(FontEnvironment::from_json(
        r#"{"id":"explicit-regular-hci-ttf","substitutions":{"HCI Poppy":"Palatino Linotype"},"trueTypeFaces":["Palatino Linotype"]}"#,
    ).unwrap())).unwrap();
    for ch in ["<", "=", ">"] {
        assert_ne!(
            record(&program, ch)["layoutMetric"]["widthSource"],
            "measuredOriginalGlyph"
        );
    }
}
#[test]
fn asset_caption_comparison_program_reaches_the_following_source_text() {
    fn collect<'a>(node: &'a Value, out: &mut Vec<&'a Value>) {
        if node["type"] == "textRun"
            && node["source"]["stableSourceKey"]
                .as_str()
                .is_some_and(|key| {
                    key.starts_with("section:2/para:22/char:") && !key.contains("/cell:")
                })
        {
            out.push(node);
        }
        match node {
            Value::Array(children) => {
                for child in children {
                    collect(child, out);
                }
            }
            Value::Object(children) => {
                for child in children.values() {
                    collect(child, out);
                }
            }
            _ => {}
        }
    }
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/issue6031/3249937_asset_management_rules.hwpx");
    let core = DocumentCore::from_bytes(&std::fs::read(path).unwrap()).unwrap();
    let source = &core.document().sections[2].paragraphs[22].text;
    let tree: Value = serde_json::from_str(
        &core
            .get_page_layer_tree_with_profile_native(55, rhwp::paint::RenderProfile::Print)
            .unwrap(),
    )
    .unwrap();
    let mut nodes = Vec::new();
    collect(&tree["root"], &mut nodes);
    let rebuilt: String = nodes
        .iter()
        .map(|node| node["text"].as_str().unwrap())
        .collect();
    assert_eq!(&rebuilt, source, "같은 쪽의 원문 순서·누락·중복 보존");
    let mut found = 0;
    for node in &nodes {
        let clusters = node["clusters"].as_array().expect("최종 replay 클러스터");
        let text = node["text"].as_str().unwrap();
        assert_eq!(clusters.len(), text.chars().count());
        for (i, ch) in text.chars().enumerate() {
            if matches!(ch, '<' | '>') {
                found += 1;
                let em = clusters[i]["advance"]["dx"].as_f64().unwrap()
                    / node["style"]["fontSize"].as_f64().unwrap();
                assert!(
                    (em - 0.605).abs() < 0.005,
                    "원 프로그램의 비교 기호 전진: {ch} {em}"
                );
            }
        }
    }
    assert_eq!(found, 2, "같은 원문의 두 비교 기호만 검사");
}
#[test]
fn worklife_repeated_plus_keeps_the_following_value_on_its_independent_origin() {
    // C94: 전6쪽 Native/fresh WASM90% 이상, devel 대비0.01%p 하락0.
    // 같은 물리 줄의 반복 '+' 누적 경계는4쪽(99.00620/98.99872%)에 있다.
    // 독립 Print의 마지막 전남(+1.0...)에서 '1'/'점' 앞 소수점 원점을 보호한다.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut core = DocumentCore::from_bytes(
        &std::fs::read(root.join("samples/issue6145/worklife_balance_index_156607916.hwpx"))
            .unwrap(),
    )
    .unwrap();
    assert_eq!(core.page_count(), 6);
    let (pi, text) = core.document().sections[0]
        .paragraphs
        .iter()
        .enumerate()
        .find(|(_, p)| p.text.contains("충북(+1.2") && p.text.contains("전남(+1.0"))
        .map(|(i, p)| (i, p.text.clone()))
        .unwrap();
    let start = text.find("전남(+1.0").unwrap();
    let digit = text[..start].chars().count() + "전남(+".chars().count();
    let tree = core.build_page_render_tree(3).unwrap();
    fn collect<'a>(
        n: &'a rhwp::renderer::render_tree::RenderNode,
        pi: usize,
        out: &mut Vec<&'a rhwp::renderer::render_tree::TextRunNode>,
    ) {
        if let rhwp::renderer::render_tree::RenderNodeType::TextRun(r) = &n.node_type {
            if r.section_index == Some(0) && r.para_index == Some(pi) {
                out.push(r)
            }
        }
        for c in &n.children {
            collect(c, pi, out)
        }
    }
    let mut runs = vec![];
    collect(&tree.root, pi, &mut runs);
    assert_eq!(
        runs.iter().map(|r| r.text.as_str()).collect::<String>(),
        text
    );
    let owner: Vec<_> = runs
        .iter()
        .filter(|r| {
            r.char_start
                .is_some_and(|i| i <= digit && digit < i + r.text.chars().count())
        })
        .collect();
    assert_eq!(owner.len(), 1);
    let source_start = owner[0].char_start.unwrap();
    let local = digit - source_start;
    assert_eq!(owner[0].text.chars().nth(local), Some('1'));
    let layer: Value = serde_json::from_str(
        &core
            .get_page_layer_tree_with_options_native(
                3,
                rhwp::paint::RenderProfile::Print,
                rhwp::paint::LayerJsonOptions {
                    omit_image_bytes: true,
                    omit_font_bytes: true,
                },
            )
            .unwrap(),
    )
    .unwrap();
    fn find<'a>(v: &'a Value, key: &str, out: &mut Vec<&'a Value>) {
        match v {
            Value::Object(o) => {
                if v["type"] == "textRun" && v["source"]["stableSourceKey"] == key {
                    out.push(v)
                }
                for x in o.values() {
                    find(x, key, out)
                }
            }
            Value::Array(a) => {
                for x in a {
                    find(x, key, out)
                }
            }
            _ => {}
        }
    }
    let mut ops = vec![];
    find(
        &layer,
        &format!("section:0/para:{pi}/char:{source_start}"),
        &mut ops,
    );
    assert_eq!(ops.len(), 1);
    let op = ops[0];
    let x = |offset: usize| {
        let cs: Vec<_> = op["clusters"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|c| c["textRangeUtf16"]["start"] == offset)
            .collect();
        assert_eq!(cs.len(), 1);
        op["placement"]["runToPage"]["e"].as_f64().unwrap() + cs[0]["origin"]["x"].as_f64().unwrap()
    };
    assert!(local > 0);
    assert!(x(local - 1) < x(local) && x(local) < x(local + 1));
    // PDF 260.8585205/267.095398pt →96CSSpx. 192/96DPI를 혼용하지 않는다.
    assert!(
        (x(local) - 347.8113606770833).abs() <= 2.0,
        "반복 '+' 뒤 숫자: {}",
        x(local)
    );
    assert!((x(local + 1) - 356.127197265625).abs() <= 2.0);
    assert!((op["placement"]["runToPage"]["f"].as_f64().unwrap() - 997.9493815104166).abs() <= 2.0);
    assert_eq!(core.document().sections[0].paragraphs[pi].text, text);
}
#[test]
fn worklife_declared_legacy_quote_keeps_the_following_year_in_canvas_print() {
    use rhwp::document_core::CanvasMetricReply;
    use rhwp::renderer::supplemental_metrics::{MetricBackend, MetricContext};
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut core = DocumentCore::from_bytes(
        &std::fs::read(root.join("samples/issue6145/worklife_balance_index_156607916.hwpx"))
            .unwrap(),
    )
    .unwrap();
    assert_eq!(core.page_count(), 6);
    let (pi, text) = core.document().sections[0]
        .paragraphs
        .iter()
        .enumerate()
        .find(|(_, p)| p.text.contains("’22년 기준 지수 세부 영역별 결과"))
        .map(|(i, p)| (i, p.text.clone()))
        .unwrap();
    let year = text[..text.find("22년").unwrap()].chars().count();
    let context = MetricContext {
        document_generation: 1,
        font_generation: 1,
        backend: MetricBackend::Canvas2d,
    };
    let batch = core.collect_canvas_metric_requests(context).unwrap();
    // 실제 Studio 대체 글꼴은 원본 HFT 따옴표의 폭을 1em으로 측정했다.
    // 이 관측을 공개 준비·선택 경로에 전달한다.
    let replies = batch
        .requests
        .iter()
        .map(|r| CanvasMetricReply {
            key: r.key.clone(),
            cluster: r.cluster.clone(),
            font: r.font.clone(),
            resolved_font: r.font.clone(),
            measured_advance_px: 20.0,
        })
        .collect();
    core.register_canvas_metric_replies(context, batch.revision, replies)
        .unwrap();
    core.select_canvas_metrics(true).unwrap();
    // Screen에서 준비한 HFT 원점은 보존한다. Print에는 휴대 메트릭을 명시적으로 선택한다.
    let screen: Value = serde_json::from_str(
        &core
            .get_canvas_page_layer_tree_with_options_native(
                3,
                rhwp::paint::RenderProfile::Screen,
                rhwp::paint::LayerJsonOptions {
                    omit_image_bytes: true,
                    omit_font_bytes: true,
                },
            )
            .unwrap(),
    )
    .unwrap();
    assert!(core
        .get_canvas_page_layer_tree_with_options_native(
            3,
            rhwp::paint::RenderProfile::Print,
            rhwp::paint::LayerJsonOptions {
                omit_image_bytes: true,
                omit_font_bytes: true,
            },
        )
        .unwrap_err()
        .to_string()
        .contains("select portable metrics before exporting"));
    core.select_canvas_metrics(false).unwrap();
    let layer: Value = serde_json::from_str(
        &core
            .get_canvas_page_layer_tree_with_options_native(
                3,
                rhwp::paint::RenderProfile::Print,
                rhwp::paint::LayerJsonOptions {
                    omit_image_bytes: true,
                    omit_font_bytes: true,
                },
            )
            .unwrap(),
    )
    .unwrap();
    fn collect<'a>(value: &'a Value, prefix: &str, out: &mut Vec<&'a Value>) {
        match value {
            Value::Object(o) => {
                if value["type"] == "textRun"
                    && value["source"]["stableSourceKey"]
                        .as_str()
                        .is_some_and(|key| key.starts_with(prefix))
                {
                    out.push(value);
                }
                for child in o.values() {
                    collect(child, prefix, out);
                }
            }
            Value::Array(a) => {
                for child in a {
                    collect(child, prefix, out);
                }
            }
            _ => {}
        }
    }
    for layer in [&screen, &layer] {
        let mut ops = vec![];
        collect(layer, &format!("section:0/para:{pi}/char:"), &mut ops);
        assert_eq!(
            ops.iter()
                .map(|r| r["text"].as_str().unwrap())
                .collect::<String>(),
            text,
            "The heading keeps every source character exactly once and in order"
        );
        let owners: Vec<_> = ops
            .iter()
            .filter(|r| {
                r["source"]["stableSourceKey"] == format!("section:0/para:{pi}/char:{year}")
            })
            .collect();
        assert_eq!(owners.len(), 1);
        assert!(owners[0]["text"].as_str().unwrap().starts_with("22"));
        let x = owners[0]["placement"]["runToPage"]["e"].as_f64().unwrap();
        // C80: Native/fresh WASM 전 6쪽이 90% 이상이며 4쪽은 99.04483/99.03763%다.
        // 독립 2020 Print 4쪽 H2hdrM 연도 원점은 82.3953476pt이며 96 CSS px로 환산한다.
        // T16 따옴표는 ToUnicode 2019, Widths 225, FontMatrix .001이며 hmtx를 추정하지 않는다.
        assert!(
            (x - 109.86046346028646).abs() <= 2.0,
            "year after the original quotation mark: {x}"
        );
    }
    core.select_canvas_metrics(true).unwrap();
    assert_eq!(core.document().sections[0].paragraphs[pi].text, text);
    assert_eq!(core.page_count(), 6);
}
#[test]
fn declared_legacy_quote_preserves_ttf_and_unmeasured_style_boundaries() {
    use rhwp::renderer::supplemental_metrics::{MetricBackend, MetricContext};
    let context = MetricContext {
        document_generation: 1,
        font_generation: 1,
        backend: MetricBackend::Canvas2d,
    };
    let mut program = core("한양중고딕", "’A", None);
    let ttf_source = program.document().clone();
    assert_ne!(
        record(&program, "’")["layoutMetric"]["widthSource"],
        "measuredOriginalGlyph"
    );
    assert!(program
        .collect_canvas_metric_requests(context)
        .unwrap()
        .requests
        .iter()
        .any(|r| r.cluster == "’"));
    let mut hft = ttf_source.clone();
    for face in hft.doc_info.font_faces.iter_mut().flatten() {
        face.alt_type = 2;
    }
    program.set_document(hft.clone());
    let quote = record(&program, "’");
    assert_eq!(
        quote["layoutMetric"]["widthSource"],
        "measuredOriginalGlyph"
    );
    assert!((advance(&quote) - 7500.0 * 225.0 / 1000.0).abs() <= 2.0);
    assert!(!program
        .collect_canvas_metric_requests(context)
        .unwrap()
        .requests
        .iter()
        .any(|r| r.cluster == "’"));
    program.set_font_environment(Some(FontEnvironment::from_json(r#"{"id":"explicit-true-type-quote","substitutions":{},"trueTypeFaces":["한양중고딕"]}"#).unwrap())).unwrap();
    assert_ne!(
        record(&program, "’")["layoutMetric"]["widthSource"],
        "measuredOriginalGlyph"
    );
    program.set_font_environment(None).unwrap();
    hft.doc_info
        .char_shapes
        .iter_mut()
        .for_each(|cs| cs.bold = true);
    program.set_document(hft);
    assert_ne!(
        record(&program, "’")["layoutMetric"]["widthSource"],
        "measuredOriginalGlyph"
    );
}
#[test]
fn legacy_human_bold_tracking_preserves_regular_ttf_spaces_and_native_program_ownership() {
    let mut program = core("휴먼명조", "가 •", None);
    let mut source = program.document().clone();
    for font in source.doc_info.font_faces.iter_mut().flatten() {
        font.alt_type = 2;
    }
    program.set_document(source.clone());
    let plain = record(&program, "가");
    let space = record(&program, " ");
    let bullet = record(&program, "•");
    for shape in &mut source.doc_info.char_shapes {
        shape.bold = true;
    }
    program.set_document(source.clone());
    // 구형 Print의 글자 전진은 공백과 기호 폭을 보존한다.
    let regular_advance = advance(&plain);
    assert!((advance(&record(&program, "가")) - regular_advance * 1.05).abs() <= 4.0);
    assert_eq!(advance(&record(&program, " ")), advance(&space));
    assert_eq!(advance(&record(&program, "•")), advance(&bullet));

    // 2024 호환 조판의 굵은 한글은 1em으로 전진한다(파일 머리 근거).
    program.set_hangul2024_compat(true);
    assert!((advance(&record(&program, "가")) - regular_advance).abs() <= 2.0);
    assert_eq!(advance(&record(&program, " ")), advance(&space));
    assert_eq!(advance(&record(&program, "•")), advance(&bullet));
    program.set_hangul2024_compat(false);
    program.set_font_environment(Some(FontEnvironment::from_json(r#"{"id":"selected-human-ttf-control","substitutions":{},"trueTypeFaces":["휴먼명조"]}"#).unwrap())).unwrap();
    assert_eq!(advance(&record(&program, "가")), advance(&plain));
    program.set_font_environment(None).unwrap();
    for font in source.doc_info.font_faces.iter_mut().flatten() {
        font.native_program = Some(rhwp::model::style::NativeFontProgram::HumanMyeongJo);
    }
    program.set_document(source);
    let final_advance = record(&program, "가")["layoutMetric"]["finalAdvanceHwpunit"]
        .as_f64()
        .unwrap();
    assert!(
        (final_advance - 7500.0 * 1.05).abs() <= 4.0,
        "원 프로그램의 bold 추적을 중복하지 않음:{final_advance}"
    );
}
#[test]
fn original_hci_bold_comparison_glyphs_preserve_style_and_ttf_boundaries() {
    let mut program = core("HCI Poppy", "A<=>A", None);
    let mut source = program.document().clone();
    for font in source.doc_info.font_faces.iter_mut().flatten() {
        font.alt_type = 2;
    }
    for shape in &mut source.doc_info.char_shapes {
        shape.bold = true;
    }
    program.set_document(source.clone());
    for c in ["<", ">", "="] {
        let decision = record(&program, c);
        assert_eq!(
            decision["layoutMetric"]["widthSource"],
            "measuredOriginalGlyph"
        );
        // 수동2024 Print T5: Widths605/FontMatrix.001, 각각 CharProc d1도605.
        assert!((advance(&decision) - 7500.0 * 0.605).abs() <= 2.0);
    }
    program.set_font_environment(Some(FontEnvironment::from_json(r#"{"id":"explicit-hci-bold-ttf","substitutions":{"HCI Poppy":"Palatino Linotype"},"trueTypeFaces":["Palatino Linotype"]}"#).unwrap())).unwrap();
    for c in ["<", ">", "="] {
        assert_ne!(
            record(&program, c)["layoutMetric"]["widthSource"],
            "measuredOriginalGlyph"
        );
    }
    program.set_font_environment(None).unwrap();
    for shape in &mut source.doc_info.char_shapes {
        shape.italic = true;
    }
    program.set_document(source);
    for c in ["<", ">", "="] {
        assert_ne!(
            record(&program, c)["layoutMetric"]["widthSource"],
            "measuredOriginalGlyph"
        );
    }
}
#[test]
fn declared_legacy_gothic_keeps_its_monospace_ascii_punctuation() {
    // 별도 빈 HWPX의 전체 ASCII 표본을 한컴2020 Print: 95자 모두500/1000em.
    // sample11의 좌표나 잠정 배치를 기대값으로 사용하지 않는다.
    let input = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("samples/hwp3-sample11.hwp");
    let original = DocumentCore::from_bytes(&std::fs::read(input).unwrap()).unwrap();
    let source_faces: Vec<_> = original
        .document()
        .doc_info
        .font_faces
        .iter()
        .flatten()
        .filter(|face| face.name == "고딕")
        .collect();
    assert!(!source_faces.is_empty());
    assert!(
        source_faces.iter().all(|face| face.alt_type == 2),
        "공통 문서 모델의 구형 글꼴 선언을 조판에 전달해 같은 폭을 적용한다"
    );
    let mut program = core("고딕", " .,:()!?A1", None);
    let mut source = program.document().clone();
    for font in source.doc_info.font_faces.iter_mut().flatten() {
        font.alt_type = 2;
    }
    for shape in &mut source.doc_info.char_shapes {
        shape.use_font_space = true;
    }
    program.set_document(source.clone());
    let space = record(&program, " ");
    assert!(
        (advance(&space) - 7500.0 * 0.5).abs() <= 2.0,
        "원본 고정폭 공백도 표시용 대체 글꼴의 폭을 소비하지 않음: {}",
        advance(&space)
    );
    assert_eq!(space["layoutMetric"]["widthSource"], "useFontSpace");
    for c in ['.', ',', ':', '(', ')', '!', '?', 'A', '1'] {
        let decision = record(&program, &c.to_string());
        assert!(
            (advance(&decision) - 7500.0 * 0.5).abs() <= 2.0,
            "원본 고정폭 ASCII {c}: {}",
            advance(&decision)
        );
        assert_eq!(
            decision["layoutMetric"]["widthSource"],
            "measuredOriginalGlyph"
        );
    }
    program
        .set_font_environment(Some(
            FontEnvironment::from_json(
                r#"{"id":"explicit-gothic-ttf","substitutions":{"고딕":"HCR Dotum"},"trueTypeFaces":["HCR Dotum"]}"#,
            )
            .unwrap(),
        ))
        .unwrap();
    assert_ne!(
        record(&program, ".")["layoutMetric"]["widthSource"],
        "measuredOriginalGlyph"
    );
    let mut ttf = core("HCR Dotum", " A", None);
    let mut ttf_source = ttf.document().clone();
    for shape in &mut ttf_source.doc_info.char_shapes {
        shape.use_font_space = true;
    }
    ttf.set_document(ttf_source);
    assert_eq!(
        advance(&record(&program, " ")),
        advance(&record(&ttf, " ")),
        "명시 TrueType 대조군은 선택한 TTF의 공백을 유지한다"
    );
    program.set_font_environment(None).unwrap();
    for shape in &mut source.doc_info.char_shapes {
        shape.italic = true;
    }
    program.set_document(source);
    assert_ne!(
        record(&program, ".")["layoutMetric"]["widthSource"],
        "measuredOriginalGlyph"
    );
}

fn pii_declared_program_core() -> DocumentCore {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut core = DocumentCore::from_bytes(
        &std::fs::read(root.join("samples/task2097/75544_pii_bunseok.hwpx"))
            .expect("독립 Print와 같은 개인정보 원본"),
    )
    .unwrap();
    core.set_hangul2024_compat(false);
    core.set_font_environment(Some(FontEnvironment::from_json(include_str!(
        "../../mydocs/pr/assets/issue7445/resolution-20261005/pii5846-reference-font-environment.json"
    )).unwrap())).unwrap();
    assert_eq!(core.page_count(), 66, "전쪽 독립 Print와 동일한 쪽 소속");
    core
}
#[test]
fn pii_declared_ttf_angles_keep_the_document_program_advance() {
    // 독립 PII18/F7·43/F4는 Palatino Type0/CIDFontType2, < >의 /W=500이다.
    // 별도2020 Print 8조건도 type1+명시 TTF 대체만500, implicit/type2는605다.
    // 큰 글자 합성본의 미검증 배치를 고정하지 않고 실제 완료 원문을 검사한다.
    let core = pii_declared_program_core();
    for (page, expected_count, bold) in [(18, 2, true), (43, 4, false)] {
        let trace: Value = serde_json::from_str(
            &core
                .get_font_decision_trace_native(page - 1, r#"{"maxCharacters":4096}"#)
                .unwrap(),
        )
        .unwrap();
        let angles: Vec<_> = trace["records"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|r| {
                matches!(r["source"]["character"].as_str(), Some("<" | ">"))
                    && r["document"]["face"] == "HCI Poppy"
            })
            .collect();
        assert_eq!(
            angles.len(),
            expected_count,
            "원문 제목의 꺾쇠 누락·중복 금지"
        );
        for decision in angles {
            let lang = decision["document"]["languageSlot"].as_u64().unwrap() as usize;
            let shape = &core.document().doc_info.char_shapes
                [decision["source"]["charShapeId"].as_u64().unwrap() as usize];
            let font = &core.document().doc_info.font_faces[lang][shape.font_ids[lang] as usize];
            assert_eq!(font.name, "HCI Poppy");
            assert_eq!(font.alt_type, 1);
            let substitute = font.subst_font.as_ref().expect("원본의 명시 대체 프로그램");
            assert_eq!(substitute.font_type, 1);
            assert_eq!(substitute.face, "Palatino Linotype");
            assert_eq!(shape.bold, bold, "원본의 일반/굵은 프로그램 보존");
            assert_eq!(
                decision["layoutMetric"]["aliasResolvedFace"],
                "Palatino Linotype"
            );
            let size = f64::from(shape.base_size) * f64::from(shape.relative_sizes[lang]) / 100.0;
            assert!(
                (advance(decision) - size * 0.5).abs() <= 2.0,
                "독립 CID /W500과 같은 TTF 자연 전진: {decision}"
            );
        }
    }
}
#[test]
fn pii_declared_ttf_closing_angles_keep_source_order_and_independent_ends() {
    use rhwp::{
        paint::{
            builder::LayerBuilder,
            layer_tree::{LayerNode, LayerNodeKind},
            paint_op::PaintOp,
            RenderProfile,
        },
        renderer::render_tree::{BoundingBox, TextRunNode},
    };
    fn collect<'a>(node: &'a LayerNode, out: &mut Vec<(&'a BoundingBox, &'a TextRunNode)>) {
        match &node.kind {
            LayerNodeKind::Group { children, .. } => {
                for child in children {
                    collect(child, out);
                }
            }
            LayerNodeKind::ClipRect { child, .. } | LayerNodeKind::ClipPath { child, .. } => {
                collect(child, out)
            }
            LayerNodeKind::Leaf { ops } => {
                for op in ops {
                    if let PaintOp::TextRun { bbox, run, .. } = op {
                        out.push((bbox, run));
                    }
                }
            }
        }
    }
    fn owner(run: &TextRunNode, page: u32) -> bool {
        if run.section_index != Some(0) {
            return false;
        }
        if page == 18 {
            return run.para_index == Some(216) && run.cell_context.is_none();
        }
        run.cell_context.as_ref().is_some_and(|cell| {
            cell.parent_para_index == 403
                && cell.path.len() == 1
                && cell.path[0].control_index == 0
                && cell.path[0].cell_index == 2
                && matches!(cell.path[0].cell_para_index, 0 | 13)
        })
    }
    let core = pii_declared_program_core();
    // 전66쪽 Native/fresh WASM90% 및18/43쪽 양쪽100%·review/overlay 직접 판독 후 추가.
    // PDF CTM .12pt × 96/72: 18쪽 x1222, size125, W500 → 205.52 CSS px;
    // p43 x1021,size117,W500 →172.72CSSpx. 평균 점수나 후보 좌표를 근거로 삼지 않는다.
    for (page, count, label, expected_end) in
        [(18, 1, " 규제 개요 ", 205.52), (43, 2, "신  설", 172.72)]
    {
        let tree = core.build_page_render_tree(page - 1).unwrap();
        let layers = LayerBuilder::new(RenderProfile::Print).build(&tree);
        let mut all = Vec::new();
        collect(&layers.root, &mut all);
        let headings: Vec<_> = all
            .iter()
            .copied()
            .filter(|(_, r)| owner(r, page))
            .collect();
        for text in ["<", label, ">"] {
            assert_eq!(
                headings.iter().filter(|(_, r)| r.text == text).count(),
                count,
                "원본 제목의 글자·문단·셀 소속과 누락·중복 보존"
            );
        }
        let starts: Vec<_> = headings.iter().filter(|(_, r)| r.text == "<").collect();
        let labels: Vec<_> = headings.iter().filter(|(_, r)| r.text == label).collect();
        let ends: Vec<_> = headings.iter().filter(|(_, r)| r.text == ">").collect();
        for ((start, middle), end) in starts.into_iter().zip(labels).zip(ends) {
            assert!(
                start.0.x + start.0.width <= middle.0.x + 0.1,
                "앞 꺾쇠와 뒤 본문의 순서·비겹침"
            );
            assert!(
                middle.0.x + middle.0.width <= end.0.x + 0.1,
                "본문과 닫는 꺾쇠의 순서·비겹침"
            );
            assert!(
                (end.0.x + end.0.width - expected_end).abs() <= 2.0,
                "독립 Print의 제목 끝 ±2CSSpx: page={page}, actual={}",
                end.0.x + end.0.width
            );
        }
    }
}

#[test]
fn exact_primary_program_certificate_preserves_native_program_boundaries() {
    // 설치 여부가 아니라 실제 공급한 동일 TTF 프로그램의 신원을 전달한다.
    // 원본 HFT 프로그램 출처가 있는 슬롯은 같은 표시 family에도 남아야 한다.
    let snapshot = serde_json::json!([{
        "query":"휴먼명조", "family":"휴먼명조",
        "programId":"verified-primary-human-program", "trueType":true
    }]);
    let source_document = |text: &str, native_latin: bool| {
        let mut program = core("휴먼명조", text, None);
        let mut source = program.document().clone();
        for font in source.doc_info.font_faces.iter_mut().flatten() {
            font.alt_type = 2;
        }
        for shape in &mut source.doc_info.char_shapes {
            shape.bold = true;
        }
        if native_latin {
            for font in &mut source.doc_info.font_faces[1] {
                font.native_program = Some(rhwp::model::style::NativeFontProgram::HumanMyeongJo);
            }
        }
        program.set_document(source);
        program
    };
    let mut primary = source_document("가", false);
    let original = primary.export_hwpx_native().unwrap();
    let selected = FontEnvironment::from_available_programs(
        &primary.document().doc_info,
        &snapshot.to_string(),
    )
    .unwrap()
    .expect("주 프로그램의 실제 신원을 스타일 해소에 전달");
    primary.set_font_environment(Some(selected)).unwrap();
    assert!(
        (advance(&record(&primary, "가")) - 7500.0).abs() <= 2.0,
        "주 TrueType 글꼴 폭에 원본 구형 글꼴의 굵기 보정을 더하지 않는다"
    );
    assert_eq!(primary.export_hwpx_native().unwrap(), original);

    // 단일 언어 run으로 실제 원 프로그램을 선택한다. 혼합 run의 언어 병합과
    // 메트릭 조회 이름의 정규화 차이를 프로그램 소유 검증에 혼동하지 않는다.
    let mut native = source_document("A", true);
    let native_before = record(&native, "A")["layoutMetric"].clone();
    let original_native = native.export_hwpx_native().unwrap();
    let selected = FontEnvironment::from_available_programs(
        &native.document().doc_info,
        &snapshot.to_string(),
    )
    .unwrap()
    .expect("다른 슬롯의 TTF 인증은 유지");
    native.set_font_environment(Some(selected)).unwrap();
    let native_after = record(&native, "A")["layoutMetric"].clone();
    // 요청 이름의 한글/영문 alias 표기 대신 실제 해소 프로그램과 전진을 비교한다.
    for field in [
        "aliasResolvedFace",
        "metricEntry",
        "widthSource",
        "baseAdvanceHwpunit",
        "finalAdvanceHwpunit",
        "transforms",
    ] {
        assert_eq!(
            native_after[field], native_before[field],
            "다른 슬롯의 TTF 인증은 원 프로그램의 실제 메트릭을 바꾸지 않는다:{field}"
        );
    }
    assert_eq!(native.export_hwpx_native().unwrap(), original_native);

    let mut presence_only = snapshot.clone();
    presence_only[0]["trueType"] = false.into();
    assert!(FontEnvironment::from_available_programs(
        &primary.document().doc_info,
        &presence_only.to_string(),
    )
    .unwrap()
    .is_none());
    let mut source = native.document().clone();
    for font in source.doc_info.font_faces.iter_mut().flatten() {
        font.native_program = Some(rhwp::model::style::NativeFontProgram::HumanMyeongJo);
    }
    assert!(
        FontEnvironment::from_available_programs(&source.doc_info, &snapshot.to_string())
            .unwrap()
            .is_none(),
        "원 프로그램 출처가 있는 문서는 설치된 TTF로 승격하지 않는다"
    );
}

#[test]
fn supplied_static_ttf_keeps_its_text_device_frame_after_metric_compaction() {
    use rhwp::paint::{LayerNode, LayerNodeKind, PaintOp, RenderProfile};
    use rhwp::renderer::render_tree::{BoundingBox, RectangleNode, RenderNode, RenderNodeType};
    fn collect(node: &LayerNode, found: &mut Vec<bool>) {
        match &node.kind {
            LayerNodeKind::Group { children, .. } => {
                for child in children {
                    collect(child, found);
                }
            }
            LayerNodeKind::ClipRect { child, .. } | LayerNodeKind::ClipPath { child, .. } => {
                collect(child, found)
            }
            LayerNodeKind::Leaf { ops } => {
                for op in ops {
                    if let PaintOp::TextRun {
                        run,
                        paint_transform,
                        ..
                    } = op
                    {
                        if run.text.contains('가') {
                            found.push(paint_transform.is_some());
                        }
                    }
                }
            }
        }
    }
    let programs: [(&str, Option<&[u8]>); 4] = [
        ("missing", None),
        (
            "static",
            Some(include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/tests/fixtures/fonts/RHWPEquationCJKRegular.ttf"
            ))),
        ),
        (
            "cff",
            Some(include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/tests/fixtures/fonts/RHWPHftOutline.otf"
            ))),
        ),
        (
            "variable",
            Some(include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/ttfs/redistributable/happiness-sans/HappinessSansVF.ttf"
            ))),
        ),
    ];
    for (name, bytes) in programs {
        for preserve in [true, false] {
            let mut document = core("휴먼명조", "가", None);
            let mut raw = document.document().clone();
            for font in raw.doc_info.font_faces.iter_mut().flatten() {
                font.alt_type = 2;
            }
            document.set_document(raw);
            let family = "RHWP Supplied Paint Program";
            let environment = serde_json::json!({"id":"supplied-paint-kind", "substitutions":{"휴먼명조":family}, "trueTypeFaces":[family], "preserveSourceMetrics":preserve});
            document
                .set_font_environment(Some(
                    FontEnvironment::from_json(&environment.to_string()).unwrap(),
                ))
                .unwrap();
            let before = advance(&record(&document, "가"));
            if let Some(bytes) = bytes {
                document
                    .prepare_native_otf_fonts_with(|request| {
                        (request.family.split(',').any(|name| name.trim() == family))
                            .then(|| (bytes.to_vec(), 0))
                    })
                    .unwrap();
            }
            if name == "static" && preserve {
                assert_eq!(
                    before,
                    advance(&record(&document, "가")),
                    "paint format evidence must not replace the original advance"
                );
            }
            assert!(
                document
                    .document()
                    .doc_info
                    .font_faces
                    .iter()
                    .flatten()
                    .all(|face| face.alt_type == 2),
                "supplied program kind does not rewrite source font types"
            );
            for profile in [
                RenderProfile::Print,
                RenderProfile::Screen,
                RenderProfile::HighQuality,
            ] {
                for after_fill in [false, true] {
                    let mut render = document.build_page_render_tree(0).unwrap();
                    if after_fill {
                        render.root.children.insert(
                            0,
                            RenderNode::new(
                                u32::MAX,
                                RenderNodeType::Rectangle(RectangleNode {
                                    control_index: Some(0),
                                    ..RectangleNode::new(
                                        0.0,
                                        rhwp::renderer::ShapeStyle {
                                            fill_color: Some(0),
                                            ..Default::default()
                                        },
                                        None,
                                    )
                                }),
                                BoundingBox::new(0.0, 0.0, 10.0, 10.0),
                            ),
                        );
                    }
                    let paint = rhwp::paint::LayerBuilder::new(profile).build(&render);
                    let mut found = Vec::new();
                    collect(&paint.root, &mut found);
                    assert!(!found.is_empty(), "the actual source text must reach paint");
                    let expected = name == "static" && preserve && profile == RenderProfile::Print;
                    assert!(found.iter().all(|frame| *frame == expected), "{name}, preserve={preserve}, profile={profile:?}, after_fill={after_fill}, frames={found:?}");
                }
            }
        }
    }
}
