//! [#9993] MCP 세션 표 조회의 창과 커서를 실제 stdio 서버로 검사한다.
#![cfg(not(target_arch = "wasm32"))]

use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

use rhwp::document_core::queries::table_extract::{extract_table_window, TableWindowQuery};
use rhwp::model::control::Control;
use rhwp::model::document::{Document, Section};
use rhwp::model::footnote::Footnote;
use rhwp::model::header_footer::Header;
use rhwp::model::page::PageDef;
use rhwp::model::paragraph::Paragraph;
use rhwp::model::shape::Caption;
use rhwp::model::style::{CharShape, ParaShape};
use rhwp::model::table::{Cell, Table};
use serde_json::{json, Value};

struct Server {
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
    id: u32,
}

impl Server {
    fn start() -> Self {
        let launcher = std::env::var_os("CARGO_BIN_EXE_rhwp")
            .unwrap_or_else(|| env!("CARGO_BIN_EXE_rhwp").into());
        let mut child = Command::new(launcher)
            .args(["mcp-serve", "--profile", "아카이브검색"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .expect("MCP 서버를 실행한다");
        let mut server = Self {
            stdin: child.stdin.take().expect("MCP stdin"),
            stdout: BufReader::new(child.stdout.take().expect("MCP stdout")),
            child,
            id: 0,
        };
        let init = server.request(
            "initialize",
            json!({
                "protocolVersion": "2025-06-18", "capabilities": {},
                "clientInfo": {"name": "table-window-contract", "version": "1"}
            }),
        );
        assert_eq!(init["serverInfo"]["name"], "rhwp");
        writeln!(
            server.stdin,
            "{}",
            json!({"jsonrpc": "2.0", "method": "notifications/initialized"})
        )
        .expect("MCP 초기화 알림을 쓴다");
        server
    }

    fn request(&mut self, method: &str, params: Value) -> Value {
        self.id += 1;
        let request = json!({"jsonrpc": "2.0", "id": self.id, "method": method, "params": params});
        writeln!(self.stdin, "{request}").expect("MCP 요청을 쓴다");
        self.stdin.flush().expect("MCP 요청을 보낸다");
        let mut line = String::new();
        loop {
            line.clear();
            assert!(
                self.stdout.read_line(&mut line).expect("MCP 응답을 읽는다") > 0,
                "{method} 응답 없이 서버가 종료됐다"
            );
            if line.trim().is_empty() {
                continue;
            }
            let response: Value = serde_json::from_str(&line).expect("MCP JSON-RPC 응답");
            if response["id"] == self.id {
                assert!(response.get("error").is_none(), "{response}");
                return response["result"].clone();
            }
        }
    }

    fn call(&mut self, name: &str, arguments: Value) -> Value {
        self.request("tools/call", json!({"name": name, "arguments": arguments}))
    }

    fn open(&mut self, path: &Path) -> String {
        let result = self.call("hwp_open", json!({"path": path}));
        successful(&result)["docId"]
            .as_str()
            .expect("문서 핸들")
            .to_owned()
    }

    fn window(&mut self, doc_id: &str, window: Value) -> Value {
        let result = self.call("hwp_doc_tables", json!({"docId": doc_id, "window": window}));
        successful(&result).clone()
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn successful(result: &Value) -> &Value {
    assert_eq!(result["isError"], false, "{result}");
    let structure = &result["structuredContent"];
    assert!(structure.is_object(), "{result}");
    let text: Value =
        serde_json::from_str(result["content"][0]["text"].as_str().expect("텍스트 본문"))
            .expect("텍스트 본문도 같은 JSON 봉투다");
    assert_eq!(text, *structure);
    structure
}

struct Fixture(std::path::PathBuf);

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

fn paragraph(text: &str) -> Paragraph {
    Paragraph {
        text: text.to_owned(),
        char_count: text.encode_utf16().count().try_into().expect("문단 길이"),
        ..Default::default()
    }
}

fn host(control: Control) -> Paragraph {
    Paragraph {
        controls: vec![control],
        ..Default::default()
    }
}

fn cell(col: u16, col_span: u16, paragraphs: Vec<Paragraph>) -> Cell {
    Cell {
        col,
        col_span,
        row_span: 1,
        width: 8_000 * u32::from(col_span),
        height: 1_400,
        paragraphs,
        ..Default::default()
    }
}

fn table(cols: u16, cells: Vec<Cell>, caption: Option<Caption>) -> Control {
    let mut table = Table {
        row_count: 1,
        col_count: cols,
        cells,
        caption,
        ..Default::default()
    };
    table.common.width = 8_000 * u32::from(cols);
    table.common.height = 1_400;
    table.rebuild_grid();
    Control::Table(Box::new(table))
}

fn named_table(text: &str) -> Control {
    table(1, vec![cell(0, 1, vec![paragraph(text)])], None)
}

fn part_one() -> String {
    format!("{}🦊", "가".repeat(255))
}

const PART_TWO: &str = "꼬리  \n\n 다음";

fn fixture() -> Fixture {
    let mut first = cell(
        0,
        2,
        vec![
            paragraph(&format!("　 {}꼬리  ", part_one())),
            paragraph(""),
            paragraph(" 다음　 "),
        ],
    );
    first.is_header = true;
    let second = cell(2, 1, vec![paragraph("오른쪽"), host(named_table("중첩표"))]);
    let caption = format!("{}🧡숨긴 뒷부분", "제".repeat(159));
    let mut section = Section::default();
    section.section_def.page_def = PageDef {
        width: 59_528,
        height: 84_188,
        ..Default::default()
    };
    section.paragraphs = vec![
        host(table(
            3,
            vec![first, second],
            Some(Caption {
                paragraphs: vec![paragraph(&caption)],
                ..Default::default()
            }),
        )),
        host(Control::Header(Box::new(Header {
            paragraphs: vec![host(named_table("머리말표"))],
            ..Default::default()
        }))),
        host(Control::Footnote(Box::new(Footnote {
            number: 1,
            paragraphs: vec![host(named_table("각주표"))],
            ..Default::default()
        }))),
        host(named_table("마지막표")),
    ];
    let mut doc = Document::default();
    doc.doc_properties.section_count = 1;
    doc.doc_info.char_shapes.push(CharShape::default());
    doc.doc_info.para_shapes.push(ParaShape::default());
    doc.sections.push(section);
    let bytes = rhwp::serializer::hwpx::serialize_hwpx(&doc).expect("합성 원본 HWPX를 기록한다");
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("system clock")
        .as_nanos();
    let path = std::env::temp_dir().join(format!(
        "rhwp-table-window-{}-{nonce}.hwpx",
        std::process::id()
    ));
    std::fs::write(&path, bytes).expect("합성 HWPX를 파일로 쓴다");
    Fixture(path)
}

#[test]
fn table_window_lists_in_legacy_preorder_without_returning_whole_cells() {
    let input = fixture();
    let mut s = Server::start();
    let list = s.request("tools/list", json!({}));
    let tool = list["tools"]
        .as_array()
        .expect("목록 도구")
        .iter()
        .find(|t| t["name"] == "hwp_doc_tables")
        .expect("아카이브검색 프로필의 표 조회 도구");
    assert_eq!(
        tool["inputSchema"]["properties"]["window"]["type"],
        "object"
    );
    assert_eq!(tool["annotations"]["readOnlyHint"], true);

    let id = s.open(&input.0);
    let raw = s.call("hwp_doc_tables", json!({"docId": id}));
    let legacy = successful(&raw);
    assert_eq!(legacy["tableCount"], 4);
    assert!(legacy.get("totalTables").is_none());
    assert_eq!(
        legacy["tables"][0]["cells"][0]["text"],
        format!("{}{PART_TWO}", part_one())
    );

    let first = s.window(&id, json!({"limit": 2}));
    assert_eq!(first["totalTables"], 5);
    assert_eq!(first["nextOffset"], 2);
    assert_eq!(first["untrustedContent"], true);
    assert!(first["untrustedFields"]
        .as_array()
        .expect("문서 출처")
        .contains(&json!("tables[].preview[]")));
    let tables = first["tables"].as_array().expect("현재 표 창");
    assert_eq!(tables.len(), 2);
    assert_eq!(tables[0]["index"], 0);
    assert_eq!(tables[0]["cellCount"], 2);
    assert_eq!(tables[0]["caption"], format!("{}🧡", "제".repeat(159)));
    assert_eq!(tables[0]["preview"], json!(["가".repeat(40), "오른쪽"]));
    assert!(tables[0].get("cells").is_none());
    assert_eq!(tables[1]["index"], 1);
    assert_eq!(tables[1]["preview"], json!(["중첩표"]));
    assert_eq!(tables[1]["containerPath"][0]["kind"], "tableCell");
    assert_eq!(tables[1]["containerPath"][0]["cell"], 1);
    assert_eq!(tables[1]["containerPath"][0]["paragraph"], 1);

    let tail = s.window(&id, json!({"offset": 2}));
    assert_eq!(tail["totalTables"], 5);
    assert!(tail.get("nextOffset").is_none());
    assert_eq!(tail["untrustedContent"], true);
    assert_eq!(tail["untrustedFields"], json!(["tables[].preview[]"]));
    assert_eq!(tail["tables"][0]["index"], 2);
    assert_eq!(tail["tables"][0]["containerPath"][0]["kind"], "header");
    assert_eq!(tail["tables"][0]["preview"], json!(["머리말표"]));
    assert_eq!(tail["tables"][1]["index"], 3);
    assert_eq!(tail["tables"][1]["containerPath"][0]["kind"], "footnote");
    assert_eq!(tail["tables"][1]["preview"], json!(["각주표"]));
    assert_eq!(tail["tables"][2]["index"], 4);
    assert_eq!(tail["tables"][2]["preview"], json!(["마지막표"]));
    let empty = s.window(&id, json!({"offset": 5}));
    assert_eq!(empty["totalTables"], 5);
    assert_eq!(empty["tables"], json!([]));
    assert!(empty.get("nextOffset").is_none());
}

#[test]
fn table_window_resumes_same_anchor_at_unicode_scalar_boundary() {
    let input = fixture();
    let mut s = Server::start();
    let id = s.open(&input.0);
    let first = s.window(&id, json!({"table": 0}));
    assert_eq!(first["totalTables"], 5);
    assert_eq!(first["nextOffset"], 0);
    assert_eq!(first["nextCharOffset"], 256);
    let table = &first["tables"][0];
    assert_eq!(table["cols"], 3);
    assert_eq!(table["cellCount"], 2);
    assert!(table.get("preview").is_none());
    assert_eq!(table["cells"].as_array().expect("현재 앵커 창").len(), 1);
    let anchor = &table["cells"][0];
    assert_eq!(anchor["row"], 0);
    assert_eq!(anchor["col"], 0);
    assert_eq!(anchor["rowSpan"], 1);
    assert_eq!(anchor["colSpan"], 2);
    assert_eq!(anchor["isHeader"], true);
    assert_eq!(anchor["sourceIndex"], 0);
    assert_eq!(anchor["text"], part_one());
    assert_eq!(anchor["continued"], true);

    let tail = s.window(
        &id,
        json!({"table": 0, "offset": first["nextOffset"], "charOffset": first["nextCharOffset"]}),
    );
    assert!(tail.get("nextOffset").is_none());
    assert!(tail.get("nextCharOffset").is_none());
    let cells = tail["tables"][0]["cells"]
        .as_array()
        .expect("표의 끝 앵커 창");
    assert_eq!(cells.len(), 2);
    assert_eq!(cells[0]["text"], PART_TWO);
    assert!(cells[0].get("continued").is_none());
    assert_eq!(cells[1]["col"], 2);
    assert_eq!(cells[1]["sourceIndex"], 1);
    assert_eq!(cells[1]["text"], "오른쪽");
    assert!(cells[1].get("nested").is_none());

    let missing = s.window(&id, json!({"table": 5}));
    assert_eq!(missing["totalTables"], 5);
    assert_eq!(missing["tables"], json!([]));
}

#[test]
fn table_window_rejects_invalid_limits_without_falling_back_to_unbounded_read() {
    let input = fixture();
    let mut s = Server::start();
    let id = s.open(&input.0);
    for window in [
        json!([]),
        json!({"limit": 0}),
        json!({"limit": 21}),
        json!({"offset": -1}),
        json!({"table": "0"}),
        json!({"charOffset": 1}),
    ] {
        let result = s.call("hwp_doc_tables", json!({"docId": id, "window": window}));
        assert_eq!(result["isError"], true, "{window}: {result}");
        assert!(result.get("structuredContent").is_none(), "{result}");
    }
}

#[test]
fn table_window_keeps_physical_indices_distinct_from_filtered_anchor_offsets() {
    // XML 역직렬화가 손상된 앵커를 정규화하기 전에도 원본 모델의 인덱스를 보존해야 한다.
    let invalid = Cell {
        row: 12,
        ..cell(0, 1, vec![paragraph("제외된 앵커")])
    };
    let mut doc = Document::default();
    doc.sections.push(Section {
        paragraphs: vec![host(table(
            2,
            vec![
                invalid,
                cell(0, 1, vec![host(named_table("중첩표"))]),
                cell(1, 1, vec![paragraph("또 다른 앵커")]),
            ],
            None,
        ))],
        ..Default::default()
    });
    let query = |table, offset, limit| {
        serde_json::to_value(extract_table_window(
            &doc,
            TableWindowQuery {
                table,
                offset,
                limit,
                char_offset: 0,
            },
        ))
        .expect("표 창 JSON")
    };
    let first = query(Some(0), 0, 1);
    assert_eq!(first["tables"][0]["cellCount"], 2);
    assert_eq!(first["tables"][0]["cells"][0]["sourceIndex"], 1);
    assert_eq!(first["nextOffset"], 1);
    let second = query(Some(0), 1, 1);
    assert_eq!(second["tables"][0]["cells"][0]["sourceIndex"], 2);
    assert_eq!(second["tables"][0]["cells"][0]["text"], "또 다른 앵커");
    assert!(second.get("nextOffset").is_none());
    let nested = query(None, 1, 1);
    assert_eq!(nested["tables"][0]["containerPath"][0]["cell"], 1);
    assert_eq!(nested["tables"][0]["preview"], json!(["중첩표"]));
}
