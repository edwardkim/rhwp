//! 관계형·고정형 회귀. 글줄 아래 자리차지 표 띠가 문단을 닫을 때 뒤 간격 미가산과 표 적합 판정의 끝 간격 면제(#10129).
//! 주석 갱신: 2026-12-09 17:20 KST(+09:00), 새 파일.
//!
//! 측정일 2026-12-09, `scripts/visual_sweep.py --silhouette-only` 96 DPI raw
//! (`silhouette_raw_match_percent`, 색상 경계 보정 전 2px 내용 실루엣). 기준은 한/글 2020
//! Print(`pdf/issue10129/school_hygiene_checklist-hancom2020.pdf`, 4쪽). 원본 4쪽 전쪽:
//! Native 100.00 / 100.00 / 100.00 / 100.00, fresh WASM 100.00 / 100.00 / 100.00 / 100.00(수정 전 devel Native
//! 5쪽, 1~4쪽 100.00 / 100.00 / 86.21 / 0.00). 전쪽 최저값 Native 100.00 / fresh WASM 100.00.
//! 정식 증거: `mydocs/pr/assets/issue_10129/`.
//!
//! 재현물 `samples/issue10129/school_hygiene_checklist.hwp` 는 공개 행정규칙 별지 서식
//! (학교 환경위생 및 식품위생 점검표) 원본 그대로다(한컴오피스 2020 저장).
//!
//! 0구역 문단 16 은 글줄 「4. 일반 환경위생…」(vpos 10660, 줄 전진 1300+184HU) 아래 세로 오프셋
//! 1676HU 에 문단 기준 자리차지 표(22행, 41603HU, 바깥 여백 141HU)를 둔다. 한/글 저장 사다리의
//! 다음 문단 첫 줄 vpos 54221 은 띠 아래끝(10660+1676+141+41603+141)과 같다 — 문단은 띠
//! 아래끝에서 닫히고 문단 뒤 간격(1000HU)은 띠 안에 묻힌다. 문단 19 의 1×1 상자 표는 띠 아래끝
//! 75585HU(1007.8px)가 본문 1009.1px 안이라 3쪽에 남고, 끝 빈 문단만 4쪽(vpos 0)에 간다.
//! 수정 전 rhwp 는 띠 뒤에 뒤 간격을 더해 상자 표가 4쪽, 빈 문단이 5쪽으로 밀렸다.
//! 기대 관계:
//! - 쪽수는 한/글 Print 와 같은 4쪽(고정형).
//! - 「※ 작성기준」 줄 위끝 = 22행 표 아래끝 + 바깥 아래 여백(원본 값에서 계산).
//! - 1×1 상자 표는 「5. 검사결과…」 줄과 같은 쪽, 그 줄 아래에 있다.
//! - 마지막 쪽에는 표가 없다.
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

const FIXTURE: &str = "samples/issue10129/school_hygiene_checklist.hwp";
const HU: f64 = 96.0 / 7200.0;
const OUTER_MARGIN_BOTTOM_PX: f64 = 141.0 * HU;
const TOL_PX: f64 = 1.0;

#[derive(Debug, Clone, Copy)]
struct Rect {
    y: f64,
    h: f64,
}

impl Rect {
    fn bottom(&self) -> f64 {
        self.y + self.h
    }
}

#[derive(Debug, Default)]
struct Page {
    lines: Vec<(String, Rect)>,
    tables: Vec<(usize, Rect)>,
}

fn text_of(n: &RenderNode, out: &mut String) {
    if let RenderNodeType::TextRun(run) = &n.node_type {
        out.push_str(&run.text);
    }
    for c in &n.children {
        text_of(c, out);
    }
}

fn collect(n: &RenderNode, page: &mut Page, in_table: bool) {
    let rect = Rect {
        y: n.bbox.y,
        h: n.bbox.height,
    };
    match &n.node_type {
        RenderNodeType::Table(table) if !in_table => {
            if let Some(para) = table.para_index {
                page.tables.push((para, rect));
            }
            for c in &n.children {
                collect(c, page, true);
            }
            return;
        }
        RenderNodeType::TextLine(_) if !in_table => {
            let mut text = String::new();
            text_of(n, &mut text);
            page.lines.push((text, rect));
        }
        _ => {}
    }
    for c in &n.children {
        collect(c, page, in_table);
    }
}

fn pages() -> Vec<Page> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(FIXTURE);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    let core = DocumentCore::from_bytes(&bytes).expect("문서 로드");
    (0..core.page_count())
        .map(|page| {
            let tree = core.build_page_render_tree(page).expect("render tree");
            let mut out = Page::default();
            collect(&tree.root, &mut out, false);
            out
        })
        .collect()
}

fn line<'a>(page: &'a Page, needle: &str) -> Option<&'a Rect> {
    page.lines
        .iter()
        .find(|(text, _)| text.contains(needle))
        .map(|(_, rect)| rect)
}

#[test]
fn topbottom_table_band_closes_host_paragraph_without_spacing_after() {
    let pages = pages();
    assert_eq!(pages.len(), 4, "한/글 2020 Print 와 같은 4쪽");

    let (index, page) = pages
        .iter()
        .enumerate()
        .find(|(_, page)| line(page, "작성기준").is_some())
        .expect("「※ 작성기준」 줄");
    let note = line(page, "작성기준").unwrap();
    let (_, band) = page
        .tables
        .iter()
        .find(|(para, _)| *para == 16)
        .unwrap_or_else(|| panic!("같은 쪽의 22행 표(문단 16): {:?}", page.tables));
    let band_end = band.bottom() + OUTER_MARGIN_BOTTOM_PX;
    assert!(
        (note.y - band_end).abs() <= TOL_PX,
        "「※ 작성기준」 줄은 표 바깥 아래끝 {band_end:.2} 에서 시작한다: 실제 {:.2}",
        note.y
    );

    let heading = line(page, "검사결과에").expect("「5. 검사결과…」 줄");
    let (_, boxed) = page
        .tables
        .iter()
        .find(|(para, _)| *para == 19)
        .unwrap_or_else(|| panic!("1×1 상자 표(문단 19)는 {}쪽에 있어야 한다", index + 1));
    assert!(
        boxed.y >= heading.bottom() - 0.01,
        "상자 표는 「5. 검사결과…」 줄 아래: 줄 {heading:?}, 표 {boxed:?}"
    );
    assert!(
        pages.last().unwrap().tables.is_empty(),
        "마지막 쪽에는 끝 빈 문단만 있다: {:?}",
        pages.last().unwrap().tables
    );
}
