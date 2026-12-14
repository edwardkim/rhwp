//! ←/→ 가 글자처럼 취급한 표를 지나는 자리의 캐럿 이동 조회 (#9748).
//!
//! 한/글 2022 는 글자처럼 취급한 표를 ←/→ 로 지날 때 표 안으로 들어가고(→ 는 첫 칸 처음,
//! ← 는 마지막 칸 끝), 첫 칸 처음의 ← 와 마지막 칸 끝의 → 로 표 앞·뒤 자리로 나온다. 본문 표와
//! 표 칸 안의 표가 같다. 글자처럼 취급하지 않은 표는 이 규칙에 들지 않는다.
//!
//! 이 조회는 문서를 바꾸지 않고, 해당하지 않는 자리에서는 `moved:false` 를 돌려줘 호출자가
//! 기존 글자 이동을 쓰게 한다. 글자 자리는 캐럿 이동과 같은 논리 자리(글자 하나, 글자처럼
//! 취급한 개체 하나가 각각 한 칸)다.

use super::super::helpers::{
    find_logical_control_positions, is_treat_as_char_object_control, json_ok_with,
    logical_paragraph_length,
};
use crate::document_core::DocumentCore;
use crate::error::HwpError;
use crate::model::control::Control;
use crate::model::paragraph::Paragraph;
use crate::model::table::Table;

type CellPath = Vec<(usize, usize, usize)>;

/// 옮겨 갈 자리. `path` 가 비면 본문 문단 `parent_para`.
struct Step {
    kind: &'static str,
    path: CellPath,
    char_offset: usize,
}

/// 문단 안에서 논리 자리 `offset` 에 놓인 글자처럼 취급한 표 — (컨트롤 번호, 표).
fn inline_table_at(para: &Paragraph, offset: usize) -> Option<(usize, &Table)> {
    let positions = find_logical_control_positions(para);
    para.controls
        .iter()
        .enumerate()
        .find_map(|(ci, ctrl)| match ctrl {
            Control::Table(table)
                if is_treat_as_char_object_control(ctrl)
                    && positions.get(ci).copied() == Some(offset) =>
            {
                Some((ci, table.as_ref()))
            }
            _ => None,
        })
}

/// 문단이 글자처럼 취급한 표로 끝나는가.
fn ends_with_inline_table(para: &Paragraph) -> bool {
    let len = logical_paragraph_length(para);
    len > 0 && inline_table_at(para, len - 1).is_some()
}

/// 읽는 차례(행, 열)의 칸 번호 — Studio `getCellReadingOrder` 와 같은 차례.
fn reading_order(table: &Table) -> Vec<usize> {
    let mut order: Vec<usize> = (0..table.cells.len()).collect();
    order.sort_by_key(|&i| (table.cells[i].row, table.cells[i].col));
    order
}

/// 칸의 마지막 문단 번호와 그 문단의 논리 끝.
fn cell_end(table: &Table, cell_idx: usize) -> Option<(usize, usize)> {
    let paras = &table.cells.get(cell_idx)?.paragraphs;
    let last = paras.len().checked_sub(1)?;
    Some((last, logical_paragraph_length(&paras[last])))
}

fn with_entry(path: &[(usize, usize, usize)], entry: (usize, usize, usize)) -> CellPath {
    let mut next = path.to_vec();
    next.push(entry);
    next
}

impl DocumentCore {
    /// ←/→ 가 글자처럼 취급한 표를 지나는 자리면 옮겨 갈 캐럿 자리를 돌려준다(조회만 한다).
    ///
    /// 지금 자리는 `path` 가 비면 본문 문단 `parent_para_idx`, 아니면 그 경로 끝 칸 문단이고,
    /// `char_offset` 은 논리 자리다. `delta` 는 `1`(→) 또는 `-1`(←).
    ///
    /// - `enter` → : 이 자리에 글자처럼 취급한 표가 있으면 그 표 첫 칸(읽는 차례) 첫 문단 처음.
    /// - `enter` ← : 바로 앞 자리에 글자처럼 취급한 표가 있으면 그 표 마지막 칸 마지막 문단 끝.
    /// - `exit` → : 글자처럼 취급한 표의 마지막 칸 마지막 문단 끝이면 그 표 바로 뒤 자리.
    /// - `exit` ← : 글자처럼 취급한 표의 첫 칸 첫 문단 처음이면 그 표 자리(표 바로 앞).
    /// - `after` ← : 칸 문단 처음에서 ← 가 닿을 앞 문단(같은 칸의 앞 문단, 칸 첫 문단이면 읽는
    ///   차례로 앞 칸의 마지막 문단)이 글자처럼 취급한 표로 끝나면 그 문단의 논리 끝(표 뒤).
    ///
    /// 결과: `{"ok":true,"moved":false}` 또는
    /// `{"ok":true,"moved":true,"kind":…,"parentParaIndex":…,"cellPath":[…],"charOffset":…}`
    /// (`cellPath` 가 비면 본문 문단 `parentParaIndex`).
    pub fn get_horizontal_table_step_native(
        &self,
        section_idx: usize,
        parent_para_idx: usize,
        path: &[(usize, usize, usize)],
        char_offset: usize,
        delta: i32,
    ) -> Result<String, HwpError> {
        if delta != 1 && delta != -1 {
            return Err(HwpError::RenderError(format!(
                "delta 는 1 또는 -1 이어야 합니다 ({})",
                delta
            )));
        }
        let para = self.resolve_control_para(section_idx, parent_para_idx, path)?;
        let len = logical_paragraph_length(para);
        if char_offset > len {
            return Err(HwpError::RenderError(format!(
                "글자 자리 {} 범위 초과 (문단 길이 {})",
                char_offset, len
            )));
        }
        let step = if delta > 0 {
            self.table_step_forward(section_idx, parent_para_idx, path, para, char_offset, len)?
        } else {
            self.table_step_backward(section_idx, parent_para_idx, path, para, char_offset)?
        };
        Ok(match step {
            None => json_ok_with("\"moved\":false"),
            Some(step) => {
                let entries: Vec<String> = step
                    .path
                    .iter()
                    .map(|(c, i, p)| {
                        format!(
                            "{{\"controlIndex\":{},\"cellIndex\":{},\"cellParaIndex\":{}}}",
                            c, i, p
                        )
                    })
                    .collect();
                json_ok_with(&format!(
                    "\"moved\":true,\"kind\":\"{}\",\"parentParaIndex\":{},\"cellPath\":[{}],\"charOffset\":{}",
                    step.kind,
                    parent_para_idx,
                    entries.join(","),
                    step.char_offset
                ))
            }
        })
    }

    /// 경로 끝 칸이 든 표와 그 표가 든 문단. 경로가 비었거나 칸이 아니면(글상자·캡션) `None`.
    fn host_table_of<'a>(
        &'a self,
        section_idx: usize,
        parent_para_idx: usize,
        path: &[(usize, usize, usize)],
    ) -> Result<Option<(&'a Paragraph, &'a Table)>, HwpError> {
        let Some((&(ctrl_idx, cell_idx, _), host_path)) = path.split_last() else {
            return Ok(None);
        };
        let host = self.resolve_control_para(section_idx, parent_para_idx, host_path)?;
        Ok(match host.controls.get(ctrl_idx) {
            Some(Control::Table(table)) if cell_idx < table.cells.len() => {
                Some((host, table.as_ref()))
            }
            _ => None,
        })
    }

    fn table_step_forward(
        &self,
        section_idx: usize,
        parent_para_idx: usize,
        path: &[(usize, usize, usize)],
        para: &Paragraph,
        char_offset: usize,
        len: usize,
    ) -> Result<Option<Step>, HwpError> {
        if let Some((ci, table)) = inline_table_at(para, char_offset) {
            if let Some(&first) = reading_order(table).first() {
                return Ok(Some(Step {
                    kind: "enter",
                    path: with_entry(path, (ci, first, 0)),
                    char_offset: 0,
                }));
            }
        }
        if char_offset < len {
            return Ok(None);
        }
        let Some((host, table)) = self.host_table_of(section_idx, parent_para_idx, path)? else {
            return Ok(None);
        };
        let (ctrl_idx, cell_idx, cell_para_idx) = path[path.len() - 1];
        let host_ctrl = &host.controls[ctrl_idx];
        let last_para = table.cells[cell_idx].paragraphs.len().saturating_sub(1);
        if !is_treat_as_char_object_control(host_ctrl)
            || cell_para_idx != last_para
            || reading_order(table).last() != Some(&cell_idx)
        {
            return Ok(None);
        }
        let Some(&table_pos) = find_logical_control_positions(host).get(ctrl_idx) else {
            return Ok(None);
        };
        Ok(Some(Step {
            kind: "exit",
            path: path[..path.len() - 1].to_vec(),
            char_offset: table_pos + 1,
        }))
    }

    fn table_step_backward(
        &self,
        section_idx: usize,
        parent_para_idx: usize,
        path: &[(usize, usize, usize)],
        para: &Paragraph,
        char_offset: usize,
    ) -> Result<Option<Step>, HwpError> {
        if char_offset > 0 {
            let Some((ci, table)) = inline_table_at(para, char_offset - 1) else {
                return Ok(None);
            };
            let Some(&last) = reading_order(table).last() else {
                return Ok(None);
            };
            let Some((last_para, end)) = cell_end(table, last) else {
                return Ok(None);
            };
            return Ok(Some(Step {
                kind: "enter",
                path: with_entry(path, (ci, last, last_para)),
                char_offset: end,
            }));
        }
        let Some((host, table)) = self.host_table_of(section_idx, parent_para_idx, path)? else {
            return Ok(None);
        };
        let (ctrl_idx, cell_idx, cell_para_idx) = path[path.len() - 1];
        let paras = &table.cells[cell_idx].paragraphs;
        if cell_para_idx > 0 {
            let Some(prev) = paras.get(cell_para_idx - 1) else {
                return Ok(None);
            };
            if !ends_with_inline_table(prev) {
                return Ok(None);
            }
            let mut to = path.to_vec();
            if let Some(last) = to.last_mut() {
                last.2 = cell_para_idx - 1;
            }
            return Ok(Some(Step {
                kind: "after",
                path: to,
                char_offset: logical_paragraph_length(prev),
            }));
        }
        let order = reading_order(table);
        let Some(at) = order.iter().position(|&c| c == cell_idx) else {
            return Ok(None);
        };
        if at == 0 {
            if !is_treat_as_char_object_control(&host.controls[ctrl_idx]) {
                return Ok(None);
            }
            let Some(&table_pos) = find_logical_control_positions(host).get(ctrl_idx) else {
                return Ok(None);
            };
            return Ok(Some(Step {
                kind: "exit",
                path: path[..path.len() - 1].to_vec(),
                char_offset: table_pos,
            }));
        }
        let prev_cell = order[at - 1];
        let Some((last_para, end)) = cell_end(table, prev_cell) else {
            return Ok(None);
        };
        if !ends_with_inline_table(&table.cells[prev_cell].paragraphs[last_para]) {
            return Ok(None);
        }
        let mut to = path.to_vec();
        if let Some(last) = to.last_mut() {
            *last = (ctrl_idx, prev_cell, last_para);
        }
        Ok(Some(Step {
            kind: "after",
            path: to,
            char_offset: end,
        }))
    }
}
