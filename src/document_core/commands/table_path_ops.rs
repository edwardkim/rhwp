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

fn error(message: impl Into<String>) -> HwpError {
    HwpError::RenderError(message.into())
}

/// 안쪽 표가 든 문단까지의 경로와 대상 표의 컨트롤 번호.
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
        let measurer = self.table_content_measurer();
        let before: Vec<Option<(i64, i64)>> = (0..path.len())
            .map(|depth| {
                let declared = self
                    .path_table(section_idx, parent_para_idx, path, depth)
                    .map(|table| i64::from(table.common.height))?;
                let content =
                    self.path_table_content(section_idx, parent_para_idx, path, depth, &measurer)?;
                Some((declared, content))
            })
            .collect();
        let value = self.edit_nested_table(section_idx, parent_para_idx, path, edit)?;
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
            move_host_row(paragraphs, host_idx, control_idx, declared, height);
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
        split: impl FnOnce(&mut Table) -> Result<(), String>,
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
        let answer = self.nested_split(section_idx, parent_para_idx, path, |t| {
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
        let answer = self.nested_split(section_idx, parent_para_idx, path, |t| {
            t.split_cell_into(row, col, n_rows, m_cols, equal_row_height, merge_first)
        })?;
        self.document.sections[section_idx].raw_stream = None;
        self.finish_nested_table_edit(section_idx, parent_para_idx, path);
        Ok(answer)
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
        let answer = self.nested_split(section_idx, parent_para_idx, path, |t| {
            t.split_cells_in_range(
                start_row,
                start_col,
                end_row,
                end_col,
                n_rows,
                m_cols,
                equal_row_height,
            )
        })?;
        self.document.sections[section_idx].raw_stream = None;
        self.finish_nested_table_edit(section_idx, parent_para_idx, path);
        Ok(answer)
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
        let response =
            self.with_nested_table(section_idx, parent_para_idx, path, |doc, control_idx| {
                doc.set_table_properties_edit(section_idx, parent_para_idx, control_idx, &json)
            })?;
        self.document.sections[section_idx].raw_stream = None;
        self.finish_nested_table_edit(section_idx, parent_para_idx, path);
        Ok(response)
    }
}
