//! 문서 변경 이벤트 정의
//!
//! 각 Command 메서드가 발행하는 이벤트로, 변경 이력 추적과
//! Batch 모드에서의 이벤트 수집에 사용된다.

/// 문서 변경 이벤트
#[derive(Debug, Clone)]
pub enum DocumentEvent {
    /// 개체 슬롯을 옮긴 뒤 새 소유 주소를 알린다.
    InlineControlMoved {
        source: crate::document_core::inline_control::InlineControlAddress,
        destination: crate::document_core::inline_control::InlineControlAddress,
    },
    /// 개체와 같은 개체를 하나 더 넣은 뒤 사본의 소유 주소를 알린다.
    InlineControlCopied {
        source: crate::document_core::inline_control::InlineControlAddress,
        destination: crate::document_core::inline_control::InlineControlAddress,
    },
    /// Atomic fixed-form fill; paragraph indices are section-local owning roots.
    TemplateFilled {
        section: usize,
        paragraphs: Vec<usize>,
        targets: usize,
    },
    // ── 텍스트 편집 ──
    TextInserted {
        section: usize,
        para: usize,
        offset: usize,
        len: usize,
    },
    TextDeleted {
        section: usize,
        para: usize,
        offset: usize,
        count: usize,
    },
    /// 머리말/꼬리말의 반열린 범위 `[start, end)`를 원자적으로 치환했다.
    ///
    /// `start`/`end`는 변경 전 HF 로컬 좌표이고 `inserted_end`는 변경 후 삽입 범위의
    /// 끝 좌표다. 따라서 collapsed range는 삽입, 같은 inserted end는 삭제, 나머지는
    /// 치환으로 손실 없이 구분할 수 있다 (#6453).
    HeaderFooterTextReplaced {
        section: usize,
        is_header: bool,
        apply_to: u8,
        start_para: usize,
        start_offset: usize,
        end_para: usize,
        end_offset: usize,
        inserted_end_para: usize,
        inserted_end_offset: usize,
    },
    ParagraphSplit {
        section: usize,
        para: usize,
        offset: usize,
    },
    ParagraphMerged {
        section: usize,
        para: usize,
    },
    ParagraphRangesSwapped {
        section: usize,
        first: usize,
        middle: usize,
        end: usize,
    },
    ParagraphRangeTransferred {
        source: usize,
        first: usize,
        end: usize,
        target: usize,
        before: usize,
    },
    ParagraphDeleted {
        section: usize,
        para: usize,
    },
    ParagraphInserted {
        section: usize,
        para: usize,
    },

    /// 텍스트를 보존한 하이퍼링크 메타데이터 변경.
    HyperlinkChanged {
        section: usize,
        para: usize,
        cell_path: Vec<(usize, usize, usize)>,
        field_id: u32,
    },

    // ── 서식 변경 ──
    CharFormatChanged {
        section: usize,
        para: usize,
        start: usize,
        end: usize,
    },
    ParaFormatChanged {
        section: usize,
        para: usize,
    },

    // ── 표 구조 ──
    /// 셀 또는 글상자의 경로로 지정한 내부 표를 삭제했다.
    CellTableDeleted {
        section: usize,
        para: usize,
        cell_path: Vec<(usize, usize, usize)>,
        ctrl: usize,
    },
    TableRowInserted {
        section: usize,
        para: usize,
        ctrl: usize,
    },
    TableRowDeleted {
        section: usize,
        para: usize,
        ctrl: usize,
    },
    TableColumnInserted {
        section: usize,
        para: usize,
        ctrl: usize,
    },
    TableColumnDeleted {
        section: usize,
        para: usize,
        ctrl: usize,
    },
    CellsMerged {
        section: usize,
        para: usize,
        ctrl: usize,
    },
    TableSplit {
        section: usize,
        para: usize,
        ctrl: usize,
    },
    TablesMerged {
        section: usize,
        para: usize,
        ctrl: usize,
    },
    CellSplit {
        section: usize,
        para: usize,
        ctrl: usize,
    },
    CellTextChanged {
        section: usize,
        para: usize,
        ctrl: usize,
        cell: usize,
    },
    TableCellsTransposed {
        section: usize,
        para: usize,
        ctrl: usize,
    },

    // ── 개체 ──
    PictureInserted {
        section: usize,
        para: usize,
    },
    PictureDeleted {
        section: usize,
        para: usize,
        ctrl: usize,
    },
    PictureMoved {
        section: usize,
        para: usize,
        ctrl: usize,
    },
    PictureResized {
        section: usize,
        para: usize,
        ctrl: usize,
    },
    FootnoteDeleted {
        section: usize,
        para: usize,
        ctrl: usize,
    },

    // ── 클립보드/HTML ──
    ContentPasted {
        section: usize,
        para: usize,
    },
    HtmlImported {
        section: usize,
        para: usize,
    },
}

impl DocumentEvent {
    /// 이벤트를 JSON 객체 문자열로 직렬화한다.
    pub fn to_json(&self) -> String {
        match self {
            DocumentEvent::InlineControlMoved { source, destination } => serde_json::json!({"type": "InlineControlMoved", "source": source, "destination": destination}).to_string(),
            DocumentEvent::InlineControlCopied { source, destination } => serde_json::json!({"type": "InlineControlCopied", "source": source, "destination": destination}).to_string(),
            DocumentEvent::HyperlinkChanged {
                section,
                para,
                cell_path,
                field_id,
            } => serde_json::json!({ "type": "HyperlinkChanged", "section": section,
                    "para": para, "cellPath": cell_path, "fieldId": field_id })
            .to_string(),
            DocumentEvent::TemplateFilled {
                section,
                paragraphs,
                targets,
            } => format!(
                r#"{{"type":"TemplateFilled","section":{},"paragraphs":{:?},"targets":{}}}"#,
                section, paragraphs, targets
            ),
            // 텍스트 편집
            DocumentEvent::TextInserted {
                section,
                para,
                offset,
                len,
            } => format!(
                r#"{{"type":"TextInserted","section":{},"para":{},"offset":{},"len":{}}}"#,
                section, para, offset, len
            ),
            DocumentEvent::TextDeleted {
                section,
                para,
                offset,
                count,
            } => format!(
                r#"{{"type":"TextDeleted","section":{},"para":{},"offset":{},"count":{}}}"#,
                section, para, offset, count
            ),
            DocumentEvent::HeaderFooterTextReplaced {
                section,
                is_header,
                apply_to,
                start_para,
                start_offset,
                end_para,
                end_offset,
                inserted_end_para,
                inserted_end_offset,
            } => format!(
                r#"{{"type":"HeaderFooterTextReplaced","section":{},"isHeader":{},"applyTo":{},"start":{{"para":{},"offset":{}}},"end":{{"para":{},"offset":{}}},"insertedEnd":{{"para":{},"offset":{}}}}}"#,
                section,
                is_header,
                apply_to,
                start_para,
                start_offset,
                end_para,
                end_offset,
                inserted_end_para,
                inserted_end_offset
            ),
            DocumentEvent::ParagraphSplit {
                section,
                para,
                offset,
            } => format!(
                r#"{{"type":"ParagraphSplit","section":{},"para":{},"offset":{}}}"#,
                section, para, offset
            ),
            DocumentEvent::ParagraphMerged { section, para } => format!(
                r#"{{"type":"ParagraphMerged","section":{},"para":{}}}"#,
                section, para
            ),
            DocumentEvent::ParagraphRangesSwapped {section, first, middle, end} => format!(
                r#"{{"type":"ParagraphRangesSwapped","section":{section},"first":{first},"middle":{middle},"end":{end}}}"#
            ),
            DocumentEvent::ParagraphRangeTransferred { source, first, end, target, before } => format!(
                r#"{{"type":"ParagraphRangeTransferred","source":{source},"first":{first},"end":{end},"target":{target},"before":{before}}}"#
            ),
            DocumentEvent::ParagraphDeleted { section, para } => format!(
                r#"{{"type":"ParagraphDeleted","section":{},"para":{}}}"#,
                section, para
            ),
            DocumentEvent::ParagraphInserted { section, para } => format!(
                r#"{{"type":"ParagraphInserted","section":{},"para":{}}}"#,
                section, para
            ),

            // 서식 변경
            DocumentEvent::CharFormatChanged {
                section,
                para,
                start,
                end,
            } => format!(
                r#"{{"type":"CharFormatChanged","section":{},"para":{},"start":{},"end":{}}}"#,
                section, para, start, end
            ),
            DocumentEvent::ParaFormatChanged { section, para } => format!(
                r#"{{"type":"ParaFormatChanged","section":{},"para":{}}}"#,
                section, para
            ),

            // 표 구조
            DocumentEvent::CellTableDeleted {
                section,
                para,
                cell_path,
                ctrl,
            } => serde_json::json!({
                "type": "CellTableDeleted",
                "section": section,
                "para": para,
                "cellPath": cell_path.iter().map(|&(control, cell, paragraph)| {
                    serde_json::json!({
                        "controlIndex": control,
                        "cellIndex": cell,
                        "cellParaIndex": paragraph,
                    })
                }).collect::<Vec<_>>(),
                "innerControlIndex": ctrl,
            })
            .to_string(),
            DocumentEvent::TableRowInserted {
                section,
                para,
                ctrl,
            } => format!(
                r#"{{"type":"TableRowInserted","section":{},"para":{},"ctrl":{}}}"#,
                section, para, ctrl
            ),
            DocumentEvent::TableRowDeleted {
                section,
                para,
                ctrl,
            } => format!(
                r#"{{"type":"TableRowDeleted","section":{},"para":{},"ctrl":{}}}"#,
                section, para, ctrl
            ),
            DocumentEvent::TableColumnInserted {
                section,
                para,
                ctrl,
            } => format!(
                r#"{{"type":"TableColumnInserted","section":{},"para":{},"ctrl":{}}}"#,
                section, para, ctrl
            ),
            DocumentEvent::TableColumnDeleted {
                section,
                para,
                ctrl,
            } => format!(
                r#"{{"type":"TableColumnDeleted","section":{},"para":{},"ctrl":{}}}"#,
                section, para, ctrl
            ),
            DocumentEvent::CellsMerged {
                section,
                para,
                ctrl,
            } => format!(
                r#"{{"type":"CellsMerged","section":{},"para":{},"ctrl":{}}}"#,
                section, para, ctrl
            ),
            DocumentEvent::TableSplit {
                section,
                para,
                ctrl,
            } => format!(
                r#"{{"type":"TableSplit","section":{},"para":{},"ctrl":{}}}"#,
                section, para, ctrl
            ),
            DocumentEvent::TablesMerged {
                section,
                para,
                ctrl,
            } => format!(
                r#"{{"type":"TablesMerged","section":{},"para":{},"ctrl":{}}}"#,
                section, para, ctrl
            ),
            DocumentEvent::CellSplit {
                section,
                para,
                ctrl,
            } => format!(
                r#"{{"type":"CellSplit","section":{},"para":{},"ctrl":{}}}"#,
                section, para, ctrl
            ),
            DocumentEvent::CellTextChanged {
                section,
                para,
                ctrl,
                cell,
            } => format!(
                r#"{{"type":"CellTextChanged","section":{},"para":{},"ctrl":{},"cell":{}}}"#,
                section, para, ctrl, cell
            ),
            DocumentEvent::TableCellsTransposed {
                section,
                para,
                ctrl,
            } => format!(
                r#"{{"type":"TableCellsTransposed","section":{},"para":{},"ctrl":{}}}"#,
                section, para, ctrl
            ),

            // 개체
            DocumentEvent::PictureInserted { section, para } => format!(
                r#"{{"type":"PictureInserted","section":{},"para":{}}}"#,
                section, para
            ),
            DocumentEvent::PictureDeleted {
                section,
                para,
                ctrl,
            } => format!(
                r#"{{"type":"PictureDeleted","section":{},"para":{},"ctrl":{}}}"#,
                section, para, ctrl
            ),
            DocumentEvent::PictureMoved {
                section,
                para,
                ctrl,
            } => format!(
                r#"{{"type":"PictureMoved","section":{},"para":{},"ctrl":{}}}"#,
                section, para, ctrl
            ),
            DocumentEvent::PictureResized {
                section,
                para,
                ctrl,
            } => format!(
                r#"{{"type":"PictureResized","section":{},"para":{},"ctrl":{}}}"#,
                section, para, ctrl
            ),
            DocumentEvent::FootnoteDeleted {
                section,
                para,
                ctrl,
            } => format!(
                r#"{{"type":"FootnoteDeleted","section":{},"para":{},"ctrl":{}}}"#,
                section, para, ctrl
            ),

            // 클립보드/HTML
            DocumentEvent::ContentPasted { section, para } => format!(
                r#"{{"type":"ContentPasted","section":{},"para":{}}}"#,
                section, para
            ),
            DocumentEvent::HtmlImported { section, para } => format!(
                r#"{{"type":"HtmlImported","section":{},"para":{}}}"#,
                section, para
            ),
        }
    }
}

/// 이벤트 로그를 JSON 배열로 직렬화한다.
pub fn serialize_event_log(events: &[DocumentEvent]) -> String {
    if events.is_empty() {
        return r#"{"ok":true,"events":[]}"#.to_string();
    }
    let items: Vec<String> = events.iter().map(|e| e.to_json()).collect();
    format!(r#"{{"ok":true,"events":[{}]}}"#, items.join(","))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_text_inserted_to_json() {
        let event = DocumentEvent::TextInserted {
            section: 0,
            para: 1,
            offset: 5,
            len: 3,
        };
        let json = event.to_json();
        assert!(json.contains(r#""type":"TextInserted""#));
        assert!(json.contains(r#""section":0"#));
        assert!(json.contains(r#""para":1"#));
        assert!(json.contains(r#""offset":5"#));
        assert!(json.contains(r#""len":3"#));
    }

    #[test]
    fn test_serialize_event_log_empty() {
        let result = serialize_event_log(&[]);
        assert_eq!(result, r#"{"ok":true,"events":[]}"#);
    }

    #[test]
    fn test_serialize_event_log_multiple() {
        let events = vec![
            DocumentEvent::TextInserted {
                section: 0,
                para: 0,
                offset: 0,
                len: 5,
            },
            DocumentEvent::TextDeleted {
                section: 0,
                para: 0,
                offset: 3,
                count: 2,
            },
        ];
        let result = serialize_event_log(&events);
        assert!(result.contains(r#""events":["#));
        assert!(result.contains(r#""type":"TextInserted""#));
        assert!(result.contains(r#""type":"TextDeleted""#));
    }
}
