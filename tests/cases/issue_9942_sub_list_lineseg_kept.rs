//! [Issue #9942] 본문에 저장 줄 없는 문단이 섞인 HWPX 를 그대로 HWPX 로 저장하면
//! 머리말·꼬리말·각주 문단의 `<hp:linesegarray>` 가 빠진다.
//!
//! 본문 원본 좌표 규칙(`body_uses_source_frames`)은 본문 문단에만 원본 쪽·단 좌표 스냅샷이
//! 잡히는 것을 전제로 한다. 머리말·꼬리말·각주는 본문 좌표를 쓰지 않는 별도 목록이라 스냅샷이
//! 없고, 이 규칙을 받으면 고치지 않은 문단의 캐시까지 빠진다. 저장 자기검증
//! (`project_paragraphs`)과 표 칸·글상자 문단은 이미 이 규칙 없이 원본 캐시를 낸다.

#![cfg(not(target_arch = "wasm32"))]

use std::io::{Cursor, Read, Write};
use std::path::Path;

use rhwp::document_core::DocumentCore;

/// 본문 좌표를 쓰지 않는 문단 목록. 표 칸·글상자 문단도 이 안에 들어 있으면 함께 센다.
const SUB_LISTS: [&str; 3] = ["header", "footer", "footNote"];

fn sample(path: &str) -> Vec<u8> {
    std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).expect("read sample")
}

/// 구역 XML 을 이름 순으로 이어 붙인다.
fn sections_xml(bytes: &[u8]) -> String {
    let mut zip = zip::ZipArchive::new(Cursor::new(bytes)).expect("zip open");
    let mut names: Vec<String> = zip
        .file_names()
        .filter_map(Result::ok)
        .map(|name| name.into_owned())
        .filter(|name| name.starts_with("Contents/section") && name.ends_with(".xml"))
        .collect();
    names.sort();
    let mut xml = String::new();
    for name in names {
        zip.by_name(&name)
            .expect("section xml")
            .read_to_string(&mut xml)
            .expect("read section xml");
    }
    xml
}

/// `<hp:{tag} …>…</hp:{tag}>` 블록 안의 `<hp:lineseg …/>` 를 블록 순서대로 모은다.
fn sub_list_linesegs<'a>(xml: &'a str, tag: &str) -> Vec<&'a str> {
    let open = format!("<hp:{tag} ");
    let close = format!("</hp:{tag}>");
    let mut found = Vec::new();
    let mut rest = xml;
    while let Some(start) = rest.find(&open) {
        let block = &rest[start..];
        let end = block.find(&close).expect("closed sub list") + close.len();
        let mut lines = &block[..end];
        while let Some(at) = lines.find("<hp:lineseg ") {
            let len = lines[at..].find("/>").expect("closed lineseg") + 2;
            found.push(&lines[at..at + len]);
            lines = &lines[at + len..];
        }
        rest = &block[end..];
    }
    found
}

/// 구역0 본문의 `para` 번째(0부터) 최상위 문단에서 `<hp:linesegarray>` 만 지운 사본.
fn strip_body_paragraph_cache(bytes: &[u8], para: usize) -> Vec<u8> {
    let mut input = zip::ZipArchive::new(Cursor::new(bytes)).expect("zip open");
    let mut output = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for i in 0..input.len() {
        let mut entry = input.by_index(i).expect("zip entry");
        let mut data = Vec::new();
        entry.read_to_end(&mut data).expect("read entry");
        let name = entry.name().expect("HWPX ZIP 엔트리 이름").into_owned();
        if name == "Contents/section0.xml" {
            let xml = String::from_utf8(data).expect("utf-8 section");
            data = strip_paragraph_cache(&xml, para).into_bytes();
        }
        output
            .start_file(
                name,
                zip::write::SimpleFileOptions::default().compression_method(entry.compression()),
            )
            .expect("start file");
        output.write_all(&data).expect("write entry");
    }
    output.finish().expect("finish zip").into_inner()
}

fn strip_paragraph_cache(xml: &str, para: usize) -> String {
    // 문단 여닫음 태그 자리. `<hp:pic` 같은 다른 태그는 고르지 않는다.
    let mut tags: Vec<(usize, bool)> = xml
        .match_indices("<hp:p")
        .filter(|(at, _)| matches!(xml.as_bytes().get(at + 5), Some(b' ' | b'>')))
        .map(|(at, _)| (at, true))
        .chain(xml.match_indices("</hp:p>").map(|(at, _)| (at, false)))
        .collect();
    tags.sort();
    let (mut depth, mut index, mut start) = (0usize, 0usize, 0usize);
    for (at, open) in tags {
        if open {
            if depth == 0 {
                start = at;
            }
            depth += 1;
            continue;
        }
        depth -= 1;
        if depth > 0 {
            continue;
        }
        if index == para {
            let end = at + "</hp:p>".len();
            let paragraph = &xml[start..end];
            let from = paragraph
                .rfind("<hp:linesegarray>")
                .expect("body paragraph keeps a line cache");
            assert!(
                paragraph[from..].ends_with("</hp:linesegarray></hp:p>"),
                "linesegarray 가 문단 끝에 있지 않다"
            );
            return format!("{}</hp:p>{}", &xml[..start + from], &xml[end..]);
        }
        index += 1;
    }
    panic!("본문 문단 {para} 을 찾지 못했다");
}

/// 고치지 않은 채 HWPX 로 저장해 머리말·꼬리말·각주 줄 캐시와 구역 전체 줄 캐시 수를 원본과 비교한다.
fn check(broken: &mut Vec<String>, label: &str, source: &[u8]) {
    let core = DocumentCore::from_bytes(source).expect("open");
    let saved = core.export_hwpx_native().expect("export hwpx");
    let (before, after) = (sections_xml(source), sections_xml(&saved));
    for tag in SUB_LISTS {
        let (want, got) = (
            sub_list_linesegs(&before, tag),
            sub_list_linesegs(&after, tag),
        );
        if want != got {
            broken.push(format!(
                "{label} {tag}: 원본 lineseg {}개, 저장본 {}개, 같은 값 {}",
                want.len(),
                got.len(),
                want.len() == got.len()
            ));
        }
    }
    let (want, got) = (
        before.matches("<hp:linesegarray").count(),
        after.matches("<hp:linesegarray").count(),
    );
    if want != got {
        broken.push(format!(
            "{label} 구역 linesegarray: 원본 {want}개, 저장본 {got}개"
        ));
    }
}

#[test]
fn sub_list_paragraphs_keep_their_line_cache_beside_uncached_body() {
    let mut broken = Vec::new();
    check(
        &mut broken,
        "HWP5-nopassword-123456",
        &sample("samples/HWP5-nopassword-123456.hwpx"),
    );
    check(
        &mut broken,
        "footnote-01 본문 문단 1 캐시 없음",
        &strip_body_paragraph_cache(&sample("samples/hwpx/footnote-01.hwpx"), 1),
    );
    check(
        &mut broken,
        "header-footer-paper-frame 본문 문단 2 캐시 없음",
        &strip_body_paragraph_cache(&sample("samples/header-footer-paper-frame.hwpx"), 2),
    );
    assert!(broken.is_empty(), "{}", broken.join("\n"));
}

#[test]
fn stripped_copy_keeps_its_sub_lists() {
    // 사본은 본문 문단 하나의 캐시만 지운다. 머리말·꼬리말·각주 블록은 원본과 같다.
    for (path, para) in [
        ("samples/hwpx/footnote-01.hwpx", 1),
        ("samples/header-footer-paper-frame.hwpx", 2),
    ] {
        let original = sample(path);
        let stripped = strip_body_paragraph_cache(&original, para);
        let (before, after) = (sections_xml(&original), sections_xml(&stripped));
        for tag in SUB_LISTS {
            assert_eq!(
                sub_list_linesegs(&before, tag),
                sub_list_linesegs(&after, tag),
                "{path} {tag}"
            );
        }
        assert_eq!(
            before.matches("<hp:linesegarray").count(),
            after.matches("<hp:linesegarray").count() + 1,
            "{path}"
        );
    }
}
