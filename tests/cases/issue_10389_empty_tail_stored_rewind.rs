//! 관계형·고정형 — [#10389] 쪽 나누기 앞 빈 문단의 저장 줄이 새 쪽으로 되감겨 있으면 흡수하지 않는다.
//! 주석 갱신 MEASURE_STAMP.
//! MEASURE_BODY
//!
//! 근거: 수성문화재단 경영평가 편람(HWP 5.0.5.0) 2쪽 목차 끝의 빈 문단 `pi=40` 은 저장 첫 줄
//! vpos 가 300 으로 앞 문단 저장 끝(64572)보다 앞이다 — 저장본이 이 줄을 새 쪽 머리에 두었다.
//! 공식 한컴 2020 Print(11.0.0.9172)도 이 줄을 3쪽으로 넘겨 쪽번호(- 3 -)만 남은 빈 쪽을 만들고,
//! 「제1장」 표지(`pi=41`, 쪽 나누기)는 4쪽에 둔다. 원본 78쪽 문서와 1~6쪽 발췌본(rhwp
//! `extract-pages`, 저장 줄 보존) 모두 한컴 쪽수와 같아야 한다.
//!
//! 반례 경계: 저장 줄이 앞 쪽에 이어져 있는 빈 문단은 종전대로 흡수한다(#967·#1706).
//! 저장 줄이 없는 합성 줄은 #7429 의 실제 줄 상자 판정을 따른다
//! (`issue_7429_inkless_tail_needs_full_line`).
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;

const SAMPLE: &str = "samples/issue10389/suseong-handbook-p1-6.hwp";

/// 한컴 2020 Print 전체 쪽 수(`pdf/issue10389/suseong-handbook-p1-6-hancom2020.pdf`).
const HANCOM_PAGE_COUNT: usize = 7;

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
fn empty_tail_stored_on_next_page_keeps_the_blank_page() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE);
    let core = DocumentCore::from_bytes(&std::fs::read(&path).expect("read fixture"))
        .expect("open fixture");
    let texts: Vec<String> = (0..core.page_count() as u32)
        .map(|page| svg_text(&core.render_page_svg_native(page).expect("svg")))
        .collect();

    assert_eq!(
        texts.len(),
        HANCOM_PAGE_COUNT,
        "한컴 2020 Print 는 저장 줄이 새 쪽으로 되감긴 빈 문단을 넘겨 7쪽이다"
    );
    // 목차 쪽 다음은 쪽번호만 남은 빈 쪽이고, 그 다음 쪽이 「제1장」 표지다.
    assert!(texts[1].contains("CONTENTS"), "2쪽은 목차여야 함");
    assert_eq!(
        texts[2].replace('-', ""),
        "3",
        "3쪽은 쪽번호(- 3 -)만 남은 빈 쪽이어야 함 — 실제 {:?}",
        texts[2]
    );
    assert!(
        texts[3].contains("제1장") && !texts[2].contains("제1장"),
        "「제1장」 표지는 빈 쪽 다음 4쪽이어야 함"
    );
    // 뒤 내용은 빠지거나 겹치지 않고 표지 다음에 같은 순서로 이어진다.
    // (목차에 같은 제목이 있으므로 마지막 「나. 사회적 책임」은 아래에서 쪽 머리로 본다.)
    let order = [
        "CONTENTS",
        "제1장",
        "가.평가의목적",
        "1.2경영실적평가평정방법",
    ];
    let pages: Vec<usize> = order
        .iter()
        .map(|needle| {
            let hits: Vec<usize> = texts
                .iter()
                .enumerate()
                .filter(|(_, t)| t.contains(needle))
                .map(|(i, _)| i)
                .collect();
            assert_eq!(hits.len(), 1, "{needle} 는 한 쪽에만 있어야 함 — {hits:?}");
            hits[0]
        })
        .collect();
    assert_eq!(
        pages,
        vec![1, 3, 4, 5],
        "한컴 2020 Print 의 쪽 소속과 같아야 함"
    );
    assert!(
        texts[6].starts_with("나.사회적책임"),
        "마지막 7쪽은 「나. 사회적 책임」으로 시작해야 함 — 실제 {:?}",
        texts[6]
    );
}
