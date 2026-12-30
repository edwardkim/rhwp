//! 교차 런 탭의 저장 전진과 현재 프레임의 정렬 정지를 구분한다.

use super::{
    estimate_text_width, estimate_text_width_exact, find_next_tab_stop, TabStop, TextStyle,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum PendingTab {
    /// 유효한 저장 줄에서 이미 정렬된 다음 블록의 시작점이다.
    StoredStart {
        position: f64,
        fill_type: u8,
    },
    /// `tab_start`는 탭 앞 글이 끝나는 자리다. 탭은 이 자리보다 뒤로 물러나지 않는다.
    Right {
        position: f64,
        tab_start: f64,
        fill_type: u8,
    },
    Center {
        position: f64,
        tab_start: f64,
        fill_type: u8,
    },
}

impl PendingTab {
    /// 측정과 배치는 같은 단 기준 시작을 소비한다. 저장 전진에는 폭을 다시 빼지 않는다.
    /// 정렬할 글이 정지까지의 폭보다 길면 탭은 나아가지 않고 앞 글에 바로 이어진다
    /// (문서 #346 5쪽 `○ \t(유사사례) …`, 같은 런 안의 탭과 같은 규칙).
    pub(super) fn block_start(self, block_width: f64) -> f64 {
        match self {
            Self::StoredStart { position, .. } => position,
            Self::Right {
                position,
                tab_start,
                ..
            } => (position - block_width).max(tab_start),
            Self::Center {
                position,
                tab_start,
                ..
            } => (position - block_width / 2.0).max(tab_start),
        }
    }

    pub(super) fn is_right_alignment(self) -> bool {
        matches!(self, Self::Right { .. })
    }

    /// 저장 전진은 가시 블록뿐 아니라 그 앞 공백 런의 시작도 소유한다.
    pub(super) fn blank_start(self, current: f64) -> f64 {
        match self {
            Self::StoredStart { position, .. } => position,
            _ => current,
        }
    }

    /// 저장 전진은 공백 앞까지다. 아직 정렬할 정지와 달리 후속 공백을 소비한다.
    pub(crate) fn carry_over_blank(self, text: &str, style: &TextStyle) -> Self {
        match self {
            Self::StoredStart {
                position,
                fill_type,
            } => Self::StoredStart {
                position: position + estimate_text_width_exact(text, style),
                fill_type,
            },
            _ => self,
        }
    }
}

/// `extensions`는 composition과 출력 프로필이 수용한 현재 런의 기하만 전달한다.
/// 저장 줄 부재·재조판·HWP3 재정렬은 생산자에서 저장 전진을 제거한다.
#[allow(clippy::too_many_arguments)]
pub(crate) fn resolve_last_tab_pending(
    run_text: &str,
    last_inline_idx: usize,
    extensions: &[[u16; 7]],
    style: &TextStyle,
    stops: &[TabStop],
    tab_width: f64,
    auto_right: bool,
    available_width: f64,
) -> Option<PendingTab> {
    let last_tab = run_text.rfind('\t')?;
    let before = &run_text[..last_tab];
    if let Some(ext) = extensions
        .get(last_inline_idx)
        .filter(|ext| !crate::model::paragraph::tab_ext_is_placeholder(ext))
    {
        match ext[2] >> 8 {
            0 | 1 => return None,
            kind @ (2 | 3) if kind == 2 || (ext[2] & 0xff) != 0 => {
                // 유효한 저장 리더 가운데 탭은 오른쪽 탭과 같이 이미 정렬한
                // 전진을 가진다. 후속 글꼴 런마다 다시 중앙 정렬하지 않는다.
                // HWP5와 HWPX의 width는 하위·상위 16비트를 합친 저장 전진이다.
                // 자동 우측 속성도 유효한 저장 줄의 전진을 무효화하지 않는다.
                // 재조판·저장 줄 부재는 생산자가 제거하므로 그때만 아래 동적 정지를 쓴다.
                let width_hu = u32::from(ext[0]) | (u32::from(ext[1]) << 16);
                if width_hu > 0 {
                    return Some(PendingTab::StoredStart {
                        position: style.line_x_offset
                            + estimate_text_width_exact(before, style)
                            + f64::from(width_hu) * 96.0 / 7200.0
                            + estimate_text_width_exact(&run_text[last_tab + 1..], style),
                        fill_type: (ext[2] & 0xff) as u8,
                    });
                }
            }
            3 => {}
            _ => return None,
        }
    }
    let tab_start = style.line_x_offset + estimate_text_width(before, style);
    let (position, kind, fill_type) = find_next_tab_stop(
        tab_start,
        stops,
        if tab_width > 0.0 { tab_width } else { 48.0 },
        auto_right,
        available_width,
        style.text_start_offset,
    );
    match kind {
        1 => Some(PendingTab::Right {
            position,
            tab_start,
            fill_type,
        }),
        2 => Some(PendingTab::Center {
            position,
            tab_start,
            fill_type,
        }),
        _ => None,
    }
}

/// 저장 줄이 마지막 탭을 왼쪽 탭의 전진으로 적었으면 다음 런은 그 끝에서 시작한다.
/// 뒤 내용이 쪽 번호라는 이유로 문단의 오른쪽 탭 정지에 다시 맞추지 않는다
/// (docs 281 3쪽 차례: 저장 폭의 끝이 오른쪽 정지보다 27px 앞에 있다).
pub(super) fn stored_left_advance_owns_next_run(run_text: &str, extensions: &[[u16; 7]]) -> bool {
    let tabs = run_text.chars().filter(|&ch| ch == '\t').count();
    tabs.checked_sub(1)
        .and_then(|last| extensions.get(last))
        .is_some_and(|ext| {
            ext[2] >> 8 == 1
                && (ext[0] != 0 || ext[1] != 0)
                && !crate::model::paragraph::tab_ext_is_placeholder(ext)
        })
}
