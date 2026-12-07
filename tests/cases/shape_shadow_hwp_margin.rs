//! 관계형 저장 여백·그리기 순서·쪽 소속 검사와 고정형 외곽·그림자 좌표·쪽수 검사.
//! 주석 갱신 2026-12-01 00:14:32 +0900. 직전 파일 변경 2026-11-30 22:26:04 +0900, 5df46a87d7.
//! 2026-12-01 KST 한컴 2024 독립 Print와 96 DPI 2px raw 실루엣으로 대조했다.
//! 용지 기준 셀 도형은 Native/fresh WASM 각 1쪽과 전쪽 최저 100.00%다
//! (pdf/pr9677/paper-anchored-cell-2024.pdf).
//! 큰 셀은 Native/fresh WASM 각각 2쪽이고 각 쪽과 전쪽 최저 100.00%다
//! (pdf/pr9677/oversized-cell-2024.pdf).
//!
//! 기존 rhwp HWP 1쪽은 저장 전 HWPX의 독립 Print(`pdf/pr9677/legacy-authored-2024.pdf`) 대비
//! Native/fresh WASM 각각 96 DPI 2px 실루엣 100.00%였다(2026-11-30 KST, 두 전쪽 최저값도 100.00%).
//! 결과는 `output/pr-review/pr9677/legacy-body-intent/`와 `focus-cell-lines/`에서 확인했다.
//!
//! 한/글 12.30은 그림자를 건 도형을 HWP로 저장하면 그림자가 틀 밖으로 나가는 몫을 개체 바깥 여백 칸에
//! 더해 적고, HWPX `outMargin`에는 더하지 않는다. 기울인 도형은 그림자를 기울인 외곽에서 다시 잰다.
//! 표본은 `shape_skew/hancom_skew.hwpx`의 사각형에 그림자를 걸어 한/글 12.30(Mac)에서 열고 HWP·HWPX로
//! 다시 저장한 문서다(`*.hwp`는 한/글 저장본, `hancom_shadow.hwpx`도 한/글 저장본).
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::paint::{GroupKind, LayerBuilder, LayerNode, LayerNodeKind, RenderProfile};
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

fn read(name: &str) -> Vec<u8> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/shape_shadow")
        .join(name);
    std::fs::read(&path).unwrap_or_else(|e| panic!("fixture 누락 {name}: {e}"))
}

fn records(buf: &[u8]) -> Vec<(u16, Vec<u8>)> {
    let mut out = Vec::new();
    let mut off = 0usize;
    while off + 4 <= buf.len() {
        let h = u32::from_le_bytes(buf[off..off + 4].try_into().unwrap());
        off += 4;
        let mut size = (h >> 20) as usize;
        if size == 0xFFF {
            size = u32::from_le_bytes(buf[off..off + 4].try_into().unwrap()) as usize;
            off += 4;
        }
        let end = (off + size).min(buf.len());
        out.push(((h & 0x3FF) as u16, buf[off..end].to_vec()));
        off = end;
    }
    out
}

/// HWP 첫 구역에 적힌 그리기 개체 CTRL_HEADER의 (가로 offset, 세로 offset, 바깥 여백 좌·우·상·하).
fn gso_margins(hwp: &[u8]) -> Vec<(u32, u32, [i16; 4])> {
    const CTRL_HEADER: u16 = 0x010 + 55;
    let mut cfb = cfb::CompoundFile::open(std::io::Cursor::new(hwp.to_vec())).expect("CFB 열기");
    let mut read = |path: &str| {
        let mut buf = Vec::new();
        std::io::Read::read_to_end(&mut cfb.open_stream(path).expect(path), &mut buf).unwrap();
        buf
    };
    let compressed = read("/FileHeader")[36] & 1 == 1;
    let raw = read("/BodyText/Section0");
    let body = if compressed {
        let mut out = Vec::new();
        std::io::Read::read_to_end(&mut flate2::read::DeflateDecoder::new(&raw[..]), &mut out)
            .unwrap();
        out
    } else {
        raw
    };
    records(&body)
        .into_iter()
        .filter(|(tag, data)| *tag == CTRL_HEADER && data.starts_with(b" osg"))
        .map(|(_, d)| {
            let i16_at = |o: usize| i16::from_le_bytes([d[o], d[o + 1]]);
            let u32_at = |o: usize| u32::from_le_bytes(d[o..o + 4].try_into().unwrap());
            (
                u32_at(12),
                u32_at(8),
                [i16_at(28), i16_at(30), i16_at(32), i16_at(34)],
            )
        })
        .collect()
}

#[test]
fn hwp_save_adds_shadow_extents_to_outer_margin_like_hancom() {
    // 평행·기울임·작게·크게 그림자, 여백 500, 기울인 사각형의 그림자를 한/글 저장본과 같은 값으로 적는다.
    for (source, hancom) in [
        ("hancom_shadow.hwpx", "hancom_shadow.hwp"),
        ("shear_scale.hwpx", "shear_scale.hwp"),
        ("skewed.hwpx", "skewed.hwp"),
    ] {
        let core = DocumentCore::from_bytes(&read(source)).expect("HWPX 열기");
        let ours = gso_margins(&core.export_hwp_native().expect("HWP 저장"));
        assert_eq!(ours, gso_margins(&read(hancom)), "{source}");
    }
}

#[test]
fn hancom_hwp_shadow_margin_reads_clean_and_round_trips() {
    let core = DocumentCore::from_bytes(&read("hancom_shadow.hwp")).expect("HWP 열기");
    let paragraph = &core.document().sections[0].paragraphs[0];
    let shapes: Vec<usize> = paragraph
        .controls
        .iter()
        .enumerate()
        .filter(|(_, c)| matches!(c, rhwp::model::control::Control::Shape(_)))
        .map(|(i, _)| i)
        .collect();
    assert_eq!(shapes.len(), 8);
    // 개체 속성 창의 바깥 여백은 한/글 HWPX와 같다(그림자 몫을 뺀 값).
    for (ctrl, margin) in shapes.iter().zip([0, 0, 0, 0, 500, 0, 0, 0]) {
        let props = core
            .get_shape_properties_native(0, 0, *ctrl)
            .expect("props");
        for key in ["Left", "Right", "Top", "Bottom"] {
            assert!(
                props.contains(&format!("\"outerMargin{key}\":{margin},")),
                "{ctrl}: {props}"
            );
        }
    }
    // HWP로 다시 저장하면 한/글 저장본의 여백을 그대로, HWPX로 저장하면 그림자 몫 없이 적는다.
    let hancom = gso_margins(&read("hancom_shadow.hwp"));
    assert_eq!(gso_margins(&core.export_hwp_native().unwrap()), hancom);
    let hwpx = DocumentCore::from_bytes(&core.export_hwpx_native().unwrap()).expect("HWPX 열기");
    assert_eq!(gso_margins(&hwpx.export_hwp_native().unwrap()), hancom);
}

#[test]
fn legacy_rhwp_hwp_keeps_the_authored_margins() {
    use rhwp::model::control::Control;

    let loaded = DocumentCore::from_bytes(&read("legacy_rhwp_margin.hwp")).expect("기존 HWP 열기");
    let hwpx = loaded.export_hwpx_native().expect("HWPX 저장");
    let reopened = DocumentCore::from_bytes(&hwpx).expect("HWPX 다시 열기");
    for core in [loaded, reopened] {
        let paragraph = &core.document().sections[0].paragraphs[0];
        let shape = paragraph
            .controls
            .iter()
            .find_map(|control| match control {
                Control::Shape(shape) => Some(shape),
                _ => None,
            })
            .expect("첫 도형");
        let margin = shape.common().margin;
        assert_eq!(
            [margin.left, margin.right, margin.top, margin.bottom],
            [1500; 4]
        );
    }
}

#[test]
fn changing_shadow_rewrites_hwp_margin_from_the_new_shadow() {
    let mut core = DocumentCore::from_bytes(&read("hancom_shadow.hwp")).expect("HWP 열기");
    let first = core.document().sections[0].paragraphs[0]
        .controls
        .iter()
        .position(|c| matches!(c, rhwp::model::control::Control::Shape(_)))
        .unwrap();
    // 오른쪽 아래 평행(883) → 왼쪽 위 평행, 저장 offset 0: 기본 이동량 600만 왼쪽·위에 적는다.
    core.set_shape_properties_native(
        0,
        0,
        first,
        r#"{"shadowType":1,"shadowOffsetX":0,"shadowOffsetY":0}"#,
    )
    .unwrap();
    let margins = gso_margins(&core.export_hwp_native().unwrap());
    assert_eq!(margins[0].2, [600, 0, 600, 0]);
}

fn rect_frames(node: &RenderNode, out: &mut Vec<(f64, f64)>) {
    if matches!(node.node_type, RenderNodeType::Rectangle(_)) && node.bbox.width < 300.0 {
        out.push((node.bbox.x, node.bbox.y));
    }
    node.children.iter().for_each(|c| rect_frames(c, out));
}

/// (그림자 행렬, 그 안의 기울이기 행렬) 짝
fn shadow_over_skew(node: &LayerNode, out: &mut Vec<([f64; 6], [f64; 6])>) {
    let transform = |node: &LayerNode| match &node.kind {
        LayerNodeKind::Group {
            group_kind: GroupKind::Group(group),
            ..
        } => group.paint_transform,
        _ => None,
    };
    match &node.kind {
        LayerNodeKind::Group { children, .. } => {
            if let (Some(outer), [child]) = (transform(node), children.as_slice()) {
                if let Some(inner) = transform(child) {
                    out.push((outer, inner));
                }
            }
            children.iter().for_each(|c| shadow_over_skew(c, out));
        }
        LayerNodeKind::ClipRect { child, .. } | LayerNodeKind::ClipPath { child, .. } => {
            shadow_over_skew(child, out)
        }
        LayerNodeKind::Leaf { .. } => {}
    }
}

const HU: f64 = 96.0 / 7200.0;

#[test]
fn skewed_shape_shadow_is_measured_from_the_skewed_outline() {
    let core = DocumentCore::from_bytes(&read("skewed.hwpx")).expect("HWPX 열기");
    let tree = core.build_page_render_tree(0).expect("page");
    let mut frames = Vec::new();
    rect_frames(&tree.root, &mut frames);
    // 왼쪽 위 기울임 그림자(30000, 30000): 한/글 HWP 왼쪽 여백 1628만큼만 본체를 민다(기울이기 전 상자로 재면 4540).
    let expected = (31628.0 * HU, 30000.0 * HU);
    assert!(
        frames
            .iter()
            .any(|f| (f.0 - expected.0).abs() < 0.05 && (f.1 - expected.1).abs() < 0.05),
        "{frames:?}"
    );
    // 평행 그림자(1000, 1000 + 기본 600)는 기울인 실루엣을 그대로 옮긴다(이동량을 기울이지 않는다).
    let layers = LayerBuilder::new(RenderProfile::Screen).build(&tree);
    let mut pairs = Vec::new();
    shadow_over_skew(&layers.root, &mut pairs);
    let shift = 1600.0 * HU;
    assert!(
        pairs.iter().any(|(outer, inner)| {
            outer[..4] == [1.0, 0.0, 0.0, 1.0]
                && (outer[4] - shift).abs() < 1e-6
                && (outer[5] - shift).abs() < 1e-6
                && inner[2].abs() > 0.1
        }),
        "{pairs:?}"
    );
}

#[test]
fn rotated_line_reports_its_frame_size_before_rotation() {
    let bytes = std::fs::read(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/shape_skew/hancom_skew.hwpx"),
    )
    .expect("fixture");
    let mut core = DocumentCore::from_bytes(&bytes).expect("open");
    let line = core.document().sections[0].paragraphs[0]
        .controls
        .iter()
        .position(|c| {
            matches!(c, rhwp::model::control::Control::Shape(s)
                if matches!(**s, rhwp::model::shape::ShapeObject::Line(_)))
        })
        .expect("직선");
    core.set_shape_properties_native(0, 0, line, r#"{"rotationAngle":30}"#)
        .expect("rotate");
    let props = core.get_shape_properties_native(0, 0, line).expect("props");
    // 한/글 12.30 배치 탭은 돌린 직선의 크기 칸에 원래 크기(12000×8000)를 보인다. 틀은 외접 상자다.
    for part in [
        "\"width\":14392,",
        "\"height\":12928,",
        "\"frameWidth\":12000,",
        "\"frameHeight\":8000",
    ] {
        assert!(props.contains(part), "{part}: {props}");
    }
}

#[test]
fn oversized_cellbreak_moves_the_cell_and_preserves_the_surrounding_text() {
    use rhwp::model::{control::Control, table::TablePageBreak};

    let fixture = read("cellbreak-oversized-legacy.hwpx");
    let original = DocumentCore::from_bytes(&fixture).expect("이전 HWPX 열기");
    let saved_hwp = original.export_hwp_native().expect("HWP 저장");
    let saved_hwpx = original.export_hwpx_native().expect("HWPX 저장");
    for (label, bytes) in [
        ("이전 HWPX", fixture),
        ("HWP 저장본", saved_hwp),
        ("HWPX 저장본", saved_hwpx),
    ] {
        let core = DocumentCore::from_bytes(&bytes).expect("저장본 열기");
        assert_eq!(core.page_count(), 2, "{label}");

        let table = core.document().sections[0]
            .paragraphs
            .iter()
            .flat_map(|paragraph| &paragraph.controls)
            .find_map(|control| match control {
                Control::Table(table) => Some(table),
                _ => None,
            })
            .expect("표");
        assert_eq!(table.layout_page_break(), TablePageBreak::CellBreak);
        let [cell] = table.cells.as_slice() else {
            panic!("단일 셀이 보존되어야 한다.");
        };
        assert_eq!(cell.paragraphs.len(), 7, "{label}");
        assert!(cell
            .paragraphs
            .iter()
            .all(|paragraph| matches!(paragraph.controls.as_slice(), [Control::Shape(_)])));

        let gather = |page| {
            let tree = core.build_page_render_tree(page).expect("렌더 트리");
            let mut line_text = Vec::new();
            let mut cell_shapes = Vec::new();
            inspect_cellbreak_page(&tree.root, &mut line_text, &mut cell_shapes);
            (line_text, cell_shapes)
        };
        let (text_first, shapes_first) = gather(0);
        let (text_second, shapes_second) = gather(1);
        assert_eq!(text_first, ["앞 문장", "뒤 문장"], "{label}");
        assert!(shapes_first.is_empty(), "{label}");
        assert!(text_second.is_empty(), "{label}");
        assert_eq!(shapes_second.len(), 7, "{label}");
        assert!(shapes_second.windows(2).all(|pair| pair[1] > pair[0]));
    }
}

fn inspect_cellbreak_page(node: &RenderNode, text: &mut Vec<String>, shapes: &mut Vec<f64>) {
    match &node.node_type {
        RenderNodeType::TextRun(run) if !run.text.is_empty() => text.push(run.text.clone()),
        RenderNodeType::Rectangle(rect) if rect.cell_index.is_some() => shapes.push(node.bbox.y),
        _ => {}
    }
    for child in &node.children {
        inspect_cellbreak_page(child, text, shapes);
    }
}

#[test]
fn paper_anchored_cell_shape_keeps_its_cell_and_paints_above_earlier_body_shape() {
    let core = DocumentCore::from_bytes(&read("paper-anchored-cell.hwpx")).expect("HWPX 열기");
    let tree = core.build_page_render_tree(0).expect("쪽 렌더 트리");
    let shapes = &tree.root.children;
    let cell_index = shapes
        .iter()
        .position(|node| {
            matches!(&node.node_type, RenderNodeType::Rectangle(rect)
                if rect.cell_index == Some(0) && rect.cell_para_index == Some(0))
        })
        .expect("쪽에 그리는 셀 사각형의 편집 주소");
    let cell = &shapes[cell_index].bbox;
    assert!(shapes[..cell_index].iter().any(|node| {
        let bounds = &node.bbox;
        matches!(&node.node_type, RenderNodeType::Rectangle(rect) if rect.cell_index.is_none())
            && bounds.x < cell.x
            && cell.x < bounds.x + bounds.width
            && bounds.y < cell.y
            && cell.y < bounds.y + bounds.height
    }));
}
