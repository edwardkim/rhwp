//! 수식 글줄의 끝과 인접 연산자 경계에서 자동 여백을 중복 예약하지 않는다.
//! 명시적인 Space는 별도 요소로 보존한다. 실제 glyph와 양쪽 여백을 같은 Row로 전달한다.

use super::{estimate_text_width, source_font_symbol, EqLayout, EqNode, LayoutBox, LayoutKind};

pub(super) fn is_dot_or_set_operator(text: &str) -> bool {
    matches!(text, "⋯" | "…" | "∩" | "∪")
}

/// 명시적인 공백은 자동 연산자 간격을 지우는 인접 경계가 아니다.
/// 한컴 Print의 `x<`-2`와 `x=-2`는 이 경계에서 서로 다른 전진을 갖는다.
fn explicit_gap(nodes: &[EqNode], left: usize, right: usize) -> bool {
    nodes[left + 1..right]
        .iter()
        .any(|node| matches!(node.ungrouped(), EqNode::Space(_)))
}

fn opening_delimiter(node: &EqNode) -> bool {
    match node.ungrouped() {
        EqNode::Symbol(text) => matches!(text.as_str(), "(" | "[" | "{"),
        EqNode::Decoration { body, .. } | EqNode::FontStyle { body, .. } => opening_delimiter(body),
        _ => false,
    }
}

/// 분수·근호의 끝 여백·닫는 괄호의 점유 뒤에 연산자 앞 여백을 중복 예약하지 않는다.
fn reserves_operator_gap(node: &EqNode, hancom_eqn: bool) -> bool {
    match node.ungrouped() {
        EqNode::Fraction { .. } | EqNode::Sqrt { .. } => true,
        EqNode::Matrix { style, .. } => !matches!(
            style,
            super::MatrixStyle::Ladder | super::MatrixStyle::ShortLadder
        ),
        // 독립 Print의 벡터 합·괄호식은 장식 점유 뒤 앞 연산자 여백을 다시 더하지 않는다.
        // 장식 본체의 좌우 여유와 연산자 뒤 여백은 각각 별도로 보존한다.
        EqNode::Decoration {
            kind:
                super::super::symbols::DecoKind::Bar
                | super::super::symbols::DecoKind::Vec
                | super::super::symbols::DecoKind::Dyad,
            ..
        } => true,
        // 글꼴 이름을 저장하지 않은 수식도 같다(docs#788 34·36쪽 `hat{Y} =162`, 한컴 2020 Print 16pt:
        // Y 원점에서 등호까지 16.96px = Y 전진 0.795em).
        EqNode::Decoration {
            kind: super::super::symbols::DecoKind::Hat,
            ..
        } if hancom_eqn => true,
        EqNode::Paren { right, .. } => !right.is_empty(),
        EqNode::FontStyle { body, .. } | EqNode::Color { body, .. } => {
            reserves_operator_gap(body, hancom_eqn)
        }
        EqNode::Row(items) => items
            .last()
            .is_some_and(|item| reserves_operator_gap(item, hancom_eqn)),
        _ => false,
    }
}

fn ends_with_script(node: &EqNode) -> bool {
    match node.ungrouped() {
        EqNode::Superscript { .. } | EqNode::Subscript { .. } => true,
        EqNode::FontStyle { body, .. } => ends_with_script(body),
        EqNode::Row(items) => items.last().is_some_and(ends_with_script),
        _ => false,
    }
}

/// [#10149] HYhwpEQ의 둥근 괄호 앞 자동 간격. 한컴의 8·11·16·22pt 인쇄에서
/// 첨자 끝에 바로 붙은 괄호만 0.10em을 차지한다. 명시 공백은 자체 폭을 보존하고
/// 일반 피연산자 간격을 쓴다. 연속된 닫는 괄호는 한 묶음으로 둔다.
fn paren_gap_em(previous: &EqNode, adjacent: bool) -> f64 {
    const OPERAND_GAP: f64 = 0.07;
    match previous.ungrouped() {
        EqNode::Text(_) | EqNode::Number(_) | EqNode::Function(_) => OPERAND_GAP,
        EqNode::Superscript { .. } | EqNode::Subscript { .. } | EqNode::SubSup { .. } => {
            if adjacent {
                0.10
            } else {
                OPERAND_GAP
            }
        }
        EqNode::Symbol(text) | EqNode::MathSymbol(text)
            if matches!(text.as_str(), "'" | "′" | "″")
                || (text.chars().count() == 1
                    && text.chars().all(
                        |ch| matches!(ch, '\u{0391}'..='\u{03A9}' | '\u{03B1}'..='\u{03C9}'),
                    )) =>
        {
            OPERAND_GAP
        }
        EqNode::Row(items) => {
            let Some(last) = items
                .iter()
                .rposition(|item| !matches!(item.ungrouped(), EqNode::Space(_) | EqNode::Empty))
            else {
                return 0.0;
            };
            paren_gap_em(
                &items[last],
                adjacent && !explicit_gap(items, last, items.len()),
            )
        }
        EqNode::FontStyle { body, .. } | EqNode::Color { body, .. } => paren_gap_em(body, adjacent),
        _ => 0.0,
    }
}

fn boundary_element(node: &EqNode, first: bool) -> &EqNode {
    match node.ungrouped() {
        EqNode::Row(items) => {
            let mut significant = items
                .iter()
                .filter(|item| !matches!(item.ungrouped(), EqNode::Space(_) | EqNode::Empty));
            let edge = if first {
                significant.next()
            } else {
                significant.next_back()
            };
            edge.map_or(node, |item| boundary_element(item, first))
        }
        // rm/it의 시작에서 바깥 연산자 문맥이 끊긴다. 끝 연산자는
        // 원래 뒤쪽 간격을 계속 소유한다.
        EqNode::FontStyle { style, .. }
            if first
                && matches!(
                    style,
                    super::super::symbols::FontStyleKind::Roman
                        | super::super::symbols::FontStyleKind::Italic
                ) =>
        {
            node
        }
        EqNode::FontStyle { body, .. } => boundary_element(body, first),
        // 현대 한컴 COLOR는 내부 행의 여백을 유지하지만, 그 끝 연산자를
        // 바깥 행의 연산자로 전파하지 않는다. 일반 Group은 위에서 계속 보존한다.
        EqNode::Color { .. } => node,
        EqNode::Superscript { base, .. }
        | EqNode::Subscript { base, .. }
        | EqNode::SubSup { base, .. }
            if first =>
        {
            boundary_element(base, true)
        }
        _ => node,
    }
}

impl EqLayout {
    fn operator_text<'a>(&self, node: &'a EqNode) -> Option<&'a str> {
        match node.ungrouped() {
            EqNode::Symbol(text) | EqNode::MathSymbol(text)
                if super::super::hancom_glyphs::is_operator(text)
                    || super::super::symbols::is_binary_symbol(text)
                    || matches!(
                        text.as_str(),
                        "=" | "≡" | "≠" | "<" | ">" | "≤" | "≥" | "≺" | "≻"
                    )
                    || (!self.legacy_hft_metrics && is_dot_or_set_operator(text)) =>
            {
                Some(text)
            }
            _ => None,
        }
    }

    fn row_operator_metrics(&self, text: &str, fs: f64) -> Option<(f64, f64)> {
        source_font_symbol::operator_metrics(text, fs, self.dpi)
    }

    fn before_operator_gap(
        &self,
        previous: &EqNode,
        adjacent: bool,
        source: bool,
        padding: f64,
        fs: f64,
        relation: bool,
    ) -> f64 {
        if (adjacent
            && self
                .operator_text(boundary_element(previous, false))
                .is_some())
            || opening_delimiter(previous)
            || (source && adjacent && reserves_operator_gap(previous, self.hat_holds_operator_gap))
        {
            0.0
        } else if source && ends_with_script(previous) {
            padding.max(fs * if relation { 0.3 } else { 0.2 })
        } else {
            padding
        }
    }

    /// 연산자 기저의 오른쪽 자동 간격은 부착 첨자 앞에서 한 번 예약한다.
    /// 바깥 행은 왼쪽 경계만 연산자로 읽고 첨자 끝을 다시 연산자로 읽지 않는다.
    pub(super) fn script_base_operator_gap(&self, base: &EqNode, fs: f64) -> f64 {
        if !self.hancom_math_face {
            return 0.0;
        }
        self.operator_text(boundary_element(base, false))
            .and_then(|text| self.row_operator_metrics(text, fs))
            .map_or(0.0, |(_, gap)| gap)
    }

    /// & 칸 경계의 연산자도 왼쪽 항이 소비한 여유를 한 번만 센다.
    pub(super) fn alignment_boundary_gap(&self, left: &EqNode, right: &EqNode, fs: f64) -> f64 {
        let Some(text) = self.operator_text(boundary_element(right, true)) else {
            return 0.0;
        };
        let source = self.row_operator_metrics(text, fs);
        self.before_operator_gap(
            left,
            true,
            source.is_some(),
            source.map_or(fs * 0.15, |(_, pad)| pad),
            fs,
            super::super::symbols::is_relation_symbol(text),
        )
    }

    /// #으로 나눈 행에서 명시한 얇은 공백 뒤의 관계 기호는 왼쪽 여백도 소유한다.
    /// 첫 유효 항의 자동 간격을 생략하는 row_children과 별개로 이 행의 원점에 한 번만 더한다.
    pub(super) fn indented_relation_gap(&self, row: &EqNode, fs: f64) -> f64 {
        if !self.uses_modern_hyhwpeq_commands() {
            return 0.0;
        }
        let EqNode::Row(items) = row else {
            return 0.0;
        };
        if !matches!(items.first(), Some(EqNode::Space(super::SpaceKind::Thin))) {
            return 0.0;
        }
        self.operator_text(boundary_element(row, true))
            .filter(|text| super::super::symbols::is_relation_symbol(text))
            .and_then(|text| self.row_operator_metrics(text, fs))
            .map_or(0.0, |(_, gap)| gap)
    }

    pub(super) fn row_children(&self, nodes: &[EqNode], fs: f64) -> Vec<LayoutBox> {
        if self.legacy_equation || self.implicit_legacy_font {
            return super::legacy::row_children(self, nodes, fs);
        }
        let significant: Vec<usize> = nodes
            .iter()
            .enumerate()
            .filter(|(_, node)| !matches!(node.ungrouped(), EqNode::Space(_) | EqNode::Empty))
            .map(|(index, _)| index)
            .collect();
        let mut next_position = 0;
        nodes
            .iter()
            .map(|node| {
                let mut result = self.layout_node(node, fs);
                if self.legacy_hft_metrics {
                    return result;
                }
                if matches!(node.ungrouped(), EqNode::Space(_) | EqNode::Empty) {
                    return result;
                }
                let position = next_position;
                next_position += 1;
                if self.hancom_math_face
                    && position > 0
                    && matches!(node.ungrouped(), EqNode::Symbol(text) if matches!(text.as_str(), "(" | ")"))
                {
                    let previous = significant[position - 1];
                    let adjacent = !explicit_gap(nodes, previous, significant[position]);
                    let left = fs * paren_gap_em(&nodes[previous], adjacent);
                    if left == 0.0 {
                        return result;
                    }
                    let width = result.width + left;
                    result.x = left;
                    return LayoutBox {
                        font_size: fs,
                        x: 0.0,
                        y: 0.0,
                        width,
                        height: result.height,
                        baseline: result.baseline,
                        kind: LayoutKind::Row(vec![result]),
                    };
                }
                if !self.hancom_math_face && !self.hancom_eqn {
                    return result;
                }
                // 항 묶음의 경계에도 바깥 피연산자의 연산자 문맥을 전달한다.
                // 첨자 결합과 명시적 그룹은 보존하고 경계 여백만 한 번 소비한다.
                let Some(operator) = self.operator_text(node) else {
                    let edge_metrics = |first| {
                        let text = self.operator_text(boundary_element(node, first))?;
                        self.row_operator_metrics(text, fs)
                            .map(|(_, pad)| (pad, super::super::symbols::is_relation_symbol(text)))
                    };
                    let left = edge_metrics(true).map_or(0.0, |(pad, relation)| {
                        if position == 0 {
                            return 0.0;
                        }
                        self.before_operator_gap(
                            &nodes[significant[position - 1]],
                            !explicit_gap(nodes, significant[position - 1], significant[position]),
                            true,
                            pad,
                            fs,
                            relation,
                        )
                    });
                    let right = edge_metrics(false).map_or(0.0, |(pad, _)| {
                        if position + 1 == significant.len()
                            || (self
                                .operator_text(boundary_element(&nodes[significant[position + 1]], true))
                                .is_some()
                                && !explicit_gap(
                                    nodes,
                                    significant[position],
                                    significant[position + 1],
                                ))
                        {
                            0.0
                        } else {
                            pad
                        }
                    });
                    if left == 0.0 && right == 0.0 {
                        return result;
                    }
                    let width = result.width + left + right;
                    result.x += left;
                    return LayoutBox {
                        font_size: fs,
                        x: 0.0,
                        y: 0.0,
                        width,
                        height: result.height,
                        baseline: result.baseline,
                        kind: LayoutKind::Row(vec![result]),
                    };
                };
                let text = match &result.kind {
                    LayoutKind::Symbol(text) => text.as_str(),
                    LayoutKind::FontGlyph { text, .. } => text.as_str(),
                    LayoutKind::HancomGlyphs(_) => operator,
                    _ => return result,
                };
                // 자동 간격은 원본 연산자의 계약을 소비한다. 표시 글리프 런의
                // 종류로 바꾸면 같은 연산자가 그룹 안팎에서 다른 여백을 갖는다.
                // HancomGlyphs의 실제 전진폭은 아래에서 그대로 보존한다.
                let source_metrics = self.row_operator_metrics(text, fs);
                let padding = source_metrics.map_or(fs * 0.15, |(_, padding)| padding);
                let left = if position == 0 {
                    0.0
                } else {
                    self.before_operator_gap(
                        &nodes[significant[position - 1]],
                        !explicit_gap(nodes, significant[position - 1], significant[position]),
                        source_metrics.is_some(),
                        padding,
                        fs,
                        super::super::symbols::is_relation_symbol(text),
                    )
                };
                let right = if position + 1 == significant.len()
                    || (self
                        .operator_text(boundary_element(&nodes[significant[position + 1]], true))
                        .is_some()
                        && !explicit_gap(nodes, significant[position], significant[position + 1]))
                {
                    0.0
                } else {
                    padding
                };
                let glyph_width = source_metrics
                    .map_or_else(|| estimate_text_width(text, fs, false), |(width, _)| width);
                if let LayoutKind::HancomGlyphs(run) = &mut result.kind {
                    for position in &mut run.positions {
                        *position += left;
                    }
                    run.width += left + right;
                    result.width = run.width;
                    return result;
                }
                result.x = left;
                result.width = glyph_width;
                LayoutBox {
                    font_size: fs,
                    x: 0.0,
                    y: 0.0,
                    width: left + glyph_width + right,
                    height: result.height,
                    baseline: result.baseline,
                    kind: LayoutKind::Row(vec![result]),
                }
            })
            .collect()
    }
}
