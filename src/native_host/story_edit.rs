//! 머리말·꼬리말과 각주·미주를 만들고, 그 글에 커서를 넣고 빼는 명령.
//!
//! 글자 입력·지우기·모양은 표 칸과 같은 셀 경로로 기존 명령이 맡는다. 여기서는 글을 가진
//! 컨트롤 자체를 다룬다.

use serde::{Deserialize, Serialize};

use crate::document_core::native_interaction::{
    legacy_cell_path, NativeCellPathEntry, NativeStoryKind, NativeTextPosition,
    NativeTextSelection, NATIVE_CELL_PATH_MAX_DEPTH,
};
use crate::document_core::{header_footer_apply_from_u8, DocumentCore};
use crate::model::control::{Control, PageHide};

use super::editor::{NativeEditOutcome, NativeEditor};
use super::{NativeDocumentSession, NativeHostError};

/// 서식 틀 번호의 끝. 0은 빈 글이고 1~10은 쪽 번호·파일 이름 배치다.
const MAX_TEMPLATE: u8 = 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum NativeHeaderFooterField {
    PageNumber,
    PageCount,
    FileName,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum NativeStoryAction {
    /// 그 쪽의 머리말이나 꼬리말에 커서를 둔다. 없으면 만든다. `apply_to`를 비우면 지금 그
    /// 쪽에 적용되는 것을 고른다.
    OpenHeaderFooter {
        page: u32,
        is_header: bool,
        #[serde(default)]
        apply_to: Option<u8>,
    },
    DeleteHeaderFooter {
        section: u32,
        is_header: bool,
        apply_to: u8,
    },
    /// 쪽 번호·파일 이름 배치 틀로 새로 채우고 그 글에 커서를 둔다.
    ApplyHeaderFooterTemplate {
        section: u32,
        is_header: bool,
        apply_to: u8,
        template: u8,
    },
    /// 커서가 있는 머리말·꼬리말에 쪽 번호·전체 쪽수·파일 이름을 넣는다.
    InsertField { field: NativeHeaderFooterField },
    /// 커서 자리에 각주나 미주를 넣고 그 글에 커서를 둔다.
    InsertNote { endnote: bool },
    /// 커서에 붙은 주석 번호의 글로 들어간다.
    OpenNote {},
    /// 커서가 있는 주석을 번호와 함께 지우고 본문으로 나온다.
    DeleteNote {},
    /// 머리말·꼬리말이나 주석 글에서 본문으로 나온다.
    Leave {},
    /// 그 쪽의 감추기를 정한다.
    SetPageHide { page: u32, hide: NativePageHide },
}

/// 그 쪽에서 감추는 것. 문서에 저장된다.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NativePageHide {
    #[serde(default)]
    pub header: bool,
    #[serde(default)]
    pub footer: bool,
    #[serde(default)]
    pub master_page: bool,
    #[serde(default)]
    pub border: bool,
    #[serde(default)]
    pub fill: bool,
    #[serde(default)]
    pub page_number: bool,
}

impl From<&PageHide> for NativePageHide {
    fn from(hide: &PageHide) -> Self {
        Self {
            header: hide.hide_header,
            footer: hide.hide_footer,
            master_page: hide.hide_master_page,
            border: hide.hide_border,
            fill: hide.hide_fill,
            page_number: hide.hide_page_num,
        }
    }
}

impl NativeDocumentSession {
    /// 그 쪽에 적용되는 감추기. 여러 개면 조판처럼 마지막 것이다.
    pub fn page_hide(&self, revision: u64, page: u32) -> Result<NativePageHide, NativeHostError> {
        self.check_revision(revision)?;
        Ok(self
            .document()
            .page_hides_on_page(page)?
            .last()
            .map_or_else(NativePageHide::default, |hide| NativePageHide::from(*hide)))
    }

    /// 그 자리에 붙은 주석 번호의 종류.
    pub fn note_at(
        &self,
        revision: u64,
        position: &NativeTextPosition,
    ) -> Result<Option<NativeStoryKind>, NativeHostError> {
        self.check_revision(revision)?;
        Ok(note_beside(self.document(), position)?.map(|(_, kind)| kind))
    }

    /// 앞이나 뒤에서 머리말(꼬리말)을 그린 가장 가까운 쪽.
    pub fn header_footer_neighbor(
        &self,
        revision: u64,
        page: u32,
        is_header: bool,
        forward: bool,
    ) -> Result<Option<u32>, NativeHostError> {
        self.check_revision(revision)?;
        let core = self.document();
        core.find_page(page)?;
        let shows = |page: &u32| {
            core.find_page(*page).is_ok_and(|(page, _, _)| {
                if is_header {
                    page.active_header.is_some()
                } else {
                    page.active_footer.is_some()
                }
            })
        };
        Ok(if forward {
            (page + 1..core.page_count()).find(shows)
        } else {
            (0..page).rev().find(shows)
        })
    }
}

impl NativeEditor {
    pub(super) fn edit_story(
        &mut self,
        revision: u64,
        action: NativeStoryAction,
    ) -> Result<NativeEditOutcome, NativeHostError> {
        use NativeStoryAction as Action;
        self.check_edit_ready(revision)?;
        let body = matches!(
            action,
            Action::OpenHeaderFooter { .. } | Action::ApplyHeaderFooterTemplate { .. }
        )
        .then(|| self.selection().clone())
        .filter(|body| (self.session().document().native_story(&body.focus)).is_none());
        let outcome = match action {
            Action::OpenHeaderFooter {
                page,
                is_header,
                apply_to,
            } => self.open_header_footer(revision, page, is_header, apply_to),
            Action::DeleteHeaderFooter {
                section,
                is_header,
                apply_to,
            } => self.delete_header_footer(revision, section, is_header, apply_to),
            Action::ApplyHeaderFooterTemplate {
                section,
                is_header,
                apply_to,
                template,
            } => {
                self.apply_header_footer_template(revision, section, is_header, apply_to, template)
            }
            Action::InsertField { field } => self.insert_header_footer_field(revision, field),
            Action::InsertNote { endnote } => self.insert_note(revision, endnote),
            Action::OpenNote {} => self.open_note(revision),
            Action::DeleteNote {} => self.delete_note(revision),
            Action::Leave {} => self.leave_story(revision),
            Action::SetPageHide { page, hide } => self.set_page_hide(revision, page, hide),
        }?;
        if body.is_some() {
            self.story_return = body;
        }
        Ok(outcome)
    }

    fn open_header_footer(
        &mut self,
        revision: u64,
        page: u32,
        is_header: bool,
        apply_to: Option<u8>,
    ) -> Result<NativeEditOutcome, NativeHostError> {
        check_page_range(apply_to.unwrap_or(0))?;
        let shown = self
            .session()
            .header_footer(revision, page, is_header)?
            .target();
        let core = self.session().document();
        let own_section = core.find_page(page)?.0.section_index;
        let (section, apply_to) = match apply_to {
            None => shown,
            Some(apply_to) if shown.1 == apply_to && exists(core, shown.0, is_header, apply_to) => {
                shown
            }
            Some(apply_to) => (own_section, apply_to),
        };
        if exists(core, section, is_header, apply_to) {
            let start = header_footer_start(core, section, is_header, apply_to)?;
            return self.set_selection(revision, collapsed(start));
        }
        self.edit_explicit_ranges_transaction(revision, |core| {
            core.create_header_footer_native(section, is_header, apply_to)?;
            Ok(collapsed(header_footer_start(
                core, section, is_header, apply_to,
            )?))
        })
    }

    /// 머리말·꼬리말이나 주석 글에서 나온다. 주석은 본문의 번호 뒤로, 머리말은 들어오기 전 본문
    /// 자리로 간다. 그 자리를 모르거나 없어졌으면 그 구역 앞으로 간다.
    fn leave_story(&mut self, revision: u64) -> Result<NativeEditOutcome, NativeHostError> {
        match self.story_marker()? {
            Some(StoryMarker::Note(marker)) => {
                self.set_selection(revision, collapsed(marker.focus))
            }
            Some(StoryMarker::HeaderFooter(position)) => {
                if let Some(body) = self.story_return.take() {
                    if let Ok(outcome) = self.set_selection(revision, body) {
                        return Ok(outcome);
                    }
                }
                self.set_selection(revision, collapsed(position))
            }
            None => self.set_selection(revision, self.selection().clone()),
        }
    }

    fn delete_note(&mut self, revision: u64) -> Result<NativeEditOutcome, NativeHostError> {
        match self.story_marker()? {
            Some(StoryMarker::Note(marker)) => self.replace_range(revision, &marker, ""),
            _ => Err(invalid("the caret is not in a footnote or endnote")),
        }
    }

    /// 커서가 있는 글이 매달린 본문 자리.
    fn story_marker(&self) -> Result<Option<StoryMarker>, NativeHostError> {
        let core = self.session().document();
        let mut position = self.selection().focus.clone();
        let Some(story) = core.native_story(&position) else {
            return Ok(None);
        };
        let host = (story.path_length as usize)
            .checked_sub(1)
            .ok_or_else(|| invalid("missing story control"))?;
        let control = position.cell_path[host].control as usize;
        // 머리말 안 표 칸에 있어도 머리말이 매달린 문단까지 나온다.
        position.cell_path.truncate(host);
        position.scalar_offset = 0;
        position.inline_affinity = 0;
        if matches!(
            story.kind,
            NativeStoryKind::Header | NativeStoryKind::Footer
        ) {
            return Ok(Some(StoryMarker::HeaderFooter(position)));
        }
        let logical = core
            .native_text_paragraph(&position)?
            .logical_control_positions()
            .get(control)
            .copied()
            .ok_or_else(|| invalid("missing note marker"))?;
        Ok(Some(StoryMarker::Note(NativeTextSelection {
            anchor: core.native_position_at_logical(&position, logical)?,
            focus: core.native_position_at_logical(&position, logical + 1)?,
        })))
    }

    fn delete_header_footer(
        &mut self,
        revision: u64,
        section: u32,
        is_header: bool,
        apply_to: u8,
    ) -> Result<NativeEditOutcome, NativeHostError> {
        let selection = self.selection().clone();
        let removed = self.header_footer_address(section, is_header, apply_to)?;
        self.edit_explicit_ranges_transaction(revision, |core| {
            core.delete_header_footer_native(section as usize, is_header, apply_to)?;
            Ok(NativeTextSelection {
                anchor: without_control(selection.anchor, section, removed),
                focus: without_control(selection.focus, section, removed),
            })
        })
    }

    fn apply_header_footer_template(
        &mut self,
        revision: u64,
        section: u32,
        is_header: bool,
        apply_to: u8,
        template: u8,
    ) -> Result<NativeEditOutcome, NativeHostError> {
        check_page_range(apply_to)?;
        if template > MAX_TEMPLATE {
            return Err(invalid("unknown header or footer template"));
        }
        let section = section as usize;
        if section >= self.session().document().document().sections.len() {
            return Err(invalid("section index out of range"));
        }
        self.edit_explicit_ranges_transaction(revision, |core| {
            core.apply_hf_template_native(section, is_header, apply_to, template)?;
            Ok(collapsed(header_footer_start(
                core, section, is_header, apply_to,
            )?))
        })
    }

    fn insert_header_footer_field(
        &mut self,
        revision: u64,
        field: NativeHeaderFooterField,
    ) -> Result<NativeEditOutcome, NativeHostError> {
        let selection = self.selection().clone();
        let start = selection.ordered().0.clone();
        let core = self.session().document();
        let story = core.native_story(&start);
        let is_header = story.is_some_and(|story| story.kind == NativeStoryKind::Header);
        let apply_to = match (story.and_then(|story| story.apply_to), &start.cell_path[..]) {
            (Some(apply_to), [_]) => apply_to,
            _ => {
                return Err(NativeHostError::Unsupported(
                    "page fields need a caret in header or footer text".into(),
                ))
            }
        };
        let section = start.section as usize;
        if core.find_header_footer_control(
            section,
            is_header,
            header_footer_apply_from_u8(apply_to),
        ) != Some((
            start.paragraph as usize,
            start.cell_path[0].control as usize,
        )) {
            return Err(NativeHostError::Unsupported(
                "editing a second header or footer for the same page range is unsupported".into(),
            ));
        }
        let field = match field {
            NativeHeaderFooterField::PageNumber => 1,
            NativeHeaderFooterField::PageCount => 2,
            NativeHeaderFooterField::FileName => 3,
        };
        self.edit_explicit_ranges_transaction(revision, |core| {
            if selection.anchor != selection.focus {
                Self::apply_replacement(core, &selection, "")?;
            }
            core.insert_field_in_hf_native(
                section,
                is_header,
                apply_to,
                start.leaf_paragraph() as usize,
                start.scalar_offset as usize,
                field,
            )?;
            let mut end = start;
            end.scalar_offset += 1;
            end.inline_affinity = 0;
            Ok(collapsed(end))
        })
    }

    /// 그 쪽의 감추기를 정한다. 새 표식은 그 쪽 첫 글 자리에 둔다.
    fn set_page_hide(
        &mut self,
        revision: u64,
        page: u32,
        hide: NativePageHide,
    ) -> Result<NativeEditOutcome, NativeHostError> {
        if self.session().page_hide(revision, page)? == hide {
            return Ok(self.outcome(false, false));
        }
        let core = self.session().document();
        // 앞 쪽에서 이어진 표만 있는 쪽은 그 쪽에 보이는 칸에 둔다.
        let anchor = match core.page_text_start(page)? {
            Some((section, paragraph, offset)) => NativeTextPosition {
                section: section as u32,
                paragraph: paragraph as u32,
                scalar_offset: offset as u32,
                cell_path: Vec::new(),
                inline_affinity: 0,
            },
            None => {
                let body = &core.find_page(page)?.0.layout.body_area;
                core.native_hit_test(page, body.x + 1.0, body.y + 1.0)?
                    .position
            }
        };
        let selection = self.selection().clone();
        let ranks = [&selection.anchor, &selection.focus].map(|at| container_ranks(core, at));
        self.edit_explicit_ranges_transaction(revision, |core| {
            core.set_page_hide_on_page_native(
                page,
                anchor.paragraph as usize,
                &legacy_cell_path(&anchor.cell_path),
                anchor.scalar_offset as usize,
                PageHide {
                    hide_header: hide.header,
                    hide_footer: hide.footer,
                    hide_master_page: hide.master_page,
                    hide_border: hide.border,
                    hide_fill: hide.fill,
                    hide_page_num: hide.page_number,
                },
            )?;
            if hide != NativePageHide::default() && core.page_hides_on_page(page)?.is_empty() {
                return Err(NativeHostError::Unsupported(
                    "this page has no text that can carry a page hiding mark".into(),
                ));
            }
            let [anchor_ranks, focus_ranks] = ranks;
            Ok(NativeTextSelection {
                anchor: at_container_ranks(core, selection.anchor, &anchor_ranks)?,
                focus: at_container_ranks(core, selection.focus, &focus_ranks)?,
            })
        })
    }

    fn insert_note(
        &mut self,
        revision: u64,
        endnote: bool,
    ) -> Result<NativeEditOutcome, NativeHostError> {
        let caret = self.selection().ordered().1.clone();
        let core = self.session().document();
        core.native_editable_text_paragraph(&caret)?;
        if core.native_story(&caret).is_some() {
            return Err(NativeHostError::Unsupported(
                "notes cannot be placed in a header, footer or another note".into(),
            ));
        }
        if caret.cell_path.len() >= NATIVE_CELL_PATH_MAX_DEPTH {
            return Err(NativeHostError::LimitExceeded(
                "this note is nested too deeply".into(),
            ));
        }
        self.edit_explicit_ranges_transaction(revision, |core| {
            Ok(collapsed(insert_note_at(core, &caret, endnote)?))
        })
    }

    fn open_note(&mut self, revision: u64) -> Result<NativeEditOutcome, NativeHostError> {
        let core = self.session().document();
        let caret = &self.selection().focus;
        let (note, _) = note_beside(core, caret)?
            .ok_or_else(|| invalid("there is no note next to the caret"))?;
        let position = note_start(core, caret, note)?;
        self.set_selection(revision, collapsed(position))
    }

    fn header_footer_address(
        &self,
        section: u32,
        is_header: bool,
        apply_to: u8,
    ) -> Result<(usize, usize), NativeHostError> {
        check_page_range(apply_to)?;
        self.session()
            .document()
            .find_header_footer_control(
                section as usize,
                is_header,
                header_footer_apply_from_u8(apply_to),
            )
            .ok_or_else(|| invalid("this header or footer does not exist"))
    }
}

enum StoryMarker {
    /// 주석 번호 하나를 덮는 범위.
    Note(NativeTextSelection),
    /// 머리말·꼬리말이 든 문단의 앞.
    HeaderFooter(NativeTextPosition),
}

/// 커서에 붙은 주석의 컨트롤 번호와 종류. 번호 바로 뒤에 선 커서가 가리키는 주석이 먼저다.
fn note_beside(
    core: &DocumentCore,
    caret: &NativeTextPosition,
) -> Result<Option<(usize, NativeStoryKind)>, NativeHostError> {
    let paragraph = core.native_text_paragraph(caret)?;
    let logical = core.native_layout_offset(caret)?;
    Ok(paragraph
        .controls
        .iter()
        .zip(paragraph.logical_control_positions())
        .enumerate()
        .filter(|(_, (_, slot))| *slot == logical || slot + 1 == logical)
        .filter_map(|(index, (control, slot))| match control {
            Control::Footnote(_) => Some((slot, index, NativeStoryKind::Footnote)),
            Control::Endnote(_) => Some((slot, index, NativeStoryKind::Endnote)),
            _ => None,
        })
        .min_by_key(|(slot, ..)| *slot)
        .map(|(_, index, kind)| (index, kind)))
}

/// 주석을 넣고 번호 뒤 첫 글자 자리를 준다.
pub(super) fn insert_note_at(
    core: &mut DocumentCore,
    caret: &NativeTextPosition,
    endnote: bool,
) -> Result<NativeTextPosition, NativeHostError> {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Inserted {
        para_idx: Option<u32>,
        control_idx: usize,
    }

    let section = caret.section as usize;
    let paragraph = caret.paragraph as usize;
    let offset = caret.scalar_offset as usize;
    let inserted = if caret.cell_path.is_empty() {
        if endnote {
            core.insert_endnote_native(section, paragraph, offset)?
        } else {
            core.insert_footnote_native(section, paragraph, offset)?
        }
    } else {
        let path = legacy_cell_path(&caret.cell_path);
        if endnote {
            core.insert_endnote_by_path_native(section, paragraph, &path, offset)?
        } else {
            core.insert_footnote_by_path_native(section, paragraph, &path, offset)?
        }
    };
    let inserted: Inserted =
        serde_json::from_str(&inserted).map_err(|_| invalid("invalid note insertion result"))?;
    let mut host = caret.clone();
    if let Some(paragraph) = inserted.para_idx.filter(|_| host.cell_path.is_empty()) {
        host.paragraph = paragraph;
    }
    note_start(core, &host, inserted.control_idx)
}

fn note_start(
    core: &DocumentCore,
    host: &NativeTextPosition,
    control: usize,
) -> Result<NativeTextPosition, NativeHostError> {
    let mut position = story_start(host.clone(), control)?;
    position.scalar_offset = core.native_story_text_start(&position);
    Ok(position)
}

pub(super) fn header_footer_start(
    core: &DocumentCore,
    section: usize,
    is_header: bool,
    apply_to: u8,
) -> Result<NativeTextPosition, NativeHostError> {
    let (paragraph, control) = core
        .find_header_footer_control(section, is_header, header_footer_apply_from_u8(apply_to))
        .ok_or_else(|| invalid("this header or footer does not exist"))?;
    let index = |value: usize| {
        u32::try_from(value).map_err(|_| {
            NativeHostError::LimitExceeded("header or footer exceeds the address range".into())
        })
    };
    story_start(
        NativeTextPosition {
            section: index(section)?,
            paragraph: index(paragraph)?,
            scalar_offset: 0,
            cell_path: Vec::new(),
            inline_affinity: 0,
        },
        control,
    )
}

fn story_start(
    mut host: NativeTextPosition,
    control: usize,
) -> Result<NativeTextPosition, NativeHostError> {
    host.cell_path.push(NativeCellPathEntry {
        control: u32::try_from(control).map_err(|_| {
            NativeHostError::LimitExceeded("story control exceeds the address range".into())
        })?,
        cell: 0,
        paragraph: 0,
    });
    host.scalar_offset = 0;
    host.inline_affinity = 0;
    Ok(host)
}

fn exists(core: &DocumentCore, section: usize, is_header: bool, apply_to: u8) -> bool {
    core.find_header_footer_control(section, is_header, header_footer_apply_from_u8(apply_to))
        .is_some()
}

/// 지운 컨트롤 안에 있던 커서는 그 문단 앞으로, 뒤 컨트롤 안의 커서는 한 번호 앞으로 옮긴다.
fn without_control(
    mut position: NativeTextPosition,
    section: u32,
    (paragraph, control): (usize, usize),
) -> NativeTextPosition {
    if position.section != section || position.paragraph as usize != paragraph {
        return position;
    }
    if let Some(entry) = position.cell_path.first_mut() {
        match (entry.control as usize).cmp(&control) {
            std::cmp::Ordering::Less => {}
            std::cmp::Ordering::Equal => {
                position.cell_path.clear();
                position.scalar_offset = 0;
                position.inline_affinity = 0;
            }
            std::cmp::Ordering::Greater => entry.control -= 1,
        }
    }
    position
}

/// 경로가 지나는 문단마다 그 컨트롤이 글을 담는 컨트롤 가운데 몇 번째인지 센다. 감추기나
/// 책갈피 같은 표식을 넣고 빼도 이 순서는 그대로다.
pub(super) fn container_ranks(core: &DocumentCore, position: &NativeTextPosition) -> Vec<usize> {
    let mut host = position.clone();
    host.cell_path.clear();
    host.scalar_offset = 0;
    host.inline_affinity = 0;
    let mut ranks = Vec::with_capacity(position.cell_path.len());
    for entry in &position.cell_path {
        let Ok(paragraph) = core.native_text_paragraph(&host) else {
            break;
        };
        ranks.push(
            paragraph.controls[..entry.control as usize]
                .iter()
                .filter(|control| holds_text(control))
                .count(),
        );
        host.cell_path.push(entry.clone());
    }
    ranks
}

pub(super) fn at_container_ranks(
    core: &DocumentCore,
    mut position: NativeTextPosition,
    ranks: &[usize],
) -> Result<NativeTextPosition, NativeHostError> {
    let mut host = position.clone();
    host.cell_path.clear();
    host.scalar_offset = 0;
    host.inline_affinity = 0;
    for (entry, rank) in position.cell_path.iter_mut().zip(ranks) {
        entry.control = core
            .native_text_paragraph(&host)?
            .controls
            .iter()
            .enumerate()
            .filter(|(_, control)| holds_text(control))
            .nth(*rank)
            .ok_or_else(|| invalid("the caret control was lost"))?
            .0 as u32;
        host.cell_path.push(entry.clone());
    }
    let length = core.native_text_paragraph(&host)?.text.chars().count() as u32;
    position.scalar_offset = position.scalar_offset.min(length);
    Ok(position)
}

fn holds_text(control: &Control) -> bool {
    matches!(
        control,
        Control::Table(_)
            | Control::Shape(_)
            | Control::Picture(_)
            | Control::Header(_)
            | Control::Footer(_)
            | Control::Footnote(_)
            | Control::Endnote(_)
    )
}

fn collapsed(position: NativeTextPosition) -> NativeTextSelection {
    NativeTextSelection {
        anchor: position.clone(),
        focus: position,
    }
}

fn check_page_range(apply_to: u8) -> Result<(), NativeHostError> {
    if apply_to > 2 {
        return Err(invalid("invalid header or footer page range"));
    }
    Ok(())
}

fn invalid(message: &str) -> NativeHostError {
    NativeHostError::InvalidArgument(message.into())
}
