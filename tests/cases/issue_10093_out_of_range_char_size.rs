//! 고정형 — [#10093] 스펙 범위(0~4096pt)를 벗어난 글자 크기는 조판에서 0 으로 보고 저장값은 그대로 둔다.
//! 주석 갱신: 2026-12-10 KST (새 파일)
//!
//! 입력: `samples/issue10093/charpr_height_out_of_range.hwpx` — 공개 샘플 `samples/hwpx_sample2.hwpx` 의
//! `Contents/header.xml` 에서 `<hh:charPr id="31">`·`<hh:charPr id="202">` 의 `height="1000"` 만
//! `height="2000000000"` 으로 바꾼 파일이다(본문에서 charPr 31 을 쓰는 글자 묶음은 238곳).
//! 기준: 이 파일을 한/글 2020 Print 로 인쇄한 `pdf/issue10093/charpr_height_out_of_range-2020.pdf`(29쪽).
//! 한/글은 쪽 수와 줄 위치를 저장된 대로 두고, 범위 밖 글자가 놓인 줄은 그리지 않는다
//! (16쪽 `• 주민등록표등본에서 배우자를 확인할 수 없는 경우` 는 `•` 만 charPr 31 인데 줄 전체가
//! 빈칸이다). 범위 밖 글자가 없는 줄은 그대로 그린다(12쪽 `등기우편으로 제출하여야 합니다.`).
//! 수정 전 devel a1a37d0ad7 은 charPr 31 변형에서 141s 뒤 강제 종료, charPr 202 변형에서 150s 안에
//! 끝나지 않았다(release-test, `rhwp info`). WASM32 는 열기 중 `capacity overflow` 로 패닉했다.
//!
//! 이 테스트는 조판이 시간 안에 끝나는지, 쪽 수가 원본·한/글과 같은지, 그려진 글자 크기가
//! 스펙 상한을 넘지 않는지, 범위 밖 글자가 놓인 줄을 그리지 않는지, 저장값이 바뀌지 않는지를
//! 고정한다.
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

const SAMPLE: &str = "samples/issue10093/charpr_height_out_of_range.hwpx";
const HANCOM_PAGES: u32 = 29;
const OUT_OF_RANGE: i32 = 2_000_000_000;
const MUTATED_IDS: [usize; 2] = [31, 202];
/// 4096pt 를 96dpi px 로 바꾼 값.
const MAX_FONT_PX: f64 = 4096.0 * 96.0 / 72.0;
/// 수정 후 release-test 에서 1초 안팎이다. 수정 전은 두 자릿수 분을 넘긴다.
const LAYOUT_LIMIT: Duration = Duration::from_secs(60);

fn sample_bytes() -> Vec<u8> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE);
    std::fs::read(&path).unwrap_or_else(|e| panic!("read {SAMPLE}: {e}"))
}

/// 범위 밖 글자와 같은 줄에 있어 한/글이 그리지 않는 글(16쪽).
const HIDDEN_LINE_TEXT: &str = "주민등록표등본에서 배우자를 확인할 수 없는 경우";
/// 범위 밖 글자가 없는 줄이라 한/글이 그리는 글(12쪽).
const KEPT_LINE_TEXT: &str = "등기우편으로 제출하여야";

#[derive(Default)]
struct Drawn {
    max_font_px: f64,
    out_of_range_runs: usize,
    text: String,
}

fn collect_drawn(node: &RenderNode, drawn: &mut Drawn) {
    if let RenderNodeType::TextRun(run) = &node.node_type {
        drawn.max_font_px = drawn.max_font_px.max(run.style.font_size);
        if run
            .char_shape_id
            .is_some_and(|id| MUTATED_IDS.contains(&(id as usize)))
        {
            drawn.out_of_range_runs += 1;
        }
        drawn.text.push_str(&run.text);
    }
    for child in &node.children {
        collect_drawn(child, drawn);
    }
}

struct Outcome {
    pages: u32,
    drawn: Drawn,
    stored: Vec<i32>,
}

#[test]
fn out_of_range_char_size_lays_out_like_hancom() {
    let bytes = sample_bytes();
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let core = DocumentCore::from_bytes(&bytes).expect("변형 HWPX 를 열 수 있어야 한다");
        let mut drawn = Drawn::default();
        for page in 0..core.page_count() {
            let tree = core.build_page_render_tree(page).expect("render tree");
            collect_drawn(&tree.root, &mut drawn);
            drawn.text.push('\n');
        }
        let char_shapes = &core.document().doc_info.char_shapes;
        let stored = MUTATED_IDS
            .iter()
            .map(|&id| char_shapes[id].base_size)
            .collect();
        let _ = tx.send(Outcome {
            pages: core.page_count(),
            drawn,
            stored,
        });
    });
    let outcome = rx.recv_timeout(LAYOUT_LIMIT).unwrap_or_else(|_| {
        panic!("#10093: 범위 밖 글자 크기 변형의 조판이 {LAYOUT_LIMIT:?} 안에 끝나지 않았다")
    });

    assert_eq!(
        outcome.pages, HANCOM_PAGES,
        "한/글 2020 Print 와 원본은 29쪽이다"
    );
    let drawn = &outcome.drawn;
    assert!(
        drawn.max_font_px <= MAX_FONT_PX,
        "그려진 글자 크기 {}px 가 스펙 상한 4096pt({MAX_FONT_PX}px)를 넘는다",
        drawn.max_font_px
    );
    assert_eq!(
        drawn.out_of_range_runs, 0,
        "범위 밖 크기 글자는 그리지 않는다"
    );
    assert!(
        !drawn.text.contains(HIDDEN_LINE_TEXT),
        "범위 밖 글자와 같은 줄의 글은 한/글처럼 그리지 않는다: {HIDDEN_LINE_TEXT}"
    );
    assert!(
        drawn.text.contains(KEPT_LINE_TEXT),
        "범위 밖 글자가 없는 줄은 그린다: {KEPT_LINE_TEXT}"
    );
    assert_eq!(
        outcome.stored,
        vec![OUT_OF_RANGE; 2],
        "저장값은 조판 보정과 무관하게 그대로여야 한다"
    );
}
