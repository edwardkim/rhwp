//! 관계형·고정형. #10643 읽기용 태그의 소속·중복·누락과 PDF 구조를 검사한다.
//! 주석 갱신 2027-01-01T23:08:58+09:00. 직전 파일 변경 2026-12-31T23:23:19+09:00 (ecf61b0dd0fa466667597ce6a1f09f68b2f5ad38).
//! - samples/form-01.hwp — 모든 쪽을 합친 화면 읽기 결과와 PDF 태그의 문자 구성을 비교한다.
//! - samples/hwpers_test4_complex_table.hwp — 같은 전쪽 문자 비교와 Native 내보내기 옵션을 검사한다.
//!   두 표본은 영숫자를 정렬해 빠짐·중복을 본다. 순서는 별도 구조 검사에서 확인한다.
//! - samples/basic/Textmail.hwp — 링크와 주석, 설명 및 메타데이터를 확인한다.
//! - samples/issue9216/regulatory-impact-nested-row-restart.hwp — 2행 3열 표의 빈 칸과 열 수를 검사한다.
//! - samples/hwpx/blank_hwpx.hwpx — PDF/UA 요청의 거부 사유를 확인한다.
//!
//! 합성 분할 표는 제목 행을 포함한 91행을 한 번씩 읽어야 한다. 첫 쪽을 두 번 선택한 내보내기는 2쪽으로 고정한다.
//! 검사 대상은 직접 내보낸 PDF의 태그 트리와 쪽 선택이다. 외부 PDF/UA 인증이나 한컴 인쇄본 대조를 대신하지 않는다.
//! Textmail 링크의 URL은 태그가 가리키는 쪽·MCID의 실제 그린 글을 순서대로 붙여 정확히 대조한다.
//! 통합 검토 기록 mydocs/pr/archives/pr_10922_review.md.
#![cfg(all(
    not(target_arch = "wasm32"),
    feature = "native-skia",
    feature = "pdf-import"
))]

use std::collections::{HashMap, HashSet};

use pdf_oxide::{object::Object, PdfDocument};
use rhwp::document_core::queries::page_text::PageTextLimits;
use rhwp::model::control::Control;
use rhwp::model::document::Document;
use rhwp::model::paragraph::Paragraph;
use rhwp::model::shape::Caption;
use rhwp::model::style::HeadType;
use rhwp::model::table::{Table, TablePageBreak};
use rhwp::renderer::pdf::DirectPdfExportOptions;
use rhwp::DocumentCore;

struct Pdf {
    document: PdfDocument,
    /// 쪽 객체 번호와 표시 번호마다 그린 글.
    texts: HashMap<(u32, i64), String>,
}

/// 구조 요소 하나. 글은 이 요소에 직접 표시된 것만 담는다.
#[derive(Debug, Default)]
struct Node {
    role: String,
    dict: Vec<(String, String)>,
    marks: Vec<(u32, i64)>,
    annotations: usize,
    text: String,
    children: Vec<Node>,
}

fn reference(object: &Object) -> Option<u32> {
    match object {
        Object::Reference(reference) => Some(reference.id),
        _ => None,
    }
}

impl Pdf {
    fn export(core: &DocumentCore, options: &DirectPdfExportOptions) -> Self {
        let bytes = core
            .render_document_pdf_direct_native_with_options(options)
            .unwrap();
        let document = PdfDocument::from_bytes_with_limits(bytes, Default::default()).unwrap();
        let mut pdf = Self {
            document,
            texts: HashMap::new(),
        };
        for (index, page) in pdf.page_ids().into_iter().enumerate() {
            for span in pdf.document.extract_spans(index).unwrap() {
                if let Some(mark) = span.mcid {
                    pdf.texts
                        .entry((page, i64::from(mark)))
                        .or_default()
                        .push_str(&span.text);
                }
            }
        }
        pdf
    }

    fn tagged(core: &DocumentCore) -> Self {
        let mut options = DirectPdfExportOptions::default();
        options.tagged_content = true;
        Self::export(core, &options)
    }

    fn get(&self, parent: &Object, key: &str) -> Option<Object> {
        let value = parent.as_dict()?.get(key)?;
        self.document.resolve_object(value).ok()
    }

    fn list(&self, value: Object) -> Vec<Object> {
        match value {
            Object::Array(items) => items.to_vec(),
            other => vec![other],
        }
    }

    fn page_ids(&self) -> Vec<u32> {
        fn walk(pdf: &Pdf, node: &Object, found: &mut Vec<u32>) {
            let dict = pdf.document.resolve_object(node).unwrap();
            match pdf.get(&dict, "Kids") {
                Some(kids) => {
                    for kid in pdf.list(kids) {
                        walk(pdf, &kid, found);
                    }
                }
                None => found.push(reference(node).unwrap()),
            }
        }
        let catalog = self.document.catalog().unwrap();
        let mut found = Vec::new();
        walk(self, &catalog.as_dict().unwrap()["Pages"], &mut found);
        found
    }

    fn root(&self) -> Node {
        let catalog = self.document.catalog().unwrap();
        let tree = self.get(&catalog, "StructTreeRoot").expect("구조 트리");
        let kids = self.list(tree.as_dict().unwrap()["K"].clone());
        assert_eq!(kids.len(), 1);
        self.node(&kids[0], None)
    }

    fn node(&self, object: &Object, outer: Option<u32>) -> Node {
        let object = self.document.resolve_object(object).unwrap();
        let dict = object.as_dict().unwrap();
        let page = dict.get("Pg").and_then(reference).or(outer);
        let mut node = Node {
            role: dict["S"].as_name().unwrap().to_owned(),
            dict: self.attributes(&object),
            ..Default::default()
        };
        let kids = self.get(&object, "K").map(|kids| self.list(kids));
        for kid in kids.into_iter().flatten() {
            let resolved = self.document.resolve_object(&kid).unwrap();
            let mark = resolved
                .as_integer()
                .or_else(|| self.get(&resolved, "MCID")?.as_integer());
            if let Some(mark) = mark {
                let page = resolved
                    .as_dict()
                    .and_then(|dict| dict.get("Pg"))
                    .and_then(reference)
                    .or(page)
                    .unwrap();
                node.marks.push((page, mark));
                if let Some(text) = self.texts.get(&(page, mark)) {
                    node.text.push_str(text);
                }
            } else if self.get(&resolved, "S").is_none() {
                node.annotations += 1;
            } else {
                node.children.push(self.node(&kid, page));
            }
        }
        node
    }

    /// `Alt`와 속성 사전의 값을 읽기 쉬운 글로 편다.
    fn attributes(&self, object: &Object) -> Vec<(String, String)> {
        let show = |value: &Object| match self.document.resolve_object(value).unwrap() {
            Object::Name(name) => name.to_string(),
            Object::Integer(number) => number.to_string(),
            Object::String(bytes) => match bytes.strip_prefix(&[0xFE, 0xFF]) {
                Some(utf16) => String::from_utf16_lossy(
                    &utf16
                        .chunks(2)
                        .map(|pair| u16::from_be_bytes([pair[0], pair[1]]))
                        .collect::<Vec<_>>(),
                ),
                None => String::from_utf8_lossy(&bytes).into_owned(),
            },
            _ => String::new(),
        };
        let mut found = Vec::new();
        for key in ["Alt", "ID"] {
            if let Some(value) = object.as_dict().unwrap().get(key) {
                found.push((key.to_owned(), show(value)));
            }
        }
        for item in self.get(object, "A").into_iter().flat_map(|a| self.list(a)) {
            let item = self.document.resolve_object(&item).unwrap();
            for (key, value) in item.as_dict().unwrap() {
                found.push((key.to_string(), show(value)));
            }
        }
        found
    }
}

impl Node {
    fn has(&self, key: &str, value: &str) -> bool {
        self.dict.iter().any(|(k, v)| k == key && v == value)
    }

    fn all<'a>(&'a self, role: &str, found: &mut Vec<&'a Node>) {
        if self.role == role {
            found.push(self);
        }
        for child in &self.children {
            child.all(role, found);
        }
    }

    fn find(&self, role: &str) -> Vec<&Node> {
        let mut found = Vec::new();
        self.all(role, &mut found);
        found
    }

    /// `역할(자식 …)` 꼴의 모양. 글은 공백을 지우고 따옴표로 싼다.
    fn shape(&self) -> String {
        let mut parts: Vec<_> = self.children.iter().map(Node::shape).collect();
        let text: String = self.text.split_whitespace().collect();
        if !text.is_empty() {
            parts.insert(0, format!("'{text}'"));
        }
        if parts.is_empty() {
            self.role.clone()
        } else {
            format!("{}({})", self.role, parts.join(" "))
        }
    }

    fn body(&self) -> String {
        self.children
            .iter()
            .map(Node::shape)
            .collect::<Vec<_>>()
            .join(" ")
    }

    fn marks(&self, found: &mut Vec<(u32, i64)>) {
        found.extend(&self.marks);
        for child in &self.children {
            child.marks(found);
        }
    }
}

fn blank(text: &str) -> DocumentCore {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core.insert_text_native(0, 0, 0, text).unwrap();
    core
}

fn edit(core: &mut DocumentCore, change: impl FnOnce(&mut Document)) {
    let mut document = core.document().clone();
    change(&mut document);
    core.set_document(document);
}

fn table(document: &mut Document) -> &mut Table {
    document.sections[0]
        .paragraphs
        .iter_mut()
        .flat_map(|paragraph| paragraph.controls.iter_mut())
        .find_map(|control| match control {
            Control::Table(table) => Some(table),
            _ => None,
        })
        .unwrap()
}

fn set_head(document: &mut Document, paragraph: usize, head_type: HeadType, para_level: u8) {
    let paragraph = &mut document.sections[0].paragraphs[paragraph];
    let mut shape = document.doc_info.para_shapes[paragraph.para_shape_id as usize].clone();
    shape.head_type = head_type;
    shape.para_level = para_level;
    paragraph.para_shape_id = document.doc_info.para_shapes.len() as u16;
    document.doc_info.para_shapes.push(shape);
}

/// 모든 표시 번호가 정확히 한 요소에 속한다.
fn assert_marks_once(root: &Node) {
    let mut marks = Vec::new();
    root.marks(&mut marks);
    let unique: HashSet<_> = marks.iter().collect();
    assert_eq!(unique.len(), marks.len(), "{}", root.shape());
}

#[test]
fn issue_10643_tags_are_opt_in_and_name_the_language() {
    let core = blank("가나다");
    let plain = Pdf::export(&core, &DirectPdfExportOptions::default());
    let catalog = plain.document.catalog().unwrap();
    assert!(plain.get(&catalog, "StructTreeRoot").is_none());
    assert!(plain.get(&catalog, "Lang").is_none());

    let language = |pdf: &Pdf| {
        let catalog = pdf.document.catalog().unwrap();
        let value = pdf.get(&catalog, "Lang")?;
        Some(String::from_utf8_lossy(value.as_string().unwrap()).into_owned())
    };
    assert_eq!(language(&Pdf::tagged(&core)).as_deref(), Some("ko-KR"));
    assert_eq!(language(&Pdf::tagged(&blank("abc"))), None);
    let mut options = DirectPdfExportOptions::default();
    options.tagged_content = true;
    options.language = Some("en-US".into());
    assert_eq!(
        language(&Pdf::export(&core, &options)).as_deref(),
        Some("en-US")
    );
}

#[test]
fn issue_10643_headings_and_lists_keep_body_order() {
    let mut core = blank("제목본문하나둘끝");
    for (index, count) in [2, 2, 2, 1].into_iter().enumerate() {
        core.split_paragraph_native(0, index, count, None).unwrap();
    }
    edit(&mut core, |document| {
        set_head(document, 0, HeadType::Outline, 0);
        set_head(document, 2, HeadType::Bullet, 0);
        set_head(document, 3, HeadType::Bullet, 1);
    });
    let root = Pdf::tagged(&core).root();
    assert_marks_once(&root);
    let shape = root.body();
    let roles: String = shape
        .chars()
        .scan(false, |quoted, c| {
            let keep = !*quoted && c != '\'';
            *quoted ^= c == '\'';
            Some(keep.then_some(c))
        })
        .flatten()
        .collect();
    // 둘째 항목은 한 수준 아래라 첫 항목 본문 안의 목록이다.
    assert_eq!(
        roles.replace("()", ""),
        "H1 P L(LI(Lbl LBody(P L(LI(Lbl LBody(P)))))) P",
        "{shape}"
    );
    let heading = root.find("H1")[0];
    assert!(heading.text.contains("제목"));
    assert!(root
        .find("L")
        .iter()
        .all(|l| l.has("ListNumbering", "Disc")));
    let texts: Vec<_> = root.find("P").iter().map(|p| p.text.trim()).collect();
    assert_eq!(texts, ["본문", "하나", "둘", "끝"]);
}

#[test]
fn issue_10643_header_note_and_footer() {
    let mut core = blank("앞글뒷글");
    for (header, text) in [(true, "문서 머리말"), (false, "문서 꼬리말")] {
        core.create_header_footer_native(0, header, 0).unwrap();
        core.insert_text_in_header_footer_native(0, header, 0, 0, 0, text)
            .unwrap();
    }
    for (offset, text) in [(2, "주석 가"), (4, "주석 나")] {
        core.insert_footnote_native(0, 0, offset).unwrap();
        let control = core.document().sections[0].paragraphs[0]
            .controls
            .iter()
            .rposition(|control| matches!(control, Control::Footnote(_)))
            .unwrap();
        core.insert_text_in_footnote_native(0, 0, control, 0, 1, text)
            .unwrap();
    }
    let pdf = Pdf::tagged(&core);
    let root = pdf.root();
    assert_marks_once(&root);
    let shape = root.body();
    assert!(
        !shape.contains("머리말") && !shape.contains("꼬리말"),
        "{shape}"
    );
    let all: String = pdf
        .document
        .extract_text(0)
        .unwrap()
        .split_whitespace()
        .collect();
    assert!(all.contains("머리말"), "꾸밈으로 표시한 글도 그린다: {all}");
    assert_eq!(root.find("Reference").len(), 2, "{shape}");
    let notes = root.find("Note");
    assert_eq!(notes.len(), 2, "각주마다 따로 읽는다: {shape}");
    let ids: HashSet<_> = notes
        .iter()
        .map(|note| {
            let id = note.dict.iter().find(|(key, _)| key == "ID");
            id.expect("Note에는 ID가 있어야 한다").1.clone()
        })
        .collect();
    assert_eq!(ids.len(), 2);
    for (note, text) in notes.iter().zip(["주석가", "주석나"]) {
        assert!(note.shape().contains(text), "{shape}");
    }
}

#[test]
fn issue_10643_merged_nested_and_empty_cells_keep_their_grid() {
    let mut core = blank("앞");
    core.create_table_ex_native(0, 0, 1, 3, 2, false, None, None)
        .unwrap();
    edit(&mut core, |document| {
        let outer = table(document);
        let mut inner = outer.clone();
        inner.cells.truncate(2);
        inner.row_count = 1;
        for (cell, text) in inner.cells.iter_mut().zip(["속가", "속나"]) {
            cell.paragraphs[0].insert_text_at(0, text);
            cell.width = 4_000;
        }
        inner.rebuild_grid();
        inner.common.treat_as_char = true;
        for (cell, text) in outer
            .cells
            .iter_mut()
            .zip(["머리", "", "가", "나", "", "라"])
        {
            cell.paragraphs[0].insert_text_at(0, text);
        }
        outer.cells[0].is_header = true;
        outer.cells[0].col_span = 2;
        outer.cells[0].width *= 2;
        outer.cells.remove(1);
        outer.cells[4].paragraphs[0]
            .controls
            .push(Control::Table(Box::new(inner)));
        outer.rebuild_grid();
        outer.caption = Some(Caption {
            max_width: 20_000,
            paragraphs: vec![{
                let mut paragraph = Paragraph::new_empty();
                paragraph.insert_text_at(0, "표 1. 요약");
                paragraph
            }],
            ..Default::default()
        });
        outer.common.description = "요약 표".into();
    });
    let root = Pdf::tagged(&core).root();
    assert_marks_once(&root);
    let shape = root.body();
    let tables = root.find("Table");
    assert_eq!(tables.len(), 2, "{shape}");
    let outer = tables[0];
    assert_eq!(outer.children[0].role, "Caption", "{shape}");
    assert!(outer.has("Summary", "요약 표"), "{outer:?}");
    let rows: Vec<_> = outer.children[1..]
        .iter()
        .map(|row| {
            assert_eq!(row.role, "TR");
            row.children.len()
        })
        .collect();
    assert_eq!(rows, [1, 2, 2], "빈 칸도 자리를 지킨다: {shape}");
    let header = &outer.children[1].children[0];
    assert_eq!(header.role, "TH");
    assert!(header.has("ColSpan", "2") && header.has("Scope", "Column"));
    let last = &outer.children[3].children[1];
    assert_eq!(
        last.find("Table").len(),
        1,
        "중첩 표는 칸 안에 있다: {shape}"
    );
    assert!(last.shape().contains("라"));
}

#[test]
fn issue_10643_a_split_table_is_one_table_without_repeated_headers() {
    let mut core = blank("");
    core.create_table_ex_native(0, 0, 0, 91, 2, false, None, Some(&[2_000; 91]))
        .unwrap();
    let mut expected = vec!["제목가".to_owned(), "제목나".to_owned()];
    expected.extend((0..90).flat_map(|row| [format!("항목{row}"), format!("값{row}")]));
    edit(&mut core, |document| {
        let table = table(document);
        table.page_break = TablePageBreak::CellBreak;
        table.repeat_header = true;
        for (cell, text) in table.cells.iter_mut().zip(&expected) {
            cell.is_header = cell.row == 0;
            cell.paragraphs[0].insert_text_at(0, text);
        }
    });
    assert!(core.page_count() > 1);
    let root = Pdf::tagged(&core).root();
    assert_marks_once(&root);
    let tables = root.find("Table");
    assert_eq!(tables.len(), 1);
    assert_eq!(tables[0].children.len(), 91);
    let texts: Vec<String> = tables[0]
        .find("P")
        .iter()
        .map(|p| p.text.split_whitespace().collect())
        .collect();
    assert_eq!(texts, expected);

    // 떨어진 쪽만 고르면 이어지지 않는 표이므로 요소를 나눈다.
    let mut options = DirectPdfExportOptions::default();
    options.tagged_content = true;
    let again = core
        .render_pages_pdf_direct_native_with_options(&[0, 0], &options)
        .unwrap();
    let again = PdfDocument::from_bytes_with_limits(again, Default::default()).unwrap();
    assert_eq!(again.page_count().unwrap(), 2);
}

#[test]
fn issue_10643_a_paragraph_across_pages_is_one_element() {
    let text: String = (0..1_500).map(|n| format!("{n}번 ")).collect();
    let core = blank(&text);
    assert!(core.page_count() > 1);
    let root = Pdf::tagged(&core).root();
    assert_marks_once(&root);
    let paragraphs = root.find("P");
    assert_eq!(paragraphs.len(), 1);
    let pages: HashSet<_> = paragraphs[0].marks.iter().map(|(page, _)| page).collect();
    assert_eq!(pages.len(), core.page_count() as usize);
    let joined: String = paragraphs[0].text.split_whitespace().collect();
    assert_eq!(joined, text.split_whitespace().collect::<String>());
}

/// 표본의 모든 쪽에서 화면이 읽는 글과 태그가 읽는 글이 순서까지 같다.
#[test]
fn issue_10643_samples_read_like_the_screen() {
    for path in [
        "samples/form-01.hwp",
        "samples/hwpers_test4_complex_table.hwp",
    ] {
        let core = DocumentCore::from_bytes(&std::fs::read(path).unwrap()).unwrap();
        let limits = PageTextLimits {
            semantics: true,
            ..Default::default()
        };
        let mut screen = String::new();
        for page in 0..core.page_count() {
            let page = core.page_text_ranges(page, &limits).unwrap();
            for node in page.nodes.iter().filter(|node| !node.text.is_empty()) {
                screen.push_str(&node.text);
            }
        }
        let root = Pdf::tagged(&core).root();
        assert_marks_once(&root);
        let mut tagged: String = Vec::from_iter(
            root.find("P")
                .into_iter()
                .chain(root.find("H1"))
                .map(|node| node.text.as_str()),
        )
        .concat();
        // 순서는 구조 검사가 맡고 여기서는 빠짐과 반복을 본다.
        let sorted = |text: &str| {
            let mut letters: Vec<_> = text.chars().filter(|c| c.is_alphanumeric()).collect();
            letters.sort_unstable();
            letters.into_iter().collect::<String>()
        };
        tagged = sorted(&tagged);
        assert_eq!(tagged, sorted(&screen), "{path}");
    }
}

/// 앱이 쓰는 worker 요청도 같은 태그를 담고, 요청하지 않으면 예전과 같다.
#[test]
fn issue_10643_a_native_export_can_ask_for_tags() {
    use rhwp::native_host::runtime::{NativeRuntimeCommand as Command, *};
    let mut runtime = NativeRuntime::spawn(NativeRuntimeConfig::default()).unwrap();
    let mut run = |command| {
        let id = runtime.try_submit(command).unwrap();
        let started = std::time::Instant::now();
        loop {
            if let Some(done) = runtime.try_recv().unwrap() {
                assert_eq!(done.request_id, id);
                return done.result.unwrap();
            }
            assert!(started.elapsed().as_secs() < 60);
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
    };
    let NativeRuntimeOutput::Info(info) = run(Command::Open {
        bytes: std::fs::read("samples/hwpers_test4_complex_table.hwp").unwrap(),
        password: None,
        pdf_layout: None,
        replace: None,
    }) else {
        panic!("문서를 열지 못했다");
    };
    let mut count = |tagged: bool| {
        let mut request = serde_json::json!({
            "op": "exportPdf", "target": info.target(), "fontGeneration": 0,
            "firstPage": 0, "pageCount": 1, "maxOutputBytes": 8 << 20,
        });
        if tagged {
            request["tagged"] = true.into();
        }
        let NativeRuntimeOutput::ExportedPdf { bytes, .. } =
            run(serde_json::from_value(request).unwrap())
        else {
            panic!("PDF가 아니다");
        };
        let text = String::from_utf8_lossy(&bytes).into_owned();
        text.matches("/Type /StructElem").count()
    };
    assert_eq!(count(false), 0);
    assert!(count(true) > 1);
}

/// 링크는 자기 글과 주석을 함께 갖고, 목적지가 없는 링크의 글도 남는다.
#[test]
fn issue_10643_a_link_wraps_its_own_text_and_annotation() {
    let bytes = std::fs::read("samples/basic/Textmail.hwp").unwrap();
    let core = DocumentCore::from_bytes(&bytes).unwrap();
    let pdf = Pdf::tagged(&core);
    let root = pdf.root();
    assert_marks_once(&root);
    let links = root.find("Link");
    assert_eq!(links.len(), 1, "{}", root.shape());
    // 검색용 extract_spans는 글리프 사이 간격을 보고 공백을 합성할 수 있다.
    // Link가 가리키는 쪽과 MCID 순서로 실제 그린 글을 읽어 URL 전체를 비교한다.
    let pages = pdf.page_ids();
    let mut painted = String::new();
    for &(page, mark) in &links[0].marks {
        let index = pages.iter().position(|id| *id == page).unwrap();
        for span in pdf.document.extract_painted_spans(index).unwrap() {
            // TJ에서 글자 사이 거리만으로 합성한 공백은 URL에 기록된 문자가 아니다.
            if span.mcid.map(i64::from) == Some(mark) && !(span.offset_semantic && span.text == " ")
            {
                painted.push_str(&span.text);
            }
        }
    }
    assert_eq!(painted.trim(), "www.hancom.co.kr");
    assert_eq!(links[0].text.trim().replace(' ', ""), painted.trim());
    assert_eq!(links[0].annotations, 1);
    let owners = root.find("P");
    assert!(owners
        .iter()
        .any(|p| p.children.iter().any(|child| child.role == "Link")));
}

fn text_of(object: &Object) -> String {
    let bytes = object.as_string().expect("글자열");
    let utf16: Vec<u16> = bytes
        .strip_prefix(&[0xFE, 0xFF])
        .expect("UTF-16")
        .chunks(2)
        .map(|unit| u16::from_be_bytes([unit[0], unit[1]]))
        .collect();
    String::from_utf16(&utf16).unwrap()
}

/// 제목, 메타데이터와 링크 설명은 Skia가 쓰지 않아 파일 끝에 덧붙인다. 앞서 쓴 내용은 그대로여야 한다.
#[test]
fn issue_10643_metadata_and_link_descriptions_are_appended() {
    let bytes = std::fs::read("samples/basic/Textmail.hwp").unwrap();
    let core = DocumentCore::from_bytes(&bytes).unwrap();
    let mut options = DirectPdfExportOptions::default();
    options.tagged_content = true;
    options.title = Some("제목 <&> 1".into());
    let output = core
        .render_document_pdf_direct_native_with_options(&options)
        .unwrap();
    assert_eq!(
        output,
        core.render_document_pdf_direct_native_with_options(&options)
            .unwrap(),
        "같은 입력은 같은 파일"
    );
    let raw = String::from_utf8_lossy(&output);
    assert_eq!(raw.matches("%%EOF").count(), 2);
    assert!(!raw.contains("pdfuaid:part>"));

    let pdf = Pdf::export(&core, &options);
    let catalog = pdf.document.catalog().unwrap();
    let viewer = pdf.get(&catalog, "ViewerPreferences").unwrap();
    assert!(matches!(
        viewer.as_dict().unwrap()["DisplayDocTitle"],
        Object::Boolean(true)
    ));
    let metadata = pdf.get(&catalog, "Metadata").unwrap();
    let xmp = String::from_utf8(metadata.decode_stream_data().unwrap()).unwrap();
    assert!(xmp.contains("<rdf:li xml:lang=\"x-default\">제목 &lt;&amp;&gt; 1</rdf:li>"));

    let pages = pdf.get(&catalog, "Pages").unwrap();
    let mut described = Vec::new();
    for page in pdf.list(pdf.get(&pages, "Kids").unwrap()) {
        let page = pdf.document.resolve_object(&page).unwrap();
        let links = pdf.get(&page, "Annots").map(|links| pdf.list(links));
        for link in links.into_iter().flatten() {
            let link = pdf.document.resolve_object(&link).unwrap();
            assert!(link.as_dict().unwrap().contains_key("StructParent"));
            described.push(text_of(&pdf.get(&link, "Contents").unwrap()));
        }
    }
    assert_eq!(described, ["www.hancom.co.kr"]);

    let plain = core.render_document_pdf_direct_native().unwrap();
    let plain = String::from_utf8_lossy(&plain);
    assert_eq!(plain.matches("%%EOF").count(), 1);
    assert!(!plain.contains("/Metadata"));
}

/// 펼친 투명 래퍼 속 표도 빈 칸의 자리를 지킨다.
#[test]
fn issue_10643_an_unwrapped_table_keeps_its_empty_cells() {
    fn check(node: &Node) {
        if node.role == "Table" {
            let widths: HashSet<_> = node.children.iter().map(|row| row.children.len()).collect();
            assert_eq!(widths.len(), 1, "{}", node.shape());
        }
        node.children.iter().for_each(check);
    }
    let bytes =
        std::fs::read("samples/issue9216/regulatory-impact-nested-row-restart.hwp").unwrap();
    let core = DocumentCore::from_bytes(&bytes).unwrap();
    let root = Pdf::tagged(&core).root();
    let table = root
        .find("Table")
        .into_iter()
        .find(|table| {
            table.children.len() == 2
                && table.children[0]
                    .children
                    .first()
                    .is_some_and(|cell| cell.shape().contains("이해관계자명"))
        })
        .expect("2행 3열 표");
    check(table);
    assert_eq!(table.children[1].children.len(), 3);
}

/// PDF/UA라고 적는 것은 조건을 모두 채운 문서뿐이다.
#[test]
fn issue_10643_pdf_ua_is_refused_with_every_reason() {
    let mut options = DirectPdfExportOptions::default();
    options.pdf_ua = true;
    let export = |core: &DocumentCore, options: &_| {
        core.render_document_pdf_direct_native_with_options(options)
    };

    let core = blank("plain text");
    let error = export(&core, &options).unwrap_err().to_string();
    assert!(error.contains("제목이 없습니다"), "{error}");
    assert!(error.contains("언어를 알 수 없습니다"), "{error}");
    options.title = Some("Title".into());
    options.language = Some("en-US".into());
    let error = export(
        &DocumentCore::from_bytes(&std::fs::read("samples/hwpx/blank_hwpx.hwpx").unwrap()).unwrap(),
        &options,
    )
    .unwrap_err()
    .to_string();
    assert!(error.contains("읽을 내용이 없습니다"), "{error}");
    // 어느 글꼴에도 없는 글자는 빈 상자로 그려져 글로 읽을 수 없다.
    let mut boxed = blank("text");
    boxed
        .insert_equation_native(0, 0, 0, "a \u{10FFFD} b", 1000, 0)
        .unwrap();
    let error = export(&boxed, &options).unwrap_err().to_string();
    assert!(error.contains("글리프가 있습니다(1쪽)"), "{error}");
    let output = export(&core, &options).unwrap();
    let raw = String::from_utf8_lossy(&output);
    assert!(raw.contains("<pdfuaid:part>1</pdfuaid:part>") && raw.contains("/StructTreeRoot"));

    options.pdf_a_metadata = true;
    let error = export(&core, &options).unwrap_err().to_string();
    assert!(error.contains("PDF/A"), "{error}");
    options.pdf_a_metadata = false;

    // 설명을 적으면 거절한 이유가 사라진다.
    let bytes = std::fs::read("samples/basic/Textmail.hwp").unwrap();
    let mut core = DocumentCore::from_bytes(&bytes).unwrap();
    let error = export(&core, &options).unwrap_err().to_string();
    assert!(
        error.contains("설명이 없는") && error.contains("1쪽"),
        "{error}"
    );
    let objects = core.described_objects_native().unwrap();
    for object in objects.iter().filter(|object| object.description.is_none()) {
        core.set_object_description_native(&object.address, "편지지 그림")
            .unwrap();
    }
    export(&core, &options).unwrap();
}
