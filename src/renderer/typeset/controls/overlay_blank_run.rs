//! 글 앞·뒤 표 밑을 흐르는 빈 줄과 표가 이미 연 쪽의 대응.
//!
//! 한/글에서 글 앞·뒤 표는 본문을 밀지 않는다. 뒤따르는 빈 줄은 표 밑에서 앵커 쪽부터 차례로
//! 놓이고, 쪽을 넘길 때마다 저장 위치가 쪽 머리로 되감긴다. 여러 쪽으로 나뉜 표의 조각은
//! rhwp 흐름에서 그 쪽들을 먼저 연다. 따라서 앵커 뒤 n번째 되감김은 n번째 이어진 쪽이며,
//! 표가 이미 연 쪽이면 다시 넘기지 않는다
//! (문서 #1265: 문단 550의 표가 68·69쪽, 빈 줄 551~572는 68쪽, 573~592는 69쪽).
use crate::model::paragraph::Paragraph;
use crate::renderer::hwpunit_to_px;
use crate::renderer::typeset::{is_synthetic_line_seg, TypesetState};

/// 표가 앵커 쪽 뒤로 이미 연 쪽 수와, 앵커부터 `para_idx`까지 저장 위치가 되감긴 횟수.
/// 저장 줄이 하나라도 없거나 편집된 구간은 저장 쪽 경계의 근거가 아니다.
fn opened_pages_and_rewinds(
    st: &TypesetState,
    paragraphs: &[Paragraph],
    para_idx: usize,
) -> Option<(usize, usize)> {
    let anchor = st.behind_float_table_para?;
    if st.col_count != 1 || st.profile.session_edited() || anchor >= para_idx {
        return None;
    }
    let run = paragraphs.get(anchor..=para_idx)?;
    let mut rewinds = 0;
    let mut previous: Option<i32> = None;
    for para in run {
        if para.stored_text_partition_is_dirty()
            || para.cell_format_vpos_dirty
            || para.line_segs.is_empty()
        {
            return None;
        }
        for line in &para.line_segs {
            if is_synthetic_line_seg(line) {
                return None;
            }
            rewinds += usize::from(previous.is_some_and(|top| line.vertical_pos < top));
            previous = Some(line.vertical_pos);
        }
    }
    let first = st
        .pages
        .iter()
        .rposition(|page| TypesetState::behind_anchor_column(page, anchor).is_some())?;
    Some((st.pages.len().saturating_sub(first + 1), rewinds))
}

/// 한 줄짜리 빈 문단의 편집 원점. 현재 쪽이 아니라 저장 줄의 소속을 사용한다.
#[derive(Clone, Copy)]
pub(in crate::renderer::typeset) struct StoredBlank {
    pub page_offset: usize,
    pub top: f64,
}

pub(in crate::renderer::typeset) fn stored_blank(
    st: &TypesetState,
    paragraphs: &[Paragraph],
    para_idx: usize,
    dpi: f64,
) -> Option<StoredBlank> {
    let [line] = paragraphs.get(para_idx)?.line_segs.as_slice() else {
        return None;
    };
    let (opened, rewinds) = opened_pages_and_rewinds(st, paragraphs, para_idx)?;
    (opened > 0 && rewinds <= opened).then(|| StoredBlank {
        page_offset: rewinds,
        top: hwpunit_to_px(line.vertical_pos, dpi),
    })
}

/// 이 문단의 저장 쪽 경계를 글 앞·뒤 표의 이어진 조각이 이미 열었는가.
pub(in crate::renderer::typeset) fn boundary_already_open(
    st: &TypesetState,
    paragraphs: &[Paragraph],
    para_idx: usize,
) -> bool {
    opened_pages_and_rewinds(st, paragraphs, para_idx)
        .is_some_and(|(opened, rewinds)| rewinds > 0 && rewinds <= opened)
}

/// 표 밑 빈 줄이 끝난 뒤의 첫 문단이 표의 이어진 쪽에서 시작하는 저장 위치(px).
pub(in crate::renderer::typeset) fn stored_resume_top(
    st: &TypesetState,
    paragraphs: &[Paragraph],
    para_idx: usize,
    dpi: f64,
) -> Option<f64> {
    let (opened, rewinds) = opened_pages_and_rewinds(st, paragraphs, para_idx)?;
    (rewinds > 0 && rewinds == opened)
        .then(|| hwpunit_to_px(paragraphs[para_idx].line_segs[0].vertical_pos, dpi))
}
