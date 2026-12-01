//! 고정형 — 공개 양식 표본의 첫 버튼을 1행 2열 표에 복사해 API 주소와 저장 계약을 검증한다.

use rhwp::wasm_api::HwpDocument;
use serde_json::{json, Value};
#[cfg(target_arch = "wasm32")]
use wasm_bindgen_test::wasm_bindgen_test;

fn decode(raw: String) -> Value {
    serde_json::from_str(&raw).unwrap()
}

fn index(value: &Value, key: &str) -> u32 {
    value[key].as_u64().unwrap().try_into().unwrap()
}

fn save(doc: &HwpDocument, hwpx: bool) -> Vec<u8> {
    if hwpx {
        doc.export_hwpx().unwrap()
    } else {
        doc.export_hwp().unwrap()
    }
}

fn caption(bytes: &[u8], table_para: u32, table_ci: u32, cell_idx: u32) -> String {
    let mut doc = HwpDocument::from_bytes(bytes).unwrap();
    let path = json!([{"controlIndex": table_ci, "cellIndex": cell_idx, "cellParaIndex": 0}]);
    doc.copy_control(0, table_para, &path.to_string(), 0)
        .unwrap();
    let pasted = decode(doc.paste_control(0, 0, 0).unwrap());
    let value = decode(
        doc.get_form_value(0, index(&pasted, "paraIdx"), index(&pasted, "controlIdx"))
            .unwrap(),
    );
    value["caption"].as_str().unwrap().to_owned()
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test)]
#[cfg_attr(not(target_arch = "wasm32"), test)]
fn cell_form_options_write_only_the_specified_cell() {
    let mut source = HwpDocument::from_bytes(include_bytes!("../../samples/form-02.hwp")).unwrap();
    let controls = decode(source.get_controls());
    let button = controls
        .as_array()
        .unwrap()
        .iter()
        .find(|entry| entry["ctrlId"] == "form")
        .unwrap();
    let para = index(button, "para");
    source
        .copy_control(0, para, "[]", index(button, "controlIndex"))
        .unwrap();
    let table = decode(source.create_table(0, para, 0, 1, 2).unwrap());
    let table_para = index(&table, "paraIdx");
    let table_ci = index(&table, "controlIdx");
    for (cell_idx, text) in [(0, "LEFT"), (1, "RIGHT")] {
        assert_eq!(
            decode(
                source
                    .paste_internal_in_cell(0, table_para, table_ci, cell_idx, 0, 0)
                    .unwrap()
            )["ok"],
            true
        );
        source
            .set_form_value_in_cell(
                0,
                table_para,
                table_ci,
                cell_idx,
                0,
                0,
                &json!({"caption": text}).to_string(),
            )
            .unwrap();
    }

    let options = json!({
        "sec": 0, "tablePara": table_para, "tableCi": table_ci, "cellIdx": 1,
        "cellPara": 0, "formCi": 0, "value": {"caption": "NEW"}
    });
    for hwpx in [false, true] {
        let original = save(&source, hwpx);
        let mut doc = HwpDocument::from_bytes(&original).unwrap();
        #[cfg(target_arch = "wasm32")]
        {
            let mut invalid = vec![json!(null), json!([])];
            for key in [
                "sec",
                "tablePara",
                "tableCi",
                "cellIdx",
                "cellPara",
                "formCi",
                "value",
            ] {
                let mut missing = options.clone();
                missing.as_object_mut().unwrap().remove(key);
                invalid.push(missing);
            }
            for invalid_cell in [
                json!("1"),
                json!(-1),
                json!(1.5),
                json!(4294967296_u64),
                json!(null),
            ] {
                let mut wrong = options.clone();
                wrong["cellIdx"] = invalid_cell;
                invalid.push(wrong);
            }
            let mut wrong = options.clone();
            wrong["value"] = json!([]);
            invalid.push(wrong);
            for wrong in invalid {
                assert!(
                    doc.set_form_value_in_cell_ex(&wrong.to_string()).is_err(),
                    "{wrong}"
                );
                let unchanged = save(&doc, hwpx);
                assert_eq!(caption(&unchanged, table_para, table_ci, 0), "LEFT");
                assert_eq!(caption(&unchanged, table_para, table_ci, 1), "RIGHT");
            }
        }
        assert_eq!(
            decode(doc.set_form_value_in_cell_ex(&options.to_string()).unwrap())["ok"],
            true
        );
        let edited = save(&doc, hwpx);
        assert_eq!(caption(&edited, table_para, table_ci, 0), "LEFT");
        assert_eq!(caption(&edited, table_para, table_ci, 1), "NEW");
    }
}
