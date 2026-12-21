//! 관계형 검사. 원문 기호에 따른 윤곽과 전진폭, 옛한글의 표시 위치와 반복 저장을 비교한다.
//! 주석 갱신 2026-12-21T20:23:46+09:00 (신규 파일).
//! 2026-12-21 측정. scripts/visual_sweep.py --silhouette-only, 96 DPI, 색상 경계 보정 전 2px 실루엣.
//! samples/issue7153/symbol-styles.hwpx 1쪽과 전체 1쪽 최저 Native 100.00%, fresh WASM 100.00%.
//! 한컴 2020 출력 pdf/issue7153/symbol-styles-2020.pdf 및 mydocs/report/assets/issue7153/README.md.
use rhwp::{
    parser::hwp3::johab::{decode_johab, decode_johab_araea_jamo},
    renderer::pua_oldhangul::map_pua_old_hangul,
    DocumentCore,
};
use serde_json::Value;

const ROUND: char = '\u{f09e}';
const SQUARE: char = '\u{f0a0}';

fn collect_runs(value: &Value, out: &mut Vec<Value>) {
    match value {
        Value::Object(_) if value["type"] == "textRun" => out.push(value.clone()),
        Value::Object(map) => map.values().for_each(|item| collect_runs(item, out)),
        Value::Array(items) => items.iter().for_each(|item| collect_runs(item, out)),
        _ => {}
    }
}

fn runs(core: &DocumentCore) -> Vec<Value> {
    let json = core.get_page_layer_tree_native(0).unwrap();
    let mut result = Vec::new();
    collect_runs(&serde_json::from_str(&json).unwrap(), &mut result);
    result
}

fn load() -> DocumentCore {
    DocumentCore::from_bytes(include_bytes!("../../samples/issue7153/symbol-styles.hwpx")).unwrap()
}

#[test]
fn old_hangul_and_ksc_coordinates_keep_their_own_decoders() {
    // HWP 3의 hchar와 HWP 5의 UTF-16 코드 단위가 같은 숫자여도 의미는 다르다.
    assert_eq!(decode_johab(0xf06c), '\u{8918}');
    assert_eq!(decode_johab(0xf09e), '\u{f9ca}');
    assert_eq!(decode_johab(0xf0a0), '\u{f9cb}');
    assert_eq!(decode_johab(0x3441), '■');
    assert_eq!(decode_johab(0x343b), '○');
    let (cho, jung, jong) = decode_johab_araea_jamo(0xd3c5).unwrap();
    assert_eq!(
        map_pua_old_hangul('\u{f53a}').unwrap(),
        [cho.unwrap(), jung, jong.unwrap()]
    );
    for ch in [ROUND, SQUARE, '\u{f06c}', '\u{f09f}'] {
        assert!(map_pua_old_hangul(ch).is_none());
    }
}

#[test]
fn body_and_marker_share_shapes_without_converting_literal_unicode() {
    let core = load();
    let ops = runs(&core);
    let mut kinds = Vec::new();
    for run in &ops {
        let Some(ink) = run["symbolInk"].as_array() else {
            continue;
        };
        let source = run["text"].as_str().unwrap();
        for shape in ink {
            let index = shape[0].as_u64().unwrap() as usize;
            let ch = source.chars().nth(index).unwrap();
            let kind = shape[1].as_str().unwrap();
            assert_eq!(
                kind,
                match ch {
                    SQUARE => "rectangle",
                    ROUND | '\u{f06c}' | '\u{f09f}' => "ellipse",
                    _ => panic!("일반 기호에 문자표 윤곽이 적용됨 {ch:?}"),
                }
            );
            let pos = run["positions"].as_array().unwrap();
            let advance = pos[index + 1].as_f64().unwrap() - pos[index].as_f64().unwrap();
            let (cx, rx) = (shape[2].as_f64().unwrap(), shape[4].as_f64().unwrap());
            assert!(
                cx > rx && cx + rx < advance,
                "기호가 다음 글자를 침범한다 {shape:?}"
            );
            kinds.push((ch, shape, advance));
        }
    }
    // 본문 두 줄의 네 기호, 자모 뒤의 두 기호, 글머리표 네 개.
    let row = "\u{f09e}\u{f0a0}\u{f06c}\u{f09f}";
    assert_eq!(
        kinds.iter().map(|pair| pair.0).collect::<String>(),
        format!("{row}{row}{SQUARE}{ROUND}{row}")
    );
    for start in [0, 4] {
        let round = kinds[start].1.as_array().unwrap();
        let square = kinds[start + 1].1.as_array().unwrap();
        // 독립 인쇄본의 두 작은 기호는 중심과 크기가 같고 윤곽만 다르다.
        assert_eq!(&round[2..], &square[2..]);
        assert_eq!(kinds[start].2, kinds[start + 1].2);
        // 폭은 글리프 자체가 소유한다. 일반 가운뎃점이나 전각 예약 칸으로 재지 않는다.
        assert!(kinds[start].2 < kinds[start + 3].2 && kinds[start + 3].2 < kinds[start + 2].2);
    }
    for (i, ratio) in [(0, 0.8), (4, 1.25)] {
        let shape = kinds[i].1;
        assert!((shape[4].as_f64().unwrap() / shape[5].as_f64().unwrap() - ratio).abs() < 1e-5);
    }
    for (body, marker) in [(4, 10), (5, 11), (2, 12), (3, 13)] {
        assert_eq!(kinds[body], kinds[marker]);
    }
}

#[test]
fn a_legacy_hangul_cluster_does_not_steal_the_following_sign() {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core.insert_text_native(0, 0, 0, "\u{f53a}\u{f0a0}\u{f09e}")
        .unwrap();
    let ops = runs(&core);
    let run = ops
        .iter()
        .find(|op| op["text"].as_str().is_some_and(|t| t.contains('\u{f53a}')))
        .unwrap();
    let marks = run["symbolInk"].as_array().unwrap();
    let jamo_count = map_pua_old_hangul('\u{f53a}').unwrap().len();
    assert_eq!(marks.len(), 2);
    assert_eq!(marks[0][0], jamo_count);
    assert_eq!(marks[0][1], "rectangle");
    assert_eq!(marks[1][0], jamo_count + 1);
    assert_eq!(marks[1][1], "ellipse");
}

#[test]
fn two_edit_and_save_cycles_keep_bullet_keys_and_literal_text() {
    for hwpx in [false, true] {
        let mut core = load();
        let originals = core
            .document()
            .doc_info
            .bullets
            .iter()
            .map(|b| b.bullet_char)
            .collect::<String>();
        assert_eq!(originals, "\u{f09e}\u{f0a0}\u{f06c}\u{f09f}");
        for _ in 0..2 {
            core.insert_text_native(0, 1, 0, "Z").unwrap();
            let input = core.document().sections[0]
                .paragraphs
                .iter()
                .map(|p| p.text.to_string())
                .collect::<Vec<_>>();
            let bytes = if hwpx {
                core.export_hwpx_native().unwrap()
            } else {
                core.export_hwp_native().unwrap()
            };
            core = DocumentCore::from_bytes(&bytes).unwrap();
            assert_eq!(
                core.document()
                    .doc_info
                    .bullets
                    .iter()
                    .map(|b| b.bullet_char)
                    .collect::<String>(),
                originals
            );
            assert_eq!(
                core.document().sections[0]
                    .paragraphs
                    .iter()
                    .map(|p| p.text.to_string())
                    .collect::<Vec<_>>(),
                input
            );
        }
    }
}
