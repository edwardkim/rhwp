//! 저장할 때 내용이 넘친 표의 높이(sz)를 실제 행 높이 합으로 적는다.
//!
//! 한컴은 칸 높이(cellSz)는 선언값 그대로 두고 표 높이만 키워 저장한다. 다시 열 때 행 높이는
//! 내용으로 다시 재므로, 넘친 행만 커지고 다른 행은 선언 높이를 지킨다.
//!
//! 새로 만든 표의 높이는 만들 때 글자 크기로 어림한 값이다. 글자가 작아지면 실제 행보다 커지므로
//! 이 표만 줄어든 높이도 적는다.
use crate::document_core::DocumentCore;
use crate::model::control::Control;
use crate::model::document::Document;
use crate::model::paragraph::Paragraph;
use crate::model::table::Table;
use crate::renderer::float_placement::is_new_table_laid_out_by_rows;
use crate::renderer::height_measurer::{HeightMeasurer, MeasuredTable};
use crate::renderer::px_to_hwpunit;

fn content_height(measured: &MeasuredTable, dpi: f64) -> u32 {
    let rows = measured.cumulative_heights.last().copied().unwrap_or(0.0);
    px_to_hwpunit(rows, dpi).max(0) as u32
}

fn grown(declared: u32, content: u32) -> Option<u32> {
    (content > declared).then_some(content)
}

/// 저장할 표 높이. 고칠 것이 없으면 `None`.
///
/// 화면이 표 높이를 행의 최소값으로 쓰지 않는 새 표는 행 합을 그대로 적는다. 채운 칸의 줄이
/// HWPX에 실려(#10348) 다시 열 때는 표 높이를 행에 나눠 주므로, 어림값이 남으면 행이 늘어나
/// 쪽 밖으로 나간다. 파일에서 읽은 표의 높이는 한컴 조판값이므로 줄이지 않는다.
fn saved_height(table: &Table, content: u32) -> Option<u32> {
    let declared = table.common.height;
    if is_new_table_laid_out_by_rows(table) {
        // 누적 행 높이는 행 사이의 간격까지만 담는다. 표 외곽에는 첫 행 위와
        // 마지막 행 아래의 간격도 포함한다(측정의 declared_table_body_height).
        let height = content.saturating_add_signed(table.outer_cell_spacing_hu());
        // 화소에서 HWPUNIT으로 되돌리며 1이 모자란 경우는 그대로 둔다.
        return (height > declared || height.saturating_add(1) < declared).then_some(height);
    }
    grown(declared, content)
}

impl DocumentCore {
    /// 지금 문서의 조판 정책으로 표 하나의 행 높이를 재는 측정기.
    pub(crate) fn table_content_measurer(&self) -> HeightMeasurer {
        let profile = self.effective_layout_profile();
        HeightMeasurer::new(self.dpi)
            .with_hwp3_variant(profile.hwp3_layout())
            .with_stored_geometry_policy(profile.stored_geometry_policy())
            .with_native_hwp5(profile.hwp5_stored_pagination_layout())
            .with_hwpx_stored_layout(profile.hwpx_stored_layout())
            .with_hwp5_origin_hwpx(profile.hwp5_origin_hwpx())
            .with_session_edited(profile.session_edited())
            .with_render_normalization(std::sync::Arc::clone(&self.render_normalization.overlay))
    }

    /// `measurer`로 잰 `table`의 행 높이 합(HWPUNIT).
    pub(crate) fn table_content_height(&self, measurer: &HeightMeasurer, table: &Table) -> i64 {
        let measured = measurer.measure_table(table, 0, 0, &self.styles);
        i64::from(content_height(&measured, self.dpi))
    }

    pub(super) fn grown_table_heights(&self) -> Vec<Option<u32>> {
        match self.grown_table_heights_with_storage(&crate::storage::Unbounded) {
            Ok(value) => value,
            Err(never) => match never {},
        }
    }

    /// 본문은 현재 측정 결과를 재사용한다. 자식 표도 같은 정책으로 재며, 편집한
    /// 내용이 없는 표의 원본 높이를 다시 쓰지 않는다. 셀의 선언 높이는 보존한다.
    pub(super) fn grown_table_heights_with_storage<S: crate::storage::Storage>(
        &self,
        storage: &S,
    ) -> Result<Vec<Option<u32>>, S::Error> {
        let mut out = storage.vec(0)?;
        let profile = self.effective_layout_profile();
        let measurer = self.table_content_measurer();
        for (section_idx, section) in self.document.sections.iter().enumerate() {
            for (para_idx, paragraph) in section.paragraphs.iter().enumerate() {
                for (control_idx, control) in paragraph.controls.iter().enumerate() {
                    let Control::Table(table) = control else {
                        continue;
                    };
                    let content = self
                        .measured_tables
                        .get(section_idx)
                        .and_then(|tables| {
                            tables.iter().find(|m| {
                                m.para_index == para_idx && m.control_index == control_idx
                            })
                        })
                        .filter(|_| {
                            // 새 표는 글을 넣지 않아도 높이가 어림값이다.
                            table.has_edited_cell_text()
                                || is_new_table_laid_out_by_rows(table)
                                || self.table_text_reflowed_path_exists(
                                    section_idx,
                                    para_idx,
                                    control_idx,
                                )
                        })
                        .map(|measured| {
                            // 같은 저장 host의 수직 프레임이 유지된 편집은 화면이
                            // 수용한 닫힌 끝 행을 저장한다. 원시 셀 최소높이의 합으로
                            // 그 여유를 다시 늘리지 않는다. 실제 줄 재배치는 기존 성장
                            // 경로가 소유하며, 내용 하한·span·되감김은 공통 helper가 검증한다.
                            let closed = if profile.hwp5_stored_pagination_layout()
                                && !self.table_text_reflowed_path_exists(section_idx, para_idx, control_idx)
                                && crate::renderer::float_placement::stored_inline_host_has_separate_float_frame(paragraph, table)
                            {
                                crate::renderer::height_measurer::fit_measured_table_declared_tail_to_declared_height_with_storage(
                                    measured, table, self.dpi, storage,
                                )?
                            } else {
                                None
                            };
                            Ok::<u32, S::Error>(content_height(closed.as_ref().unwrap_or(measured), self.dpi))
                        })
                        .transpose()?;
                    storage.push(
                        &mut out,
                        content.and_then(|value| saved_height(table, value)),
                    )?;
                    self.push_nested_grown_heights_with_storage(
                        &table.cells,
                        &measurer,
                        &mut out,
                        storage,
                    )?;
                }
            }
        }
        Ok(out)
    }

    fn push_nested_grown_heights_with_storage<S: crate::storage::Storage>(
        &self,
        cells: &[crate::model::table::Cell],
        measurer: &HeightMeasurer,
        out: &mut Vec<Option<u32>>,
        storage: &S,
    ) -> Result<(), S::Error> {
        // 형제 표의 원본 순서와 apply 순서를 보존하는 깊이 우선 순회다.
        for cell in cells {
            for paragraph in &cell.paragraphs {
                for control in &paragraph.controls {
                    let Control::Table(table) = control else {
                        continue;
                    };
                    storage.bytes(0)?;
                    let height = if table.has_edited_cell_text() {
                        let measured = measurer.measure_table_with_storage(
                            table,
                            0,
                            0,
                            &self.styles,
                            storage,
                        )?;
                        saved_height(table, content_height(&measured, self.dpi))
                    } else {
                        None
                    };
                    storage.push(out, height)?;
                    self.push_nested_grown_heights_with_storage(
                        &table.cells,
                        measurer,
                        out,
                        storage,
                    )?;
                }
            }
        }
        Ok(())
    }
}

/// 문서를 열면서 다시 나눈 칸 줄에 그 출처를 남긴다. 이후 편집이 줄을 교체하면 지워진다.
///
/// `grown_table_heights`가 보는 표(본문 표와 그 칸 안의 표)만 표시한다.
pub(super) fn mark_loaded_cell_lines(document: &mut Document) {
    fn walk(paragraphs: &mut [Paragraph]) {
        for paragraph in paragraphs {
            for control in &mut paragraph.controls {
                let Control::Table(table) = control else {
                    continue;
                };
                for cell in &mut table.cells {
                    for paragraph in &mut cell.paragraphs {
                        paragraph.layout_lines_from_load =
                            !paragraph.layout_space_metrics.is_empty();
                    }
                    walk(&mut cell.paragraphs);
                }
            }
        }
    }
    for section in &mut document.sections {
        walk(&mut section.paragraphs);
    }
}

/// `grown_table_heights`와 같은 순서로 저장 사본의 표 높이를 적는다.
pub(super) fn apply_grown_table_heights(document: &mut Document, heights: &[Option<u32>]) {
    fn walk(paragraphs: &mut [Paragraph], heights: &mut std::slice::Iter<'_, Option<u32>>) {
        for paragraph in paragraphs {
            for control in &mut paragraph.controls {
                let Control::Table(table) = control else {
                    continue;
                };
                if let Some(Some(height)) = heights.next() {
                    table.sync_ctrl_height(*height);
                }
                for cell in &mut table.cells {
                    walk(&mut cell.paragraphs, heights);
                }
            }
        }
    }
    let mut heights = heights.iter();
    for section in &mut document.sections {
        walk(&mut section.paragraphs, &mut heights);
    }
}
