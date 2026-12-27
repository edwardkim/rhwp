//! HWP 5 문단 헤더의 개수 필드는 각각 u16이다.
//! 본문과 중첩 문단, 메모 꼬리 목록은 모두 같은 구역 레코드로 모인다.
//! 모델을 재순회하면 생략한 캐시 줄을 세거나 형광펜 태그를 두 번 만들게 된다.

use super::SerializeError;
use crate::model::{document::Section, paragraph::Paragraph};
use crate::parser::{record::Record, tags};
use crate::serializer::body_text::{prepare_section, SectionData};
use crate::serializer::record_writer::try_write_records;
use crate::storage::Storage;

/// 실제로 내보낼 목록만 검사하고, 개수가 잘린 헤더는 CFB에 싣지 않는다.
pub(super) fn serialize_section<S: Storage>(
    section: &Section,
    version: u32,
    memos: &[(u32, &[Paragraph])],
    storage: &S,
) -> Result<Vec<u8>, SerializeError>
where
    S::Error: std::fmt::Display,
{
    let storage_error = |error: S::Error| SerializeError::CfbError(error.to_string());
    match prepare_section(section, Some(version), Some(memos), storage).map_err(storage_error)? {
        SectionData::Preserved(bytes) => Ok(bytes),
        SectionData::Rebuilt(records) => {
            validate_paragraph_counts(&records)?;
            try_write_records(&records, storage).map_err(storage_error)
        }
    }
}

fn validate_paragraph_counts(records: &[Record]) -> Result<(), SerializeError> {
    for record in records {
        // HWP 5의 글자 모양 위치·범위 태그·줄 정보 항목은 각각 8·12·36바이트다.
        let (name, item_size) = match record.tag_id {
            tags::HWPTAG_PARA_CHAR_SHAPE => ("char_shapes", 8),
            tags::HWPTAG_PARA_RANGE_TAG => ("range_tags", 12),
            tags::HWPTAG_PARA_LINE_SEG => ("line_segs", 36),
            _ => continue,
        };
        let count = record.data.len() / item_size;
        if count > usize::from(u16::MAX) {
            return Err(SerializeError::UnsupportedInput(format!(
                "paragraph {name} count {count} exceeds HWP u16 limit {}",
                u16::MAX
            )));
        }
    }
    Ok(())
}
