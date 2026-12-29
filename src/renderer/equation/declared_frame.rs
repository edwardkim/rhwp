//! 미계산 본문을 다시 조판해도 원본이 선언한 수식 프레임은 별도 소유자다.

use crate::model::control::{DeclaredEquationFrameSource, Equation, EQUATION_LINE_MODE_BIT};

fn frame_signature(equation: &Equation) -> [u8; 32] {
    // 색 변경·호스트 이동은 수식 내부의 선언 프레임을 바꾸지 않는다.
    // 내용·글꼴·범위·크기·기준선·보호 변경에는 이전 출처를 재사용하지 않는다.
    equation.declared_frame_signature()
}

/// 호출자는 원본 본문의 저장 좌표가 미계산임을 확인하고 캐시를 비우기 전에 봉인한다.
pub(crate) fn retain_unpositioned_host_frame(equation: &mut Equation) {
    if equation.uses_hyhwpeq_font()
        && equation.common.treat_as_char
        && equation.attr & EQUATION_LINE_MODE_BIT == 0
        && equation.common.width > 0
        && equation.common.width <= i32::MAX as u32
        && equation.common.height >= equation.font_size
        && equation.common.height <= i32::MAX as u32
        && equation.font_size > 0
        && !equation.script.trim().is_empty()
        && (1..=100).contains(&equation.baseline)
    {
        equation.unpositioned_host_frame_seal = Some(DeclaredEquationFrameSource {
            signature: frame_signature(equation),
            legacy_layout: true,
        });
    }
}

pub(super) fn retains_unpositioned_host_frame(equation: &Equation) -> bool {
    equation
        .unpositioned_host_frame_seal
        .as_ref()
        .is_some_and(|source| source.legacy_layout && source.signature == frame_signature(equation))
}

pub(super) fn has_unpositioned_source_frame(equation: &Equation) -> bool {
    equation
        .unpositioned_host_frame_seal
        .as_ref()
        .is_some_and(|source| source.signature == frame_signature(equation))
}

/// 원본 서명을 보존하고 수식 프레임의 조판 세대가 바뀐 구역을 반환한다.
pub(crate) fn set_generation(
    document: &mut crate::model::document::Document,
    hangul2024: bool,
) -> Vec<usize> {
    use crate::model::control::Control;
    use crate::model::identity::walk::{walk, Node};

    let mut changed_sections = Vec::new();
    for (index, section) in document.sections.iter_mut().enumerate() {
        let mut changed = false;
        walk(&mut section.paragraphs, |node| {
            if let Node::Control(Control::Equation(equation)) = node {
                for source in [
                    &mut equation.unpositioned_host_frame_seal,
                    &mut equation.implicit_source_frame,
                ]
                .into_iter()
                .flatten()
                {
                    changed |= source.legacy_layout == hangul2024;
                    source.legacy_layout = !hangul2024;
                }
                // 이 세대는 표시 폭만 가른다. 줄과 칸의 측정은 같은 선언 상자를 쓴다.
                if let Some(source) = &mut equation.legacy_source_frame_seal {
                    source.legacy_layout = !hangul2024;
                }
            }
            Ok(())
        })
        .expect("목표 수식 세대 전달은 실패하지 않는다");
        if changed {
            changed_sections.push(index);
        }
    }
    changed_sections
}
