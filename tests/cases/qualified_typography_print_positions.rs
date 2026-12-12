//! #7702: 독립 Print의 장평·상대 크기·자간·따옴표 뒤 글자 위치를 보호한다.
//!
//! 기준 PDF는 pdf/issue7702/{curly_quote_latin_slot,ratio_steps,
//! relative_size_letter_spacing,size_ratio_relsize}-2020.pdf다.
//! PDF raw 문자 원점을 72pt→96dpi CSS px로 환산했으며 허용 오차는 ±2px다.
//! code2d500a의 전쪽 Native/fresh WASM 최저90%와 각 고정 쪽의 양쪽98% 이상을
//! 확인하고 같은 영역을 직접 확대 판독했다. 표준 혼합문 2쪽은 양쪽100%다.
//! 중요한 매개변수 조합이 있는1쪽도 함께 보호하며 기존 메트릭 관계 검사는 유지한다.
//! SVG 문자열의 실제 글자 원점을 검사하며 SVG 파일이나 전체 해시는 만들지 않는다.
//! 최종 glyph 모양은 Native/fresh WASM Visual Sweep으로 따로 검증한다.

use rhwp::document_core::DocumentCore;

type Glyph = (f64, String);
struct Line {
    baseline: f64,
    glyphs: Vec<Glyph>,
}
// (1부터 쪽, 공백을 뺀 줄 내용, Print 첫 글자 x, Print 기준선, Print 검사 글자 x)
// 따옴표는 첫 따옴표 뒤 글자(원본 index2), 장평·자간 사다리는 마지막 글자를 검사한다.
type Expected = (u32, &'static str, f64, f64, f64);
fn compact(text: &str) -> String {
    text.chars().filter(|c| !c.is_whitespace()).collect()
}
fn attr<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let key = format!(" {name}=\"");
    let start = tag.find(&key)? + key.len();
    Some(&tag[start..start + tag[start..].find('"')?])
}
fn origin(tag: &str) -> Option<(f64, f64)> {
    if let (Some(x), Some(y)) = (attr(tag, "x"), attr(tag, "y")) {
        return Some((x.parse().ok()?, y.parse().ok()?));
    }
    let args = attr(tag, "transform")?.strip_prefix("translate(")?;
    let (x, y) = args[..args.find(')')?].split_once(',')?;
    Some((x.trim().parse().ok()?, y.trim().parse().ok()?))
}
fn lines(core: &DocumentCore, page: u32, quotes_only: bool) -> Vec<Line> {
    let svg = core
        .render_page_svg_native(page - 1)
        .expect("최종 SVG paint");
    let mut rest = svg.as_str();
    let mut lines: Vec<Line> = Vec::new();
    while let Some(start) = rest.find("<text ") {
        rest = &rest[start..];
        let end = rest.find('>').expect("text 태그 끝");
        let close = rest.find("</text>").expect("text 내용 끝");
        let text = rest[end + 1..close]
            .replace("&quot;", "\"")
            .replace("&apos;", "'")
            .replace("&lt;", "<")
            .replace("&gt;", ">")
            .replace("&amp;", "&");
        let text = compact(&text);
        if !text.is_empty() {
            let (x, y) = origin(&rest[..end]).expect("실제 글자 원점");
            assert_eq!(text.chars().count(), 1, "이 문서의 글자별 paint 계약");
            if let Some(line) = lines.iter_mut().find(|l| (l.baseline - y).abs() < 0.001) {
                line.glyphs.push((x, text));
            } else {
                lines.push(Line {
                    baseline: y,
                    glyphs: vec![(x, text)],
                });
            }
        }
        rest = &rest[close + 7..];
    }
    lines.sort_by(|a, b| a.baseline.total_cmp(&b.baseline));
    for line in &mut lines {
        line.glyphs.sort_by(|a, b| a.0.total_cmp(&b.0));
    }
    if quotes_only {
        lines.retain(|l| {
            l.glyphs
                .iter()
                .map(|(_, t)| t.as_str())
                .collect::<String>()
                .starts_with("가“가”가‘가’")
        });
    }
    lines
}
fn check(input: &str, pages: u32, quotes_only: bool, expected: &[Expected]) {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(input);
    let core = DocumentCore::from_bytes(&std::fs::read(path).expect("원본")).expect("문서 열기");
    assert_eq!(core.page_count(), pages, "독립 Print 전체 쪽수");
    for page in 1..=pages {
        let actual = lines(&core, page, quotes_only);
        let want: Vec<_> = expected.iter().filter(|e| e.0 == page).collect();
        assert_eq!(actual.len(), want.len(), "{page}쪽 줄의 누락·중복 없음");
        for (index, (line, &&(_, text, x, y, probe_x))) in
            actual.iter().zip(want.iter()).enumerate()
        {
            assert_eq!(
                line.glyphs
                    .iter()
                    .map(|(_, t)| t.as_str())
                    .collect::<String>(),
                text,
                "{page}쪽 줄{index} 내용·순서"
            );
            let (probe_name, probe_index) = if quotes_only {
                ("첫 따옴표 뒤 글자 x", 2)
            } else {
                ("끝 글자 x", line.glyphs.len() - 1)
            };
            for (name, got, print) in [
                ("첫 글자 x", line.glyphs[0].0, x),
                ("기준선", line.baseline, y),
                (probe_name, line.glyphs[probe_index].0, probe_x),
            ] {
                assert!(
                    (got - print).abs() <= 2.0,
                    "{page}쪽 줄{index} {name}: Print {print}, 실제 {got}"
                );
            }
        }
    }
}

#[test]
fn issue7702_curly_quote_latin_slot_keeps_print_glyph_origins() {
    check(
        "samples/issue7702/curly_quote_latin_slot.hwpx",
        1,
        true,
        &[
            (
                1,
                "가“가”가‘가’가\"가'가“가”가‘가’가",
                94.50877889,
                163.18167114,
                121.21430461,
            ),
            (
                1,
                "가“가”가‘가’가\"가'가“가”가‘가’가",
                94.50877889,
                183.00000000,
                113.69837443,
            ),
            (
                1,
                "가“가”가‘가’가\"가'가“가”가‘가’가",
                94.50877889,
                202.65852865,
                121.21430461,
            ),
            (
                1,
                "가“가”가‘가’가\"가'가“가”가‘가’가",
                94.50877889,
                222.31703695,
                113.69837443,
            ),
        ],
    );
}

#[test]
fn issue7702_ratio_steps_keeps_print_glyph_origins() {
    check(
        "samples/issue7702/ratio_steps.hwp",
        2,
        false,
        &[
            (
                1,
                "가나다라마바사아자차카타파하가나다라마바사아자차카타파하가나다라마바사아자차",
                113.37855021,
                143.52315267,
                592.63732910,
            ),
            (
                1,
                "가나다라마바사아자차카타파하가나다라마바사아자차카타파하가나다라마바사아자차",
                113.37855021,
                164.77991740,
                586.74369303,
            ),
            (
                1,
                "가나다라마바사아자차카타파하가나다라마바사아자차카타파하가나다라마바사아자차",
                113.37855021,
                186.19651286,
                580.78991699,
            ),
            (
                1,
                "가나다라마바사아자차카타파하가나다라마바사아자차카타파하가나다라마바사아자차",
                113.37855021,
                207.45328776,
                576.80310059,
            ),
            (
                1,
                "가나다라마바사아자차카타파하가나다라마바사아자차카타파하가나다라마바사아자차",
                113.37855021,
                228.71006266,
                570.87182617,
            ),
            (
                1,
                "가나다라마바사아자차카타파하가나다라마바사아자차카타파하가나다라마바사아자차",
                113.37855021,
                250.12664795,
                567.04846191,
            ),
            (
                1,
                "가나다라마바사아자차카타파하가나다라마바사아자차카타파하가나다라마바사아자차",
                113.37855021,
                271.38342285,
                561.12015788,
            ),
            (
                1,
                "가나다라마바사아자차카타파하가나다라마바사아자차카타파하가나다라마바사아자차",
                113.37855021,
                292.64019775,
                553.15140788,
            ),
            (
                1,
                "가나다라마바사아자차카타파하가나다라마바사아자차카타파하가나다라마바사아자차",
                113.37855021,
                314.05678304,
                543.39213053,
            ),
            (
                1,
                "가나다라마바사아자차카타파하가나다라마바사아자차카타파하가나다라마바사아자차",
                113.37855021,
                335.31355794,
                519.72090658,
            ),
            (
                1,
                "가나다라마바사아자차카타파하가나다라마바사아자차카타파하가나다라마바사아자차",
                113.37855021,
                356.57031250,
                496.04646810,
            ),
            (
                1,
                "가나다라마바사아자차카타파하가나다라마바사아자차카타파하가나다라마바사아자차",
                113.37855021,
                377.98689779,
                470.30517578,
            ),
            (
                1,
                "가나다라마바사아자차카타파하가나다라마바사아자차카타파하가나다라마바사아자차",
                113.37855021,
                399.24369303,
                399.29471842,
            ),
            (
                1,
                "가나다라마바사아자차카타파하가나다라마바사아자차카타파하가나다라마바사아자차",
                113.37855021,
                420.50044759,
                351.97078451,
            ),
            (
                1,
                "가나다라마바사아자차카타파하가나다라마바사아자차카타파하가나다라마바사아자차",
                113.37855021,
                441.91703288,
                638.06660970,
            ),
            (
                1,
                "가나다라마바사아자차카타파하가나다라마바사아자차카타파하가나다라마바사아",
                113.37855021,
                463.17382812,
                656.27742513,
            ),
            (1, "자차", 113.37855021, 484.43058268, 128.88995361),
            (
                1,
                "가나다라마바사아자차카타파하가나다라마바사아자차카타파하가",
                113.37855021,
                505.84716797,
                655.14953613,
            ),
            (
                1,
                "나다라마바사아자차",
                113.37855021,
                527.10396322,
                268.17026774,
            ),
            (
                2,
                "가나다라English12345가,나.다!마바사아test67890자차카타파하가나다라English",
                113.37855021,
                143.52315267,
                671.47786458,
            ),
            (
                2,
                "12345가,나.다!마바사아test67890자차카타파하",
                113.37855021,
                164.77991740,
                411.77665202,
            ),
        ],
    );
}

#[test]
fn issue7702_relative_size_letter_spacing_keeps_print_glyph_origins() {
    check(
        "samples/issue7702/relative_size_letter_spacing.hwp",
        2,
        false,
        &[
            (
                1,
                "가나다라마바사아자차0123456789abcdefghij",
                113.37855021,
                143.52315267,
                272.97434489,
            ),
            (
                1,
                "가나다라마바사아자차0123456789abcdefghij",
                113.37855021,
                164.77991740,
                291.20314535,
            ),
            (
                1,
                "가나다라마바사아자차0123456789abcdefghij",
                113.37855021,
                186.19651286,
                309.27213542,
            ),
            (
                1,
                "가나다라마바사아자차0123456789abcdefghij",
                113.37855021,
                207.45328776,
                313.90958659,
            ),
            (
                1,
                "가나다라마바사아자차0123456789abcdefghij",
                113.37855021,
                228.71006266,
                335.97705078,
            ),
            (
                1,
                "가나다라마바사아자차0123456789abcdefghij",
                113.37855021,
                250.12664795,
                358.04667155,
            ),
            (
                1,
                "가나다라마바사아자차0123456789abcdefghij",
                113.37855021,
                271.38342285,
                363.16430664,
            ),
            (
                1,
                "가나다라마바사아자차0123456789abcdefghij",
                113.37855021,
                292.64019775,
                390.98673503,
            ),
            (
                1,
                "가나다라마바사아자차0123456789abcdefghij",
                113.37855021,
                314.05678304,
                418.81372070,
            ),
            (
                1,
                "가나다라마바사아자차0123456789abcdefghij",
                113.37855021,
                335.31355794,
                313.90958659,
            ),
            (
                1,
                "가나다라마바사아자차0123456789abcdefghij",
                113.37855021,
                356.57031250,
                335.97776286,
            ),
            (
                1,
                "가나다라마바사아자차0123456789abcdefghij",
                113.37855021,
                377.98689779,
                358.04484049,
            ),
            (
                1,
                "가나다라마바사아자차0123456789abcdefghij",
                113.37855021,
                399.24369303,
                364.44433594,
            ),
            (
                1,
                "가나다라마바사아자차0123456789abcdefghij",
                113.37855021,
                420.50044759,
                392.26822917,
            ),
            (
                1,
                "가나다라마바사아자차0123456789abcdefghij",
                113.37855021,
                441.91703288,
                420.25467936,
            ),
            (
                1,
                "가나다라마바사아자차0123456789abcdefghij",
                113.37855021,
                463.17382812,
                426.64782715,
            ),
            (
                1,
                "가나다라마바사아자차0123456789abcdefghij",
                113.37855021,
                484.43058268,
                461.19315592,
            ),
            (
                1,
                "가나다라마바사아자차0123456789abcdefghij",
                113.37855021,
                505.84716797,
                495.73050944,
            ),
            (
                1,
                "가나다라마바사아자차0123456789abcdefghij",
                113.37855021,
                527.10396322,
                353.56742350,
            ),
            (
                1,
                "가나다라마바사아자차0123456789abcdefghij",
                113.37855021,
                548.36071777,
                379.95336914,
            ),
            (
                1,
                "가나다라마바사아자차0123456789abcdefghij",
                113.37855021,
                569.77730306,
                406.49881999,
            ),
            (
                1,
                "가나다라마바사아자차0123456789abcdefghij",
                113.37855021,
                591.03409831,
                413.53637695,
            ),
            (
                1,
                "가나다라마바사아자차0123456789abcdefghij",
                113.37855021,
                612.29085286,
                447.27628581,
            ),
            (
                1,
                "가나다라마바사아자차0123456789abcdefghij",
                113.37855021,
                633.70743815,
                480.85896810,
            ),
            (
                1,
                "가나다라마바사아자차0123456789abcdefghij",
                113.37855021,
                654.96423340,
                487.73498535,
            ),
            (
                1,
                "가나다라마바사아자차0123456789abcdefghij",
                113.37855021,
                676.22098796,
                529.47318522,
            ),
            (
                1,
                "가나다라마바사아자차0123456789abcdefghij",
                113.37855021,
                697.63761393,
                571.21134440,
            ),
            (
                2,
                "가나다라English12345가,나.다!마바사아test67890자차카타파하가나다라English",
                113.37855021,
                143.52315267,
                671.47786458,
            ),
            (
                2,
                "12345가,나.다!마바사아test67890자차카타파하",
                113.37855021,
                164.77991740,
                411.77665202,
            ),
        ],
    );
}

#[test]
fn issue7702_size_ratio_relsize_keeps_print_glyph_origins() {
    check(
        "samples/issue7702/size_ratio_relsize.hwp",
        2,
        false,
        &[
            (
                1,
                "가나다라마바사아자차카타파하가나다라마바사아자차",
                113.37855021,
                141.28559367,
                351.15966797,
            ),
            (
                1,
                "가나다라마바사아자차카타파하가나다라마바사아자차",
                113.37855021,
                158.22708130,
                339.01957194,
            ),
            (
                1,
                "가나다라마바사아자차카타파하가나다라마바사아자차",
                113.37855021,
                175.32838949,
                326.70737712,
            ),
            (
                1,
                "가나다라마바사아자차카타파하가나다라마바사아자차",
                113.37855021,
                193.54848226,
                380.58784993,
            ),
            (
                1,
                "가나다라마바사아자차카타파하가나다라마바사아자차",
                113.37855021,
                212.72751872,
                367.17211914,
            ),
            (
                1,
                "가나다라마바사아자차카타파하가나다라마바사아자차",
                113.37855021,
                231.90655518,
                353.73616536,
            ),
            (
                1,
                "가나다라마바사아자차카타파하가나다라마바사아자차",
                113.37855021,
                252.20438639,
                411.29614258,
            ),
            (
                1,
                "가나다라마바사아자차카타파하가나다라마바사아자차",
                113.37855021,
                273.46114095,
                395.30350749,
            ),
            (
                1,
                "가나다라마바사아자차카타파하가나다라마바사아자차",
                113.37855021,
                294.87774658,
                380.59761556,
            ),
            (
                1,
                "가나다라마바사아자차카타파하가나다라마바사아자차",
                113.37855021,
                317.25329590,
                440.72387695,
            ),
            (
                1,
                "가나다라마바사아자차카타파하가나다라마바사아자차",
                113.37855021,
                340.74761963,
                423.60445150,
            ),
            (
                1,
                "가나다라마바사아자차카타파하가나다라마바사아자차",
                113.37855021,
                364.08211263,
                407.61820475,
            ),
            (
                1,
                "가나다라마바사아자차카타파하가나다라마바사아자차",
                113.37855021,
                388.69523112,
                470.14518229,
            ),
            (
                1,
                "가나다라마바사아자차카타파하가나다라마바사아자차",
                113.37855021,
                414.26725260,
                451.73811849,
            ),
            (
                1,
                "가나다라마바사아자차카타파하가나다라마바사아자차",
                113.37855021,
                439.83931478,
                433.36027018,
            ),
            (
                1,
                "가나다라마바사아자차카타파하가나다라마바사아자차",
                113.37855021,
                466.53015137,
                499.56026204,
            ),
            (
                1,
                "가나다라마바사아자차카타파하가나다라마바사아자차",
                113.37855021,
                494.17993164,
                479.91076660,
            ),
            (
                1,
                "가나다라마바사아자차카타파하가나다라마바사아자차",
                113.37855021,
                521.98954264,
                460.38777669,
            ),
            (
                1,
                "가나다라마바사아자차카타파하가나다라마바사아자차",
                113.37855021,
                550.75809733,
                530.27530924,
            ),
            (
                1,
                "가나다라마바사아자차카타파하가나다라마바사아자차",
                113.37855021,
                580.64542643,
                508.19681803,
            ),
            (
                1,
                "가나다라마바사아자차카타파하가나다라마바사아자차",
                113.37855021,
                610.53279622,
                487.23763021,
            ),
            (
                1,
                "가나다라마바사아자차카타파하가나다라마바사",
                113.37855021,
                647.13277181,
                630.39737956,
            ),
            (1, "아자차", 113.37855021, 689.64632161, 165.03236898),
            (
                1,
                "가나다라마바사아자차카타파하가나다라마바사아자",
                113.37855021,
                732.31966146,
                652.76973470,
            ),
            (1, "차", 113.37855021, 774.99308268, 113.37855021),
            (
                1,
                "가나다라마바사아자차카타파하가나다라마바사아자차",
                113.37855021,
                817.50659180,
                647.97770182,
            ),
            (
                1,
                "가나다라마바사아자차카타파하가나다라마바사아자차",
                113.37855021,
                848.83235677,
                395.30647786,
            ),
            (
                1,
                "가나다라마바사아자차카타파하가나다라마바사아자차",
                113.37855021,
                870.24894206,
                380.58784993,
            ),
            (
                1,
                "가나다라마바사아자차카타파하가나다라마바사아자차",
                113.37855021,
                894.86206055,
                479.91088867,
            ),
            (
                1,
                "가나다라마바사아자차카타파하가나다라마바사아자차",
                113.37855021,
                922.51180013,
                460.39611816,
            ),
            (
                2,
                "가나다라English12345가,나.다!마바사아test67890자차카타파하가나다라English",
                113.37855021,
                143.52315267,
                671.47786458,
            ),
            (
                2,
                "12345가,나.다!마바사아test67890자차카타파하",
                113.37855021,
                164.77991740,
                411.77665202,
            ),
        ],
    );
}

#[test]
fn malgun_ring_operator_uses_hancom_print_supplier_advance() {
    use rhwp::renderer::render_tree::RenderNodeType;

    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/hwpx/korean-government/rda-care-farming-plan-2023.hwpx");
    let bytes = std::fs::read(&path).expect("치유농업 시행계획 원본");
    let core = DocumentCore::from_bytes(&bytes).expect("시행계획 열기");
    assert_eq!(core.page_count(), 37, "한컴 Print 쪽수");
    let page = core
        .build_page_render_tree(32)
        .expect("원본 33쪽 렌더 트리");
    let mut pending = vec![&page.root];
    let mut ring_count = 0;
    let mut advances_for_first_target = Vec::new();
    while let Some(node) = pending.pop() {
        pending.extend(node.children.iter());
        if !matches!(node.node_type, RenderNodeType::TextLine(_)) {
            continue;
        }
        for pair in node.children.windows(2) {
            let [mark, following] = pair else { continue };
            let (RenderNodeType::TextRun(ring), RenderNodeType::TextRun(text)) =
                (&mark.node_type, &following.node_type)
            else {
                continue;
            };
            if ring.text != "∘" {
                continue;
            }
            ring_count += 1;
            if text.text == "34" {
                advances_for_first_target.push(following.bbox.x - mark.bbox.x);
            }
        }
    }
    assert_eq!(ring_count, 53, "인쇄본의 원형 연산자 수");
    let [advance] = advances_for_first_target.as_slice() else {
        panic!("원본의 ∘34종이 한 번 있어야 합니다");
    };
    // 독립 PDF의 ∘·3 원점은 294.72·303.84pt다. 96 DPI 전진폭은 12.16px이다.
    assert!(
        (advance - 12.16).abs() <= 1.0,
        "원형 연산자 전진 {advance}px"
    );
}

#[test]
fn humanmyeongjo_one_dot_keeps_print_advance_with_display_substitution() {
    use rhwp::renderer::font_environment::FontEnvironment;
    use rhwp::renderer::render_tree::RenderNodeType;

    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/hwpx/korean-government/rda-care-farming-plan-2023.hwpx");
    let bytes = std::fs::read(path).expect("치유농업 시행계획 원본");
    let mut core = DocumentCore::from_bytes(&bytes).expect("시행계획 열기");
    let environment = FontEnvironment::from_json(
        r#"{"id":"care-print-display", "substitutions":{"휴먼명조":"NotoSansKR-Regular"},
             "glyphFallbacks":{"NotoSansKR-Regular":["HCR Batang","HCR Dotum"]},
             "preserveSourceMetrics":true}"#,
    )
    .expect("Native 표시 대체 설정");
    core.set_font_environment(Some(environment))
        .expect("표시 대체 적용");
    assert_eq!(core.page_count(), 37, "한컴 Print 쪽수");

    let source = &core.document().doc_info;
    let page = core
        .build_page_render_tree(25)
        .expect("물리 26쪽 렌더 트리");
    let mut pending = vec![&page.root];
    let mut following_runs = Vec::new();
    while let Some(node) = pending.pop() {
        pending.extend(node.children.iter());
        if !matches!(node.node_type, RenderNodeType::TextLine(_)) {
            continue;
        }
        for pair in node.children.windows(2) {
            let [mark, following] = pair else { continue };
            let (RenderNodeType::TextRun(dot), RenderNodeType::TextRun(text)) =
                (&mark.node_type, &following.node_type)
            else {
                continue;
            };
            if dot.text != "․" || dot.section_index != Some(0) || dot.para_index != Some(443) {
                continue;
            }
            let shape = &source.char_shapes[dot.char_shape_id.expect("원본 글자 모양") as usize];
            let font = &source.font_faces[5][shape.font_ids[5] as usize];
            assert_eq!((font.name.as_str(), font.alt_type), ("휴먼명조", 1));
            assert!(dot.style.font_family.starts_with("NotoSansKR-Regular"));
            assert!(dot.style.glyph_fallback_advance_explicit);
            assert_eq!(mark.bbox.y, following.bbox.y);

            // 두 기호 모두 독립 한컴 2020 Print에서 한컴바탕으로 2.64pt 전진한다.
            let advance = following.bbox.x - mark.bbox.x;
            assert!((advance - 3.52).abs() < 0.5, "한점 리더 전진 {advance}px");
            following_runs.push(text.text.as_str());
        }
    }
    let [psychology, counseling] = following_runs.as_slice() else {
        panic!("농업․심리․상담의 두 한점 리더가 각각 한 번 표시되어야 합니다");
    };
    assert_eq!(*psychology, "심리");
    assert!(counseling.starts_with("상담"));
}
