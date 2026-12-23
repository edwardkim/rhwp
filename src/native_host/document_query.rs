//! 앱 화면이 명령을 보이거나 창을 채울 때 읽는 문서 정보.
//!
//! 문서를 바꾸지 않는다. 결과는 물음마다 정한 JSON 하나다.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::document_core::native_interaction::NativeTextPosition;

use super::editable_object::NativeObjectAddress;
use super::{NativeDocumentSession, NativeHostError};

/// 한 번에 돌려주는 결과의 한도.
pub const MAX_DOCUMENT_QUERY_BYTES: usize = 2 * 1024 * 1024;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum NativeDocumentQuery {
    /// 그 쪽에 적용되는 머리말(꼬리말)의 구역·적용 쪽과 영역.
    HeaderFooter {
        page: u32,
        is_header: bool,
    },
    /// 그 쪽에서 감추는 것.
    PageHide {
        page: u32,
    },
    /// 앞이나 뒤에서 머리말(꼬리말)을 그린 가장 가까운 쪽.
    HeaderFooterNeighbor {
        page: u32,
        is_header: bool,
        forward: bool,
    },
    /// 그 자리에 붙은 주석 번호.
    NoteAt {
        position: NativeTextPosition,
    },
    /// 그 자리의 링크.
    LinkAt {
        position: NativeTextPosition,
    },
    /// 문서의 모든 책갈피.
    Bookmarks {},
    /// 그 자리의 누름틀.
    FieldAt {
        position: NativeTextPosition,
    },
    /// 문서의 모든 누름틀과 채운 값.
    Fields {},
    /// 문서의 모든 메모.
    Memos {},
    MemoShape {
        section: u32,
    },
    SectionSettings {
        section: u32,
    },
    NoteShape {
        section: u32,
        endnote: bool,
    },
    /// 문서의 모든 스타일.
    Styles {},
    /// 스타일의 글자 모양과 문단 모양.
    StyleShape {
        id: u8,
    },
    /// 문서에 정의된 번호 모양과 글머리표 모양.
    ListDefinitions {},
    /// 그 셀에 든 계산식. 없으면 null이다.
    CellFormula {
        position: NativeTextPosition,
    },
    /// 그 셀에 계산식을 넣었을 때의 결과.
    FormulaPreview {
        position: NativeTextPosition,
        formula: String,
        format: String,
    },
    /// 그 개체에 쓸 수 있는 명령과 캡션.
    ObjectState {
        object: NativeObjectAddress,
    },
    /// 차트의 항목·계열과 값.
    ChartData {
        object: NativeObjectAddress,
    },
}

impl NativeDocumentSession {
    pub fn document_query(
        &self,
        revision: u64,
        query: NativeDocumentQuery,
    ) -> Result<String, NativeHostError> {
        use NativeDocumentQuery as Query;
        let value: Value = match query {
            Query::HeaderFooter { page, is_header } => {
                encode(&self.header_footer(revision, page, is_header)?)?
            }
            Query::PageHide { page } => encode(&self.page_hide(revision, page)?)?,
            Query::HeaderFooterNeighbor {
                page,
                is_header,
                forward,
            } => json!({
                "page": self.header_footer_neighbor(revision, page, is_header, forward)?
            }),
            Query::NoteAt { position } => json!({ "note": self.note_at(revision, &position)? }),
            Query::LinkAt { position } => json!({ "link": self.link_at(revision, &position)? }),
            Query::Bookmarks {} => json!({ "bookmarks": self.bookmarks(revision)? }),
            Query::FieldAt { position } => json!({ "field": self.field_at(revision, &position)? }),
            Query::Fields {} => json!({ "fields": self.fields(revision)? }),
            Query::Memos {} => json!({ "memos": self.memos(revision)? }),
            Query::MemoShape { section } => encode(&self.memo_shape(revision, section)?)?,
            Query::SectionSettings { section } => {
                Value::Object(self.section_settings(revision, section)?)
            }
            Query::NoteShape { section, endnote } => {
                Value::Object(self.note_shape(revision, section, endnote)?)
            }
            Query::Styles {} => json!({ "styles": self.styles(revision)? }),
            Query::StyleShape { id } => encode(&self.style_shape(revision, id)?)?,
            Query::ListDefinitions {} => json!({
                "numberings": self.numberings(revision)?,
                "bullets": self.bullets(revision)?,
            }),
            Query::CellFormula { position } => {
                json!({ "formula": self.cell_formula(revision, &position)? })
            }
            Query::FormulaPreview {
                position,
                formula,
                format,
            } => encode(&self.formula_preview(revision, &position, &formula, &format)?)?,
            Query::ObjectState { object } => encode(&self.object_state(revision, object)?)?,
            Query::ChartData { object } => self.chart_data(revision, object)?,
        };
        let result = value.to_string();
        if result.len() > MAX_DOCUMENT_QUERY_BYTES {
            return Err(NativeHostError::LimitExceeded(
                "the document query result is too large".into(),
            ));
        }
        Ok(result)
    }
}

fn encode(value: &impl Serialize) -> Result<Value, NativeHostError> {
    serde_json::to_value(value).map_err(|error| NativeHostError::InvalidArgument(error.to_string()))
}
