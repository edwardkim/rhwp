//! 관계형·고정형: 쪽 높이에 가까운 글자처럼 취급한 그림의 쪽 소속과 본문 안 시작(관계형), 전체 쪽수가 독립 Print와 같다(고정형).
//! 주석 갱신: 2026-12-07 09:33 +09:00 (신규 파일).
//! 측정: 2026-12-07, `scripts/visual_sweep.py --silhouette-only`, PDFium 96 DPI, 색상 경계 보정 전 2px raw 실루엣,
//! compat 2024, `RHWP_FONT_PATH=C:\Windows\Fonts`(Native·fresh WASM 동일 공급), source 033ca34806.
//! - issue-docs #169 `samples/issue9987_linked_info_guide_press.hwp` ↔ `pdf/issue9987/linked_info_guide_press-2024.pdf`
//!   (한컴 2024 Print), 4쪽 = 4쪽. 대상 3쪽 Native 99.95 / WASM 99.95, 4쪽 99.96 / 99.96.
//!   전쪽 최저 Native 99.95(3쪽) / WASM 99.95(3쪽). 수정 전 devel 48e6cbe0c0 Native 3쪽 98.59, 쪽수 3(4쪽 없음).
//!
//! 증거: `mydocs/pr/assets/issue_9987/{native,wasm}/<문서>_silhouette.tsv`. 좌표 고정 검사는 두지 않는다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::DocumentCore;
use serde_json::Value;
use std::{fs, path::PathBuf};

const SAMPLE: &str = "issue9987_linked_info_guide_press.hwp";

fn core() -> DocumentCore {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("samples")
        .join(SAMPLE);
    let mut core = DocumentCore::from_bytes(&fs::read(path).unwrap()).unwrap();
    core.set_hangul2024_compat(true);
    core
}

fn page_tree(core: &DocumentCore, page: u32) -> Value {
    serde_json::from_str(&core.build_page_render_tree(page).unwrap().root.to_json()).unwrap()
}

fn children(node: &Value) -> impl Iterator<Item = &Value> {
    node.get("children")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
}

fn collect<'a>(node: &'a Value, kind: &str, out: &mut Vec<&'a Value>) {
    if node["type"] == kind {
        out.push(node);
    }
    for child in children(node) {
        collect(child, kind, out);
    }
}

fn span(node: &Value) -> (f64, f64) {
    let b = &node["bbox"];
    let y = b["y"].as_f64().unwrap();
    (y, y + b["h"].as_f64().unwrap())
}

struct PageImages {
    body: (f64, f64),
    /// 본문 흐름의 그림(문단 번호, 위, 아래)을 그려진 순서대로.
    images: Vec<(u64, f64, f64)>,
}

fn page_images(tree: &Value) -> PageImages {
    let mut bodies = Vec::new();
    collect(tree, "Body", &mut bodies);
    assert_eq!(bodies.len(), 1, "쪽마다 본문 영역은 하나다");
    let mut images = Vec::new();
    collect(bodies[0], "Image", &mut images);
    PageImages {
        body: span(bodies[0]),
        images: images
            .into_iter()
            .map(|image| {
                let (top, bottom) = span(image);
                (image["pi"].as_u64().unwrap(), top, bottom)
            })
            .collect(),
    }
}

/// issue-docs #169: 저장 줄 `4545..69489` 의 표지 그림(pi=45) 뒤 그림 문단 pi=46 은 `vpos 0` 으로
/// 되감긴다. 한컴 2024 Print 는 pi=46(935.7px)을 4쪽 첫머리에 두는데, 저장 줄 겹침 신뢰가 쪽 위 줄을
/// 3쪽 바닥 흐름(934.5px)과 겹친다고 읽어 3쪽 본문 아래(y=1029)에 그렸다.
#[test]
fn rewound_tall_picture_starts_the_next_page() {
    let core = core();
    // 독립 한컴 2024 Print PDF(pdf/issue9987/linked_info_guide_press-2024.pdf)의 전체 쪽수.
    assert_eq!(core.page_count(), 4);
    let pages: Vec<PageImages> = (0..core.page_count())
        .map(|page| page_images(&page_tree(&core, page)))
        .collect();
    // 모든 그림은 자기 쪽 본문 안에서 시작한다(하단 여백으로 넘치는 끝은 허용).
    for (index, page) in pages.iter().enumerate() {
        for &(pi, top, _) in &page.images {
            assert!(
                top >= page.body.0 - 0.5 && top < page.body.1,
                "{}쪽 pi={pi} 그림 위 {top:.1}px 가 본문 {:.1}..{:.1} 밖에서 시작한다",
                index + 1,
                page.body.0,
                page.body.1
            );
        }
    }
    let owners = |pi: u64| -> Vec<usize> {
        (0..pages.len())
            .filter(|&page| pages[page].images.iter().any(|image| image.0 == pi))
            .collect()
    };
    // 표지 그림은 3쪽, 되감긴 그림은 4쪽 하나만 소유하고 그 쪽의 첫 본문 내용이다.
    assert_eq!(owners(45), vec![2]);
    assert_eq!(owners(46), vec![3]);
    let first = pages[3].images.first().unwrap();
    assert_eq!(first.0, 46);
    assert!(
        (first.1 - pages[3].body.0).abs() <= 0.5,
        "4쪽 첫머리에서 시작"
    );
}
