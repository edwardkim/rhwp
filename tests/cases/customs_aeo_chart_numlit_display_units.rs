//! 관계형(막대 길이 비율·레이블 값): 서식 문자열로 저장된 `c:numLit` 값과 값축 표시 단위.
//! 주석 갱신: 2026-12-12 (새 파일).
//!
//! 관세청 보도자료(korea.kr 2026-12-11 게시) 2쪽의 두 OOXML 차트는 값을 `c:numLit` 에
//! 서식이 입혀진 문자열로 저장한다. 예: `<c:v xml:space="preserve"> 254,267,546</c:v>`.
//! 앞뒤 공백과 천 단위 쉼표 때문에 평문 해석이 실패해 수정 전 rhwp 는 모든 값을 0 으로 읽었고,
//! 두 차트 모두 막대가 사라졌다. 값축의 `c:dispUnits/c:builtInUnit val="hundredMillions"` 도
//! 무시해, 축 최댓값 `500000000` 이 그대로 눈금 라벨로 그려졌다.
//!
//! 한컴 2020 독립 Print와 배포처의 한컴 2022 PDF 모두 왼쪽 차트는 0~30 축(간격 5)에
//! 막대 2.5/9.2/26.2/10.8, 오른쪽 누적 차트는 0~5 축(간격 0.5)에 수입 1.5 · 수출 2.2 ·
//! 수출입 5.0이다. 왼쪽에는 범주 두 개가, 오른쪽에는 한 개가 세로쓰기로 남는다.
//!
//! 오른쪽 차트의 레이블은 점별 `c:dLbl` 이 `numFmt="0.0_);[빨강](0.0)"`·`showSerName=1`·
//! 구분자 " " 를 지정하므로 한컴은 "수입 1.5" 처럼 계열 이름과 서식 값을 함께 쓴다. 두 차트
//! 모두 `c:legend` 요소가 없고 기준 PDF 에도 범례가 없다. 주석 갱신: 2026-12-13.
//!
//! - `samples/customs-aeo-chart-numlit/156793437-aeo-formatted-numlit-chart.hwpx`
//!   (SHA-256 `b183614909dc3ea163674955281f2995a3892bf76990644a29404da3a9847b52`) ↔
//!   `pdf/customs-aeo-chart-numlit/156793437-aeo-formatted-numlit-chart-2020.pdf` (9쪽).
#![cfg(not(target_arch = "wasm32"))]

use rhwp::DocumentCore;

const INPUT: &[u8] = include_bytes!(
    "../../samples/customs-aeo-chart-numlit/156793437-aeo-formatted-numlit-chart.hwpx"
);

/// 원본 `c:numLit` 값(원) — 왼쪽 차트 `중소/중견/대기업/전체`.
const SIZE_VALUES: [f64; 4] = [
    254_267_546.0,
    921_201_534.0,
    2_619_765_727.0,
    1_080_903_403.0,
];

fn charts(svg: &roxmltree::Document<'_>) -> Vec<roxmltree::NodeId> {
    svg.descendants()
        .filter(|n| n.has_tag_name("g") && n.attribute("class") == Some("hwp-ooxml-chart"))
        .map(|n| n.id())
        .collect()
}

fn texts(svg: &roxmltree::Document<'_>, chart: roxmltree::NodeId) -> Vec<String> {
    svg.get_node(chart)
        .unwrap()
        .descendants()
        .filter(|n| n.has_tag_name("text"))
        .filter_map(|n| n.text().map(str::to_string))
        .collect()
}

#[test]
fn formatted_numlit_values_and_display_units_draw_scaled_bars() {
    let core = DocumentCore::from_bytes(INPUT).expect("원본 배치");
    let svg = core.render_page_svg_native(1).expect("2쪽 SVG");
    let doc = roxmltree::Document::parse(&svg).expect("SVG XML");
    let ids = charts(&doc);
    assert_eq!(ids.len(), 2, "2쪽 차트 두 개");

    // 왼쪽 묶은 가로 막대: 막대 길이 비율이 원본 값 비율과 같다 (0 으로 읽으면 길이 0).
    let left = doc.get_node(ids[0]).unwrap();
    let widths: Vec<f64> = left
        .descendants()
        .filter(|n| {
            n.has_tag_name("rect")
                && n.attribute("class").is_none()
                && n.attribute("fill") == Some("#6183d7")
        })
        .map(|n| n.attribute("width").unwrap().parse().unwrap())
        .collect();
    assert_eq!(widths.len(), SIZE_VALUES.len(), "막대 네 개: {widths:?}");
    for (w, v) in widths.iter().zip(SIZE_VALUES) {
        let expected = widths[0] * v / SIZE_VALUES[0];
        assert!(
            widths[0] > 1.0 && (w - expected).abs() <= expected * 0.01,
            "막대 길이 {widths:?} 가 값 비율 {SIZE_VALUES:?} 과 다르다"
        );
    }
    let left_texts = texts(&doc, ids[0]);
    let tick_labels = |texts: &[String]| {
        texts
            .iter()
            .filter_map(|t| t.parse::<f64>().ok())
            .collect::<Vec<_>>()
    };
    assert_eq!(tick_labels(&left_texts), [0., 5., 10., 15., 20., 25., 30.]);
    let visible: Vec<_> = left_texts
        .iter()
        .map(String::as_str)
        .filter(|t| ["중소(136)", "중견(102)", "대기업(86)", "전체(324)"].contains(t))
        .collect();
    assert_eq!(visible, ["중소(136)", "대기업(86)"]);

    // 오른쪽 누적 가로 막대: 값축 max=500000000 은 억 단위로 5, 데이터 레이블도 억 단위.
    let right_texts = texts(&doc, ids[1]);
    assert_eq!(
        tick_labels(&right_texts),
        [0., 0.5, 1., 1.5, 2., 2.5, 3., 3.5, 4., 4.5, 5.]
    );
    assert!(!right_texts.iter().any(|t| t == "개별부문"));
    let vertical: Vec<_> = doc
        .get_node(ids[1])
        .unwrap()
        .descendants()
        .filter(|n| n.has_tag_name("text") && n.attribute("writing-mode") == Some("vertical-rl"))
        .filter_map(|n| n.text())
        .collect();
    assert_eq!(vertical, ["동시취득"]);
    for t in left_texts.iter().chain(&right_texts) {
        assert!(
            !(t.len() >= 7 && t.bytes().all(|b| b.is_ascii_digit())),
            "원 단위 숫자가 라벨로 남았다: {t}"
        );
    }
    let labels: Vec<String> = doc
        .get_node(ids[1])
        .unwrap()
        .descendants()
        .filter(|n| n.attribute("class") == Some("hwp-chart-data-label"))
        .filter_map(|n| n.text().map(str::to_string))
        .collect();
    let mut sorted = labels.clone();
    sorted.sort();
    assert_eq!(
        sorted,
        ["수입 1.5", "수출 2.2", "수출입 5.0"],
        "점별 레이블 서식·계열 이름: {labels:?}"
    );

    // `c:legend` 가 없는 두 차트는 범례를 그리지 않는다 (기준 PDF 도 범례 없음).
    for id in &ids {
        let keys = doc
            .get_node(*id)
            .unwrap()
            .descendants()
            .filter(|n| n.attribute("class") == Some("hwp-chart-legend-key"))
            .count();
        assert_eq!(keys, 0, "c:legend 없는 차트에 범례 키");
    }
}
