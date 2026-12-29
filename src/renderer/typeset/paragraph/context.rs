//! 문단 구성에 필요한 엔진 관측값의 읽기 전용 경계.
//!
//! 생성 시 값을 미리 읽거나 RefCell을 빌리지 않는다. 각 조회가 기존 구성 경로의
//! get/borrow 위치에서 실행되도록 하며, 구성 모듈에는 set/borrow_mut를 노출하지 않는다.

use std::cell::{Cell, Ref, RefCell};

use crate::model::paragraph::{LineSeg, Paragraph};
use crate::model::provenance::LayoutCompatibilityProfile;
use crate::renderer::float_placement::FloatCarveEvidence;
use crate::renderer::style_resolver::ResolvedStyleSet;

pub(in crate::renderer::typeset) struct ParagraphFormatContext<'a> {
    dpi: f64,
    profile: &'a Cell<LayoutCompatibilityProfile>,
    uniform_filler_ladder: &'a Cell<bool>,
    float_carve_evidence: &'a RefCell<Vec<FloatCarveEvidence>>,
    next_stored_vpos: Option<i32>,
}

impl<'a> ParagraphFormatContext<'a> {
    pub(in crate::renderer::typeset) fn new(
        dpi: f64,
        profile: &'a Cell<LayoutCompatibilityProfile>,
        uniform_filler_ladder: &'a Cell<bool>,
        float_carve_evidence: &'a RefCell<Vec<FloatCarveEvidence>>,
        next_stored_vpos: Option<i32>,
    ) -> Self {
        Self {
            dpi,
            profile,
            uniform_filler_ladder,
            float_carve_evidence,
            next_stored_vpos,
        }
    }

    /// 본문 흐름에서 구성 중인 문단 바로 뒤 문단이 시작하는 저장 자리(없으면 None).
    /// [`next_paragraph_stored_origin`] 이 문단 사이 간격을 뺀 값이다.
    pub(super) fn next_stored_vpos(&self) -> Option<i32> {
        self.next_stored_vpos
    }

    pub(super) fn dpi(&self) -> f64 {
        self.dpi
    }

    pub(super) fn profile(&self) -> LayoutCompatibilityProfile {
        self.profile.get()
    }

    pub(super) fn uniform_filler_ladder(&self) -> bool {
        self.uniform_filler_ladder.get()
    }

    pub(super) fn float_carve_evidence(&self) -> Ref<'_, Vec<FloatCarveEvidence>> {
        self.float_carve_evidence.borrow()
    }
}

/// `para` 바로 뒤 문단 `next` 가 저장 사다리에서 시작하는 자리(HWPUNIT).
///
/// 두 저장 줄 사이가 앞 문단의 줄 전진에 앞 문단 뒤 간격과 뒤 문단 앞 간격을 더한 값이면 그
/// 간격은 줄이 아니라 문단 사이의 몫이므로 뺀다. 그 밖에는 뒤 문단의 첫 저장 줄 자리 그대로다.
pub(crate) fn next_paragraph_stored_origin(
    para: &Paragraph,
    next: &Paragraph,
    styles: &ResolvedStyleSet,
    dpi: f64,
) -> Option<i32> {
    let synthetic = |line: &LineSeg| line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0;
    let next_top = next
        .line_segs
        .first()
        .filter(|line| !synthetic(line))?
        .vertical_pos;
    let Some(last) = para.line_segs.last().filter(|line| !synthetic(line)) else {
        return Some(next_top);
    };
    let style = |para: &Paragraph| styles.para_styles.get(usize::from(para.para_shape_id));
    let spacing = style(para).map_or(0.0, |style| style.spacing_after)
        + style(next).map_or(0.0, |style| style.spacing_before);
    let own_end =
        i64::from(last.vertical_pos) + i64::from(last.line_height) + i64::from(last.line_spacing);
    let gap = i64::from(next_top) - own_end;
    let spacing = i64::from(crate::renderer::px_to_hwpunit(spacing, dpi));
    if gap > 0 && (gap - spacing).abs() <= 1 {
        return i32::try_from(own_end).ok();
    }
    Some(next_top)
}
