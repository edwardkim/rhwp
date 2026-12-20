//! 관계형·고정형 회귀. 줄 높이보다 작은 글자 높이만큼 전진한 저장 줄은 쪽 되감김이 아니다.
//! 주석 갱신: 2026-12-20 21:10 KST (새 파일)
//!
//! 입력: `samples/nars-mediation-conference/notice.hwp` (SHA-256 `5912412adbf8da9a3747740e55dc46ef181d6f8c945cdc807158482d4e2eb096`,
//! 10k 코퍼스 `nars_downloads/unknown-year/43496_(보도자료_20231205) 국회입법조사처 제8회 아시아태평양조정컨퍼런스 성료.hwp`
//! 와 같은 바이트, 저장 제품 한컴오피스 2018).
//! 기준: 한컴 2024 Print `pdf/nars-mediation-conference/notice.pdf` (`Hwp 2024 13.0.0.564`, Hancom PDF 1.3.0.404,
//! SHA-256 `43c1af438ac096afe2584a882dbf63d40f12adba6767cc8801695eff34acf704`, 2쪽).
//! 표 행 7 칸의 문단 10 은 저장 줄 0(vpos 24772, lh 29844, th 1300, ls 652)과 줄 1(vpos 26724,
//! 글자처럼 취급한 사진 29844)을 가진다. 줄 1 의 vpos 는 줄 0 의 vpos + 글자 높이 + 줄 간격이다.
//! 수정 전(devel `25f767ea95`) rhwp 는 줄 1 이 줄 0 의 바닥(vpos + lh)보다 위라는 이유로 저장 쪽
//! 되감김으로 읽어 사진 앞에서 쪽을 끊었다(3쪽: 2쪽에 글 382.8px 만, 3쪽에 사진과 안내 문단).
//! - 관계형: 1쪽에는 사진이 없다. 2쪽은 「제3세션」 문단, 「세미나 관련 정보」 문단, 사진, 「※ 자세한
//!   내용」 문단 순서이며 사진은 앞 문단 아래, 안내 문단은 사진 아래에서 시작한다.
//! - 고정형: 전체 쪽수 2(독립 한컴 Print PDF).
//!
//! 측정: 2026-12-20, `scripts/visual_sweep.py --silhouette-only --compat 2024 --dpi 96 --font-path ttfs/opensource`
//! (`silhouette_raw_match_percent`, 색상 경계 보정 전 2px 내용 실루엣). 수정 source(`25f767ea95` + 이 변경).
//! - 1쪽: Native 100.00, fresh WASM 99.95. 2쪽: Native 99.98, fresh WASM 99.98.
//! - 전체 2쪽(한컴 Print 와 같음). 전쪽 최저 Native 99.98·WASM 99.95.
//! - 증거: `mydocs/pr/assets/nars-mediation-conference/{native,wasm}.tsv`, 대표 review·overlay PNG.
use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

/// 사진 BinData ID(표 행 7 칸 문단 10 의 글자처럼 취급한 그림).
const PHOTO_BIN: u16 = 1;

#[derive(Default)]
struct Page {
    /// (위끝, 아래끝)
    photo: Option<(f64, f64)>,
    /// 글줄마다 (이어 붙인 텍스트, 위끝, 아래끝)
    runs: Vec<(String, f64, f64)>,
}

fn line_text(node: &RenderNode, text: &mut String) {
    if let RenderNodeType::TextRun(run) = &node.node_type {
        text.push_str(&run.text);
    }
    for child in &node.children {
        line_text(child, text);
    }
}

fn collect(node: &RenderNode, page: &mut Page) {
    let (top, bottom) = (node.bbox.y, node.bbox.y + node.bbox.height);
    match &node.node_type {
        RenderNodeType::Image(image) if image.bin_data_id == PHOTO_BIN => {
            assert!(page.photo.is_none(), "사진은 한 번만 그린다");
            page.photo = Some((top, bottom));
        }
        RenderNodeType::TextLine(_) => {
            let mut text = String::new();
            line_text(node, &mut text);
            if !text.trim().is_empty() {
                page.runs.push((text, top, bottom));
            }
        }
        _ => {}
    }
    for child in &node.children {
        collect(child, page);
    }
}

fn page(core: &DocumentCore, index: u32) -> Page {
    let tree = core.build_page_render_tree(index).unwrap();
    let mut page = Page::default();
    collect(&tree.root, &mut page);
    page
}

fn run<'a>(page: &'a Page, needle: &str) -> Option<&'a (String, f64, f64)> {
    page.runs.iter().find(|(text, _, _)| text.contains(needle))
}

#[test]
fn photo_line_after_text_height_step_stays_on_page_two_with_preceding_text() {
    let core = DocumentCore::from_bytes(include_bytes!(
        "../../samples/nars-mediation-conference/notice.hwp"
    ))
    .unwrap();
    assert_eq!(core.page_count(), 2, "한컴 인쇄본과 같은 두 쪽");

    let first = page(&core, 0);
    assert!(first.photo.is_none(), "사진은 1쪽에 그리지 않는다");
    assert!(
        run(&first, "제2세션").is_some(),
        "1쪽은 「제2세션」 문단까지 담는다"
    );
    assert!(
        run(&first, "제3세션").is_none(),
        "「제3세션」 문단은 2쪽에서 시작한다"
    );

    let second = page(&core, 1);
    let session = run(&second, "제3세션").expect("2쪽 「제3세션」 문단");
    let seminar = run(&second, "세미나").expect("2쪽 「세미나 관련 정보」 문단");
    let (photo_top, photo_bottom) = second.photo.expect("사진은 2쪽에 앞 문단과 함께 놓인다");
    let notice = run(&second, "※").expect("2쪽 「※ 자세한 내용」 문단");

    assert!(session.2 <= seminar.1, "「제3세션」 다음에 「세미나」 문단");
    assert!(
        seminar.2 <= photo_top,
        "사진은 「세미나」 문단 아래에서 시작한다"
    );
    assert!(
        photo_bottom <= notice.1 + 0.5,
        "안내 문단은 사진 아래에서 시작한다: 사진 끝 {photo_bottom}, 안내 위끝 {}",
        notice.1
    );
}
