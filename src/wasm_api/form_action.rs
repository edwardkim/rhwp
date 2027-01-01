use super::HwpDocument;
use crate::document_core::queries::form_action::FormAddress;
use crate::document_core::queries::form_control::{FormControlChange, MAX_FORM_TEXT_BYTES};
use wasm_bindgen::prelude::*;

fn parse<T: serde::de::DeserializeOwned>(json: &str, limit: usize) -> Result<T, JsValue> {
    if json.len() > limit {
        return Err(JsValue::from_str("FORM_CONTROL_INVALID: input is too long"));
    }
    serde_json::from_str(json)
        .map_err(|error| JsValue::from_str(&format!("FORM_CONTROL_INVALID: {error}")))
}

fn to_json(value: &impl serde::Serialize) -> Result<String, JsValue> {
    serde_json::to_string(value).map_err(|error| JsValue::from_str(&error.to_string()))
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct FormControlValue {
    address: FormAddress,
    change: FormControlChange,
}

#[wasm_bindgen]
impl HwpDocument {
    /// 문서의 양식 개체 `[{address, type, charOffset, enabled, tabStop}]`를 읽는 순서로 반환한다.
    #[wasm_bindgen(js_name = getFormControls)]
    pub fn get_form_controls(&self) -> Result<String, JsValue> {
        to_json(&self.core.form_controls_native().map_err(JsValue::from)?)
    }
    /// 사용 중지·읽기 전용과 종류를 확인하고 양식 값을 바꾼다.
    ///
    /// `change`는 `{"value":1}` 또는 `{"text":"입력"}`이다. 함께 해제된 라디오 단추를 포함해
    /// 바뀐 값 `[{address, before, after}]`를 반환한다.
    #[wasm_bindgen(js_name = setFormControl)]
    pub fn set_form_control(
        &mut self,
        address_json: &str,
        change_json: &str,
    ) -> Result<String, JsValue> {
        let address: FormAddress = parse(address_json, 4096)?;
        // 제어 문자는 JSON에서 여섯 글자까지 늘어난다.
        let change: FormControlChange = parse(change_json, 6 * MAX_FORM_TEXT_BYTES + 64)?;
        let deltas = self
            .core
            .plan_form_control_native(&address, &change)
            .map_err(JsValue::from)?;
        self.core
            .apply_form_control_values_native(
                deltas.iter().map(|delta| (&delta.address, &delta.after)),
            )
            .map_err(JsValue::from)?;
        to_json(&deltas)
    }
    /// `setFormControl`이 돌려준 앞뒤 값 `[{address, change}]`를 그대로 적용한다.
    #[wasm_bindgen(js_name = applyFormControlValues)]
    pub fn apply_form_control_values(&mut self, values_json: &str) -> Result<(), JsValue> {
        let values: Vec<FormControlValue> = parse(values_json, 1 << 20)?;
        self.core
            .apply_form_control_values_native(
                values.iter().map(|value| (&value.address, &value.change)),
            )
            .map_err(JsValue::from)
    }
    #[wasm_bindgen(js_name = getFormActionContext)]
    pub fn get_form_action_context(&self, address_json: &str) -> Result<String, JsValue> {
        if address_json.len() > 4096 {
            return Err(JsValue::from_str("FORM_ACTION_INVALID"));
        }
        let address: FormAddress = serde_json::from_str(address_json)
            .map_err(|_| JsValue::from_str("FORM_ACTION_INVALID"))?;
        self.core
            .form_action_context_native(&address)
            .map_err(|e| JsValue::from_str(&e.to_string()))
    }
    #[wasm_bindgen(js_name = applyFormActionUpdates)]
    pub fn apply_form_action_updates(&mut self, updates_json: &str) -> Result<(), JsValue> {
        self.core
            .apply_form_action_updates_native(updates_json)
            .map_err(|e| JsValue::from_str(&e.to_string()))
    }
}
