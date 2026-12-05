//! 관계형: HWPX 저장본의 `Chart/`·`BinData/` 파트와 본문 차트 참조의 관계를 검사한다.
//! 주석 갱신: 2026-12-05 (KST). 렌더러·조판 코드는 바꾸지 않아 새 시각 측정은 없다.
//!
//! [#9884] HWPX 차트는 `<hp:chart chartIDRef="Chart/chartN.xml">` 와 `<hp:switch>` 대체
//! `<hp:ole binaryItemIDRef="imageK">` 두 자원을 쓴다. #8941 정리는 차트의 sparse id
//! (60000+N)와 대체 OLE 를 참조로 세지 않아, 불러올 때 두 자원을 「처음부터 참조 없음」
//! 으로 분류해 영구 보존했다. 그래서 차트를 지워도 두 파트가 저장본에 남았다.
#![cfg(not(target_arch = "wasm32"))]

use std::collections::{BTreeMap, BTreeSet};
use std::io::{Cursor, Read};
use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::model::shape::{OleShape, ShapeObject};

/// 본문 문단 0에 차트 하나 (#3546 표본)
const ONE_CHART: &str = "tests/fixtures/inline-control-move/chart-before.hwpx";
/// 표 셀·중첩 표·글상자에 차트 넷
const CONTAINER_CHARTS: &str = "tests/fixtures/container_charts/container-charts.hwpx";

fn open(rel: &str) -> DocumentCore {
    let bytes = std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join(rel))
        .unwrap_or_else(|e| panic!("read {rel}: {e}"));
    DocumentCore::from_bytes(&bytes).expect("표본 열기")
}

/// 저장본의 `BinData/`·`Chart/` 파트와 압축을 푼 내용
fn resource_parts(hwpx: &[u8]) -> BTreeMap<String, Vec<u8>> {
    let mut zip = zip::ZipArchive::new(Cursor::new(hwpx)).expect("HWPX zip");
    let mut parts = BTreeMap::new();
    for index in 0..zip.len() {
        let mut entry = zip.by_index(index).expect("zip 항목");
        let name = entry.name().expect("zip 이름").to_string();
        if name.starts_with("BinData/") || name.starts_with("Chart/") {
            let mut bytes = Vec::new();
            entry.read_to_end(&mut bytes).expect("파트 읽기");
            parts.insert(name, bytes);
        }
    }
    parts
}

/// 저장본 본문의 `binaryItemIDRef`·`chartIDRef` 가운데 가리키는 파트가 없는 것
fn dangling_refs(hwpx: &[u8]) -> Vec<String> {
    let mut zip = zip::ZipArchive::new(Cursor::new(hwpx)).expect("HWPX zip");
    let mut texts = BTreeMap::new();
    for index in 0..zip.len() {
        let mut entry = zip.by_index(index).expect("zip 항목");
        let name = entry.name().expect("zip 이름").to_string();
        if name == "Contents/content.hpf" || name.starts_with("Contents/section") {
            let mut text = String::new();
            entry.read_to_string(&mut text).expect("XML 읽기");
            texts.insert(name, text);
        }
    }
    let names: BTreeSet<String> = (0..zip.len())
        .map(|index| zip.by_index(index).unwrap().name().unwrap().to_string())
        .collect();
    let values = |text: &str, key: &str| -> Vec<String> {
        text.split(key)
            .skip(1)
            .filter_map(|rest| rest.split('"').next().map(str::to_string))
            .collect()
    };
    let manifest: BTreeMap<String, String> = texts["Contents/content.hpf"]
        .split("<opf:item ")
        .skip(1)
        .filter_map(|item| {
            let id = values(item, "id=\"").into_iter().next()?;
            let href = values(item, "href=\"").into_iter().next()?;
            Some((id, href))
        })
        .collect();
    let mut dangling = Vec::new();
    for (name, text) in texts
        .iter()
        .filter(|(name, _)| name.starts_with("Contents/section"))
    {
        for id in values(text, "binaryItemIDRef=\"") {
            if !manifest.get(&id).is_some_and(|href| names.contains(href)) {
                dangling.push(format!("{name}: binaryItemIDRef={id}"));
            }
        }
        for href in values(text, "chartIDRef=\"") {
            if !names.contains(&href) {
                dangling.push(format!("{name}: chartIDRef={href}"));
            }
        }
    }
    dangling
}

fn sorted_contents(parts: &BTreeMap<String, Vec<u8>>) -> Vec<Vec<u8>> {
    let mut contents: Vec<_> = parts.values().cloned().collect();
    contents.sort();
    contents
}

/// 차트가 쓰는 두 파트 이름: `Chart/chartN.xml` 과 대체 OLE `BinData/imageK.OLE`
fn chart_parts(ole: &OleShape) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    names.insert(ole.chart_id_ref.clone().expect("HWPX 차트"));
    let fallback = ole.chart_switch_fallback.as_ref().expect("대체 OLE");
    names.insert(format!("BinData/image{}.OLE", fallback.bin_data_id));
    names
}

fn body_chart(core: &DocumentCore) -> (usize, OleShape) {
    core.document().sections[0].paragraphs[0]
        .controls
        .iter()
        .enumerate()
        .find_map(|(index, control)| match control {
            Control::Shape(shape) => match &**shape {
                ShapeObject::Ole(ole) if ole.chart_id_ref.is_some() => {
                    Some((index, (**ole).clone()))
                }
                _ => None,
            },
            _ => None,
        })
        .expect("본문 차트")
}

/// 문단 0 표의 셀 0 안 차트: (표 컨트롤, 셀 문단, 셀 안 컨트롤, 차트)
fn first_cell_chart(core: &DocumentCore) -> (usize, usize, usize, OleShape) {
    let para = &core.document().sections[0].paragraphs[0];
    for (table_index, control) in para.controls.iter().enumerate() {
        let Control::Table(table) = control else {
            continue;
        };
        for (cell_para, paragraph) in table.cells[0].paragraphs.iter().enumerate() {
            for (inner, control) in paragraph.controls.iter().enumerate() {
                if let Control::Shape(shape) = control {
                    if let ShapeObject::Ole(ole) = &**shape {
                        if ole.chart_id_ref.is_some() {
                            return (table_index, cell_para, inner, (**ole).clone());
                        }
                    }
                }
            }
        }
    }
    panic!("셀 0 차트 없음")
}

#[test]
fn deleted_chart_leaves_no_chart_parts_in_hwpx() {
    let mut core = open(ONE_CHART);
    let (index, _) = body_chart(&core);
    core.delete_shape_control_native(0, 0, index)
        .expect("차트 지우기");

    let saved = core.export_hwpx_native().expect("HWPX 저장");
    let parts: Vec<_> = resource_parts(&saved).into_keys().collect();
    assert!(parts.is_empty(), "남은 파트: {parts:?}");
    assert_eq!(dangling_refs(&saved), Vec::<String>::new());
    let reopened = DocumentCore::from_bytes(&saved).expect("다시 열기");
    assert!(reopened.document().bin_data_content.is_empty());
}

#[test]
fn untouched_chart_keeps_both_parts() {
    let core = open(ONE_CHART);
    let (_, chart) = body_chart(&core);
    let saved = core.export_hwpx_native().expect("HWPX 저장");
    let parts: BTreeSet<_> = resource_parts(&saved).into_keys().collect();
    assert_eq!(parts, chart_parts(&chart));
}

#[test]
fn undoing_the_delete_brings_the_chart_parts_back() {
    let mut core = open(ONE_CHART);
    let original = resource_parts(&core.export_hwpx_native().expect("원본 저장"));
    let before_delete = core.save_snapshot_native();
    let (index, _) = body_chart(&core);
    core.delete_shape_control_native(0, 0, index)
        .expect("차트 지우기");
    let _ = core.export_hwpx_native().expect("지운 뒤 저장");
    assert_eq!(
        core.document().bin_data_content.len(),
        2,
        "저장은 편집 문서의 자원을 지우지 않는다"
    );

    core.restore_snapshot_native(before_delete)
        .expect("되돌리기");
    let restored = resource_parts(&core.export_hwpx_native().expect("되돌린 뒤 저장"));
    assert_eq!(restored, original);
}

#[test]
fn deleting_one_cell_chart_keeps_the_other_charts_across_two_saves() {
    let mut core = open(CONTAINER_CHARTS);
    let original = resource_parts(&core.export_hwpx_native().expect("원본 저장"));
    assert_eq!(original.len(), 8, "차트 넷, 파트 여덟");
    let (table, cell_para, inner, chart) = first_cell_chart(&core);
    let deleted = chart_parts(&chart);
    let path = format!(r#"[{{"controlIndex":{table},"cellIndex":0,"cellParaIndex":{cell_para}}}]"#);
    core.delete_cell_shape_control_by_path_native(0, 0, &path, inner)
        .expect("셀 차트 지우기");

    let expected: BTreeMap<_, _> = original
        .into_iter()
        .filter(|(name, _)| !deleted.contains(name))
        .collect();
    let first = core.export_hwpx_native().expect("첫 저장");
    assert_eq!(resource_parts(&first), expected, "첫 저장");
    assert_eq!(dangling_refs(&first), Vec::<String>::new(), "첫 저장 참조");

    // 다시 열면 파서가 `binaryItemIDRef` 를 매니페스트 위치 이름으로 맞춘다(#3460).
    // 그래서 이름 대신 내용과 참조를 본다.
    let reopened = DocumentCore::from_bytes(&first).expect("다시 열기");
    let second = reopened.export_hwpx_native().expect("다시 저장");
    assert_eq!(
        sorted_contents(&resource_parts(&second)),
        sorted_contents(&expected),
        "다시 저장 파트 내용"
    );
    assert_eq!(
        dangling_refs(&second),
        Vec::<String>::new(),
        "다시 저장 참조"
    );
}
