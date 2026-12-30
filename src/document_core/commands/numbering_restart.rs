//! 문단 번호의 앞 목록 연결·이전 목록 복귀·새 목록 시작.
//!
//! HWP 5.0 표 38과 HWPX의 numbering/paraHead에는 정의별·수준별 시작값이 있다.
//! 한/글은 문단 모양이 가리키는 번호 정의의 ID로 목록을 구분한다.
//! samples/para-head-num-2.hwp 및 mydocs/tech/hwp_spec_errata.md §25 참조.

use super::numbering_char_shape::set_para_head_start;
use crate::document_core::DocumentCore;
use crate::error::HwpError;
use crate::model::document::Section;
use crate::model::event::DocumentEvent;
use crate::model::paragraph::{NumberingRestart, Paragraph};
use crate::model::style::{HeadType, Numbering, ParaShapeMods, NUMBERING_LEVELS};
use crate::renderer::layout::{default_outline_numbering, numbering_flow, resolve_numbering_id};
use std::collections::BTreeMap;

#[derive(Clone, Copy)]
struct ListHead {
    kind: HeadType,
    id: u16,
    level: usize,
}

impl DocumentCore {
    fn list_head(&self, section: &Section, para: &Paragraph) -> Option<ListHead> {
        let shape = self
            .document
            .doc_info
            .para_shapes
            .get(usize::from(para.para_shape_id))?;
        let kind = shape.head_type;
        if !matches!(kind, HeadType::Number | HeadType::Outline) || !numbering_flow::counts(para) {
            return None;
        }
        let id = resolve_numbering_id(
            kind,
            shape.numbering_id,
            section.section_def.outline_numbering_id,
        );
        Some(ListHead {
            kind,
            id,
            level: usize::from(shape.para_level).min(NUMBERING_LEVELS - 1),
        })
    }

    fn counted_head(&self, section: &Section, para: &Paragraph) -> Option<ListHead> {
        // numbering_head_text와 같이 정의 없는 NUMBER는 세지 않는다.
        // 개요는 정의가 없어도 한/글 기본 모양으로 계수한다.
        self.list_head(section, para).filter(|h| {
            h.kind == HeadType::Outline
                || (h.id != 0 && usize::from(h.id) <= self.document.doc_info.numberings.len())
        })
    }

    /// 번호 계수기는 구역이 달라져도 이어진다. 번호가 없는 본문은 목록을 끊지 않는다.
    fn preceding_list_ids(&self, sec: usize, para: usize) -> impl Iterator<Item = u16> + '_ {
        self.document.sections[..=sec]
            .iter()
            .enumerate()
            .rev()
            .flat_map(move |(i, section)| {
                let paragraphs = if i == sec {
                    &section.paragraphs[..para]
                } else {
                    &section.paragraphs[..]
                };
                paragraphs.iter().rev().flat_map(move |root| {
                    let mut ids = Vec::new();
                    numbering_flow::walk(root, &mut |p| {
                        if let Some(head) = self.counted_head(section, p) {
                            ids.push(head.id);
                        }
                    });
                    ids.into_iter().rev()
                })
            })
    }

    pub(super) fn numbering_restart_properties(
        &self,
        sec: usize,
        para: usize,
    ) -> Option<(u8, u32)> {
        let section = &self.document.sections[sec];
        let paragraph = &section.paragraphs[para];
        let head = self.counted_head(section, paragraph)?;
        if let Some(NumberingRestart::NewStart(start)) = paragraph.numbering_restart {
            return Some((2, start.max(1)));
        }
        let mut ids = self.preceding_list_ids(sec, para);
        let mode = if ids.next() == Some(head.id) {
            0
        } else if ids.any(|id| id == head.id) {
            1
        } else {
            2
        };
        let start = head
            .id
            .checked_sub(1)
            .and_then(|i| self.document.doc_info.numberings.get(usize::from(i)))
            .map_or(1, |n| n.level_start_numbers[head.level].max(1));
        Some((mode, start))
    }

    fn restarted_numbering(&self, head: ListHead, start: u32) -> Result<Numbering, HwpError> {
        let mut definition = match head
            .id
            .checked_sub(1)
            .and_then(|i| self.document.doc_info.numberings.get(usize::from(i)))
        {
            Some(n) => n.clone(),
            None if head.kind == HeadType::Outline => default_outline_numbering(),
            None => {
                return Err(HwpError::RenderError(format!(
                    "번호 정의 {}가 없음",
                    head.id
                )))
            }
        };
        definition.raw_data = None;
        definition.level_start_numbers[head.level] = start;
        if head.level == 0 {
            // 5.0.2.5 이전 독자는 1수준의 UINT16만 읽는다. 수준별 값은 UINT32로 유지한다.
            definition.start_number = start.min(u32::from(u16::MAX)) as u16;
        } else if definition.start_number == 0 {
            // 0은 "앞 구역에 이어"라 새로 시작하는 목록에 남기면 앞 개요 번호를 다시 잇는다.
            definition.start_number =
                definition.level_start_numbers[0].clamp(1, u16::MAX.into()) as u16;
        }
        if let Some(raw) = &definition.raw_para_heads {
            definition.raw_para_heads = set_para_head_start(raw, head.level + 1, start);
        }
        Ok(definition)
    }

    /// mode 0은 직전 번호 목록, 1은 중간에 다른 목록이 끼기 전의 이전 목록,
    /// 2는 현재 수준에서 start_num으로 시작하는 새 번호 목록을 뜻한다.
    pub fn set_numbering_restart_native(
        &mut self,
        section_idx: usize,
        para_idx: usize,
        mode: u8,
        start_num: u32,
    ) -> Result<String, HwpError> {
        let section = self
            .document
            .sections
            .get(section_idx)
            .ok_or_else(|| HwpError::RenderError("구역 범위 초과".into()))?;
        let paragraph = section
            .paragraphs
            .get(para_idx)
            .ok_or_else(|| HwpError::RenderError("문단 범위 초과".into()))?;
        let Some(head) = self.list_head(section, paragraph) else {
            // 번호 모양이 없는 문단에 번호 정의를 임의로 붙이지 않는다.
            return Ok(crate::document_core::helpers::json_ok());
        };
        let count = self.document.doc_info.numberings.len();
        let valid_id =
            |id: u16| usize::from(id) <= count && (id != 0 || head.kind == HeadType::Outline);
        if !valid_id(head.id) {
            return Err(HwpError::RenderError(format!(
                "번호 정의 {}가 없음",
                head.id
            )));
        }
        let mut new_definition = None;
        let id = match mode {
            0 => self
                .preceding_list_ids(section_idx, para_idx)
                .next()
                .unwrap_or(head.id),
            1 => {
                let mut ids = self.preceding_list_ids(section_idx, para_idx);
                let previous = ids.next();
                let earlier = ids.find(|id| Some(*id) != previous);
                // 이미 이전 목록에 복귀한 문단은 원래 참조를 보존한다.
                if previous != Some(head.id) && ids.any(|id| id == head.id) {
                    head.id
                } else {
                    earlier.or(previous).unwrap_or(head.id)
                }
            }
            2 => {
                let next = u16::try_from(self.document.doc_info.numberings.len() + 1)
                    .map_err(|_| HwpError::RenderError("번호 정의를 더 만들 수 없음".into()))?;
                // 새 정의가 기존의 누락 참조를 채우면 선택 밖의 문단까지 달라진다.
                if self.numbering_in_use(next) {
                    return Err(HwpError::RenderError(format!(
                        "누락된 번호 정의 {next}의 기존 참조가 있음"
                    )));
                }
                new_definition = Some(self.restarted_numbering(head, start_num.max(1))?);
                next
            }
            _ => return Err(HwpError::RenderError("번호 시작 방식 범위 초과".into())),
        };
        if new_definition.is_none() && !valid_id(id) {
            return Err(HwpError::RenderError(format!("번호 정의 {id}가 없음")));
        }
        if id == head.id && paragraph.numbering_restart.is_none() {
            return Ok(crate::document_core::helpers::json_ok());
        }

        // 현재 수준과 그 하위 목록의 문단 모양만 바꾼다. 상위 수준에 돌아오면
        // 원래 ID를 사용해 상위 계수기와 이후 하위 목록의 기본 시작값을 모두 유지한다.
        let mut edits = Vec::new();
        let mut shapes = BTreeMap::new();
        'run: for (si, section) in self.document.sections.iter().enumerate().skip(section_idx) {
            let first = if si == section_idx { para_idx } else { 0 };
            for (pi, root) in section.paragraphs.iter().enumerate().skip(first) {
                let mut pending = 0;
                let mut stop = false;
                let mut unrepresentable = false;
                numbering_flow::walk(root, &mut |p| {
                    if stop {
                        return;
                    }
                    let Some(current) = self.counted_head(section, p) else {
                        return;
                    };
                    // 같은 정의를 쓰는 번호와 개요는 한 계수기에 속한다.
                    if current.id != head.id
                        || current.level < head.level
                        || (!edits.is_empty() || pending != 0) && p.numbering_restart.is_some()
                    {
                        stop = true;
                        return;
                    }
                    // ID 0은 구역의 기본 개요를 가리킨다. 번호 문단에 쓰면
                    // 번호가 사라지고 구역 기본값이 다르면 다른 목록이 된다.
                    if id == 0
                        && (current.kind != HeadType::Outline
                            || section.section_def.outline_numbering_id != 0)
                    {
                        unrepresentable = true;
                        stop = true;
                        return;
                    }
                    pending += 1;
                    shapes.insert(p.para_shape_id, 0);
                });
                if unrepresentable {
                    return Err(HwpError::RenderError(
                        "기본 개요 번호 0으로 연결할 수 없음".into(),
                    ));
                }
                if pending != 0 {
                    edits.push((si, pi, pending));
                }
                if stop {
                    break 'run;
                }
            }
        }
        if self.document.doc_info.para_shapes.len() + shapes.len() > usize::from(u16::MAX) + 1 {
            return Err(HwpError::RenderError("문단 모양을 더 만들 수 없음".into()));
        }
        // 새 문단 모양 ID와 겹치는 결손 참조를 살려서 편집 밖의 문단까지 번호에
        // 참여시키지 않는다. 쓰기 전에 번호 순회 순서대로 같은 범위를 검사한다.
        let first_new = self.document.doc_info.para_shapes.len();
        let allocated = first_new..first_new + shapes.len();
        for section in &self.document.sections {
            for root in &section.paragraphs {
                let mut overlaps = false;
                numbering_flow::walk(root, &mut |p| {
                    overlaps |= allocated.contains(&usize::from(p.para_shape_id));
                });
                if overlaps {
                    return Err(HwpError::RenderError(
                        "새 문단 모양과 겹치는 누락 참조가 있음".into(),
                    ));
                }
            }
        }
        if let Some(definition) = new_definition {
            self.document.doc_info.numberings.push(definition);
            self.document.doc_info.raw_stream_dirty = true;
        }
        let mods = ParaShapeMods {
            numbering_id: Some(id),
            ..Default::default()
        };
        for (&base, shape) in &mut shapes {
            *shape = self.document.find_or_create_para_shape(base, &mods);
        }
        // 같은 순서로 다시 순회해 수용한 문단 수만 바꾼다. 같은 표 안에서 다른
        // 목록을 거쳐 원래 ID로 돌아오는 뒤쪽 문단까지 바꾸지 않는다.
        for (si, pi, mut pending) in edits {
            let section = &mut self.document.sections[si];
            section.raw_stream = None;
            numbering_flow::walk_mut(&mut section.paragraphs[pi], &mut |p| {
                if pending == 0 || !numbering_flow::counts(p) {
                    return;
                }
                let Some(&shape) = shapes.get(&p.para_shape_id) else {
                    return;
                };
                pending -= 1;
                p.para_shape_id = shape;
                p.numbering_restart = None;
                p.invalidate_layout_inputs();
            });
            debug_assert_eq!(pending, 0);
            self.event_log.push(DocumentEvent::ParaFormatChanged {
                section: si,
                para: pi,
            });
        }
        self.rebuild_derived_state();
        Ok(crate::document_core::helpers::json_ok())
    }
}
