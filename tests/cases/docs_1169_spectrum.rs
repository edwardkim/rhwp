//! 관계형·고정형 회귀 — 5G 주파수 공급 보도자료의 첫 쪽 표 경계와 기호 뒤 줄바꿈
//! 주석 갱신 2026-12-31 01:54 KST. 직전 파일 변경은 2026-12-18T21:36:29+09:00의 b447c5f278이다.
//! 2026-12-30~31 코드 792070911e, visual_sweep.py --silhouette-only --compat 2024, 96 DPI,
//! 보정 전 2px 실루엣(silhouette_raw_match_percent), Native / fresh WASM 순서다.
//! 기준 pdf/docs1169/spectrum-2024.pdf(한글 2024 13.0.0.4225 Print).
//! 1쪽 99.87% / 99.88%, 전체 5쪽 최저 96.64%(3쪽) / 96.42%(3쪽).
//! 3쪽은 인쇄 서버에 HCI Poppy 가 없어 셋째 줄의 줄바꿈이 다르다. 그 글꼴로 인쇄한
//! spectrum-2024-build564.pdf 와는 같은 쪽이 99.86%(Native)다.
//! 증거 mydocs/pr/assets/docs1251/{native,wasm}/ 의 TSV 와 PNG.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType as Kind};

fn load() -> DocumentCore {
    let mut doc =
        DocumentCore::from_bytes(include_bytes!("../../samples/docs1169/spectrum.hwp")).unwrap();
    doc.set_hangul2024_compat(true);
    doc
}

fn column(n: &RenderNode) -> Option<&RenderNode> {
    if matches!(n.node_type, Kind::Column(0)) {
        return Some(n);
    }
    n.children.iter().find_map(column)
}

fn lines(c: &RenderNode, pi: usize) -> Vec<&RenderNode> {
    c.children
        .iter()
        .filter(|n| matches!(&n.node_type,Kind::TextLine(l) if l.para_index==Some(pi)))
        .collect()
}

fn table(c: &RenderNode, pi: usize) -> &RenderNode {
    let mut tables=c.children.iter().filter(|n|matches!(&n.node_type,Kind::Table(t) if t.para_index==Some(pi)&&t.cell_context.is_none()));
    let t = tables.next().expect("본문 표");
    assert!(tables.next().is_none(), "표 중복");
    t
}

fn text(n: &RenderNode) -> String {
    if let Kind::TextRun(r) = &n.node_type {
        return r.display_or_text().to_owned();
    }
    n.children.iter().map(text).collect()
}

#[test]
fn terminal_table_spacing_is_consumed_once_below_the_control_line() {
    let doc = load();
    assert_eq!(doc.page_count(), 5);
    let page = doc.build_page_render_tree(0).unwrap();
    let c = column(&page.root).unwrap();
    let release = table(c, 0);
    let date = table(c, 1);
    let contacts = table(c, 2);
    let title = table(c, 4);
    assert!(text(date).contains("배포 일시"));
    assert!(text(contacts).contains("담당부서"));
    assert!(text(title).contains("주파수"));
    // 저장 줄의 원점 차이는 4740 - 600 HU다. 같은 위 여백을 쓰는 두 표는
    // 한컴 인쇄본에서 아래 변과 위 변을 공유하며 다음 제목은 표 밖에 놓인다.
    let paragraphs = &doc.document().sections[0].paragraphs;
    // 첫 표는 쪽 번호 제어 줄 아래 저장 원점(60 HU)에 놓이고, 둘째 표는 같은 축에서
    // 음수 줄간격을 한 번만 소비해 첫 표의 아래 변에 붙는다(인쇄본 161.9 / 161.6px).
    let first = paragraphs[0].line_segs[1].vertical_pos;
    assert_eq!(first, 60);
    let origin = |t: &RenderNode, vpos: i32| t.bbox.y - f64::from(vpos + 283) * 96.0 / 7200.0;
    assert!((origin(release, first) - c.bbox.y).abs() < 0.1);
    assert!((origin(date, paragraphs[1].line_segs[0].vertical_pos) - c.bbox.y).abs() < 0.1);
    let step = paragraphs[2].line_segs[0].vertical_pos - paragraphs[1].line_segs[0].vertical_pos;
    assert_eq!(step, 4740 - 600);
    assert!((contacts.bbox.y - date.bbox.y - f64::from(step) * 96.0 / 7200.0).abs() < 0.1);
    assert!((date.bbox.y + date.bbox.height - contacts.bbox.y).abs() < 1.0);
    assert!(contacts.bbox.y + contacts.bbox.height < title.bbox.y);
}

#[test]
fn symbol_points_keep_the_following_word_on_its_own_line() {
    let doc = load();
    let page = doc.build_page_render_tree(1).unwrap();
    let c = column(&page.root).unwrap();
    let rows = lines(c, 29);
    assert_eq!(rows.len(), 3);
    let content: Vec<_> = rows.iter().map(|n| text(n)).collect();
    assert_eq!(
        content.concat().trim(),
        doc.document().sections[0].paragraphs[29].text.trim()
    );
    assert!(content[1]
        .trim_end()
        .ends_with("장비‧칩셋‧단말 업체에 대한"));
    assert!(content[2].starts_with("의견수렴도 병행하여"));
}

#[test]
fn mixed_weight_body_reflows_at_the_printed_word_boundaries() {
    let doc = load();
    for (page_index, para_index, breaks) in [
        (
            1,
            19,
            &[(0, "할당가", "능 여부"), (1, "크다", "고 판단")][..],
        ),
        (3, 63, &[(1, "발생될 것", "으로 기대")][..]),
    ] {
        let page = doc.build_page_render_tree(page_index).unwrap();
        let rows = lines(column(&page.root).unwrap(), para_index);
        let content: Vec<_> = rows.iter().map(|n| text(n)).collect();
        assert_eq!(content.len(), 3, "문단 {para_index}");
        assert_eq!(
            content.concat().trim(),
            doc.document().sections[0].paragraphs[para_index]
                .text
                .trim()
        );
        for &(i, end, start) in breaks {
            assert!(content[i].trim_end().ends_with(end), "{content:?}");
            assert!(
                content[i + 1].trim_start().starts_with(start),
                "{content:?}"
            );
        }
    }
}

/// 4225 인쇄 환경처럼 영문 슬롯의 원 글꼴을 대체하되 저장 폭을 유지하면
/// 휴먼명조의 굵기 차이만으로 줄 끝을 당기지 않는다.
#[test]
fn substituted_latin_with_preserved_metrics_keeps_fitting_source_rows() {
    use rhwp::renderer::font_environment::FontEnvironment;

    let mut doc = load();
    let env = FontEnvironment::from_json(
        r#"{"id":"latin-fallback","preserveSourceMetrics":true,"substitutions":{"HCI Poppy":"Gulim"},"trueTypeFaces":["Gulim"]}"#,
    )
    .unwrap();
    doc.set_font_environment(Some(env)).unwrap();
    assert_eq!(doc.page_count(), 5);
    for (page_index, para_index) in [(1, 19), (2, 32), (3, 63)] {
        let page = doc.build_page_render_tree(page_index).unwrap();
        let rows = lines(column(&page.root).unwrap(), para_index);
        let para = &doc.document().sections[0].paragraphs[para_index];
        assert_eq!(rows.len(), para.line_segs.len());
        let mut chars = para.text.chars();
        for (i, row) in rows.iter().enumerate() {
            let expected: String = match para.line_segs.get(i + 1) {
                Some(next) => chars
                    .by_ref()
                    .take((next.text_start - para.line_segs[i].text_start) as usize)
                    .collect(),
                None => chars.by_ref().collect(),
            };
            assert_eq!(
                text(row).trim(),
                expected.trim(),
                "문단 {para_index} 줄 {i}"
            );
        }
    }
}
