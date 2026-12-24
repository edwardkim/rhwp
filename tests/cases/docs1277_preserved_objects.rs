//! 관계형 저장 회귀. 묶음 안 글맵시(`hp:textart`)와 `hp:unknownObj`가 저장 뒤 원문과 자리를
//! 지키고, 묶음의 크기 변경과 다시 묶기를 같은 묶음의 타원과 함께 따르는지 검사한다.
//! 주석 갱신 2026-12-24 12:48 KST. 화면 좌표나 쪽수는 검사하지 않는다.
//! 측정 2026-12-24, 96 DPI, 색상 경계 보정 전 2px 실루엣, 두 번 저장한 HWPX와 원본의 한글 2024
//! Print PDF 대조. 증거는 `mydocs/pr/assets/docs1277/`에 있다.
//! `cgmp_evaluation_table.hwpx` 전체 48쪽의 최저는 Native 99.81%, fresh WASM 99.82%다.
//! `2509855.hwpx` 전체 1쪽은 Native 68.37%, fresh WASM 68.41%다. rhwp가 글맵시를 그리지 않아
//! 생기는 기존 차이이므로 이 문서는 저장 내용만 검사하고 화면 회귀에 쓰지 않는다.
use rhwp::model::control::Control;
use rhwp::model::document::Document;
use rhwp::model::shape::{GroupShape, ShapeObject};
use rhwp::serializer::hwpx::roundtrip::diff_documents;
use rhwp::DocumentCore;
use std::io::{Cursor, Read};

fn sample(name: &str) -> Vec<u8> {
    std::fs::read(format!("samples/{name}")).unwrap()
}

fn section_xml(hwpx: &[u8]) -> String {
    let mut xml = String::new();
    zip::ZipArchive::new(Cursor::new(hwpx))
        .unwrap()
        .by_name("Contents/section0.xml")
        .unwrap()
        .read_to_string(&mut xml)
        .unwrap();
    xml
}

fn elements(xml: &str, name: &str) -> Vec<String> {
    let close = format!("</hp:{name}>");
    xml.match_indices(&format!("<hp:{name} "))
        .map(|(at, _)| {
            let rest = &xml[at..];
            rest[..rest.find(&close).unwrap() + close.len()].to_string()
        })
        .collect()
}

/// 묶음 경계, 타원, 원문 개체가 놓인 순서.
fn object_order(xml: &str) -> Vec<String> {
    xml.split('<')
        .filter_map(|tag| {
            let name = tag.split([' ', '>']).next().unwrap();
            [
                "hp:container",
                "/hp:container",
                "hp:ellipse",
                "hp:textart",
                "hp:unknownObj",
            ]
            .contains(&name)
            .then(|| name.to_string())
        })
        .collect()
}

fn attribute(tag: &str, name: &str) -> f64 {
    let rest = tag.split_once(&format!(" {name}=\"")).unwrap().1;
    rest.split_once('"').unwrap().0.parse().unwrap()
}

fn compose(a: [f64; 6], b: [f64; 6]) -> [f64; 6] {
    [
        a[0] * b[0] + a[1] * b[3],
        a[0] * b[1] + a[1] * b[4],
        a[0] * b[2] + a[1] * b[5] + a[2],
        a[3] * b[0] + a[4] * b[3],
        a[3] * b[1] + a[4] * b[4],
        a[3] * b[2] + a[4] * b[5] + a[5],
    ]
}

/// 요소가 직접 가진 `renderingInfo`를 이동 × (회전 × 크기)… 순서로 합성한 행렬과 단계 수.
fn placement(element: &str) -> ([f64; 6], usize) {
    let info = element.split_once("<hp:renderingInfo>").unwrap().1;
    let info = info.split_once("</hp:renderingInfo>").unwrap().0;
    let matrices: Vec<[f64; 6]> = info
        .split("<hc:")
        .skip(1)
        .map(|m| ["e1", "e2", "e3", "e4", "e5", "e6"].map(|e| attribute(m, e)))
        .collect();
    let pairs = matrices[1..].chunks(2);
    let steps = pairs.len();
    let all = pairs.fold(matrices[0], |acc, p| compose(compose(acc, p[1]), p[0]));
    (all, steps)
}

fn assert_near(label: &str, actual: [f64; 6], expected: [f64; 6]) {
    for (a, e) in actual.iter().zip(expected) {
        assert!(
            (a - e).abs() < 0.01,
            "{label}: {actual:?} 기대 {expected:?}"
        );
    }
}

fn groups(document: &Document) -> Vec<(usize, usize, &GroupShape)> {
    let mut out = Vec::new();
    for (p, paragraph) in document.sections[0].paragraphs.iter().enumerate() {
        for (c, control) in paragraph.controls.iter().enumerate() {
            if let Control::Shape(shape) = control {
                if let ShapeObject::Group(group) = shape.as_ref() {
                    out.push((p, c, group));
                }
            }
        }
    }
    out
}

/// 다른 문단을 고친 뒤 되풀이해 저장해도 원문 개체의 내용과 자리가 같아야 한다.
fn assert_survives_edit_and_repeated_save(name: &str, element: &str, count: usize) {
    let source = sample(name);
    let xml = section_xml(&source);
    let expected = elements(&xml, element);
    assert_eq!(expected.len(), count, "{name}: 원본 개수");
    let mut doc = DocumentCore::from_bytes(&source).unwrap();
    let last = doc.document().sections[0].paragraphs.len() - 1;
    doc.insert_text_native(0, last, 0, "확인").unwrap();
    // 편집한 문단의 줄 위치는 다시 열 때 구역 기준으로 채워지므로 연 문서끼리 비교한다.
    doc = DocumentCore::from_bytes(&doc.export_hwpx_native().unwrap()).unwrap();
    for round in 1..=2 {
        let saved = doc.export_hwpx_native().unwrap();
        let saved_xml = section_xml(&saved);
        assert_eq!(elements(&saved_xml, element), expected, "{name}: {round}차");
        assert_eq!(object_order(&saved_xml), object_order(&xml), "{name}");
        let reopened = DocumentCore::from_bytes(&saved).unwrap();
        let diff = diff_documents(doc.document(), reopened.document());
        assert!(diff.is_empty(), "{name}: {:?}", diff.differences);
        doc = reopened;
    }
}

/// 글맵시의 원래 크기가 그것을 담은 묶음의 원래 크기를 덮어쓰지 않아야 한다.
#[test]
fn docs1277_text_art_does_not_change_group_size() {
    let source = sample("docs1277/2509855.hwpx");
    let sizes = |hwpx: &[u8]| -> Vec<(f64, f64)> {
        elements(&section_xml(hwpx), "container")
            .iter()
            .map(|group| {
                let size = group.split_once("<hp:orgSz").unwrap().1;
                (attribute(size, "width"), attribute(size, "height"))
            })
            .collect()
    };
    let doc = DocumentCore::from_bytes(&source).unwrap();
    assert_eq!(sizes(&source).len(), 5);
    assert_eq!(sizes(&doc.export_hwpx_native().unwrap()), sizes(&source));
}

#[test]
fn docs1277_grouped_text_art_survives_edit_and_repeated_save() {
    assert_survives_edit_and_repeated_save("docs1277/2509855.hwpx", "textart", 10);
}

#[test]
fn docs1276_unknown_objects_survive_edit_and_repeated_save() {
    assert_survives_edit_and_repeated_save("issue6035/cgmp_evaluation_table.hwpx", "unknownObj", 4);
}

#[test]
fn docs1277_verify_reports_lost_group_object() {
    let doc = DocumentCore::from_bytes(&sample("docs1277/2509855.hwpx")).unwrap();
    let mut lost = doc.document().clone();
    let (p, c, _) = groups(&lost)[0];
    let Control::Shape(shape) = &mut lost.sections[0].paragraphs[p].controls[c] else {
        unreachable!()
    };
    let ShapeObject::Group(group) = shape.as_mut() else {
        unreachable!()
    };
    group.preserved_children.pop().unwrap();
    assert!(!diff_documents(doc.document(), &lost).is_empty());
}

/// 묶음을 늘리면 글맵시도 같은 묶음의 타원과 같은 배율로 늘어난다.
#[test]
fn docs1277_resizing_group_scales_text_art_with_siblings() {
    let mut doc = DocumentCore::from_bytes(&sample("docs1277/2509855.hwpx")).unwrap();
    let before = section_xml(&doc.export_hwpx_native().unwrap());
    let (p, c, width, height) = {
        let (p, c, group) = groups(doc.document())[0];
        (p, c, group.common.width, group.common.height)
    };
    let size = serde_json::json!({ "width": width * 2, "height": height * 3 });
    doc.set_shape_properties_native(0, p, c, &size.to_string())
        .unwrap();
    let after = section_xml(&doc.export_hwpx_native().unwrap());

    let factor = [2.0, 0.0, 0.0, 0.0, 3.0, 0.0];
    for (name, resized) in [("ellipse", 2), ("textart", 2)] {
        let pairs = elements(&before, name)
            .into_iter()
            .zip(elements(&after, name));
        for (k, (old, new)) in pairs.enumerate() {
            let expected = if k < resized {
                compose(factor, placement(&old).0)
            } else {
                placement(&old).0
            };
            assert_near(&format!("{name} {k}"), placement(&new).0, expected);
        }
    }
    let reopened = DocumentCore::from_bytes(&doc.export_hwpx_native().unwrap()).unwrap();
    assert!(diff_documents(doc.document(), reopened.document()).is_empty());
}

/// 묶음을 다시 묶으면 글맵시도 타원과 함께 한 단계 안으로 들어가고 같은 만큼 옮겨진다.
#[test]
fn docs1277_grouping_again_moves_text_art_with_siblings() {
    let mut doc = DocumentCore::from_bytes(&sample("docs1277/2509855.hwpx")).unwrap();
    let before = section_xml(&doc.export_hwpx_native().unwrap());
    let targets: Vec<_> = groups(doc.document())
        .iter()
        .take(2)
        .map(|(p, c, _)| (*p, *c))
        .collect();
    doc.group_shapes_native(0, &targets).unwrap();
    let after = section_xml(&doc.export_hwpx_native().unwrap());

    let moved = |name: &str| -> Vec<(f64, f64)> {
        let old = elements(&before, name);
        // 묶음은 z-order 순으로 놓이므로 같은 원본을 instid로 찾는다.
        old.iter()
            .take(4)
            .map(|old| {
                let id = attribute(old, "instid");
                let new = elements(&after, name);
                let new = new.iter().find(|e| attribute(e, "instid") == id).unwrap();
                assert_eq!(attribute(new, "groupLevel"), 2.0, "{name}");
                let ((a, _), (b, steps)) = (placement(old), placement(new));
                assert_eq!(steps, 3, "{name}: 단계마다 크기·회전 행렬 한 쌍");
                assert_near(
                    name,
                    [b[0], b[1], 0.0, b[3], b[4], 0.0],
                    [a[0], a[1], 0.0, a[3], a[4], 0.0],
                );
                (b[2] - a[2], b[5] - a[5])
            })
            .collect()
    };
    let (ellipse, text_art) = (moved("ellipse"), moved("textart"));
    assert_eq!((ellipse.len(), text_art.len()), (4, 4));
    for ((ex, ey), (tx, ty)) in ellipse.iter().zip(&text_art) {
        assert!((ex - tx).abs() < 0.01 && (ey - ty).abs() < 0.01);
    }
    assert!(ellipse.iter().any(|(x, y)| x.abs() + y.abs() > 100.0));
}

/// 글맵시를 단독 개체로 옮길 수 없으므로, 묶음 풀기는 문서를 바꾸지 않고 거절한다.
#[test]
fn docs1277_ungrouping_is_refused_without_losing_text_art() {
    let mut doc = DocumentCore::from_bytes(&sample("docs1277/2509855.hwpx")).unwrap();
    let before = section_xml(&doc.export_hwpx_native().unwrap());
    let (p, c, _) = groups(doc.document())[0];
    assert!(doc.ungroup_shape_native(0, p, c).is_err());
    assert_eq!(section_xml(&doc.export_hwpx_native().unwrap()), before);
}
