//! 부착 첨자의 인자 경계와 문서 오류 이후 입력 중단.

use super::*;

impl EqParser {
    /// 현재 중괄호 그룹이 끝난 자리에 가는 공백(`)과 첨자가 이어지는지 토큰만 보고 확인한다.
    pub(super) fn group_precedes_spaced_script(&self) -> bool {
        if self.current_type() != TokenType::LBrace {
            return false;
        }
        let mut depth = 0usize;
        let mut rest = self.tokens[self.pos..].iter();
        for token in rest.by_ref() {
            match token.ty {
                TokenType::LBrace => depth += 1,
                TokenType::RBrace => depth -= 1,
                _ => {}
            }
            if depth == 0 {
                break;
            }
        }
        rest.next()
            .is_some_and(|token| token.ty == TokenType::Whitespace && token.value == "`")
            && rest.next().is_some_and(|token| {
                matches!(token.ty, TokenType::Subscript | TokenType::Superscript)
            })
    }

    /// 첨자(subscript/superscript) 파싱 시도
    /// 한컴 수식에서 함수/기호 뒤에 Thin 공백(`)이 오고 첨자가 따라오는 패턴이 일반적이므로,
    /// Thin 공백 뒤에 첨자가 있으면 공백을 건너뛰고 첨자를 파싱한다.
    pub(super) fn try_parse_scripts(&mut self, base: EqNode) -> EqNode {
        let mut result = base;
        // 구형 명시적 그룹 기저는 첫 첨자 안으로 뒤 첨자를 이어받는다.
        // 일반 a_b^c의 병렬 슬롯과 {a}_b^c의 중첩 소속을 구분한다.
        // 독립 세대·순서·중괄호 Print: f4eb7352-d61b-4cdc-956b-46934265d01c.
        let grouped_legacy_base = self.legacy_display && matches!(result, EqNode::Group(_));
        let mut has_sub = false;
        let mut has_sup = false;
        let mut sub = None;
        let mut sup = None;

        loop {
            if self.at_end() || (self.document_terms && self.pos >= self.term_limit) {
                break;
            }
            // Thin 공백(`) 뒤에 첨자가 오면 첨자 결합은 유지하되(과거 exam_math
            // `log`_{2}` 첨자 파싱 실패 수정), 공백의 시각 폭은 base 뒤에 보존한다.
            // 한컴은 `a_{2}` 와 `` a`_{2} `` 를 다르게 렌더한다 — 공백 토큰을
            // 삭제만 하면 첨자가 붙는 위치(가로)와 AST 정보가 함께 사라진다(#5534).
            // Subscript/Superscript 레이아웃은 base box 오른쪽 끝에 첨자를 두므로
            // base 를 Row[base, Space(Thin)] 로 감싸면 첨자가 1/4 공백만큼
            // 오른쪽에 놓인다.
            if self.current_type() == TokenType::Whitespace && self.current_value() == "`" {
                let next_pos = self.pos + 1;
                if next_pos < self.tokens.len() {
                    let next_ty = self.tokens[next_pos].ty;
                    if next_ty == TokenType::Subscript || next_ty == TokenType::Superscript {
                        // 아래첨자 뒤 명시 공백은 다음 위첨자의 독립 기저다.
                        // 기존 아래첨자의 높이를 위첨자 기저에 합치면 전체
                        // 수식 기준선까지 달라진다. ~와 마찬가지로 공백을
                        // 다음 atom이 소유하게 하고 첫 첨자를 여기서 확정한다.
                        if self.document_terms
                            && has_sub
                            && !has_sup
                            && next_ty == TokenType::Superscript
                        {
                            break;
                        }
                        // 옛 표시의 `C_H`_max`는 가는 공백 뒤 둘째 아래첨자를 버리지 않고 앞 첨자
                        // 뒤에 같은 크기로 이어 그린다(한글 2020·2024 Print).
                        if self.legacy_display
                            && has_sub
                            && !has_sup
                            && next_ty == TokenType::Subscript
                        {
                            result = EqNode::Subscript {
                                base: Box::new(result),
                                sub: Box::new(sub.take().unwrap_or(EqNode::Empty)),
                            };
                            has_sub = false;
                        }
                        self.pos += 1; // Thin 공백 소비 (폭은 아래에서 보존)
                        result = EqNode::Row(vec![result, EqNode::Space(SpaceKind::Thin)]);
                    }
                }
            }
            // Version 60의 명시적 빈 그룹/인용문은 아래첨자 뒤 위첨자의
            // 경계를 다시 연다. 독립 2020·2024 Print (#10122).
            if self.document_terms
                && !self.legacy_display
                && has_sub
                && !has_sup
                && self.depth < MAX_EQ_DEPTH
            {
                let marker_len = match (self.current_type(), self.current_value()) {
                    (TokenType::Quoted, "") => 1,
                    (TokenType::LBrace, _)
                        if self
                            .tokens
                            .get(self.pos + 1)
                            .is_some_and(|token| token.ty == TokenType::RBrace) =>
                    {
                        2
                    }
                    _ => 0,
                };
                if marker_len > 0
                    && self
                        .tokens
                        .get(self.pos + marker_len)
                        .is_some_and(|token| token.ty == TokenType::Superscript)
                {
                    self.pos += marker_len + 1;
                    if self.stop_at_missing_script_operand() {
                        break;
                    }
                    sup = Some(self.parse_superscript_operand(true));
                    has_sup = true;
                    sub = Some(self.recover_group_tail(sub.take().unwrap_or(EqNode::Empty)));
                    break;
                }
            }
            let ty = self.current_type();
            if ty == TokenType::Subscript && !has_sub {
                self.pos += 1;
                if self.stop_at_missing_script_operand() {
                    break;
                }
                sub = Some(self.parse_script_operand(has_sup || grouped_legacy_base));
                has_sub = true;
            } else if ty == TokenType::Superscript && !has_sup {
                self.pos += 1;
                if self.stop_at_missing_script_operand() {
                    break;
                }
                sup = Some(self.parse_superscript_operand(has_sub));
                has_sup = true;
            } else {
                break;
            }
        }

        if has_sub && has_sup {
            EqNode::SubSup {
                base: Box::new(result),
                sub: Box::new(sub.unwrap_or(EqNode::Empty)),
                sup: Box::new(sup.unwrap_or(EqNode::Empty)),
            }
        } else if has_sub {
            EqNode::Subscript {
                base: Box::new(result),
                sub: Box::new(sub.unwrap_or(EqNode::Empty)),
            }
        } else if has_sup {
            EqNode::Superscript {
                base: Box::new(result),
                sup: Box::new(sup.unwrap_or(EqNode::Empty)),
            }
        } else {
            result
        }
    }

    /// 명시 그룹의 마지막 아래첨자와 다음 위첨자는 같은 기저를 공유한다.
    pub(super) fn try_parse_group_scripts(&mut self, mut group: EqNode) -> EqNode {
        let named =
            self.current_type() == TokenType::Command && Self::cmd_eq(self.current_value(), "SUP");
        if self.document_terms
            && !self.legacy_display
            && self.depth < MAX_EQ_DEPTH
            && (named || self.current_type() == TokenType::Superscript)
        {
            if let Some(tail) = trailing_subscript(&mut group) {
                self.pos += 1;
                let sup = if named {
                    self.parse_named_script_operand()
                } else {
                    if self.stop_at_missing_script_operand() {
                        return group;
                    }
                    self.parse_superscript_operand(true)
                };
                let EqNode::Subscript { base, sub } = std::mem::replace(tail, EqNode::Empty) else {
                    unreachable!("trailing_subscript returns a Subscript")
                };
                *tail = EqNode::SubSup {
                    base,
                    sub: Box::new(self.recover_group_tail(*sub)),
                    sup: Box::new(sup),
                };
                return group;
            }
        }
        self.try_parse_scripts(group)
    }

    /// 한컴의 복구된 아래첨자에는 후속 표현식 뒤에 원 첨자가 남는다.
    fn recover_group_tail(&mut self, sub: EqNode) -> EqNode {
        self.depth += 1;
        let suffix = self.parse_expression();
        self.depth -= 1;
        match suffix {
            EqNode::Empty => sub,
            EqNode::Row(mut children) => {
                // 원 첨자는 복구한 첫 행의 끝에 남는다.
                let end = children
                    .iter()
                    .position(|node| matches!(node, EqNode::Newline))
                    .unwrap_or(children.len());
                children.insert(end, sub);
                EqNode::Row(children).simplify()
            }
            node => EqNode::Row(vec![node, sub]).simplify(),
        }
    }

    /// 명시적 빈 그룹은 유효한 첨자 인자이며 누락과 구분한다.
    fn stop_at_missing_script_operand(&mut self) -> bool {
        if self.document_terms
            && (self.at_end()
                || self.pos >= self.term_limit
                || matches!(
                    self.current_type(),
                    TokenType::RBrace
                        | TokenType::RBracket
                        | TokenType::Subscript
                        | TokenType::Superscript
                )
                || (self.current_type() == TokenType::Whitespace
                    && !matches!(self.current_value(), "`" | "~"))
                || (!self.legacy_display && self.current_type() == TokenType::RParen))
        {
            self.stopped_document_input = true;
            true
        } else {
            false
        }
    }
}

fn trailing_subscript(node: &mut EqNode) -> Option<&mut EqNode> {
    match node {
        EqNode::Subscript { .. } => Some(node),
        EqNode::Row(children) => children.last_mut().and_then(trailing_subscript),
        _ => None,
    }
}
