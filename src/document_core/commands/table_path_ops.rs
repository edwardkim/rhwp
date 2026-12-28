//! 평면 표 호출(`table_ops.rs`)의 셀 경로판(`insertTableRowByPath` 등).
//!
//! 평면 호출은 `(구역, 문단, 컨트롤)`로 본문 표만 가리킨다. 이 모듈의 호출은 다른
//! `*_by_path`와 같은 경로 `[(controlIndex, cellIndex, cellParaIndex), ...]`를 받아
//! 마지막 단계가 가리키는 표를 고친다. 한 단계 경로는 본문 표이므로 평면 호출로 그대로
//! 위임한다. 마지막 앞의 단계는 표 칸으로 내려가고, 첫 단계만 글상자를 허용한다(편집기
//! 커서가 쓰는 모양). 그 뒤의 글상자, 범위 밖이거나 표가 아닌 단계, 칸 테두리를 개체로
//! 그린 안쪽 표는 문서를 바꾸기 전에 오류로 거절한다.
//!
//! 편집 본체는 평면 호출의 모델 부분이다. 안쪽 표가 든 문단을 잠시 본문 문단 자리에
//! 두고(`with_nested_table`) 그 모델 부분을 부른다. 글자처럼 취급 안쪽 표의 높이가 바뀌면
//! 표가 놓인 칸(글상자) 문단의 저장 줄 높이와 같은 칸 뒤 문단의 vpos를 `move_host_row`로
//! 같은 차이만큼 옮긴다. 줄·칸 구조 편집(`with_nested_structure`)은 편집한 표와 그 표를
//! 품은 표들의 높이를 편집 전후 행 내용 높이의 차이만큼 바꾸고, 문단 기준 위아래 배치
//! 표는 `move_block_below`로 표 아래 저장 줄과 뒤 문단 vpos를 같은 차이만큼 옮긴다(#9754 리뷰).
use super::border_paint_structure::{table_has_border_paint, StructureEdit};
use super::table_ops::SplitBorderFills;
use crate::document_core::helpers::{get_textbox_at, get_textbox_at_mut};
use crate::document_core::tac_host_rows::{move_block_below, move_host_row};
use crate::document_core::DocumentCore;
use crate::error::HwpError;
use crate::model::control::Control;
use crate::model::event::DocumentEvent;
use crate::model::paragraph::Paragraph;
use crate::model::table::Table;

/// 측정 px 왕복 반올림 오차는 높이 변화로 보지 않는다(`tac_host_rows`와 같은 값).
const ROUNDING_HU: i64 = 10;

type CellPath = [(usize, usize, usize)];

const DRAWN_BORDERS: &str = "칸 테두리를 개체로 그린 안쪽 표는 아직 고칠 수 없습니다";
const CAPTION: &str = "안쪽 표의 캡션은 아직 넣거나 고칠 수 없습니다";

/// [#10403] 표 선언 너비 기준 목표를 칸 너비 합 목표로 바꾼다. 선언 너비와 칸 합이 원래 다르면 그 차이를 둔다.
fn width_target(table: &Table, target: u32) -> i64 {
    let declared = i64::from(table.common.width);
    if declared > 0 {
        i64::from(target) - (declared - super::table_scale::widest_row_width(table))
    } else {
        i64::from(target)
    }
}

/// [#10403] 표 선언 높이 기준 목표를 그려진 줄 합 목표로 바꾼다. 선언 높이와 그려진 높이가 원래 다르면 그 차이를
/// 둔다(`with_path_heights` 가 표 높이를 편집 전 높이 + 내용 변화로 적으므로 그래야 표 높이가 목표와 같아진다).
fn height_target(table: &Table, target: u32, drawn_rows: &[i64]) -> i64 {
    let drawn_total: i64 = drawn_rows.iter().sum();
    if table.common.height > 0 && drawn_total > 0 {
        i64::from(target) - (i64::from(table.common.height) - drawn_total)
    } else {
        i64::from(target)
    }
}

/// [#10403] 표 선언 너비를 적는다(HWP 저장용 원본 바이트 포함).
fn set_declared_width(table: &mut Table, width: u32) {
    use crate::model::shape::common_obj_offsets;
    table.common.width = width;
    if table.raw_ctrl_data.len() >= common_obj_offsets::WIDTH.end {
        table.raw_ctrl_data[common_obj_offsets::WIDTH].copy_from_slice(&width.to_le_bytes());
    }
}

fn error(message: impl Into<String>) -> HwpError {
    HwpError::RenderError(message.into())
}

/// 안쪽 표가 든 문단까지의 경로와 대상 표의 컨트롤 번호.
/// 문단 `para` 의 `control_idx` 표가 놓인 저장 줄에 다른 글자처럼 취급 개체(수식·각주 등)도 있는가.
fn shares_stored_line(para: &Paragraph, control_idx: usize) -> bool {
    use crate::renderer::layout::control_line_seg_index;
    let Some(row) = control_line_seg_index(para, control_idx) else {
        return false;
    };
    para.controls.iter().enumerate().any(|(index, control)| {
        index != control_idx
            && control.is_logical_inline()
            && control_line_seg_index(para, index) == Some(row)
    })
}

fn split_path(path: &CellPath) -> Result<(&CellPath, usize), HwpError> {
    let (&(control_idx, _, _), steps) = path
        .split_last()
        .ok_or_else(|| error("경로가 비어있습니다"))?;
    Ok((steps, control_idx))
}

/// 경로 단계 오류: 표 칸이거나 첫 단계일 때만 글상자여야 한다.
fn step_error(i: usize, control: Option<&Control>, control_idx: usize) -> HwpError {
    match control {
        None => error(format!("경로[{}]: controls[{}] 범위 초과", i, control_idx)),
        Some(Control::Shape(_)) if i > 0 => error(format!(
            "경로[{}]: 표 칸 안의 글상자에 든 표는 고칠 수 없습니다",
            i
        )),
        Some(Control::Shape(_)) => error(format!(
            "경로[{}]: controls[{}] 개체에 글상자가 없습니다",
            i, control_idx
        )),
        Some(_) => error(format!(
            "경로[{}]: controls[{}]가 표나 글상자가 아닙니다",
            i, control_idx
        )),
    }
}

fn paragraph_error(i: usize, cell_para_idx: usize, count: usize) -> HwpError {
    error(format!(
        "경로[{}]: 문단 {} 범위 초과 (총 {}개)",
        i, cell_para_idx, count
    ))
}

/// `outer`에서 `steps`를 따라 내려간 호스트 문단.
fn host_paragraph<'a>(outer: &'a Paragraph, steps: &CellPath) -> Result<&'a Paragraph, HwpError> {
    let mut para = outer;
    for (i, &(control_idx, cell_idx, cell_para_idx)) in steps.iter().enumerate() {
        let control = para.controls.get(control_idx);
        let paragraphs = match control {
            Some(Control::Table(table)) => {
                &table
                    .cells
                    .get(cell_idx)
                    .ok_or_else(|| {
                        error(format!(
                            "경로[{}]: 셀 {} 범위 초과 (총 {}개)",
                            i,
                            cell_idx,
                            table.cells.len()
                        ))
                    })?
                    .paragraphs
            }
            Some(Control::Shape(shape)) if i == 0 => {
                &get_textbox_at(shape, cell_idx)
                    .ok_or_else(|| step_error(i, control, control_idx))?
                    .paragraphs
            }
            _ => return Err(step_error(i, control, control_idx)),
        };
        para = paragraphs
            .get(cell_para_idx)
            .ok_or_else(|| paragraph_error(i, cell_para_idx, paragraphs.len()))?;
    }
    Ok(para)
}

/// 쓰기용 `host_paragraph`. `host_paragraph` 검증을 통과한 경로에서만 부른다.
fn host_paragraph_mut<'a>(
    outer: &'a mut Paragraph,
    steps: &CellPath,
) -> Result<&'a mut Paragraph, HwpError> {
    let mut para = outer;
    for (i, &(control_idx, cell_idx, cell_para_idx)) in steps.iter().enumerate() {
        let paragraphs = match para.controls.get_mut(control_idx) {
            Some(Control::Table(table)) => {
                &mut table
                    .cells
                    .get_mut(cell_idx)
                    .ok_or_else(|| error(format!("경로[{}]: 셀 {} 범위 초과", i, cell_idx)))?
                    .paragraphs
            }
            Some(Control::Shape(shape)) if i == 0 => {
                &mut get_textbox_at_mut(shape, cell_idx)
                    .ok_or_else(|| error(format!("경로[{}]: 글상자가 없습니다", i)))?
                    .paragraphs
            }
            _ => return Err(error(format!("경로[{}]: 표나 글상자가 아닙니다", i))),
        };
        let count = paragraphs.len();
        para = paragraphs
            .get_mut(cell_para_idx)
            .ok_or_else(|| paragraph_error(i, cell_para_idx, count))?;
    }
    Ok(para)
}

/// 저장 줄이 따라가는 글자처럼 취급 표(캡션 없음)의 높이.
fn tac_height(table: &Table) -> Option<i64> {
    (table.common.treat_as_char && table.caption.is_none()).then(|| i64::from(table.common.height))
}

/// `set_table_properties_by_path_native` 입력 JSON에서 캡션 키를 검사·제거한다.
/// 안쪽 표의 캡션을 넣거나 빼거나 바꾸는 값은 거절하고, 대화상자가 보내는 같은 값은 버린다.
fn without_caption_keys(json: &str, table: &Table) -> Result<String, HwpError> {
    use crate::model::shape::{CaptionDirection, CaptionVertAlign};
    let serde_json::Value::Object(mut obj) =
        serde_json::from_str(json).map_err(|e| error(format!("표 속성 JSON 파싱 실패: {}", e)))?
    else {
        return Err(error("표 속성은 JSON 객체여야 합니다"));
    };
    if let Some(has) = obj.remove("hasCaption") {
        if has
            .as_bool()
            .is_some_and(|has| has != table.caption.is_some())
        {
            return Err(error(CAPTION));
        }
    }
    let int = |obj: &serde_json::Map<String, serde_json::Value>, key: &str| {
        obj.get(key).and_then(|v| v.as_i64())
    };
    if let Some(cap) = &table.caption {
        let unchanged = [
            int(&obj, "captionDirection").is_none_or(|v| {
                let wanted = match v {
                    0 => CaptionDirection::Left,
                    1 => CaptionDirection::Right,
                    2 => CaptionDirection::Top,
                    _ => CaptionDirection::Bottom,
                };
                wanted == cap.direction
            }),
            int(&obj, "captionSpacing").is_none_or(|v| v == i64::from(cap.spacing)),
            int(&obj, "captionWidth").is_none_or(|v| v == i64::from(cap.width)),
            int(&obj, "captionVertAlign").is_none_or(|v| {
                let wanted = match v {
                    1 => CaptionVertAlign::Center,
                    2 => CaptionVertAlign::Bottom,
                    _ => CaptionVertAlign::Top,
                };
                wanted == cap.vert_align
            }),
        ];
        if unchanged.contains(&false) {
            return Err(error(CAPTION));
        }
    }
    for key in [
        "captionDirection",
        "captionSpacing",
        "captionWidth",
        "captionVertAlign",
    ] {
        obj.remove(key);
    }
    Ok(serde_json::Value::Object(obj).to_string())
}

impl DocumentCore {
    /// 경로가 가리키는 안쪽 표의 호스트 문단과 컨트롤 번호.
    fn nested_table_host(
        &self,
        section_idx: usize,
        parent_para_idx: usize,
        path: &CellPath,
    ) -> Result<(&Paragraph, usize), HwpError> {
        let (steps, control_idx) = split_path(path)?;
        let outer = self
            .document
            .sections
            .get(section_idx)
            .ok_or_else(|| error(format!("구역 {} 범위 초과", section_idx)))?
            .paragraphs
            .get(parent_para_idx)
            .ok_or_else(|| error(format!("문단 {} 범위 초과", parent_para_idx)))?;
        let host = host_paragraph(outer, steps)?;
        match host.controls.get(control_idx) {
            Some(Control::Table(_)) => Ok((host, control_idx)),
            Some(_) => Err(error(format!(
                "경로[{}]: controls[{}]가 표가 아닙니다",
                steps.len(),
                control_idx
            ))),
            None => Err(error(format!(
                "경로[{}]: controls[{}] 범위 초과",
                steps.len(),
                control_idx
            ))),
        }
    }

    fn nested_table(
        &self,
        section_idx: usize,
        parent_para_idx: usize,
        path: &CellPath,
    ) -> Result<&Table, HwpError> {
        let (host, control_idx) = self.nested_table_host(section_idx, parent_para_idx, path)?;
        match &host.controls[control_idx] {
            Control::Table(table) => Ok(table),
            _ => unreachable!("nested_table_host checked the table"),
        }
    }

    /// 경로가 가리키는 안쪽 표에 `edit(self, control)`를 실행한다.
    ///
    /// 호스트 문단을 잠시 본문 문단 자리에 올려 평면 모델 편집 함수가
    /// `(section_idx, parent_para_idx, control_idx)`로 바로 다루게 한다. 경로를 먼저 검증하므로
    /// 틀린 경로에서는 아무것도 바뀌지 않는다. 글자처럼 취급 표 높이가 바뀌면 저장 줄과 같은
    /// 컨테이너 뒤 문단 vpos를 옮긴다.
    fn with_nested_table<R>(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        path: &CellPath,
        edit: impl FnOnce(&mut Self, usize) -> Result<R, HwpError>,
    ) -> Result<R, HwpError> {
        let (host, control_idx) = self.nested_table_host(section_idx, parent_para_idx, path)?;
        let declared = match &host.controls[control_idx] {
            Control::Table(table) => tac_height(table),
            _ => None,
        };
        let value = self.edit_nested_table(section_idx, parent_para_idx, path, edit)?;
        if let Some(declared) = declared {
            self.move_nested_tac_host_row(section_idx, parent_para_idx, path, declared);
        }
        Ok(value)
    }

    /// 경로가 가리키는 안쪽 표의 줄·칸 구조를 `edit(self, control)`로 바꾼다.
    ///
    /// 한컴은 구조 편집 뒤 편집한 표와 그 표를 품은 표들의 높이(sz)를 각 표의 행 내용이
    /// 달라진 만큼만 바꾼다(칸 높이 cellSz는 그대로). 평면 모델 편집이 적는 표 높이는 행
    /// 높이를 비례로 나눈 추정이라 행 높이가 고르지 않은 표나 나눈 칸에서 어긋나므로, 편집
    /// 전후에 같은 측정기로 잰 행 높이 합의 차이를 편집 전 높이에 더해 안쪽에서 바깥쪽으로
    /// 적는다. 원래 높이가 행 합보다 큰 표는 그 여유를 그대로 둔다. 글자처럼 취급 표는
    /// 놓인 저장 줄과 같은 컨테이너 뒤 문단 vpos도 같은 차이만큼 옮겨, 바깥 표의 다음
    /// 측정이 바뀐 줄을 본다. 문단 기준 위아래 배치 표는 표 아래 뒤 문단 vpos를 옮긴다.
    /// 첫 단계가 글상자면 글상자 크기는 바꾸지 않는다.
    fn with_nested_structure<R>(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        path: &CellPath,
        edit: impl FnOnce(&mut Self, usize) -> Result<R, HwpError>,
    ) -> Result<R, HwpError> {
        self.nested_table_host(section_idx, parent_para_idx, path)?;
        self.with_path_heights(section_idx, parent_para_idx, path, |doc| {
            doc.edit_nested_table(section_idx, parent_para_idx, path, edit)
        })
    }

    /// `edit` 전후에 `path`의 각 단계가 가리키는 표(글상자 단계는 건너뜀)의 행 내용 높이를
    /// 재고, 그 차이만큼 안쪽에서 바깥쪽으로 표 높이와 저장 줄·뒤 문단 vpos를 옮긴다
    /// (`with_nested_structure` 설명). 표 나누기·붙이기 경로판은 대상 표가 놓인 칸까지의
    /// 경로로 불러 그 칸을 품은 표들을 맞춘다. 본문 표의 줄 넣기·지우기(평면 호출)는 길이 1 경로로
    /// 불러 같은 규칙으로 표 높이를 적는다(#9803).
    pub(crate) fn with_path_heights<R>(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        path: &CellPath,
        edit: impl FnOnce(&mut Self) -> Result<R, HwpError>,
    ) -> Result<R, HwpError> {
        self.with_reindexed_path_heights(section_idx, parent_para_idx, path, path, edit)
    }

    /// 본문 개체를 빼거나 넣으면 같은 표의 컨트롤 번호가 달라질 수 있다.
    /// 편집 전후에 같은 깊이의 같은 표를 각각 그때의 경로로 측정한다.
    pub(crate) fn with_reindexed_path_heights<R>(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        previous: &CellPath,
        path: &CellPath,
        edit: impl FnOnce(&mut Self) -> Result<R, HwpError>,
    ) -> Result<R, HwpError> {
        debug_assert_eq!(previous.len(), path.len());
        if path.is_empty() {
            return edit(self);
        }
        let measurer = self.table_content_measurer();
        let before: Vec<Option<(i64, i64)>> = (0..path.len())
            .map(|depth| {
                let declared = self
                    .path_table(section_idx, parent_para_idx, previous, depth)
                    .map(|table| i64::from(table.common.height))?;
                let content = self.path_table_content(
                    section_idx,
                    parent_para_idx,
                    previous,
                    depth,
                    &measurer,
                )?;
                Some((declared, content))
            })
            .collect();
        let value = edit(self)?;
        // 안쪽에서 바깥쪽으로: 바깥 표의 행은 그 안에서 바뀐 칸 하나가 바뀐 만큼보다 더
        // 바뀔 수 없다. 측정기가 여러 겹 중첩 칸의 내용을 겹쳐 세는 경우에도 바깥 표가
        // 안쪽 표보다 더 자라거나 줄지 않게, 바로 안쪽 표가 바뀐 양으로 범위를 둔다.
        let mut inner_change: Option<i64> = None;
        for depth in (0..path.len()).rev() {
            let Some((declared, content_before)) = before[depth] else {
                inner_change = None;
                continue;
            };
            let Some(content_after) =
                self.path_table_content(section_idx, parent_para_idx, path, depth, &measurer)
            else {
                inner_change = None;
                continue;
            };
            let mut change = content_after - content_before;
            if change.abs() <= ROUNDING_HU {
                change = 0;
            }
            if let Some(inner) = inner_change {
                change = change.clamp(inner.min(0), inner.max(0));
            }
            self.settle_path_table_height(
                section_idx,
                parent_para_idx,
                path,
                depth,
                declared,
                declared + change,
            );
            inner_change = Some(change);
        }
        Ok(value)
    }

    /// 경로의 `depth`번째 단계가 가리키는 표. 글상자 단계면 None이다.
    fn path_table(
        &self,
        section_idx: usize,
        parent_para_idx: usize,
        path: &CellPath,
        depth: usize,
    ) -> Option<&Table> {
        let outer = self
            .document
            .sections
            .get(section_idx)?
            .paragraphs
            .get(parent_para_idx)?;
        let host = host_paragraph(outer, &path[..depth]).ok()?;
        match host.controls.get(path[depth].0)? {
            Control::Table(table) => Some(table),
            _ => None,
        }
    }

    /// 경로 `depth`번째 표의 행 내용 높이 합(HWPUNIT). 측정기는 행을 표 높이(sz)까지 늘려
    /// 재므로, 내용이 줄어든 것도 보이도록 표 높이를 잠시 0으로 두고 잰다.
    fn path_table_content(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        path: &CellPath,
        depth: usize,
        measurer: &crate::renderer::height_measurer::HeightMeasurer,
    ) -> Option<i64> {
        let declared = std::mem::take(
            &mut self
                .path_table_mut(section_idx, parent_para_idx, path, depth)?
                .common
                .height,
        );
        let content = self
            .path_table(section_idx, parent_para_idx, path, depth)
            .map(|table| self.table_content_height(measurer, table));
        if let Some(table) = self.path_table_mut(section_idx, parent_para_idx, path, depth) {
            table.common.height = declared;
        }
        content
    }

    fn path_table_mut(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        path: &CellPath,
        depth: usize,
    ) -> Option<&mut Table> {
        let (paragraphs, host_idx) =
            self.path_host_paragraphs(section_idx, parent_para_idx, path, depth)?;
        match paragraphs
            .get_mut(host_idx)?
            .controls
            .get_mut(path[depth].0)?
        {
            Control::Table(table) => Some(table),
            _ => None,
        }
    }

    /// 경로 `depth`번째 표가 놓인 문단 목록(본문·칸·글상자)과 그 안의 문단 번호.
    fn path_host_paragraphs(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        path: &CellPath,
        depth: usize,
    ) -> Option<(&mut Vec<Paragraph>, usize)> {
        if depth == 0 {
            let paragraphs = &mut self.document.sections.get_mut(section_idx)?.paragraphs;
            return Some((paragraphs, parent_para_idx));
        }
        let paragraphs = self
            .get_cell_paragraphs_mut_by_path(section_idx, parent_para_idx, &path[..depth])
            .ok()?;
        Some((paragraphs, path[depth - 1].2))
    }

    /// 경로 `depth`번째 표의 높이를 `declared`에서 `height`로 적는다. 글자처럼 취급 표는
    /// 놓인 저장 줄과 같은 컨테이너 뒤 문단 vpos를, 문단 기준 위아래 배치 표는 표 아래
    /// 저장 줄과 뒤 문단 vpos를 같은 차이만큼 옮긴다.
    fn settle_path_table_height(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        path: &CellPath,
        depth: usize,
        declared: i64,
        height: i64,
    ) {
        let Ok(height_hu) = u32::try_from(height) else {
            return;
        };
        let Some((paragraphs, host_idx)) =
            self.path_host_paragraphs(section_idx, parent_para_idx, path, depth)
        else {
            return;
        };
        let control_idx = path[depth].0;
        let treat_as_char = matches!(
            paragraphs.get(host_idx).and_then(|para| para.controls.get(control_idx)),
            Some(Control::Table(table)) if tac_height(table).is_some()
        );
        if treat_as_char && height != declared {
            // 수식·양식 등 다른 글자처럼 취급 개체와 함께 쓰는 저장 줄은 표 높이만으로 갱신할 수
            // 없다(`delete_table_row_native` 의 소유 줄 조건과 같은 규칙). 표 높이만 적는다.
            let shares_line = paragraphs
                .get(host_idx)
                .is_some_and(|para| shares_stored_line(para, control_idx));
            if !shares_line {
                move_host_row(paragraphs, host_idx, control_idx, declared, height);
            }
        } else if height != declared {
            move_block_below(paragraphs, host_idx, control_idx, declared, height);
        }
        if let Some(Control::Table(table)) = paragraphs
            .get_mut(host_idx)
            .and_then(|para| para.controls.get_mut(control_idx))
        {
            if i64::from(table.common.height) != height {
                table.sync_ctrl_height(height_hu);
            }
        }
    }

    /// 안쪽 표가 든 문단을 잠시 본문 문단 자리에 두고 `edit(self, control)`를 실행한다.
    fn edit_nested_table<R>(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        path: &CellPath,
        edit: impl FnOnce(&mut Self, usize) -> Result<R, HwpError>,
    ) -> Result<R, HwpError> {
        let (host, control_idx) = self.nested_table_host(section_idx, parent_para_idx, path)?;
        if table_has_border_paint(host, control_idx) {
            return Err(error(DRAWN_BORDERS));
        }
        let (steps, _) = split_path(path)?;

        let paragraphs = &mut self.document.sections[section_idx].paragraphs;
        let mut outer = std::mem::take(&mut paragraphs[parent_para_idx]);
        let host = match host_paragraph_mut(&mut outer, steps) {
            Ok(host) => std::mem::take(host),
            Err(e) => {
                paragraphs[parent_para_idx] = outer;
                return Err(e);
            }
        };
        paragraphs[parent_para_idx] = host;
        let result = edit(self, control_idx);
        let paragraphs = &mut self.document.sections[section_idx].paragraphs;
        let host = std::mem::replace(&mut paragraphs[parent_para_idx], outer);
        // 편집 동안 바깥 문단은 문서 밖에 있었으므로 `steps`가 가리키는 빈 자리는 그대로다.
        *host_paragraph_mut(&mut paragraphs[parent_para_idx], steps)
            .expect("the outer paragraph keeps its shape while the host is out") = host;
        result
    }

    /// 글자처럼 취급 안쪽 표 높이가 `declared`에서 달라졌을 때 그 표가 놓인 칸(글상자)
    /// 문단의 저장 줄과 같은 컨테이너 뒤 문단 vpos를 같은 차이만큼 옮긴다.
    fn move_nested_tac_host_row(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        path: &CellPath,
        declared: i64,
    ) {
        let Ok((steps, control_idx)) = split_path(path) else {
            return;
        };
        let Some(&(_, _, host_idx)) = steps.last() else {
            return;
        };
        let Ok(paragraphs) =
            self.get_cell_paragraphs_mut_by_path(section_idx, parent_para_idx, steps)
        else {
            return;
        };
        let content = match paragraphs
            .get(host_idx)
            .and_then(|para| para.controls.get(control_idx))
        {
            Some(Control::Table(table)) => i64::from(table.common.height),
            _ => return,
        };
        if content != declared {
            move_host_row(paragraphs, host_idx, control_idx, declared, content);
        }
    }

    /// 안쪽 표 편집 뒤 바깥 표·구역을 다시 조판하고 쪽을 나눈다.
    /// 호출자가 구역의 `raw_stream`을 이미 비웠다.
    fn finish_nested_table_edit(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        path: &CellPath,
    ) {
        let (outer_control, outer_cell, _) = path[0];
        self.mark_cell_control_dirty(section_idx, parent_para_idx, outer_control);
        self.recompose_section(section_idx);
        self.paginate_if_needed();
        self.event_log.push(DocumentEvent::CellTextChanged {
            section: section_idx,
            para: parent_para_idx,
            ctrl: outer_control,
            cell: outer_cell,
        });
    }

    /// 안쪽 표의 행·열 구조 편집 본체. 호출자가 뒤처리를 맡는다.
    fn nested_structure_edit(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        path: &CellPath,
        edit: StructureEdit,
    ) -> Result<String, HwpError> {
        let (row_count, col_count) =
            self.with_nested_structure(section_idx, parent_para_idx, path, |doc, control_idx| {
                let table = doc.get_table_mut(section_idx, parent_para_idx, control_idx)?;
                edit.apply(table, |_, _| {})
                    .map_err(HwpError::RenderError)?;
                Ok((table.row_count, table.col_count))
            })?;
        Ok(crate::document_core::helpers::json_ok_with(&format!(
            "\"rowCount\":{},\"colCount\":{}",
            row_count, col_count
        )))
    }

    /// 경로가 가리키는 표에 행을 삽입한다 (`insert_table_row_native`의 경로판).
    pub fn insert_table_row_by_path_native(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        path: &CellPath,
        row_idx: u16,
        below: bool,
    ) -> Result<String, HwpError> {
        if let [(control_idx, _, _)] = *path {
            return self.insert_table_row_native(
                section_idx,
                parent_para_idx,
                control_idx,
                row_idx,
                below,
            );
        }
        let answer = self.nested_structure_edit(
            section_idx,
            parent_para_idx,
            path,
            StructureEdit::InsertRow(row_idx, below),
        )?;
        self.document.sections[section_idx].raw_stream = None;
        self.finish_nested_table_edit(section_idx, parent_para_idx, path);
        Ok(answer)
    }

    /// 경로가 가리키는 표에 열을 삽입한다 (`insert_table_column_native`의 경로판).
    pub fn insert_table_column_by_path_native(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        path: &CellPath,
        col_idx: u16,
        right: bool,
    ) -> Result<String, HwpError> {
        if let [(control_idx, _, _)] = *path {
            return self.insert_table_column_native(
                section_idx,
                parent_para_idx,
                control_idx,
                col_idx,
                right,
            );
        }
        let answer = self.nested_structure_edit(
            section_idx,
            parent_para_idx,
            path,
            StructureEdit::InsertColumn(col_idx, right),
        )?;
        self.document.sections[section_idx].raw_stream = None;
        self.finish_nested_table_edit(section_idx, parent_para_idx, path);
        Ok(answer)
    }

    /// 경로가 가리키는 표에서 행을 삭제한다 (`delete_table_row_native`의 경로판).
    pub fn delete_table_row_by_path_native(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        path: &CellPath,
        row_idx: u16,
    ) -> Result<String, HwpError> {
        if let [(control_idx, _, _)] = *path {
            return self.delete_table_row_native(
                section_idx,
                parent_para_idx,
                control_idx,
                row_idx,
            );
        }
        let answer = self.nested_structure_edit(
            section_idx,
            parent_para_idx,
            path,
            StructureEdit::DeleteRow(row_idx),
        )?;
        self.document.sections[section_idx].raw_stream = None;
        self.finish_nested_table_edit(section_idx, parent_para_idx, path);
        Ok(answer)
    }

    /// 경로가 가리키는 표에서 열을 삭제한다 (`delete_table_column_native`의 경로판).
    pub fn delete_table_column_by_path_native(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        path: &CellPath,
        col_idx: u16,
    ) -> Result<String, HwpError> {
        if let [(control_idx, _, _)] = *path {
            return self.delete_table_column_native(
                section_idx,
                parent_para_idx,
                control_idx,
                col_idx,
            );
        }
        let answer = self.nested_structure_edit(
            section_idx,
            parent_para_idx,
            path,
            StructureEdit::DeleteColumn(col_idx),
        )?;
        self.document.sections[section_idx].raw_stream = None;
        self.finish_nested_table_edit(section_idx, parent_para_idx, path);
        Ok(answer)
    }

    /// 경로가 가리키는 표의 셀을 병합한다 (`merge_table_cells_native`의 경로판).
    #[allow(clippy::too_many_arguments)]
    pub fn merge_table_cells_by_path_native(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        path: &CellPath,
        start_row: u16,
        start_col: u16,
        end_row: u16,
        end_col: u16,
    ) -> Result<String, HwpError> {
        if let [(control_idx, _, _)] = *path {
            return self.merge_table_cells_native(
                section_idx,
                parent_para_idx,
                control_idx,
                start_row,
                start_col,
                end_row,
                end_col,
            );
        }
        let cell_count =
            self.with_nested_structure(section_idx, parent_para_idx, path, |doc, control_idx| {
                doc.merge_table_cells_edit(
                    section_idx,
                    parent_para_idx,
                    control_idx,
                    (start_row, start_col, end_row, end_col),
                )
            })?;
        self.document.sections[section_idx].raw_stream = None;
        self.finish_nested_table_edit(section_idx, parent_para_idx, path);
        Ok(crate::document_core::helpers::json_ok_with(&format!(
            "\"cellCount\":{}",
            cell_count
        )))
    }

    /// 안쪽 표의 셀 분할 본체. 호출자가 뒤처리를 맡는다.
    fn nested_split(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        path: &CellPath,
        split: impl FnOnce(&mut Table, &mut SplitBorderFills) -> Result<(), String>,
    ) -> Result<String, HwpError> {
        let cell_count =
            self.with_nested_structure(section_idx, parent_para_idx, path, |doc, control_idx| {
                doc.split_table_cells_edit(section_idx, parent_para_idx, control_idx, true, split)
            })?;
        Ok(crate::document_core::helpers::json_ok_with(&format!(
            "\"cellCount\":{}",
            cell_count
        )))
    }

    /// 경로가 가리키는 표의 병합된 셀을 나눈다 (`split_table_cell_native`의 경로판).
    pub fn split_table_cell_by_path_native(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        path: &CellPath,
        row: u16,
        col: u16,
    ) -> Result<String, HwpError> {
        if let [(control_idx, _, _)] = *path {
            return self.split_table_cell_native(
                section_idx,
                parent_para_idx,
                control_idx,
                row,
                col,
            );
        }
        let answer = self.nested_split(section_idx, parent_para_idx, path, |t, _| {
            t.split_cell(row, col)
        })?;
        self.document.sections[section_idx].raw_stream = None;
        self.finish_nested_table_edit(section_idx, parent_para_idx, path);
        Ok(answer)
    }

    /// 경로가 가리키는 표의 셀을 N줄 × M칸으로 나눈다 (`split_table_cell_into_native`의 경로판).
    #[allow(clippy::too_many_arguments)]
    pub fn split_table_cell_into_by_path_native(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        path: &CellPath,
        row: u16,
        col: u16,
        n_rows: u16,
        m_cols: u16,
        equal_row_height: bool,
        merge_first: bool,
    ) -> Result<String, HwpError> {
        if let [(control_idx, _, _)] = *path {
            return self.split_table_cell_into_native(
                section_idx,
                parent_para_idx,
                control_idx,
                row,
                col,
                n_rows,
                m_cols,
                equal_row_height,
                merge_first,
            );
        }
        let cell_count =
            self.with_nested_structure(section_idx, parent_para_idx, path, |doc, control_idx| {
                doc.split_table_cell_into_edit(
                    section_idx,
                    parent_para_idx,
                    control_idx,
                    row,
                    col,
                    n_rows,
                    m_cols,
                    equal_row_height,
                    merge_first,
                )
            })?;
        self.document.sections[section_idx].raw_stream = None;
        self.finish_nested_table_edit(section_idx, parent_para_idx, path);
        Ok(crate::document_core::helpers::json_ok_with(&format!(
            "\"cellCount\":{}",
            cell_count
        )))
    }

    /// 경로가 가리키는 표의 범위 셀을 N줄 × M칸으로 나눈다 (`split_table_cells_in_range_native`의 경로판).
    #[allow(clippy::too_many_arguments)]
    pub fn split_table_cells_in_range_by_path_native(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        path: &CellPath,
        start_row: u16,
        start_col: u16,
        end_row: u16,
        end_col: u16,
        n_rows: u16,
        m_cols: u16,
        equal_row_height: bool,
    ) -> Result<String, HwpError> {
        if let [(control_idx, _, _)] = *path {
            return self.split_table_cells_in_range_native(
                section_idx,
                parent_para_idx,
                control_idx,
                start_row,
                start_col,
                end_row,
                end_col,
                n_rows,
                m_cols,
                equal_row_height,
            );
        }
        let answer = self.nested_split(section_idx, parent_para_idx, path, |t, borders| {
            t.split_cells_in_range_with_borders(
                start_row,
                start_col,
                end_row,
                end_col,
                n_rows,
                m_cols,
                equal_row_height,
                &mut |id, side| borders.for_new_cell(id, side),
            )
        })?;
        self.document.sections[section_idx].raw_stream = None;
        self.finish_nested_table_edit(section_idx, parent_para_idx, path);
        Ok(answer)
    }

    /// 경로가 가리키는 표에서 칸 경계를 블록의 행(열)에서만 옮긴다
    /// (`move_table_cell_edge_native`의 경로판).
    ///
    /// 높이는 안쪽 표를 지금 조판 정책의 측정기로 재어 그린 행 경계를 얻는다. 옮길 수 없으면
    /// 문서를 바꾸지 않고 평면과 같은 무변화 응답을 돌려준다. 바뀐 표와 그 표를 품은 표들의
    /// 높이는 다른 구조 편집과 같이 `with_nested_structure`가 맞춘다.
    #[allow(clippy::too_many_arguments)]
    pub fn move_table_cell_edge_by_path_native(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        path: &CellPath,
        cell_idx: usize,
        block: (u16, u16),
        axis: crate::model::table::CellSizeAxis,
        delta: i32,
    ) -> Result<String, HwpError> {
        if let [(control_idx, _, _)] = *path {
            return self.move_table_cell_edge_native(
                section_idx,
                parent_para_idx,
                control_idx,
                cell_idx,
                block,
                axis,
                delta,
            );
        }
        let (host, control_idx) = self.nested_table_host(section_idx, parent_para_idx, path)?;
        if table_has_border_paint(host, control_idx) {
            return Err(error(DRAWN_BORDERS));
        }
        let table = self.nested_table(section_idx, parent_para_idx, path)?;
        let rows = match axis {
            crate::model::table::CellSizeAxis::Width => Vec::new(),
            crate::model::table::CellSizeAxis::Height => self.drawn_row_bounds(table, None),
        };
        let Some(plan) = self.plan_cell_edge_move(table, cell_idx, block, axis, delta, rows)?
        else {
            return Ok(super::table_ops::EDGE_UNCHANGED.to_string());
        };
        let answer =
            self.with_nested_structure(section_idx, parent_para_idx, path, |doc, control_idx| {
                doc.apply_cell_edge_move(section_idx, parent_para_idx, control_idx, &plan)
            })?;
        self.document.sections[section_idx].raw_stream = None;
        self.finish_nested_table_edit(section_idx, parent_para_idx, path);
        Ok(answer)
    }

    /// 경로가 가리키는 표에서 셀 블록의 너비 또는 높이를 같게 맞춘다
    /// (`equalize_table_cell_sizes_native`의 경로판).
    ///
    /// 높이는 안쪽 표를 지금 조판 정책의 측정기로 재어 그린 행 경계를 얻는다. 블록의 셀이 이미
    /// 거의 같은 크기면 문서를 바꾸지 않고 평면과 같은 무변화 응답을 돌려준다. 바뀐 표와 그
    /// 표를 품은 표들의 높이는 다른 구조 편집과 같이 `with_nested_structure`가 맞춘다.
    pub fn equalize_table_cell_sizes_by_path_native(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        path: &CellPath,
        block: (u16, u16, u16, u16),
        axis: crate::model::table::CellSizeAxis,
    ) -> Result<String, HwpError> {
        if let [(control_idx, _, _)] = *path {
            return self.equalize_table_cell_sizes_native(
                section_idx,
                parent_para_idx,
                control_idx,
                block,
                axis,
            );
        }
        let (host, control_idx) = self.nested_table_host(section_idx, parent_para_idx, path)?;
        if table_has_border_paint(host, control_idx) {
            return Err(error(DRAWN_BORDERS));
        }
        let table = self.nested_table(section_idx, parent_para_idx, path)?;
        let bounds = match axis {
            crate::model::table::CellSizeAxis::Width => table.column_bounds(),
            crate::model::table::CellSizeAxis::Height => Some(self.drawn_row_bounds(table, None)),
        };
        // 문서를 건드리기 전에 사본으로 거절·무변화를 가린다.
        if table
            .clone()
            .equalize_cell_block_for_edit(axis, block, bounds.as_deref())
            .map_err(error)?
            .is_none()
        {
            return Ok(super::table_ops::equalize_unchanged(table));
        }
        let answer =
            self.with_nested_structure(section_idx, parent_para_idx, path, |doc, control_idx| {
                doc.equalize_cell_block_edit(
                    section_idx,
                    parent_para_idx,
                    control_idx,
                    block,
                    axis,
                    bounds.as_deref(),
                )?
                .ok_or_else(|| error("셀 크기를 같게 맞추지 못했습니다"))
            })?;
        self.document.sections[section_idx].raw_stream = None;
        self.finish_nested_table_edit(section_idx, parent_para_idx, path);
        Ok(answer)
    }

    /// [#10403] 표 개체 손잡이(e·s·se) 끌기 — 경로가 가리키는 표를 새 표 크기로 비례 조절한다.
    ///
    /// 규칙(한/글 2022 실측)은 `table_scale.rs` 머리말에 있다. `path` 는 표까지의 셀 경로(깊이 1 이면 본문 표).
    /// - `new_width` = 새 표 너비(HWPUNIT, 표 선언 너비 기준). `None` 이면 너비 그대로(s 손잡이).
    /// - `new_height` = 새 표 높이(HWPUNIT, 표 선언 높이 기준). `None` 이면 높이 그대로(e 손잡이).
    ///   선언 크기와 칸 합(그려진 줄 합)이 원래 다른 표는 그 차이를 두고 칸을 맞춘다. 최소에 걸리면 목표보다 크다.
    ///
    /// 표 안의 표는 바깥 칸에 막히지 않는다. 바깥 표의 칸 크기는 그대로 두고, 표 높이(sz)만 안쪽에서 바깥쪽으로
    /// 내용이 달라진 만큼 다시 적는다(`with_path_heights`, 다른 경로판 구조 편집과 같음).
    /// 반환: `{"ok":true,"changed":bool}`.
    pub fn scale_table_by_path_native(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        path: &CellPath,
        new_width: Option<u32>,
        new_height: Option<u32>,
    ) -> Result<String, HwpError> {
        use super::table_scale::{scale_heights, scale_widths, widest_row_width};
        const UNCHANGED: &str = "{\"ok\":true,\"changed\":false}";
        if path.is_empty() {
            return Err(error("경로가 비어있습니다"));
        }
        let depth = path.len() - 1;
        let table = self
            .path_table(section_idx, parent_para_idx, path, depth)
            .ok_or_else(|| error("경로가 가리키는 표가 없습니다"))?;
        // 보호는 바깥 표가 아닌 실제 조절 대상에서 확인한다. 그대로인 축을 다시
        // 계산하면 내용에 밀린 행의 초과 높이가 칸의 선언 높이에 더해질 수 있다.
        let new_width = new_width.filter(|&w| w != table.common.width);
        let new_height = new_height.filter(|&h| h != table.common.height);
        if table.common.size_protect || (new_width.is_none() && new_height.is_none()) {
            return Ok(UNCHANGED.to_string());
        }
        let measurer = self.table_content_measurer();
        // 끌기 전 그려진 줄 높이(내용에 밀려 선언보다 긴 줄 포함). 측정기는 줄을 표 높이까지 늘려 재므로
        // 표 높이를 0 으로 둔 사본을 잰다(`path_table_content` 와 같은 방식).
        let drawn_rows: Vec<i64> = match new_height {
            Some(_) => {
                let mut probe = table.clone();
                probe.common.height = 0;
                self.measured_rows_hu(&measurer, &probe)
            }
            None => Vec::new(),
        };

        // 문서를 건드리기 전에 사본으로 무변화를 가린다.
        let mut trial = table.clone();
        let width_deltas = new_width.and_then(|target| {
            let target = width_target(&trial, target);
            scale_widths(&mut trial, target)
        });
        let trial_height = new_height.map(|target| height_target(&trial, target, &drawn_rows));
        let height_may_change = trial_height.is_some_and(|target| {
            // 늘리는 쪽은 바닥이 없으니 사본으로 바로 안다. 줄이는 쪽은 바닥을 재야 하므로 바뀐다고 본다.
            let mut probe = trial.clone();
            scale_heights(&mut probe, target, &drawn_rows, &[])
        });
        if width_deltas.is_none() && !height_may_change {
            return Ok(UNCHANGED.to_string());
        }

        let changed = self.with_path_heights(section_idx, parent_para_idx, path, |doc| {
            let mut changed = false;
            if let Some(target) = new_width {
                let table =
                    doc.resolve_table_mut_by_cell_path(section_idx, parent_para_idx, path)?;
                let declared = i64::from(table.common.width);
                let widest_before = widest_row_width(table);
                if let Some(deltas) = scale_widths(table, width_target(table, target)) {
                    changed = true;
                    // 표 선언 너비 = 처음 선언 너비 + 가장 넓은 줄의 너비 변화(`apply_cell_resize_updates` 와 같은 규칙).
                    let widest_after = widest_row_width(table);
                    let width = if declared > 0 {
                        declared + widest_after - widest_before
                    } else {
                        widest_after
                    };
                    set_declared_width(table, width.clamp(1, i64::from(u32::MAX)) as u32);
                    let reflow: Vec<(usize, usize)> = deltas
                        .iter()
                        .enumerate()
                        .filter(|(_, &d)| d != 0)
                        .filter_map(|(i, _)| Some((i, table.cells.get(i)?.paragraphs.len())))
                        .collect();
                    doc.reflow_scaled_table_cells(section_idx, parent_para_idx, path, &reflow);
                }
            }
            if let Some(target) = new_height {
                let table =
                    doc.resolve_table_mut_by_cell_path(section_idx, parent_para_idx, path)?;
                let rows_target = height_target(table, target, &drawn_rows);
                let drawn_total: i64 = drawn_rows.iter().sum();
                // 줄일 때만 칸마다 자기 내용 높이(너비를 바꾼 뒤의 줄바꿈 기준)를 잰다.
                let shrinking = rows_target < drawn_total;
                let floors = if shrinking {
                    let table = doc
                        .path_table(section_idx, parent_para_idx, path, depth)
                        .ok_or_else(|| error("경로가 가리키는 표가 없습니다"))?;
                    doc.cell_content_floors_hu(&measurer, table)
                } else {
                    Vec::new()
                };
                let table =
                    doc.resolve_table_mut_by_cell_path(section_idx, parent_para_idx, path)?;
                changed |= scale_heights(table, rows_target, &drawn_rows, &floors);
            }
            Ok(changed)
        })?;
        if !changed {
            return Ok(UNCHANGED.to_string());
        }
        self.document.sections[section_idx].raw_stream = None;
        if depth == 0 {
            self.recompose_section(section_idx);
            self.paginate_if_needed();
        } else {
            self.finish_nested_table_edit(section_idx, parent_para_idx, path);
        }
        Ok("{\"ok\":true,\"changed\":true}".to_string())
    }

    /// `table` 의 줄 높이(HWPUNIT)를 `measurer` 로 잰다.
    fn measured_rows_hu(
        &self,
        measurer: &crate::renderer::height_measurer::HeightMeasurer,
        table: &Table,
    ) -> Vec<i64> {
        measurer
            .measure_table(table, 0, 0, &self.styles)
            .row_heights
            .iter()
            .map(|&px| i64::from(crate::renderer::px_to_hwpunit(px, self.dpi).max(0)))
            .collect()
    }

    /// 칸마다 자기 내용 높이(HWPUNIT) — 칸 하나만 든 1×1 표로 잰다. 표를 칸 수만큼 복제하지 않게 칸 없는
    /// 뼈대를 한 번만 만든다.
    fn cell_content_floors_hu(
        &self,
        measurer: &crate::renderer::height_measurer::HeightMeasurer,
        table: &Table,
    ) -> Vec<i64> {
        let mut skeleton = table.clone();
        skeleton.cells.clear();
        skeleton.row_count = 1;
        skeleton.col_count = 1;
        skeleton.common.height = 0;
        table
            .cells
            .iter()
            .map(|cell| {
                let mut probe = skeleton.clone();
                let mut one = cell.clone();
                one.row = 0;
                one.col = 0;
                one.row_span = 1;
                one.col_span = 1;
                one.height = 0;
                probe.cells = vec![one];
                probe.rebuild_grid();
                probe.rebuild_row_sizes();
                self.measured_rows_hu(measurer, &probe)
                    .first()
                    .copied()
                    .unwrap_or(0)
            })
            .collect()
    }

    /// 너비가 바뀐 칸 문단을 다시 나눈다 — 본문 표는 평면, 표 안의 표는 안쪽 칸 폭 기준 경로판
    /// (`resize_table_cells_by_cell_path_native` 와 같음).
    fn reflow_scaled_table_cells(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        path: &CellPath,
        reflow: &[(usize, usize)],
    ) {
        let Some(&(control_idx, _, _)) = path.last() else {
            return;
        };
        if path.len() == 1 {
            self.reflow_table_cell_paragraphs(section_idx, parent_para_idx, control_idx, reflow);
            return;
        }
        let depth = path.len() - 1;
        let mut inner_path: Vec<(usize, usize, usize)> = path[..depth].to_vec();
        inner_path.push((control_idx, 0, 0));
        for &(cell_idx, para_count) in reflow {
            for cell_para_idx in 0..para_count {
                inner_path[depth] = (control_idx, cell_idx, cell_para_idx);
                self.reflow_cell_paragraph_by_path(
                    section_idx,
                    parent_para_idx,
                    &inner_path,
                    cell_para_idx,
                );
            }
        }
    }

    /// 경로가 가리키는 표의 셀 속성을 수정한다 (`set_cell_properties_native`의 경로판).
    pub fn set_cell_properties_by_path_native(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        path: &CellPath,
        cell_idx: usize,
        json: &str,
    ) -> Result<String, HwpError> {
        if let [(control_idx, _, _)] = *path {
            return self.set_cell_properties_native(
                section_idx,
                parent_para_idx,
                control_idx,
                cell_idx,
                json,
            );
        }
        let response =
            self.with_nested_table(section_idx, parent_para_idx, path, |doc, control_idx| {
                doc.set_cell_properties_edit(
                    section_idx,
                    parent_para_idx,
                    &[(control_idx, cell_idx, 0)],
                    cell_idx,
                    json,
                    false,
                )
            })?;
        self.document.sections[section_idx].raw_stream = None;
        self.finish_nested_table_edit(section_idx, parent_para_idx, path);
        Ok(response)
    }

    /// 경로가 가리키는 표의 셀 고유 속성(cellzone 제외)을 읽는다 (`get_cell_own_properties_native`의 경로판).
    pub fn get_cell_own_properties_by_path_native(
        &self,
        section_idx: usize,
        parent_para_idx: usize,
        path: &CellPath,
        cell_idx: usize,
    ) -> Result<String, HwpError> {
        if let [(control_idx, _, _)] = *path {
            return self.get_cell_own_properties_native(
                section_idx,
                parent_para_idx,
                control_idx,
                cell_idx,
            );
        }
        let table = self.nested_table(section_idx, parent_para_idx, path)?;
        self.cell_properties_json(table, cell_idx, false)
    }

    /// 경로가 가리키는 표에 cellzone 테두리·배경을 적용한다 (`set_cell_zone_properties_native`의 경로판).
    #[allow(clippy::too_many_arguments)]
    pub fn set_cell_zone_properties_by_path_native(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        path: &CellPath,
        start_row: u16,
        start_col: u16,
        end_row: u16,
        end_col: u16,
        json: &str,
    ) -> Result<String, HwpError> {
        if let [(control_idx, _, _)] = *path {
            return self.set_cell_zone_properties_native(
                section_idx,
                parent_para_idx,
                control_idx,
                start_row,
                start_col,
                end_row,
                end_col,
                json,
            );
        }
        let response =
            self.with_nested_table(section_idx, parent_para_idx, path, |doc, control_idx| {
                doc.set_cell_zone_properties_edit(
                    section_idx,
                    parent_para_idx,
                    &[(control_idx, 0, 0)],
                    (start_row, start_col, end_row, end_col),
                    json,
                )
            })?;
        self.document.sections[section_idx].raw_stream = None;
        self.finish_nested_table_edit(section_idx, parent_para_idx, path);
        Ok(response)
    }

    /// 경로가 가리키는 표의 셀·zone border_fill_id를 직접 대입한다 (`apply_cell_border_fill_ids_native`의 경로판).
    /// 안쪽 표에는 개체 테두리 복원이 없으므로 `borderPaintUndoIds`가 비어 있어야 한다.
    pub fn apply_cell_border_fill_ids_by_path_native(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        path: &CellPath,
        json: &str,
    ) -> Result<String, HwpError> {
        if let [(control_idx, _, _)] = *path {
            return self.apply_cell_border_fill_ids_native(
                section_idx,
                parent_para_idx,
                control_idx,
                json,
            );
        }
        let paint_undo = serde_json::from_str::<serde_json::Value>(json)
            .ok()
            .and_then(|v| v.get("borderPaintUndoIds").cloned())
            .and_then(|v| v.as_array().map(|ids| !ids.is_empty()))
            .unwrap_or(false);
        if paint_undo {
            return Err(error(DRAWN_BORDERS));
        }
        self.with_nested_table(section_idx, parent_para_idx, path, |doc, control_idx| {
            doc.apply_cell_border_fill_ids_edit(section_idx, parent_para_idx, control_idx, json)
        })?;
        self.document.sections[section_idx].raw_stream = None;
        self.finish_nested_table_edit(section_idx, parent_para_idx, path);
        Ok("{\"ok\":true}".to_string())
    }

    /// 경로가 가리키는 표의 칸 배경을 그림으로 채운다 (`set_cell_background_image_native`의 경로판).
    #[allow(clippy::too_many_arguments)]
    pub fn set_cell_background_image_by_path_native(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        path: &CellPath,
        cell_idx: usize,
        image_data: &[u8],
        extension: &str,
    ) -> Result<String, HwpError> {
        if let [(control_idx, _, _)] = *path {
            return self.set_cell_background_image_native(
                section_idx,
                parent_para_idx,
                control_idx,
                cell_idx,
                image_data,
                extension,
            );
        }
        let response =
            self.with_nested_table(section_idx, parent_para_idx, path, |doc, control_idx| {
                doc.set_cell_background_image_edit(
                    section_idx,
                    parent_para_idx,
                    control_idx,
                    cell_idx,
                    image_data,
                    extension,
                )
            })?;
        self.document.sections[section_idx].raw_stream = None;
        self.finish_nested_table_edit(section_idx, parent_para_idx, path);
        Ok(response)
    }

    /// 경로가 가리키는 표의 칸 배경 그림을 지운다 (`clear_cell_background_image_native`의 경로판).
    pub fn clear_cell_background_image_by_path_native(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        path: &CellPath,
        cell_idx: usize,
    ) -> Result<String, HwpError> {
        if let [(control_idx, _, _)] = *path {
            return self.clear_cell_background_image_native(
                section_idx,
                parent_para_idx,
                control_idx,
                cell_idx,
            );
        }
        let response =
            self.with_nested_table(section_idx, parent_para_idx, path, |doc, control_idx| {
                doc.clear_cell_background_image_edit(
                    section_idx,
                    parent_para_idx,
                    control_idx,
                    cell_idx,
                )
            })?;
        self.document.sections[section_idx].raw_stream = None;
        self.finish_nested_table_edit(section_idx, parent_para_idx, path);
        Ok(response)
    }

    /// 경로가 가리키는 표의 속성을 조회한다 (`get_table_properties_native`의 경로판).
    pub fn get_table_properties_by_path_native(
        &self,
        section_idx: usize,
        parent_para_idx: usize,
        path: &CellPath,
    ) -> Result<String, HwpError> {
        if let [(control_idx, _, _)] = *path {
            return self.get_table_properties_native(section_idx, parent_para_idx, control_idx);
        }
        let table = self.nested_table(section_idx, parent_para_idx, path)?;
        self.table_properties_json(table)
    }

    /// 경로가 가리키는 표의 속성을 수정한다 (`set_table_properties_native`의 경로판).
    /// 안쪽 표의 캡션을 넣거나 빼거나 바꾸는 JSON은 거절한다.
    pub fn set_table_properties_by_path_native(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        path: &CellPath,
        json: &str,
    ) -> Result<String, HwpError> {
        if let [(control_idx, _, _)] = *path {
            return self.set_table_properties_native(
                section_idx,
                parent_para_idx,
                control_idx,
                json,
            );
        }
        let json =
            without_caption_keys(json, self.nested_table(section_idx, parent_para_idx, path)?)?;
        let inline_width_before =
            self.nested_inline_table_width(section_idx, parent_para_idx, path)?;
        let response =
            self.with_nested_table(section_idx, parent_para_idx, path, |doc, control_idx| {
                doc.set_table_properties_edit(section_idx, parent_para_idx, control_idx, &json)
            })?;
        self.document.sections[section_idx].raw_stream = None;
        // 줄에서 차지하는 폭이 달라졌으면 본문 표처럼 줄을 다시 나눈다(#10969). 높이만 달라진
        // 줄은 `with_nested_table`이 이미 옮겼다.
        let inline_width = self.nested_inline_table_width(section_idx, parent_para_idx, path)?;
        if inline_width != inline_width_before {
            let (steps, _) = split_path(path)?;
            if let Some(&(_, _, host_idx)) = steps.last() {
                self.reflow_cell_paragraph_by_path(section_idx, parent_para_idx, steps, host_idx);
                self.recalculate_cell_paragraph_vpos_by_path(
                    section_idx,
                    parent_para_idx,
                    steps,
                    host_idx,
                    None,
                );
            }
        }
        self.finish_nested_table_edit(section_idx, parent_para_idx, path);
        Ok(response)
    }

    /// 글자처럼 취급한 안쪽 표가 줄에서 차지하는 폭. 떠 있는 표는 줄에 자리가 없다.
    fn nested_inline_table_width(
        &self,
        section_idx: usize,
        parent_para_idx: usize,
        path: &CellPath,
    ) -> Result<Option<i32>, HwpError> {
        let (host, control_idx) = self.nested_table_host(section_idx, parent_para_idx, path)?;
        let control = &host.controls[control_idx];
        Ok(
            matches!(control, Control::Table(table) if table.common.treat_as_char)
                .then(|| {
                    crate::renderer::composer::inline_control_occupied_size_hwp(
                        control,
                        &self.styles,
                        self.dpi,
                    )
                })
                .flatten()
                .map(|(width, _)| width),
        )
    }

    /// 경로가 가리키는 표의 행 내용 높이(HWPUNIT). 측정기는 행을 표 높이(sz)까지 늘려
    /// 재므로 표 높이를 0으로 둔 사본을 잰다(`path_table_content`와 같은 방식).
    fn detached_table_content(
        &self,
        measurer: &crate::renderer::height_measurer::HeightMeasurer,
        table: &Table,
    ) -> i64 {
        let mut table = table.clone();
        table.common.height = 0;
        self.table_content_height(measurer, &table)
    }

    /// 경로가 가리키는 표를 `at_row` 행에서 둘로 나눈다 (`split_table_native`의 경로판).
    ///
    /// 나누는 규칙(첫 행·세로로 합친 칸이 가로지르는 행 거절, 뒤 표의 속성 상속, 캡션은 앞
    /// 표)과 두 표 사이 빈 문단·뒤 표 문단 골격은 평면 호출과 같고, 두 문단은 앞 표가 놓인
    /// 칸(글상자) 문단 목록의 앞 표 문단 뒤에 끼운다. 앞·뒤 표 높이(sz)는 구조 편집과 같이
    /// 편집 전 높이에 각 표의 행 내용 높이가 달라진 만큼을 더한다. 바뀐 칸 문단의 줄을 다시
    /// 짜고 vpos를 이은 뒤, 그 칸을 품은 표들의 높이를 `with_path_heights`로 맞춘다.
    ///
    /// 반환: `{"ok":true,"frontRows":N,"backCellParaIdx":K}` — `K`는 같은 칸에서 뒤 표가 든
    /// 문단 번호다(깊이 1은 평면 호출의 반환을 그대로 돌려준다).
    pub fn split_table_by_path_native(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        path: &CellPath,
        at_row: u16,
    ) -> Result<String, HwpError> {
        if let [(control_idx, _, _)] = *path {
            return self.split_table_native(section_idx, parent_para_idx, control_idx, at_row);
        }
        let (host, control_idx) = self.nested_table_host(section_idx, parent_para_idx, path)?;
        if table_has_border_paint(host, control_idx) {
            return Err(error(DRAWN_BORDERS));
        }
        let host_para_shape_id = host.para_shape_id;
        let host_char_shape_id = host
            .char_shapes
            .first()
            .map(|cs| cs.char_shape_id)
            .unwrap_or(0);
        let Control::Table(table) = &host.controls[control_idx] else {
            unreachable!("nested_table_host checked the table");
        };
        let original = table.as_ref().clone();
        let back_id = super::clone_identity::next_instance_id(&self.document)?;
        let mut front = original.clone();
        let mut back = super::table_ops::split_table_rows(&mut front, at_row, back_id)?;

        let measurer = self.table_content_measurer();
        let declared = i64::from(original.common.height);
        let whole = self.detached_table_content(&measurer, &original);
        for table in [&mut front, &mut back] {
            let change = self.detached_table_content(&measurer, table) - whole;
            if let Ok(height) = u32::try_from(declared + change) {
                table.sync_ctrl_height(height);
            }
        }

        let (steps, _) = split_path(path)?;
        let host_idx = steps[steps.len() - 1].2;
        let (mut between_para, mut back_para) =
            super::table_ops::table_split_paragraphs(host_para_shape_id, host_char_shape_id, back);
        self.with_path_heights(section_idx, parent_para_idx, steps, |doc| {
            let paragraphs =
                doc.get_cell_paragraphs_mut_by_path(section_idx, parent_para_idx, steps)?;
            paragraphs[host_idx].controls[control_idx] = Control::Table(Box::new(front));
            // 끼운 문단의 자리 표시 vpos가 0이면 칸 vpos 재계산이 칸 조각 시작으로 보고
            // 멈추므로, 앞 표 문단의 vpos에서 시작해 이어지게 한다.
            let vpos = paragraphs[host_idx]
                .line_segs
                .first()
                .map_or(0, |line| line.vertical_pos);
            for para in [&mut between_para, &mut back_para] {
                for line in &mut para.line_segs {
                    line.vertical_pos = vpos;
                }
            }
            paragraphs.insert(host_idx + 1, between_para);
            paragraphs.insert(host_idx + 2, back_para);
            for cell_para_idx in host_idx..host_idx + 3 {
                doc.reflow_cell_paragraph_by_path(
                    section_idx,
                    parent_para_idx,
                    steps,
                    cell_para_idx,
                );
            }
            doc.recalculate_cell_paragraph_vpos_by_path(
                section_idx,
                parent_para_idx,
                steps,
                host_idx,
                None,
            );
            Ok(())
        })?;
        self.document.sections[section_idx].raw_stream = None;
        self.finish_nested_table_edit(section_idx, parent_para_idx, path);
        Ok(crate::document_core::helpers::json_ok_with(&format!(
            "\"frontRows\":{},\"backCellParaIdx\":{}",
            at_row,
            host_idx + 2
        )))
    }

    /// 경로가 가리키는 표에 같은 칸(글상자)의 다음 표를 이어 붙인다
    /// (`merge_table_with_next_native`의 경로판).
    ///
    /// 다음 표 찾기·거절 조건(사이에 빈 문단만, 앞 표 뒤 내용·뒤 표 문단의 다른 내용·뒤 표
    /// 캡션·행 수 초과 거절)과 행 이어붙이기·외곽 폭 계산은 평면 호출과 같다. 뒤 표 문단과
    /// 사이 빈 문단들은 그 칸 문단 목록에서 지운다. 개체 테두리 표는 앞·뒤 표 모두 거절한다.
    /// 붙인 표의 높이(sz)는 앞 표 높이에 행 내용 높이가 늘어난 만큼을 더하고, 칸 문단의 줄과
    /// vpos를 다시 맞춘 뒤 그 칸을 품은 표들의 높이를 `with_path_heights`로 맞춘다.
    ///
    /// 반환: `{"ok":true,"rowCount":N}`
    pub fn merge_table_with_next_by_path_native(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        path: &CellPath,
    ) -> Result<String, HwpError> {
        if let [(control_idx, _, _)] = *path {
            return self.merge_table_with_next_native(section_idx, parent_para_idx, control_idx);
        }
        let (host, control_idx) = self.nested_table_host(section_idx, parent_para_idx, path)?;
        if table_has_border_paint(host, control_idx) {
            return Err(error(DRAWN_BORDERS));
        }
        let (steps, _) = split_path(path)?;
        let host_idx = steps[steps.len() - 1].2;
        let (front, back, back_para_idx, back_reflow_key) = {
            let paragraphs =
                self.get_cell_paragraphs_mut_by_path(section_idx, parent_para_idx, steps)?;
            let (back_para_idx, back_ctrl_idx, back_rows, back_max_row) =
                super::table_ops::next_table_to_attach(paragraphs, host_idx, control_idx)?;
            if table_has_border_paint(&paragraphs[back_para_idx], back_ctrl_idx) {
                return Err(error(DRAWN_BORDERS));
            }
            let (Control::Table(front), Control::Table(back)) = (
                &paragraphs[host_idx].controls[control_idx],
                &paragraphs[back_para_idx].controls[back_ctrl_idx],
            ) else {
                unreachable!("both tables were checked");
            };
            super::table_ops::check_attached_row_count(front.row_count, back_rows, back_max_row)?;
            let key = crate::document_core::TableTextReflowKey::from_table(back.as_ref());
            (
                front.as_ref().clone(),
                back.as_ref().clone(),
                back_para_idx,
                key,
            )
        };

        let measurer = self.table_content_measurer();
        let declared = i64::from(front.common.height);
        let front_content = self.detached_table_content(&measurer, &front);
        let mut merged = front;
        super::table_ops::append_table_rows(&mut merged, back);
        let change = self.detached_table_content(&measurer, &merged) - front_content;
        if let Ok(height) = u32::try_from(declared + change) {
            merged.sync_ctrl_height(height);
        }
        let row_count = merged.row_count;

        self.with_path_heights(section_idx, parent_para_idx, steps, |doc| {
            doc.render_normalization
                .text_reflowed_tables
                .remove(&back_reflow_key);
            let paragraphs =
                doc.get_cell_paragraphs_mut_by_path(section_idx, parent_para_idx, steps)?;
            paragraphs[host_idx].controls[control_idx] = Control::Table(Box::new(merged));
            paragraphs.drain(host_idx + 1..=back_para_idx);
            doc.reflow_cell_paragraph_by_path(section_idx, parent_para_idx, steps, host_idx);
            doc.recalculate_cell_paragraph_vpos_by_path(
                section_idx,
                parent_para_idx,
                steps,
                host_idx,
                None,
            );
            Ok(())
        })?;
        self.document.sections[section_idx].raw_stream = None;
        self.finish_nested_table_edit(section_idx, parent_para_idx, path);
        Ok(crate::document_core::helpers::json_ok_with(&format!(
            "\"rowCount\":{}",
            row_count
        )))
    }
}
