//! 관계형·고정형 검사. 이름과 순번으로 지정한 누름틀 값, 종료 코드와 파일 보존을 확인한다.
//! 주석 갱신 2026-12-22T03:43:44+09:00 (새 파일).
//! 2026-12-22 문서 #1285의 2636521·3066565·3066801·3066821·3066803에서
//! 서로 다른 두 요청이 같은 값으로 닫혀도 2건 성공을 보고했다. 첫째·셋째는 별도 값이 남았다.
//! CLI의 결과와 재열기 후 필드 값을 대조한다. 화면 좌표를 검사하지 않는다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::parser::hwpx::section::parse_hwpx_section;
use rhwp::DocumentCore;
use serde_json::{json, Value};
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

struct Form(PathBuf);

impl Drop for Form {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

impl Form {
    fn new(tag: &str) -> Self {
        let dir = std::env::temp_dir().join(format!(
            "rhwp-fields-{tag}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&dir).unwrap();
        let form = Self(dir);
        let xml = r#"<hs:sec xmlns:hp="http://www.hancom.co.kr/hwpml/2011/paragraph" xmlns:hs="http://www.hancom.co.kr/hwpml/2011/section">
        <hp:p id="0" paraPrIDRef="0" styleIDRef="0"><hp:run charPrIDRef="0">
          <hp:ctrl><hp:fieldBegin id="11" fieldid="11" type="CLICK_HERE" name="outer" dirty="1"/></hp:ctrl>
          <hp:ctrl><hp:fieldBegin id="12" fieldid="12" type="CLICK_HERE" name="inner" dirty="1"/></hp:ctrl>
          <hp:t>원본</hp:t><hp:ctrl><hp:fieldEnd beginIDRef="12" fieldid="12"/></hp:ctrl>
          <hp:ctrl><hp:fieldEnd beginIDRef="11" fieldid="11"/></hp:ctrl>
        </hp:run></hp:p>
        <hp:p id="1" paraPrIDRef="0" styleIDRef="0"><hp:run charPrIDRef="0">
          <hp:ctrl><hp:fieldBegin id="13" fieldid="13" type="CLICK_HERE" name="other" dirty="1"/></hp:ctrl>
          <hp:t>대조</hp:t><hp:ctrl><hp:fieldEnd beginIDRef="13" fieldid="13"/></hp:ctrl>
        </hp:run></hp:p></hs:sec>"#;
        let mut core = DocumentCore::new_empty();
        core.create_blank_document_native().unwrap();
        core.document_mut().sections = vec![parse_hwpx_section(xml).unwrap()];
        fs::write(form.0.join("form.hwpx"), core.export_hwpx_native().unwrap()).unwrap();
        form
    }

    fn run(&self, args: &[&str]) -> Output {
        let cli = std::env::var("CARGO_BIN_EXE_rhwp")
            .unwrap_or_else(|_| env!("CARGO_BIN_EXE_rhwp").to_string());
        Command::new(cli)
            .current_dir(&self.0)
            .args(args)
            .output()
            .unwrap()
    }

    fn fill(&self, data: Value, options: &[&str]) -> Output {
        let mut args = vec!["edit", "fill-fields", "form.hwpx", "--data"];
        let body = data.to_string();
        args.extend([body.as_str(), "-o", "out.hwpx", "--json"]);
        args.extend_from_slice(options);
        self.run(&args)
    }
}

#[test]
fn conflicting_requests_never_overwrite_an_existing_output() {
    let form = Form::new("collision");
    let path = form.0.join("out.hwpx");
    fs::write(&path, b"earlier output").unwrap();
    for options in [&[][..], &["--verify"], &["--dry-run"]] {
        let output = form.fill(
            json!({"inner":"first-value","outer":"second-value","other":"independent"}),
            options,
        );
        let error = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(), Some(1), "{error}");
        assert!(
            error.contains("inner") && error.contains("outer"),
            "{error}"
        );
        assert!(!error.contains("other"));
        assert!(!error.contains("first-value") && !error.contains("second-value"));
        assert!(output.stdout.is_empty());
        assert_eq!(fs::read(&path).unwrap(), b"earlier output");
    }
}

#[test]
fn matching_values_and_independent_fields_survive_reopening() {
    let form = Form::new("independent");
    let result = form.fill(
        json!({"inner":"같음","outer":"같음","other[0]":"다름"}),
        &["--verify"],
    );
    assert!(result.status.success(), "{result:?}");
    assert_eq!(
        serde_json::from_slice::<Value>(&result.stdout).unwrap()["filledCount"],
        3
    );
    let output = DocumentCore::from_bytes(&fs::read(form.0.join("out.hwpx")).unwrap()).unwrap();
    let fields = output.collect_all_fields();
    for (name, value) in [("inner", "같음"), ("outer", "같음"), ("other", "다름")] {
        let found = fields
            .iter()
            .find(|f| f.field.field_name() == Some(name))
            .unwrap();
        assert_eq!(found.value, value);
    }
}

#[test]
fn alias_keys_and_failed_batch_rows_use_the_same_check() {
    let form = Form::new("batch");
    let data = "{\"outer\":\"A\",\"outer[0]\":\"B\"}\n{\"outer\":\"C\",\"other\":\"D\"}\n";
    fs::write(form.0.join("rows.ndjson"), data).unwrap();
    let output = form.run(&[
        "batch",
        "fill",
        "--form",
        "form.hwpx",
        "--data",
        "rows.ndjson",
        "--out-dir",
        "out",
        "--json",
    ]);
    let records: Vec<Value> = String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(|s| serde_json::from_str(s).unwrap())
        .collect();
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(records.len(), 2, "{output:?}");
    assert!(records[0]["error"].is_string(), "{records:?}");
    assert!(records[0].get("filledCount").is_none());
    assert_eq!(records[1]["filledCount"], 2);
    assert_eq!(fs::read_dir(form.0.join("out")).unwrap().count(), 1);
}

#[test]
fn space_controls_stored_in_another_form_are_not_conflicts() {
    let form = Form::new("spaces");
    for value in ["가\u{001F}나", "가\u{001E}나", "가\n나", "가\t나", ""] {
        let result = form.fill(json!({"inner": value, "other": "대조"}), &["--dry-run"]);
        assert!(result.status.success(), "{value:?}: {result:?}");
        let conflict = form.fill(json!({"inner": value, "outer": "다른 값"}), &["--dry-run"]);
        assert_eq!(conflict.status.code(), Some(1), "{value:?}: {conflict:?}");
    }
}
