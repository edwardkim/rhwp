//! 관계형·고정형: 묶음 개체 안 글상자의 겹친 줄 상자는 같은 글상자의 다음 줄로 남고 줄 위끝이 되돌아간 문단만 넘침으로 떼며(127쪽), WMF 하위 메타파일은 ScaleViewportExt 뷰포트 영역에 놓이고(151쪽), 보충 사용자 영역 B 글머리는 glyph 0 틀과 1em 전진으로 첫 줄 본문을 내어쓰기 열에 맞춘다(44쪽)(관계형). 전체 쪽수 202쪽은 고정형이다.
//! 주석 갱신: 2026-12-21T13:13:13+09:00 (새 파일, 직전 파일 커밋 없음).
//! 측정: 2026-12-21, 96dpi, scripts/visual_sweep.py --silhouette-only 의 silhouette_raw_match_percent(2px 실루엣), 기준 PDF 는 한/글 2020 Print(pdf/issue10577/ip_statistics_final_report-2020.pdf, 전 202쪽, 저장 제품 한/글 2010).
//! 대상 쪽 Native / fresh WASM: 127쪽 100.00 / 100.00(수정 전 47.73), 44쪽 99.99 / 100.00(수정 전 95.07), 151쪽 95.18 / 94.91(수정 전 87.22 — 남은 차이는 위 표 WMF 굵은 글꼴 합성 굵기, 배치 아님). 151쪽 WMF 검사는 98% 미만이라 px 를 고정하지 않고 그림 안 상대 영역만 본다
//! 전 202쪽 최저: Native 92.37%(93쪽), fresh WASM 92.88%(93쪽). 98% 미만 Native 93·98·133·151쪽, Native 넷은 수정 전에도 98% 미만이던 별개 원인이다. WASM 은 그에 더해 90쪽 96.84%(Native 98.68%, 수정 전 Native 97.74%; 글줄은 일치하고 화면 캡처 비트맵 축소 차이만 남음 — 수정 전 WASM 값은 측정하지 않았다). 수정 전 devel 19bfdc969d Native 최저 47.73%(127쪽, 69604b1408 과 같음).
//! 측정 source: devel 19bfdc969d 위로 리베이스한 4bf4dec69b(리베이스 전 cace917b4e 와 쪽별 값 동일). 증거: mydocs/pr/assets/issue_10577/{native,wasm,base-native}/ip_statistics_final_report_silhouette.tsv, png/review_*.png·overlay_*.png.
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use base64::Engine;
use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::model::paragraph::Paragraph;
use rhwp::model::shape::ShapeObject;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

const SAMPLE: &str = "samples/issue10577/ip_statistics_final_report.hwp";
/// 독립 한컴 Print PDF 전체 쪽수.
const PDF_PAGES: u32 = 202;
/// 「제5장」 장 표지(0 기반 126).
const CHAPTER_PAGE: u32 = 126;
/// 하위 메타파일 둘을 끼운 WMF 그림 쪽(0 기반 150).
const WMF_PAGE: u32 = 150;
/// U+100089 글머리 문단 쪽(0 기반 43).
const BULLET_PAGE: u32 = 43;
const BULLET: char = '\u{100089}';
const CHAPTER_LINES: [&str; 5] = ["제5장", "제1절", "제2절", "제3절", "제4절"];

fn load() -> DocumentCore {
    let bytes = std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE))
        .expect("#10577 정식 원본 읽기");
    DocumentCore::from_bytes(&bytes).expect("문서 로드")
}

fn visit<'a>(node: &'a RenderNode, f: &mut dyn FnMut(&'a RenderNode)) {
    f(node);
    for child in &node.children {
        visit(child, f);
    }
}

fn contains(outer: &BoundingBox, inner: &BoundingBox) -> bool {
    inner.x >= outer.x - 0.5
        && inner.y >= outer.y - 0.5
        && inner.x + inner.width <= outer.x + outer.width + 0.5
        && inner.y + inner.height <= outer.y + outer.height + 0.5
}

/// 장 표지 글상자의 각 목록 줄이 그 글상자 안에서 그려진 위치. 없는 줄은 `None`.
fn chapter_lines(core: &DocumentCore) -> Vec<Option<BoundingBox>> {
    let tree = core
        .build_page_render_tree(CHAPTER_PAGE)
        .expect("render tree");
    let mut boxes: Vec<(BoundingBox, Vec<(String, BoundingBox)>)> = Vec::new();
    visit(&tree.root, &mut |node| {
        if matches!(node.node_type, RenderNodeType::TextBox) {
            let mut lines = Vec::new();
            visit(node, &mut |child| {
                if let RenderNodeType::TextLine(_) = child.node_type {
                    let mut text = String::new();
                    visit(child, &mut |run| {
                        if let RenderNodeType::TextRun(tr) = &run.node_type {
                            text.push_str(&tr.text);
                        }
                    });
                    lines.push((text, child.bbox));
                }
            });
            boxes.push((node.bbox, lines));
        }
    });
    let (area, lines) = boxes
        .into_iter()
        .find(|(_, lines)| lines.iter().any(|(t, _)| t.contains("제5장")))
        .expect("「제5장」 을 담은 장 표지 글상자");
    CHAPTER_LINES
        .iter()
        .map(|key| {
            lines
                .iter()
                .find(|(t, _)| t.contains(key))
                .map(|(_, b)| *b)
                .filter(|b| contains(&area, b))
        })
        .collect()
}

/// 장 표지 글상자는 p[0] 이 vpos 400·lh 1700(아래끝 2100), p[1] 이 vpos 1248 이고 sw 가
/// 첫 문단(35448)과 다르다(38872). 줄 상자는 겹쳤지만 줄 위끝은 400 → 1248 → 1968 … 로
/// 앞으로만 간다. 수정 전에는 앞 줄 **아래끝** 최댓값과 비교해 p[1] 이후를 연결 글상자 몫으로
/// 떼어 「제5장」·「제1절」~「제4절」 이 통째로 사라졌다(127쪽 Native 47.73%).
#[test]
fn overlapping_line_boxes_stay_in_the_same_text_box() {
    let core = load();
    let lines = chapter_lines(&core);
    for (key, line) in CHAPTER_LINES.iter().zip(&lines) {
        assert!(
            line.is_some(),
            "「{key}」 줄이 장 표지 글상자 안에 그려져야 한다"
        );
    }
    let ys: Vec<f64> = lines.iter().map(|b| b.unwrap().y).collect();
    assert!(
        ys.windows(2).all(|w| w[0] < w[1]),
        "목록은 저장 순서대로 위에서 아래로 놓인다: {ys:?}"
    );
}

fn chapter_text_box_paragraphs(shape: &mut ShapeObject) -> Option<&mut Vec<Paragraph>> {
    if let ShapeObject::Group(group) = shape {
        return group
            .children
            .iter_mut()
            .find_map(chapter_text_box_paragraphs);
    }
    let text_box = shape.drawing_mut()?.text_box.as_mut()?;
    text_box
        .paragraphs
        .iter()
        .any(|p| p.text.contains("제5장 지식재산통계서비스"))
        .then_some(&mut text_box.paragraphs)
}

/// 음성 대조: 연결된 글상자로 넘어간 문단은 다음 상자의 위에서 줄 위끝을 다시 시작한다.
/// 같은 글상자에서 「제1절」 문단(p[3])의 줄 위끝을 첫 줄 위끝(400)으로 되돌리면 sw 가 다른
/// 그 문단부터는 이 글상자의 줄이 아니다. 앞 문단 「제5장」 은 그대로 남는다.
#[test]
fn line_top_restart_still_marks_linked_overflow() {
    let mut core = load();
    let mut doc = core.document().clone();
    let paragraphs = doc
        .sections
        .iter_mut()
        .flat_map(|s| s.paragraphs.iter_mut())
        .flat_map(|p| p.controls.iter_mut())
        .find_map(|c| match c {
            Control::Shape(shape) => chapter_text_box_paragraphs(shape),
            _ => None,
        })
        .expect("장 표지 글상자");
    assert!(paragraphs[3].text.contains("제1절"));
    let first = paragraphs[0].line_segs[0].clone();
    let restarted = &mut paragraphs[3].line_segs[0];
    assert_ne!(restarted.segment_width, first.segment_width);
    restarted.vertical_pos = first.vertical_pos;
    core.set_document(doc);

    let lines = chapter_lines(&core);
    assert!(lines[0].is_some(), "넘침 앞 문단 「제5장」 은 남는다");
    for (key, line) in CHAPTER_LINES.iter().zip(&lines).skip(1) {
        assert!(
            line.is_none(),
            "줄 위끝을 되돌린 「{key}」 는 연결 글상자 몫이다"
        );
    }
}

struct SvgText {
    x: f64,
    y: f64,
    text: String,
}

/// 151쪽 그림 BIN0025.wmf 를 변환한 내장 SVG 의 viewBox 크기와 글자.
fn wmf_picture(svg: &str) -> ((f64, f64), Vec<SvgText>) {
    let page = roxmltree::Document::parse(svg).expect("쪽 SVG");
    for image in page.descendants().filter(|n| n.has_tag_name("image")) {
        let Some(href) = image
            .attributes()
            .find(|a| a.name() == "href")
            .map(|a| a.value())
        else {
            continue;
        };
        let Some(data) = href.strip_prefix("data:image/svg+xml;base64,") else {
            continue;
        };
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(data)
            .expect("내장 SVG base64");
        let inner = String::from_utf8(bytes).expect("내장 SVG UTF-8");
        let doc = roxmltree::Document::parse(&inner).expect("내장 SVG");
        let root = doc.root_element();
        let view: Vec<f64> = root
            .attribute("viewBox")
            .expect("viewBox")
            .split_whitespace()
            .map(|v| v.parse().unwrap())
            .collect();
        let texts = doc
            .descendants()
            .filter(|n| n.has_tag_name("text"))
            .filter_map(|n| {
                Some(SvgText {
                    x: n.attribute("x")?.parse().ok()?,
                    y: n.attribute("y")?.parse().ok()?,
                    text: n
                        .descendants()
                        .filter(|d| d.is_text())
                        .filter_map(|d| d.text())
                        .collect(),
                })
            })
            .collect::<Vec<SvgText>>();
        // 글자는 셀 단위 tspan 으로 나뉘므로 이어 붙인 글자로 그림을 고른다.
        if texts.iter().any(|t| t.text.contains("통계표정보")) {
            return ((view[2], view[3]), texts);
        }
    }
    panic!("「통계표정보」 를 담은 WMF 그림");
}

/// 그림 아래 ER 도표는 `SaveDC → SetMapMode(MM_ANISOTROPIC) → ScaleViewportExt →
/// SetWindowOrg/Ext` 로 자기 창을 바깥 그림의 한 영역에 놓는 하위 메타파일이다. 한컴 Print 는
/// 검색 화면 아래(그림 아래 절반)에 「통계표정보」 상자를, 오른쪽 절반에 「코드번호」 상자를
/// 그린다. 수정 전에는 뷰포트 축소를 무시해 하위 창 단위 좌표(x 56~604, y 389~590)가 그대로
/// 바깥 그림 왼쪽 위 검색 화면 위에 작게 겹쳤다(151쪽 Native 87.22%).
#[test]
fn wmf_sub_metafile_is_placed_in_its_viewport() {
    let core = load();
    let svg = core.render_page_svg_native(WMF_PAGE).expect("151쪽 SVG");
    let ((width, height), texts) = wmf_picture(&svg);
    let find = |key: &str| {
        texts
            .iter()
            .find(|t| t.text.contains(key))
            .unwrap_or_else(|| panic!("「{key}」"))
    };
    let table = find("통계표정보");
    let code = find("코드번호");
    let panel = find("코드타입");
    assert!(
        table.y > height / 2.0 && table.y < height,
        "「통계표정보」 는 그림 아래 절반: y {:.0} / {height:.0}",
        table.y
    );
    assert!(
        code.x > width / 2.0 && code.x < width,
        "「코드번호」 는 그림 오른쪽 절반: x {:.0} / {width:.0}",
        code.x
    );
    assert!(
        table.y > panel.y && code.y > panel.y,
        "ER 도표는 위 검색 화면 「코드타입」 아래에 놓인다"
    );
}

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

/// 휴먼명조 16px run 머리의 U+100089 는 rhwp 의 어떤 PUA 소유자도 다루지 않는다. 한컴 2020
/// Print 는 내장 Haansoft Batang 의 CID 0(`.notdef`, 바깥 154,9–870,725 / UPEM 1024, 전진
/// 1024)으로 빈 네모를 찍고 1em 뒤 공백 다음에 본문을 시작한다. 그래서 첫 줄 본문이 둘째 줄의
/// 내어쓰기 열에 맞는다. 수정 전에는 아무 것도 그리지 않고 0.5em 만 전진해 첫 줄이 약 7px
/// 왼쪽으로 쏠렸다.
#[test]
fn supplementary_pua_bullet_draws_glyph_zero_and_advances_one_em() {
    let core = load();
    let svg = core.render_page_svg_native(BULLET_PAGE).expect("44쪽 SVG");
    let all = glyphs(&svg);
    let bullets: Vec<&Glyph> = all.iter().filter(|g| g.text.contains(BULLET)).collect();
    assert_eq!(bullets.len(), 4, "44쪽 U+100089 글머리 넷");
    let em = 16.0;

    let doc = roxmltree::Document::parse(&svg).unwrap();
    let sources: Vec<_> = doc
        .descendants()
        .filter(|n| n.has_tag_name("text") && n.text().is_some_and(|t| t.contains(BULLET)))
        .collect();
    let mut aligned = 0;
    for (bullet, source) in bullets.iter().zip(&sources) {
        assert!(bullet.transparent, "글머리 원문은 검색용으로만 남긴다");
        let frame = source.prev_sibling_element().expect("글머리 빈 네모");
        assert!(frame.has_tag_name("path"));
        assert_eq!(frame.attribute("fill-rule"), Some("evenodd"));
        let d = frame.attribute("d").unwrap();
        let outer = d.split('M').nth(1).expect("바깥 윤곽");
        let (_, edges) = outer.split_once('h').unwrap();
        let (side, _) = edges.split_once('v').unwrap();
        let side: f64 = side.parse().unwrap();
        assert!(
            (side / em - 716.0 / 1024.0).abs() < 0.002,
            "Haansoft Batang .notdef 바깥 716/1024em: {side:.3}px"
        );

        let first = all
            .iter()
            .filter(|g| (g.y - bullet.y).abs() < 0.5 && g.x > bullet.x + 0.1)
            .filter(|g| !g.text.trim().is_empty())
            .min_by(|a, b| a.x.total_cmp(&b.x))
            .expect("글머리 뒤 첫 글자");
        assert!(
            first.x - bullet.x >= 1.25 * em,
            "글머리는 1em 전진한 뒤 공백 다음에 본문을 시작한다: {:.2} → {:.2}",
            bullet.x,
            first.x
        );
        let next_y = all
            .iter()
            .map(|g| g.y)
            .filter(|y| *y > bullet.y + 5.0)
            .min_by(f64::total_cmp)
            .expect("다음 줄");
        let second = all
            .iter()
            .filter(|g| (g.y - next_y).abs() < 0.5 && !g.text.trim().is_empty())
            .min_by(|a, b| a.x.total_cmp(&b.x))
            .expect("다음 줄 첫 글자");
        // 다음 줄이 하위 항목(○)이면 내어쓰기 열이 아니다.
        if second.text != "○" {
            assert!(
                (first.x - second.x).abs() <= 1.5,
                "첫 줄 「{}」 {:.2}px 가 내어쓰기 열(「{}」 {:.2}px)에 맞아야 한다",
                first.text,
                first.x,
                second.text,
                second.x
            );
            aligned += 1;
        }
    }
    assert_eq!(aligned, 3, "이어지는 줄이 있는 글머리 문단 셋");
}

#[test]
fn page_count_matches_independent_print() {
    assert_eq!(load().page_count(), PDF_PAGES);
}
