//! 문서 원본과 그 정규화 사본이 소유한 문단·표·칸의 주소 범위.
//!
//! 주소를 키로 쓰는 조판 메모는 그 주소의 개체가 조판 범위 동안 살아 있어야 맞다.
//! 배치와 측정은 칸·문단·표를 복제해 문단 범위를 자르거나 줄 좌표를 투영하고, 그
//! 복제본은 쓰고 나면 해제되어 같은 주소를 다음 복제본이 받는다. 해제된 복제본의
//! 주소로 남긴 값은 다른 개체의 값으로 읽힌다. 메모는 이 범위 안의 주소만 키로 받는다.

use crate::model::control::Control;
use crate::model::document::Document;
use crate::model::identity::walk::{walk_ref, RefNode};
use crate::model::paragraph::Paragraph;
use crate::model::table::Table;

/// 시작 주소로 정렬한 `[시작, 끝)` 범위. 살아 있는 개체의 범위라 서로 겹치지 않는다.
#[derive(Clone, Debug, Default)]
pub(crate) struct SourceMemory {
    ranges: Vec<(usize, usize)>,
}

fn slice_range<T>(values: &[T]) -> (usize, usize) {
    let start = values.as_ptr() as usize;
    (start, start + std::mem::size_of_val(values))
}

fn collect_table<S: crate::storage::Storage>(
    table: &Table,
    ranges: &mut Vec<(usize, usize)>,
    storage: &S,
) -> Result<(), S::Error> {
    let start = table as *const Table as usize;
    storage.push(ranges, (start, start + std::mem::size_of::<Table>()))?;
    if !table.cells.is_empty() {
        storage.push(ranges, slice_range(&table.cells))?;
    }
    Ok(())
}

fn collect<S: crate::storage::Storage>(
    paragraphs: &[Paragraph],
    ranges: &mut Vec<(usize, usize)>,
    storage: &S,
) -> Result<(), S::Error> {
    walk_ref(paragraphs, storage, |node| match node {
        RefNode::Paragraphs(paragraphs) if !paragraphs.is_empty() => {
            storage.push(ranges, slice_range(paragraphs))
        }
        RefNode::Control(Control::Table(table)) => collect_table(table, ranges, storage),
        _ => Ok(()),
    })
}

impl SourceMemory {
    pub(crate) fn collect_with_storage<'a, S: crate::storage::Storage>(
        document: &'a Document,
        rendered_sections: impl Iterator<Item = &'a [Paragraph]>,
        storage: &S,
    ) -> Result<Self, S::Error> {
        let mut ranges = Vec::new();
        let source = document.sections.iter().flat_map(|section| {
            std::iter::once(section.paragraphs.as_slice()).chain(
                section
                    .section_def
                    .master_pages
                    .iter()
                    .map(|master| master.paragraphs.as_slice()),
            )
        });
        for paragraphs in source.chain(rendered_sections) {
            collect(paragraphs, &mut ranges, storage)?;
        }
        ranges.sort_unstable();
        Ok(Self { ranges })
    }

    /// 이 개체가 원본 또는 정규화 사본 안에 놓여 있는지.
    pub(crate) fn owns<T>(&self, value: &T) -> bool {
        self.owns_address(value as *const T as usize)
    }

    pub(crate) fn owns_address(&self, address: usize) -> bool {
        let after = self.ranges.partition_point(|range| range.0 <= address);
        after > 0 && address < self.ranges[after - 1].1
    }
}
