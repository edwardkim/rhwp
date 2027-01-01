use super::HwpDocument;
use crate::document_core::queries::object_description::DescribedObjectAddress;
use wasm_bindgen::prelude::*;

fn address(json: &str) -> Result<DescribedObjectAddress, JsValue> {
    if json.len() > 4096 {
        return Err(JsValue::from_str(
            "OBJECT_DESCRIPTION_INVALID: address is too long",
        ));
    }
    serde_json::from_str(json)
        .map_err(|error| JsValue::from_str(&format!("OBJECT_DESCRIPTION_INVALID: {error}")))
}

/// 설명을 적을 때 보여 줄 그림.
#[wasm_bindgen]
pub struct ObjectPreview {
    mime: &'static str,
    bytes: Vec<u8>,
}

#[wasm_bindgen]
impl ObjectPreview {
    #[wasm_bindgen(getter)]
    pub fn mime(&self) -> String {
        self.mime.to_owned()
    }
    #[wasm_bindgen(js_name = takeBytes)]
    pub fn take_bytes(&mut self) -> Vec<u8> {
        std::mem::take(&mut self.bytes)
    }
}

#[wasm_bindgen]
impl HwpDocument {
    /// 문서의 그림·차트·OLE·그림 묶음 `[{address, kind, page, description?}]`를 문서 순서로 반환한다.
    #[wasm_bindgen(js_name = getDescribedObjects)]
    pub fn get_described_objects(&self) -> Result<String, JsValue> {
        let objects = self
            .core
            .described_objects_native()
            .map_err(JsValue::from)?;
        serde_json::to_string(&objects).map_err(|error| JsValue::from_str(&error.to_string()))
    }
    /// 개체의 설명을 바꾼다. 빈 글은 설명을 지운다. 바뀌었는지 반환한다.
    #[wasm_bindgen(js_name = setObjectDescription)]
    pub fn set_object_description(
        &mut self,
        address_json: &str,
        text: &str,
    ) -> Result<bool, JsValue> {
        self.core
            .set_object_description_native(&address(address_json)?, text)
            .map_err(JsValue::from)
    }
    /// 브라우저가 그릴 수 있는 그림. 미리 볼 수 없는 개체면 `undefined`다.
    #[wasm_bindgen(js_name = getObjectPreview)]
    pub fn get_object_preview(&self, address_json: &str) -> Result<Option<ObjectPreview>, JsValue> {
        Ok(self
            .core
            .described_object_preview_native(&address(address_json)?)
            .map(|(mime, bytes)| ObjectPreview { mime, bytes }))
    }
}
