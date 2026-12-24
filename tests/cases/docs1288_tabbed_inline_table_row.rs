//! MEASURE
use rhwp::model::control::Control;
use rhwp::model::paragraph::Paragraph;
use rhwp::DocumentCore;
use std::io::{Cursor, Read, Write};

/// 글과 탭 뒤에 글자처럼 취급하는 표가 놓인 본문 문단.
const HOSTS: [(&str, &[usize]); 2] = [
    ("3179300.hwpx", &[23, 50, 109, 142, 194]),
    ("1068710.hwpx", &[337, 341]),
];

fn sample(name: &str) -> Vec<u8> {
    std::fs::read(format!("samples/docs1288/{name}")).unwrap()
}

fn host(core: &DocumentCore, index: usize) -> &Paragraph {
    let para = &core.document().sections[0].paragraphs[index];
    assert!(para.text.contains('\t'), "{index}: {}", para.text);
    assert!(
        matches!(para.controls.as_slice(), [Control::Table(table)] if table.common.treat_as_char),
        "{index}"
    );
    para
}

fn read_part(hwpx: &[u8], name: &str) -> Vec<u8> {
    let mut data = Vec::new();
    zip::ZipArchive::new(Cursor::new(hwpx))
        .unwrap()
        .by_name(name)
        .unwrap()
        .read_to_end(&mut data)
        .unwrap();
    data
}

/// 첫 `[서식 1-2]` 표 문단을 고치고 그 문단의 저장 줄을 뺀 문서.
fn with_edited_host(edit: impl Fn(&str) -> String) -> Vec<u8> {
    const SECTION: &str = "Contents/section0.xml";
    let source = sample("3179300.hwpx");
    let xml = String::from_utf8(read_part(&source, SECTION)).unwrap();
    let table = xml.find("id=\"1121679972\"").unwrap();
    let start = xml[..table].rfind("[서식 1-2]").unwrap();
    let end = table + xml[table..].find("</hp:tbl>").unwrap();
    let lines_open = end + xml[end..].find("<hp:linesegarray>").unwrap();
    let close = "</hp:linesegarray>";
    let lines_end = lines_open + xml[lines_open..].find(close).unwrap() + close.len();
    let edited = format!(
        "{}{}{}{}",
        &xml[..start],
        edit(&xml[start..end]),
        &xml[end..lines_open],
        &xml[lines_end..]
    );

    let mut input = zip::ZipArchive::new(Cursor::new(&source)).unwrap();
    let mut output = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for index in 0..input.len() {
        let mut entry = input.by_index(index).unwrap();
        let name = entry.name().expect("HWPX ZIP 엔트리 이름").to_string();
        let mut data = Vec::new();
        entry.read_to_end(&mut data).unwrap();
        if name == SECTION {
            data = edited.clone().into_bytes();
        }
        output
            .start_file(name, zip::write::SimpleFileOptions::default())
            .unwrap();
        output.write_all(&data).unwrap();
    }
    output.finish().unwrap().into_inner()
}

fn table_width(host: &str, width: u32) -> String {
    assert_eq!(host.matches("width=\"10806\"").count(), 2);
    host.replace("width=\"10806\"", &format!("width=\"{width}\""))
}

/// 표가 놓인 줄이 앞 글의 줄과 같은가.
fn table_shares_text_row(hwpx: &[u8]) -> bool {
    let core = DocumentCore::from_bytes(hwpx).unwrap();
    match host(&core, 23).line_segs.as_slice() {
        [_] => true,
        [text, table] => {
            assert!(table.vertical_pos >= text.vertical_pos + text.line_height);
            false
        }
        rows => panic!("{} rows", rows.len()),
    }
}

#[test]
fn docs1288_tabbed_table_stays_on_its_text_row() {
    for (name, hosts) in HOSTS {
        let core = DocumentCore::from_bytes(&sample(name)).unwrap();
        for &index in hosts {
            let para = host(&core, index);
            assert_eq!(para.line_segs.len(), 1, "{name} {index}");
        }
    }
}

#[test]
fn docs1288_page_count_matches_hancom_before_and_after_saving() {
    for (name, pages) in [("3179300.hwpx", 39), ("1068710.hwpx", 32)] {
        let core = DocumentCore::from_bytes(&sample(name)).unwrap();
        assert_eq!(core.page_count(), pages, "{name}");
        for saved in [
            core.export_hwpx_native().unwrap(),
            core.export_hwp_native().unwrap(),
        ] {
            let reopened = DocumentCore::from_bytes(&saved).unwrap();
            assert_eq!(reopened.page_count(), pages, "{name}");
        }
    }
}

#[test]
fn docs1288_saving_keeps_the_stored_row_of_the_host() {
    for (name, hosts) in HOSTS {
        let source = DocumentCore::from_bytes(&sample(name)).unwrap();
        let first = source.export_hwpx_native().unwrap();
        let second = DocumentCore::from_bytes(&first)
            .unwrap()
            .export_hwpx_native()
            .unwrap();
        let count = |hwpx: &[u8]| {
            String::from_utf8(read_part(hwpx, "Contents/section0.xml"))
                .unwrap()
                .matches("<hp:linesegarray>")
                .count()
        };
        let stored = count(&sample(name));
        assert_eq!(count(&first), stored, "{name}");
        assert_eq!(count(&second), stored, "{name}");
        let reopened = DocumentCore::from_bytes(&second).unwrap();
        for &index in hosts {
            let (before, after) = (host(&source, index), host(&reopened, index));
            assert_eq!(after.line_segs.len(), 1, "{name} {index}");
            assert_eq!(
                (
                    before.line_segs[0].line_height,
                    before.line_segs[0].segment_width
                ),
                (
                    after.line_segs[0].line_height,
                    after.line_segs[0].segment_width
                ),
                "{name} {index}"
            );
        }
    }
}

/// 저장 줄이 없을 때 한글 2024가 인쇄한 줄 나눔. 탭 8개는 줄 시작에서 36000에 닿고, 줄 폭은 48188이다.
#[test]
fn docs1288_table_moves_down_only_when_tabs_leave_no_room() {
    assert!(table_shares_text_row(&with_edited_host(|host| {
        table_width(host, 11000)
    })));
    assert!(!table_shares_text_row(&with_edited_host(|host| {
        table_width(host, 12200)
    })));
    // 탭이 하나 늘면 같은 표가 들어갈 자리가 없다.
    assert!(!table_shares_text_row(&with_edited_host(|host| {
        let tab = "<hp:tab width=\"4000\" leader=\"0\" type=\"1\"/>";
        assert_eq!(host.matches(tab).count(), 7);
        host.replacen(tab, &tab.repeat(2), 1)
    })));
}
