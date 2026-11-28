//! 한컴이 문서를 열면서 수식의 정렬 방식을 결정하는 경계를 보존한다.

use crate::model::control::{Control, Equation};
use crate::model::document::Document;
use crate::model::identity::walk::{walk, walk_ref, Node, RefNode};

/// 본문이 없는 MATRIX가 문서에 있으면 EQALIGN은 행별 원점을 소비한다.
/// 동일한 6쪽 저장본에서 마지막 수식만 MATRIX, MATRIX{}, 정상 MATRIX,
/// PILE, EQALIGN으로 바꾸어 한컴 Print를 비교했다. 앞쪽 동일 수식의
/// 두 행이 원점을 공유한 것은 MATRIX의 본문이 비었거나 빠진 경우다.
/// 다른 문서는 &의 공통 열 정렬을 유지한다.
pub(crate) fn prepare(document: &mut Document) {
    let mut has_incomplete_matrix = false;
    let mut uses_alignment = false;
    for section in &document.sections {
        let mut collect = |node: RefNode<'_>| {
            if let RefNode::Control(Control::Equation(equation)) = node {
                if is_current_equation(equation) {
                    has_incomplete_matrix |= !has_incomplete_matrix
                        && super::document_script::has_matrix_without_body(equation);
                    uses_alignment |= super::document_script::contains_command_candidate(
                        &equation.script,
                        b"EQALIGN",
                    );
                }
            }
            Ok(())
        };
        walk_ref(
            &section.paragraphs,
            &crate::storage::Unbounded,
            &mut collect,
        )
        .unwrap();
        for master in &section.section_def.master_pages {
            walk_ref(&master.paragraphs, &crate::storage::Unbounded, &mut collect).unwrap();
        }
    }
    if !uses_alignment {
        return;
    }
    for section in &mut document.sections {
        let mut apply = |node: &mut Node<'_>| {
            if let Node::Control(Control::Equation(equation)) = node {
                equation.align_equation_rows_independently = has_incomplete_matrix
                    && is_current_equation(equation)
                    && super::document_script::contains_command_candidate(
                        &equation.script,
                        b"EQALIGN",
                    );
            }
            Ok(())
        };
        walk(&mut section.paragraphs, &mut apply).expect("수식 배치 표시만 갱신한다");
        for master in &mut section.section_def.master_pages {
            walk(&mut master.paragraphs, &mut apply).expect("수식 배치 표시만 갱신한다");
        }
    }
}

fn is_current_equation(equation: &Equation) -> bool {
    equation.uses_hyhwpeq_font() && !equation.uses_legacy_display()
}
