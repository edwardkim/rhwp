//! 관계형 회귀: 문단·단 기준으로 띄운 그림이 저장된 앞뒤 순서대로 그려지는지 검사한다.
//! 입력·기준: 이 파일의 합성 그림·도형. 문서에 놓인 차례와 저장 순위를 엇갈리게 두고 SVG 그리기
//! 순서와 배치 조회의 순위를 대조하며 절대 좌표는 고정하지 않는다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use serde_json::{json, Value};

const LOGO: &[u8] = include_bytes!("../../assets/logo/logo-16.png");

/// (폭 HWPUNIT, SVG 폭 px)
const FIRST: (u32, u32) = (6000, 80);
const SECOND: (u32, u32) = (7500, 100);

fn document_with_two_pictures(wrap: &str, horz: &str, first_rank: i32) -> DocumentCore {
    let mut doc = DocumentCore::new_empty();
    doc.create_blank_document_native().unwrap();
    doc.insert_text_native(0, 0, 0, "Order specimen").unwrap();
    for (width, _) in [SECOND, FIRST] {
        let inserted: Value = serde_json::from_str(
            &doc.insert_picture_native(
                0,
                0,
                0,
                &[],
                LOGO,
                width,
                width,
                16,
                16,
                "png",
                "",
                None,
                None,
            )
            .unwrap(),
        )
        .unwrap();
        doc.set_picture_properties_native(
            0,
            inserted["paraIdx"].as_u64().unwrap() as usize,
            inserted["controlIdx"].as_u64().unwrap() as usize,
            &json!({
                "treatAsChar": false, "textWrap": wrap,
                "vertRelTo": "Para", "horzRelTo": horz,
                "vertOffset": 0, "horzOffset": 0,
            })
            .to_string(),
        )
        .unwrap();
    }
    let mut document = doc.document().clone();
    let mut ranked = 0;
    for control in document.sections[0]
        .paragraphs
        .iter_mut()
        .flat_map(|para| para.controls.iter_mut())
    {
        if let Control::Picture(picture) = control {
            picture.common.z_order = if picture.common.width == FIRST.0 {
                first_rank
            } else {
                2
            };
            ranked += 1;
        }
    }
    assert_eq!(ranked, 2, "그림 두 개");
    document.sections[0].raw_stream = None;
    doc.set_document(document);
    doc
}

fn assert_order(doc: &DocumentCore, first_rank: i32, label: &str) {
    let layout: Value =
        serde_json::from_str(&doc.get_page_control_layout_native(0).unwrap()).unwrap();
    let ranks: Vec<i64> = layout["controls"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|row| row["type"] == "image")
        .map(|row| row["zOrder"].as_i64().unwrap())
        .collect();
    assert_eq!(ranks.len(), 2, "{label}: 그림 두 개가 배치된다");
    assert!(
        ranks.contains(&i64::from(first_rank)) && ranks.contains(&2),
        "{label}: 배치 조회가 저장 순위를 낸다 {ranks:?}"
    );

    let svg = doc.render_page_svg_native(0).unwrap();
    let position = |width: u32| {
        svg.find(&format!("width=\"{width}\" height=\"{width}\""))
            .unwrap_or_else(|| panic!("{label}: 폭 {width} 그림"))
    };
    assert_eq!(
        position(FIRST.1) > position(SECOND.1),
        first_rank > 2,
        "{label}: 순위가 큰 그림을 나중에 그린다"
    );
}

fn verify(wrap: &str, horz: &str, first_rank: i32) {
    let doc = document_with_two_pictures(wrap, horz, first_rank);
    let label = format!("{wrap}/{horz}/{first_rank}");
    assert_order(&doc, first_rank, &label);
    for (kind, bytes) in [
        ("HWP", doc.export_hwp_with_adapter_snapshot().unwrap()),
        ("HWPX", doc.export_hwpx_native().unwrap()),
    ] {
        let reopened = DocumentCore::from_bytes(&bytes).unwrap();
        assert_order(&reopened, first_rank, &format!("{label}/{kind}"));
    }
}

#[test]
fn pictures_in_front_of_text_follow_stored_rank() {
    verify("InFrontOfText", "Para", 5);
    verify("InFrontOfText", "Column", 5);
}

#[test]
fn pictures_behind_text_follow_stored_rank() {
    verify("BehindText", "Para", 5);
    verify("BehindText", "Column", 5);
}

#[test]
fn pictures_already_in_document_order_stay_in_order() {
    verify("InFrontOfText", "Para", 1);
    verify("BehindText", "Column", 1);
}

/// 한글 2022에서 만든 견본. 빨강(왼쪽)·파랑(오른쪽) 네모를 여섯 묶음으로 겹쳤고, 2·3·5·6번은
/// 먼저 넣은 빨강을 「맨 앞으로」 보냈다. 기준 출력은
/// `pdf/picture-paint-order/overlapping_pictures-2022.pdf`이다.
#[test]
fn hancom_specimen_paints_the_front_picture_last() {
    let red_in_front = [false, true, true, false, true, true];
    for (kind, bytes) in [
        (
            "HWP",
            &include_bytes!("../../samples/picture-paint-order/overlapping_pictures.hwp")[..],
        ),
        (
            "HWPX",
            &include_bytes!("../../samples/picture-paint-order/overlapping_pictures.hwpx")[..],
        ),
    ] {
        let doc = DocumentCore::from_bytes(bytes).unwrap();
        assert_eq!(doc.page_count(), 1, "{kind}: 쪽 수");
        let svg = doc.render_page_svg_native(0).unwrap();
        // (y, x, 그린 차례)
        let mut drawn: Vec<(f64, f64, usize)> = svg
            .match_indices("<image ")
            .enumerate()
            .map(|(turn, (at, _))| {
                let tag = &svg[at..];
                let number = |key: &str| {
                    let from = tag.find(key).expect(key) + key.len();
                    let len = tag[from..].find('"').expect("따옴표");
                    tag[from..from + len].parse::<f64>().expect("좌표")
                };
                (number(" y=\""), number(" x=\""), turn)
            })
            .collect();
        assert_eq!(drawn.len(), 12, "{kind}: 그림 열두 개");
        drawn.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (group, pair) in drawn.chunks(2).enumerate() {
            let (red, blue) = (pair[0], pair[1]);
            assert!(red.1 < blue.1, "{kind} {}번: 빨강이 왼쪽", group + 1);
            assert_eq!(
                red.2 > blue.2,
                red_in_front[group],
                "{kind} {}번: 앞에 놓인 그림을 나중에 그린다",
                group + 1
            );
        }
    }
}
