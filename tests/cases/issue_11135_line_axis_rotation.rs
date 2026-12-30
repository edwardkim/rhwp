//! [Issue #11135] 검사 유형: 관계형(직선 끝점의 축 방향·길이와 남은 회전각).
//!
//! 저장 행렬이 이미 한 축을 접은 직선(공통 상자의 접힌 축 0~4HU)에 회전 90·270도를
//! 다시 적용하면 선이 반대 축으로 눕는다. 원본의 네 선은 한글 2020에서 모두 세로다.
//! 나머지 행은 원본의 선 값만 IR에서 바꿔 만든다.
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::model::shape::ShapeObject;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

const SAMPLE: &str = "tests/fixtures/issue_11135_line_axis_rotation/line_vertical_rotate90.hwpx";
/// 8664HU @ 96dpi
const LEN: f64 = 115.52;

/// 로컬 (0,0)->(100,100)에 곱하는 배율, 공통 상자(HU), 회전 전 크기(HU), 회전각.
type Source = ((f64, f64), (u32, u32), (u32, u32), i16);

const V: (f64, f64) = (0.0, 86.64);
const H: (f64, f64) = (86.64, 0.0);
const TALL: (u32, u32) = (4, 8664);
const WIDE: (u32, u32) = (8664, 4);
const SQUARE: (u32, u32) = (8664, 8664);

/// 회전을 적용하기 전 끝점의 |dx|, |dy|(px)와 paint에 남는 회전각.
fn lines(node: &RenderNode, out: &mut Vec<(f64, f64, f64)>) {
    if let RenderNodeType::Line(l) = &node.node_type {
        out.push((
            (l.x2 - l.x1).abs(),
            (l.y2 - l.y1).abs(),
            l.transform.rotation,
        ));
    }
    for child in &node.children {
        lines(child, out);
    }
}

#[test]
fn collapsed_axis_line_does_not_rotate_twice() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE);
    let bytes = std::fs::read(path).expect("read sample");
    let mut core = DocumentCore::from_bytes(&bytes).expect("open");
    let original = core.document().clone();

    // (이름, 바꿀 값(None=원본), 기대 dx, dy, 회전각)
    #[rustfmt::skip]
    let cases: [(&str, Option<Source>, f64, f64, f64); 8] = [
        ("원본 세로선(상자 1·4HU)+90",    None,                                      0.0, LEN, 0.0),
        ("세로선 4x8664+270",             Some((V, TALL, TALL, 270)),                0.0, LEN, 0.0),
        ("가로선 8664x4+90",              Some((H, WIDE, WIDE, 90)),                 LEN, 0.0, 0.0),
        ("가로선 8664x4+270",             Some((H, WIDE, WIDE, 270)),                LEN, 0.0, 0.0),
        ("상자 폭 5 세로선+90",           Some((V, (5, 8664), (5, 8664), 90)),       0.0, LEN, 90.0),
        ("회전 0 가로선",                 Some((H, WIDE, WIDE, 0)),                  LEN, 0.0, 0.0),
        ("대각선+90",                     Some(((86.64, 86.64), SQUARE, SQUARE, 90)), LEN, LEN, 90.0),
        ("세로선+180",                    Some((V, TALL, TALL, 180)),                0.0, LEN, 180.0),
    ];

    let mut failures = Vec::new();
    for (name, source, dx, dy, rotation) in cases {
        let mut doc = original.clone();
        if let Some((scale, common, current, angle)) = source {
            for para in doc.sections.iter_mut().flat_map(|s| &mut s.paragraphs) {
                for control in &mut para.controls {
                    let Control::Shape(shape) = control else {
                        continue;
                    };
                    let ShapeObject::Line(line) = shape.as_mut() else {
                        continue;
                    };
                    (line.common.width, line.common.height) = common;
                    let sa = &mut line.drawing.shape_attr;
                    (sa.current_width, sa.current_height) = current;
                    (sa.render_sx, sa.render_sy) = scale;
                    sa.rotation_angle = angle;
                }
            }
        }
        core.set_document(doc);
        let page = core.build_page_render_tree(0).expect("page 1 render tree");
        let mut actual = Vec::new();
        lines(&page.root, &mut actual);
        let ok = actual.len() == 4
            && actual
                .iter()
                .all(|&(x, y, r)| (x - dx).abs() < 0.1 && (y - dy).abs() < 0.1 && r == rotation);
        if !ok {
            failures.push(format!("{name}: {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
