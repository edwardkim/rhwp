//! 선택 문자열을 생략한 수식에서 큰 대괄호가 감싼 분수를 분자·분모로 갖는 겹분수의 표시 계약.
//!
//! 문서 #668 147쪽 두 수식을 한/글 2020에서 인쇄하고, 선언 폭·높이만 바꾼 저장본을 다시 인쇄해
//! 확인한 em 비율이다. 자연 폭과 높이는 선언 크기 35270×5082 HWPUNIT(11pt)과 같다.

use super::{
    implicit_legacy::{atom, cjk_text, has_cjk},
    legacy, EqLayout, EqNode, LayoutBox, LayoutKind,
};

fn simple_fraction(node: &EqNode) -> bool {
    matches!(node.ungrouped(), EqNode::Fraction { numer, denom } if atom(numer) && atom(denom))
}

fn bracketed_fraction(node: &EqNode) -> bool {
    match node.ungrouped() {
        EqNode::Row(items) if items.len() == 1 => bracketed_fraction(&items[0]),
        EqNode::Paren { left, right, body } if left == "[" && right == "]" => {
            let body = match body.ungrouped() {
                EqNode::Row(items) if items.len() == 1 => &items[0],
                body => body,
            };
            simple_fraction(body)
        }
        _ => false,
    }
}

fn nested_fraction(node: &EqNode) -> bool {
    matches!(node.ungrouped(), EqNode::Fraction { numer, denom }
        if bracketed_fraction(numer) && bracketed_fraction(denom))
}

fn bracket(node: &EqNode) -> Option<&str> {
    match node.ungrouped() {
        EqNode::Symbol(text) | EqNode::MathSymbol(text) if matches!(text.as_str(), "[" | "]") => {
            Some(text)
        }
        _ => None,
    }
}

/// 글줄 안의 대괄호·글자와 겹분수만 있는 한 줄 수식인가.
pub(super) fn supports(node: &EqNode) -> bool {
    fn line(node: &EqNode) -> bool {
        match node {
            EqNode::Row(items) => items.iter().all(line),
            _ => {
                atom(node)
                    || bracket(node).is_some()
                    || simple_fraction(node)
                    || nested_fraction(node)
            }
        }
    }
    fn owns_nested(node: &EqNode) -> bool {
        match node {
            EqNode::Row(items) => items.iter().any(owns_nested),
            _ => nested_fraction(node),
        }
    }
    line(node) && owns_nested(node)
}

impl EqLayout {
    /// 겹분수가 있는 줄의 문자·대괄호 전진. 해당하지 않는 노드는 기존 경로가 소유한다.
    pub(super) fn layout_nested_fraction_node(&self, node: &EqNode, fs: f64) -> Option<LayoutBox> {
        match node {
            EqNode::Text(text) if super::super::text_has_cjk(text) => {
                // 한글과 숫자의 원점 간격은 10.8pt와 5.4pt로 정확히 두 배다.
                Some(cjk_text(text, fs, 1.0))
            }
            // 백분율과 곱셈 기호는 영문자와 달리 기울이지 않는다.
            EqNode::Text(text) | EqNode::Symbol(text) | EqNode::MathSymbol(text)
                if matches!(text.as_str(), "%" | "×") =>
            {
                Some(legacy::text(text, fs))
            }
            EqNode::Fraction { numer, denom } => Some(legacy::fraction(
                self.layout_node(numer, fs),
                self.layout_node(denom, fs),
                fs,
            )),
            EqNode::Paren { left, right, body } => {
                let body = self.layout_node(body, fs);
                Some(stretched_brackets(left, right, body, fs))
            }
            _ => None,
        }
    }
}

/// 큰 대괄호의 전진은 본체보다 1.05em 넓고, 여는 괄호와 본체는 0.23em·0.64em에서 시작한다.
fn stretched_brackets(left: &str, right: &str, body: LayoutBox, fs: f64) -> LayoutBox {
    let body_width = body.width;
    let mut value = legacy::parentheses(left, right, body, fs);
    value.width = body_width + fs * 1.05;
    if let LayoutKind::Row(items) = &mut value.kind {
        let origins = [fs * 0.23, fs * 0.64, fs * 0.64 + body_width + fs * 0.115];
        for (item, x) in items.iter_mut().zip(origins) {
            item.x = x;
        }
    }
    value
}

/// 앞 항의 종류가 정하는 여백. 공백 노드는 자기 폭을 따로 가지므로 건너뛴다.
pub(super) fn leading_gap(nodes: &[EqNode], index: usize, boxes: &[LayoutBox], fs: f64) -> f64 {
    let Some(previous) = (0..index)
        .rev()
        .find(|&at| !matches!(nodes[at], EqNode::Space(_) | EqNode::Empty))
    else {
        return 0.0;
    };
    let after_fraction = matches!(nodes[previous].ungrouped(), EqNode::Fraction { .. });
    match nodes[index].ungrouped() {
        EqNode::Symbol(text) | EqNode::MathSymbol(text) => match text.as_str() {
            "×" if after_fraction => fs * 0.146,
            "[" if has_cjk(&boxes[previous]) => fs * 0.055,
            "]" => fs * 0.055,
            _ => 0.0,
        },
        _ => 0.0,
    }
}
