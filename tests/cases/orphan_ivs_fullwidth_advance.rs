//! 관계형·고정형(쪽수) 검사로 기저 한자 없는 이체자 선택자의 전진 폭과 표에 이어지는 그림 위치를 확인한다.
//! 주석 갱신 2026-12-13 20:50:55 KST (직전 변경 3d5e0380a41 2026-12-13 18:13:18 +0900)
//! 한컴 2020 독립 Print와 96 DPI로 렌더링한 2px 실루엣 원값을 비교했다.
//! - 156793376 (한컴 PDF와 같은 쪽 번호)
//!   2026-12-13 17:55 KST Native Skia 3쪽 99.37%, 5쪽 99.76%, 전체 5쪽 최저 99.37%.
//!   `mydocs/pr/assets/rda-orphan-ivs-advance/head/native/376_silhouette.tsv`
//!   2026-12-13 18:07 KST fresh WASM Canvas2D 3쪽 99.39%, 5쪽 99.77%, 전체 5쪽 최저 99.39%.
//!   `mydocs/pr/assets/rda-orphan-ivs-advance/head/wasm/376_silhouette.tsv`
//!
//! 같은 원본 5쪽의 제목 표와 논문 표지는 문단 위 간격을 포함한 두 저장 줄에 배치한다.
//!
//! 농촌진흥청 국립축산과학원 보도자료(korea.kr 2026-12-11 게시) 3쪽 「붙임 1」 아래 문단
//! (s0:pi=35, 양쪽 정렬, 내어쓰기 −4302 HU)은 바탕체 14pt 진하게 run 하나에 U+E0100(VS17)만
//! 담고 시작한다. 앞에 수정할 한자가 없는 저작 잔재다. 한컴 Print 는 이 자리에 대체 글꼴의
//! glyph 0(빈 네모)을 찍고 1em(18.67px) 전진해 첫 줄 「두」가 둘째 줄 「포메라니안」의 내어쓰기
//! 열(약 104.2px)에 맞는다. 수정 전 rhwp 는 메트릭이 없는 이 글자를 반각 폴백(0.5em)으로
//! 재어 첫 줄 본문이 8px 왼쪽으로 쏠렸다.
//!
//! 독립 한컴 2020 Print와 배포처의 한컴 2024 PDF에서 선택자의 윤곽과 간격이 일치한다.
//! PDF 3쪽 내용 스트림: `/F7 117 Tf … 472 1041 Tm [<0000>]TJ`, 다음 공백 글자는 589 (= 1em).
//!
//! - `samples/rda-orphan-ivs-advance/156793376-orphan-ivs-bullet.hwpx`
//!   (SHA-256 `e8f8ead3e3bbeec3235122d08f5969e48c475f6e77c03d3814f679dcf51e3e5f`) ↔
//!   `pdf/rda-orphan-ivs-advance/156793376-orphan-ivs-bullet-2020.pdf` (독립 Print),
//!   `pdf/rda-orphan-ivs-advance/156793376-orphan-ivs-bullet.pdf` (배포처).
//!
//! 음성 대조: 같은 문서의 선택자 앞에 기저 한자 `一` 를 넣으면 정상 IVS 열이다. 이 열은 한컴
//! 근거가 없으므로 종전 측정(선택자 0.5em)을 유지한다. `一` 는 한자 슬롯, IVS 는 기본 한글
//! 슬롯이라 언어 run 이 갈라지면 IVS 가 새 run 머리가 되어 홀로 놓인 것으로 오판된다.
#![cfg(not(target_arch = "wasm32"))]

use std::io::{Cursor, Read, Write};

use rhwp::renderer::render_tree::RenderNodeType;
use rhwp::DocumentCore;

const SAMPLE: &str = "samples/rda-orphan-ivs-advance/156793376-orphan-ivs-bullet.hwpx";

struct Glyph {
    x: f64,
    y: f64,
    text: String,
    transparent: bool,
}

fn glyphs(svg: &str) -> Vec<Glyph> {
    let doc = roxmltree::Document::parse(svg).expect("SVG XML");
    doc.descendants()
        .filter(|n| n.has_tag_name("text"))
        .filter_map(|n| {
            Some(Glyph {
                x: n.attribute("x")?.parse().ok()?,
                y: n.attribute("y")?.parse().ok()?,
                text: n.text()?.to_string(),
                transparent: n.attribute("fill-opacity") == Some("0"),
            })
        })
        .collect()
}

fn sample_bytes() -> Vec<u8> {
    std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE))
        .expect("korea.kr 보도자료 원본")
}

/// 선택자 앞에 기저 한자 `一` 를 넣은 사본.
fn with_hanja_base(bytes: &[u8], separate_style: bool) -> Vec<u8> {
    const SECTION: &str = "Contents/section0.xml";
    const ORPHAN: &str = "<hp:run charPrIDRef=\"51\"><hp:t>\u{E0100}</hp:t></hp:run>";
    // 두 글자 모양은 모두 바탕체 14pt이다. 49는 보통, 51은 진하게다.
    let replacement = if separate_style {
        format!("<hp:run charPrIDRef=\"49\"><hp:t>一</hp:t></hp:run>{ORPHAN}")
    } else {
        ORPHAN.replace("<hp:t>", "<hp:t>一")
    };
    let mut source = zip::ZipArchive::new(Cursor::new(bytes)).expect("HWPX zip");
    let mut output = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for index in 0..source.len() {
        let mut entry = source.by_index(index).expect("zip 항목");
        if entry.name().expect("항목 이름") == SECTION {
            let mut xml = String::new();
            entry.read_to_string(&mut xml).expect("section0.xml");
            assert_eq!(xml.matches(ORPHAN).count(), 1, "홀로 놓인 선택자 run 하나");
            output
                .start_file(SECTION, zip::write::SimpleFileOptions::default())
                .expect("section0.xml 쓰기");
            output
                .write_all(xml.replace(ORPHAN, &replacement).as_bytes())
                .expect("section0.xml 쓰기");
        } else {
            output.raw_copy_file(entry).expect("항목 복사");
        }
    }
    output.finish().expect("HWPX zip").into_inner()
}

/// 한컴 2020 Print F7 glyph 0은 UPEM 1024, 바깥 716, 안쪽 616인 네모다.
/// 2 Tr 2.34 w / 117 Tf로 획을 더한 뒤의 비율을 원문 글자의 기준점과 대조한다.
fn assert_orphan_frame(svg: &str, ivs: &Glyph, em: f64) {
    let doc = roxmltree::Document::parse(svg).unwrap();
    let source = doc
        .descendants()
        .find(|n| n.has_tag_name("text") && n.text() == Some("\u{E0100}"))
        .unwrap();
    assert!(ivs.transparent, "선택자는 검색용 원문으로만 남긴다");
    let frame = source.prev_sibling_element().expect("선택자의 빈 네모");
    assert!(frame.has_tag_name("path"));
    assert_eq!(frame.attribute("fill-rule"), Some("evenodd"));
    assert_ne!(frame.attribute("fill"), Some("none"));
    assert_eq!(
        frame.attribute("stroke"),
        None,
        "굵게 획을 두 번 적용하지 않는다"
    );
    let mut contours = frame.attribute("d").unwrap().split('M').skip(1);
    for expected_side in [716.0 / 1024.0 + 0.02, 616.0 / 1024.0 - 0.02] {
        let contour = contours.next().expect("바깥과 안쪽 윤곽");
        let (origin, edges) = contour.split_once('h').unwrap();
        let (x, y) = origin.split_once(' ').unwrap();
        let (w, rest) = edges.split_once('v').unwrap();
        let (h, _) = rest.split_once('h').unwrap();
        let (x, y) = (x.parse::<f64>().unwrap(), y.parse::<f64>().unwrap());
        let (w, h) = (w.parse::<f64>().unwrap(), h.parse::<f64>().unwrap());
        assert!((w / em - expected_side).abs() < 0.002);
        assert!((h / em - expected_side).abs() < 0.002);
        assert!(((x + w / 2.0 - ivs.x) / em - 0.5).abs() < 0.002);
        assert!(((ivs.y - y - h / 2.0) / em - 367.0 / 1024.0).abs() < 0.002);
    }
    assert!(contours.next().is_none());
}

#[test]
fn orphan_ivs_advances_one_em_so_first_line_meets_hanging_indent() {
    let bytes = sample_bytes();
    let core = DocumentCore::from_bytes(&bytes).expect("원본 배치");
    let svg = core.render_page_svg_native(2).expect("3쪽 SVG");
    let glyphs = glyphs(&svg);

    let ivs = glyphs
        .iter()
        .find(|g| g.text == "\u{E0100}")
        .expect("3쪽 문단 머리의 U+E0100");
    let first = glyphs
        .iter()
        .filter(|g| g.text == "두" && (g.y - ivs.y).abs() < 0.5 && g.x > ivs.x)
        .min_by(|a, b| a.x.total_cmp(&b.x))
        .expect("첫 줄 「두」");
    // 첫 줄 바로 아래 줄(같은 문단 둘째 줄)의 첫 글자.
    let next_y = glyphs
        .iter()
        .map(|g| g.y)
        .filter(|y| *y > ivs.y + 5.0)
        .min_by(f64::total_cmp)
        .expect("둘째 줄");
    let second = glyphs
        .iter()
        .filter(|g| (g.y - next_y).abs() < 0.5 && !g.text.trim().is_empty())
        .min_by(|a, b| a.x.total_cmp(&b.x))
        .expect("둘째 줄 첫 글자");
    assert_eq!(second.text, "포", "둘째 줄은 「포메라니안」 으로 시작한다");

    // 한컴: 빈 네모 75.5 → 공백 94.2 → 「두」 104.2, 둘째 줄 「포」 104.2.
    let em = 14.0 * 96.0 / 72.0;
    assert_orphan_frame(&svg, ivs, em);
    assert!(
        first.x - ivs.x >= em + 0.25 * em,
        "선택자는 1em 전진해야 한다: 선택자 {:.2} → 「두」 {:.2}",
        ivs.x,
        first.x
    );
    assert!(
        (first.x - second.x).abs() <= 0.5,
        "첫 줄 「두」 {:.2}px 가 내어쓰기 열(둘째 줄 「포」 {:.2}px)에 맞아야 한다",
        first.x,
        second.x
    );
}

#[test]
fn ivs_after_hanja_keeps_its_previous_advance() {
    assert_hanja_advance(false);
}

#[test]
fn ivs_after_hanja_across_char_shape_boundary_keeps_its_previous_advance() {
    assert_hanja_advance(true);
}

fn assert_hanja_advance(separate_style: bool) {
    let core = DocumentCore::from_bytes(&with_hanja_base(&sample_bytes(), separate_style))
        .expect("사본 배치");
    let svg = core.render_page_svg_native(2).expect("3쪽 SVG");
    let glyphs = glyphs(&svg);

    let ivs = glyphs
        .iter()
        .find(|g| g.text == "\u{E0100}")
        .expect("3쪽 문단 머리의 U+E0100");
    let base = glyphs
        .iter()
        .find(|g| g.text == "一" && (g.y - ivs.y).abs() < 0.5)
        .expect("기저 한자 一");
    assert!(base.x < ivs.x, "기저 한자가 선택자 앞에 놓인다");
    assert!(!ivs.transparent, "한자 뒤의 선택자를 네모로 바꾸지 않는다");
    let first = glyphs
        .iter()
        .filter(|g| g.text == "두" && (g.y - ivs.y).abs() < 0.5 && g.x > ivs.x)
        .min_by(|a, b| a.x.total_cmp(&b.x))
        .expect("첫 줄 「두」");

    // 종전 측정: 선택자 0.5em + 공백 0.5em = 1em.
    let em = 14.0 * 96.0 / 72.0;
    assert!(
        (first.x - ivs.x - em).abs() <= 0.5,
        "한자 뒤 선택자는 종전 0.5em 을 유지해야 한다: 선택자 {:.2} → 「두」 {:.2}",
        ivs.x,
        first.x
    );
}

/// 5쪽 「붙임 2」는 하나의 빈 문단 안에서 표와 그림이 각각 저장 줄을 소유한다.
/// 2020 독립 Print와 2024 배포처 PDF 모두 표 아래에 바깥 여백과 줄 간격이 남는다.
#[test]
fn following_picture_keeps_the_opening_table_line_before_space() {
    let core = DocumentCore::from_bytes(&sample_bytes()).expect("원본 배치");
    assert_eq!(core.page_count(), 5, "독립 한컴 Print 전체 쪽수");
    let tree = core.build_page_render_tree(4).expect("5쪽 배치");
    let body = tree
        .root
        .children
        .iter()
        .find(|node| matches!(node.node_type, RenderNodeType::Body { .. }))
        .expect("5쪽 본문");
    let column = body
        .children
        .iter()
        .find(|node| matches!(node.node_type, RenderNodeType::Column(0)))
        .expect("본문 단");
    let mut tables = column.children.iter().filter(|node| {
        matches!(&node.node_type, RenderNodeType::Table(t) if t.para_index == Some(45) && t.control_index == Some(0))
    });
    let mut pictures = column.children.iter().filter(|node| {
        matches!(&node.node_type, RenderNodeType::Image(i) if i.para_index == Some(45) && i.control_index == Some(1))
    });
    let table = tables.next().expect("첫 줄의 붙임 2 표").bbox;
    let image = pictures.next().expect("둘째 줄의 논문 표지").bbox;
    assert!(
        tables.next().is_none() && pictures.next().is_none(),
        "각 개체를 한 번씩만 그린다"
    );

    // 원본 첫 줄 vpos 500, 높이 2817(표 2535와 위아래 여백 141씩),
    // 간격 632. 둘째 줄 vpos는 3949이고 그림에 바깥 여백이 없다.
    let px = 96.0 / 7200.0;
    let gap = image.y - (table.y + table.height);
    assert!(
        (gap - (141.0 + 632.0) * px).abs() <= 0.5,
        "표 아래 여백과 줄 간격을 보존해야 한다. 실제 간격 {gap}px"
    );
    let top = image.y - body.bbox.y;
    assert!(
        (top - 3949.0 * px).abs() <= 0.5,
        "첫 줄의 문단 위 간격을 한 번 소비해야 한다. 본문 기준 그림 위치 {top}px"
    );
    assert!(image.y + image.height <= body.bbox.y + body.bbox.height + 0.5);
}
