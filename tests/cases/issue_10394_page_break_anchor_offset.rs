//! 관계형·고정형 — [#10394] 쪽 나누기 문단의 쪽 머리 자리차지 표는 세로 오프셋을 적용한다.
//! 주석 갱신 2026-12-16 10:00 KST(새 파일). 측정 2026-12-16, source 726e0b6036.
//! 측정: `scripts/visual_sweep.py --silhouette-only` 96 DPI, `silhouette_raw_match_percent`,
//! 기준 `pdf/issue10394/suseong-handbook-p29-31-hancom2020.pdf`(한컴 2020 Print, 4쪽).
//! 발췌본 4쪽 — Native: 1 100.00 · 2 100.00 · 3 100.00 · 4 99.87(최저 99.87),
//! fresh WASM: 1~4 100.00(최저 100.00). 수정 전 Native 2쪽 59.08.
//! 증거: `mydocs/pr/assets/issue_10394/{native,wasm}/suseong-handbook-p29-31_silhouette.tsv`.
//!
//! 근거: 수성문화재단 경영평가 편람(HWP 5.0.5.0) 29~31쪽 발췌본(rhwp `extract-pages`, 저장 줄
//! 보존). 2쪽 첫 문단(원본 `pi=236`)은 쪽 나누기 문단이고 그 자리차지 표(문단 기준, 위아래)의
//! 세로 오프셋은 502HU 다. 앞 문단(1쪽 머리의 글자처럼 취급한 표 한 줄)과 이 문단의 저장 첫 줄
//! vpos 가 모두 0 이라 되감김 비교(#4068)로는 「이 단에서 시작한 앵커」로 읽히지 않았다.
//! 한컴 2020 Print(11.0.0.9172) 는 오프셋을 적용해 2쪽 표 윗 괘선을 오프셋 0 인 3쪽 같은 표보다
//! 6px(96 DPI 래스터, 502HU = 6.69px) 아래에 둔다.
//!
//! 반례 경계: 나누기 없이 앞 쪽에서 넘어온 표는 종전대로 오프셋을 버린다(#4068,
//! `issue_4068_column_top_table_outer_margin`).
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;

const SAMPLE: &str = "samples/issue10394/suseong-handbook-p29-31.hwp";

/// 한컴 2020 Print 전체 쪽 수(`pdf/issue10394/suseong-handbook-p29-31-hancom2020.pdf`).
const HANCOM_PAGE_COUNT: usize = 4;

/// 2쪽 표의 원본 세로 오프셋(문단 기준).
const PAGE2_TABLE_VERTICAL_OFFSET_HU: f64 = 502.0;

fn first_text_y(svg: &str, glyph: &str) -> f64 {
    let needle = format!(">{glyph}</text>");
    let end = svg.find(&needle).expect("glyph");
    let start = svg[..end].rfind("<text").expect("text element");
    let element = &svg[start..end];
    let y = element.split(" y=\"").nth(1).expect("y attribute");
    y[..y.find('"').unwrap()].parse().expect("y value")
}

fn svg_text(svg: &str) -> String {
    let mut out = String::new();
    for cap in svg.split("</text>") {
        if let Some(i) = cap.rfind('>') {
            out.push_str(&cap[i + 1..]);
        }
    }
    out.chars().filter(|c| !c.is_whitespace()).collect()
}

#[test]
fn page_break_anchor_keeps_table_vertical_offset() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE);
    let core = DocumentCore::from_bytes(&std::fs::read(&path).expect("read fixture"))
        .expect("open fixture");
    assert_eq!(
        core.page_count() as usize,
        HANCOM_PAGE_COUNT,
        "한컴 2020 Print 쪽 수"
    );

    let svgs: Vec<String> = (0..core.page_count() as u32)
        .map(|page| core.render_page_svg_native(page).expect("svg"))
        .collect();
    // 2·3쪽은 각자 지표 표 하나를 쪽 머리에 둔다.
    assert!(
        svg_text(&svgs[1]).contains("복리후생비집행및공개"),
        "2쪽 표 소속"
    );
    assert!(
        !svg_text(&svgs[2]).contains("복리후생비집행및공개"),
        "2쪽 표가 3쪽에 중복"
    );

    // 같은 모양의 표에서 첫 칸 「지 표 명」의 글자 위치 차이는 두 표의 세로 원점 차이다.
    let offset_px = PAGE2_TABLE_VERTICAL_OFFSET_HU * 96.0 / 7200.0;
    let delta = first_text_y(&svgs[1], "지") - first_text_y(&svgs[2], "지");
    assert!(
        (delta - offset_px).abs() < 0.5,
        "쪽 나누기 문단의 표는 세로 오프셋 {offset_px:.2}px 만큼 아래여야 함 — 실제 {delta:.2}px"
    );
}
