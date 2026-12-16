//! 관계형 — [#10370] Wingdings 글머리표 U+F06C 는 원 프로그램 윤곽의 꽉 찬 원으로 그리고 본문 앞에서 끝난다.
//! 주석 갱신 2026-12-16 04:19 KST(Asia/Seoul).
//! 측정 2026-12-16, `scripts/visual_sweep.py --silhouette-only` 의 silhouette_raw_match_percent(색상 경계 보정 전 2px
//! 내용 실루엣), 96dpi. Native 는 release-test `rhwp`, fresh WASM 은 `scripts/wasm-pack-locked.sh` 의 web 패키지
//! (통합 스택 head `4a2a4d99f5` 소스, 이 시험 파일만 다른 최종 head 와 바이너리 SHA-256 동일).
//! 대상 340쪽: Native 100.00, fresh WASM 100.00.
//! 1191000 전쪽 391쪽(PDF 391쪽): Native 최저 96.67(293쪽)·fresh WASM 최저 96.68(293쪽), 98% 미만은 293·344쪽(글꼴 예외).
//! 증거: `mydocs/pr/assets/issue_10345/`(전쪽 TSV).
//!
//! 근거: 1191000 「과학기술정책 역량 강화방안」 엔진 2020 Print(Hwp 11.0.0.9172) 340쪽의 글머리표
//! 17개는 `INPILL+Wingdings-Regular` glyph 3 이고 잉크 상자가 6.4×6.5pt(11pt)다. 내장 프로그램:
//! UPEM 2048, advance 1529, 윤곽 (173,148)..(1358,1332) → 지름 1185/2048 = 0.579em.
//! 문단 머리(DocInfo BULLET 2: attr 0x08, 거리 50%)는 bit2 가 꺼져 마커 영역이 전각 칸이다.

use rhwp::document_core::DocumentCore;

fn attr(tag: &str, name: &str) -> f64 {
    let tag = format!(" {tag}");
    let key = format!(" {name}=\"");
    let start = tag.find(&key).unwrap() + key.len();
    let end = tag[start..].find('"').unwrap() + start;
    tag[start..end].parse().unwrap()
}

#[test]
fn wingdings_black_circle_bullets_use_program_outline() {
    let bytes = include_bytes!("../../samples/issue10345/1191000_science_policy_capacity.hwp");
    let core = DocumentCore::from_bytes(bytes).unwrap();
    let svg = core.render_page_svg_native(339).expect("340쪽 SVG");
    // 11pt 본문(14.667px)의 원 지름 0.579em ≈ 8.49px.
    let size = 11.0 * 96.0 / 72.0;
    let ellipses: Vec<(f64, f64, f64, f64)> = svg
        .split("<ellipse ")
        .skip(1)
        .map(|tag| {
            let tag = &tag[..tag.find("/>").unwrap()];
            (
                attr(tag, "cx"),
                attr(tag, "cy"),
                attr(tag, "rx"),
                attr(tag, "ry"),
            )
        })
        .filter(|&(_, _, rx, _)| (2.0 * rx / size - 1185.0 / 2048.0).abs() < 0.02)
        .collect();
    assert_eq!(
        ellipses.len(),
        17,
        "Print 의 Wingdings 글머리표 17개가 원 프로그램 지름의 원이어야 함"
    );
    // 텍스트 추출용 투명 글자(`fill-opacity="0"`)만 남고 보이는 ● 글리프는 없다.
    let visible_marks = svg
        .split("<text ")
        .skip(1)
        .filter(|tag| {
            tag.contains(">●</text>")
                && !tag[..tag.find('>').unwrap()].contains("fill-opacity=\"0\"")
        })
        .count();
    assert_eq!(visible_marks, 0, "표시용 ● 글자를 대체 글꼴로 그리지 않음");
    // 각 원은 같은 줄 본문 첫 글자보다 왼쪽에서 끝난다(겹침 없음).
    let texts: Vec<(f64, f64)> = svg
        .split("<text ")
        .skip(1)
        .filter_map(|tag| {
            let head = &tag[..tag.find('>')?];
            let body = &tag[tag.find('>')? + 1..tag.find("</text>")?];
            body.chars()
                .next()
                .filter(|c| ('\u{AC00}'..='\u{D7A3}').contains(c))
                .map(|_| (attr(head, "x"), attr(head, "y")))
        })
        .collect();
    for &(cx, cy, rx, _) in &ellipses {
        let first = texts
            .iter()
            .filter(|&&(x, y)| (y - cy).abs() < size && x > cx)
            .map(|&(x, _)| x)
            .fold(f64::INFINITY, f64::min);
        assert!(first.is_finite(), "원 ({cx:.1},{cy:.1}) 오른쪽 본문");
        assert!(
            cx + rx < first,
            "원 오른쪽 {:.1} < 본문 {first:.1}",
            cx + rx
        );
    }
}
