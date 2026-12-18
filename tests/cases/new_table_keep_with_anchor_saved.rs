//! 검사 유형: 관계형. 새로 만든 표에 켠 「개체와 조판부호를 항상 같은 쪽에 놓기」(`keepWithAnchor`)가 HWP·HWPX
//! 저장본에 남는지 본다. 이 속성을 쓰지 않은 표의 저장 바이트가 그대로인지도 함께 본다.
//! 주석 갱신 2026-12-17T21:40:00+09:00. 새 파일.
//! 기대값은 사용자가 설정한 값과 한글문서파일형식 5.0 표 69 의 배치(개체 번호 뒤 INT32 쪽나눔 방지, 설명문
//! 길이 WORD)다. 화면 좌표는 쓰지 않는다.
//!
//! 새 표의 CTRL_HEADER raw 는 쪽나눔 방지 자리가 없는 38바이트라 값이 조용히 버려졌다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::model::table::Table;

/// 개체 번호 뒤에 빈 설명문 길이만 둔, 새 표가 쓰던 배치.
const SHORT_RAW: usize = 38;
/// 쪽나눔 방지 4바이트와 빈 설명문 길이 2바이트까지 있는 표준 배치.
const FULL_RAW: usize = 42;

fn blank() -> DocumentCore {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().expect("빈 문서");
    core
}

fn table(core: &DocumentCore) -> (usize, usize, &Table) {
    for (p, para) in core.document().sections[0].paragraphs.iter().enumerate() {
        for (c, control) in para.controls.iter().enumerate() {
            if let Control::Table(table) = control {
                return (p, c, table);
            }
        }
    }
    panic!("표가 없음");
}

fn set(core: &mut DocumentCore, json: &str) {
    let (p, c, _) = table(core);
    core.set_table_properties_native(0, p, c, json)
        .expect("표 속성");
}

fn keep(core: &DocumentCore) -> bool {
    let (p, c, _) = table(core);
    let json = core.get_table_properties_native(0, p, c).expect("표 속성");
    let value: serde_json::Value = serde_json::from_str(&json).expect("JSON");
    value["keepWithAnchor"].as_bool().expect("keepWithAnchor")
}

fn hwp(core: &DocumentCore) -> DocumentCore {
    DocumentCore::from_bytes(&core.export_hwp_native().expect("HWP 저장")).expect("HWP 열기")
}

fn hwpx(core: &DocumentCore) -> DocumentCore {
    DocumentCore::from_bytes(&core.export_hwpx_native().expect("HWPX 저장")).expect("HWPX 열기")
}

/// 표를 새로 만드는 세 경로와, 짧은 배치로 저장된 파일(`scaffold` 산출)에서 연 표.
/// 파일에서 연 표는 raw 와 IR 이 어긋나면 저장할 때 IR 로 다시 쓰므로 전에도 값이 남았다.
fn new_tables() -> Vec<(&'static str, DocumentCore)> {
    let mut plain = blank();
    plain.create_table_native(0, 0, 0, 2, 2).expect("표");
    let mut inline = blank();
    inline
        .create_table_ex_native(0, 0, 0, 2, 2, true, None, None)
        .expect("글자처럼 취급 표");
    let mut pasted = blank();
    pasted
        .paste_html_native(
            0,
            0,
            0,
            "<table><tr><td>가</td><td>나</td></tr><tr><td>다</td><td>라</td></tr></table>",
        )
        .expect("HTML 붙여넣기");
    let spec = rhwp::scaffold::parse_scaffold_str(
        r#"{"version":"1","blocks":[{"type":"table","rows":[["가","나"],["다","라"]]}]}"#,
    );
    let mut all = vec![
        ("createTable", plain),
        ("createTableEx", inline),
        ("HTML 붙여넣기", pasted),
    ];
    let scaffold = rhwp::scaffold::build_scaffold(&spec.expect("scaffold"));
    let bytes = rhwp::serializer::serialize_document(&scaffold).expect("scaffold 저장");
    all.push((
        "scaffold 저장본",
        DocumentCore::from_bytes(&bytes).expect("scaffold 열기"),
    ));
    all
}

#[test]
fn keep_with_anchor_on_a_new_table_survives_every_save_route() {
    for (name, mut core) in new_tables() {
        assert!(!keep(&core), "{name}: 새 표의 기본값");
        set(&mut core, r#"{"keepWithAnchor":true}"#);
        assert!(keep(&core), "{name}: 설정 직후");
        assert!(keep(&hwp(&core)), "{name}: HWP");
        assert!(keep(&hwp(&hwp(&core))), "{name}: HWP 재저장");
        assert!(keep(&hwpx(&hwpx(&core))), "{name}: HWPX 재저장");
        assert!(keep(&hwpx(&hwp(&core))), "{name}: HWP → HWPX");
        assert!(keep(&hwp(&hwpx(&core))), "{name}: HWPX → HWP");
    }
}

#[test]
fn turning_it_off_again_is_saved_and_other_fields_stay() {
    for (name, mut core) in new_tables() {
        let before = {
            let (_, _, table) = table(&core);
            (
                table.common.width,
                table.common.height,
                table.common.instance_id,
            )
        };
        set(&mut core, r#"{"keepWithAnchor":true}"#);
        // 켠 뒤의 다른 속성 편집이 켠 값과 나머지 필드를 건드리지 않는다.
        set(&mut core, r#"{"outerLeft":500}"#);
        let saved = hwp(&core);
        let (_, _, table_) = table(&saved);
        assert_eq!(
            (
                table_.common.width,
                table_.common.height,
                table_.common.instance_id
            ),
            before,
            "{name}: 크기와 개체 번호"
        );
        assert_eq!(table_.common.margin.left, 500, "{name}: 바깥 여백");
        assert_eq!(table_.common.description, "", "{name}: 설명문");
        assert!(table_.common.raw_extra.is_empty(), "{name}: 남는 바이트");
        assert_eq!(table_.raw_ctrl_data.len(), FULL_RAW, "{name}: 표준 배치");
        assert!(keep(&saved), "{name}: 켠 값");

        let mut reopened = saved;
        set(&mut reopened, r#"{"keepWithAnchor":false}"#);
        assert!(!keep(&hwp(&reopened)), "{name}: 끈 값");
    }
}

/// 이 속성을 켜지 않은 표와, 예전 판이 저장한 짧은 배치를 연 표는 저장 바이트가 그대로다.
#[test]
fn tables_that_never_turn_it_on_keep_their_saved_bytes() {
    for (name, mut core) in new_tables() {
        assert_eq!(table(&core).2.raw_ctrl_data.len(), SHORT_RAW, "{name}");
        let untouched = core.export_hwp_native().expect("HWP 저장");
        set(&mut core, r#"{"keepWithAnchor":false}"#);
        assert_eq!(
            table(&core).2.raw_ctrl_data.len(),
            SHORT_RAW,
            "{name}: 끄기만 한 표"
        );
        assert_eq!(
            core.export_hwp_native().expect("HWP 저장"),
            untouched,
            "{name}: 저장 바이트"
        );

        // 짧은 배치로 저장된 파일을 다시 열어 켜도 남는다.
        let mut reopened = DocumentCore::from_bytes(&untouched).expect("짧은 배치 열기");
        assert_eq!(table(&reopened).2.raw_ctrl_data.len(), SHORT_RAW, "{name}");
        assert!(!keep(&reopened), "{name}: 짧은 배치의 값");
        set(&mut reopened, r#"{"keepWithAnchor":true}"#);
        assert!(keep(&hwp(&reopened)), "{name}: 다시 연 뒤 켠 값");
    }
}
