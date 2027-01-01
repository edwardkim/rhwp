//! 저장 문서 수식은 한컴 명령과 LaTeX 호환 명령의 생성 문법을 구분한다.

use super::dispatch::{classify_command, EqCommandClass};
use super::tokenizer::{self, Token, TokenType};

/// 파일 속성의 표시 세대를 측정과 모든 실제 배치 경로에 함께 전달한다.
pub(crate) fn parse(equation: &crate::model::control::Equation) -> super::ast::EqNode {
    super::parser::EqParser::for_equation(equation).parse()
}

pub(super) fn has_matrix_without_body(equation: &crate::model::control::Equation) -> bool {
    if !contains_command_candidate(&equation.script, b"MATRIX") {
        return false;
    }
    let mut parser = super::parser::EqParser::for_equation(equation);
    parser.parse();
    parser.missing_matrix_body()
}

pub(super) fn contains_command_candidate(script: &str, keyword: &[u8]) -> bool {
    script
        .as_bytes()
        .windows(keyword.len())
        .any(|word| word.eq_ignore_ascii_case(keyword))
}

/// 옛 표시의 식이 글자 모양 전환 `rm`·`it`으로 시작하는지 확인한다.
/// AST는 전환을 뒤 글자들의 모양으로 합치므로 전환 자체의 자리는 원문에서 찾는다.
pub(super) fn starts_with_font_switch(script: &str) -> bool {
    tokenize_with_display(script, true)
        .first()
        .is_some_and(|token| {
            token.ty == super::tokenizer::TokenType::Command
                && ["rm", "it"]
                    .iter()
                    .any(|name| token.value.eq_ignore_ascii_case(name))
        })
}

/// bare LaTeX 전용 이름은 문서에서 일반 문자다. 인자와 첨자는 원래 토큰을
/// 유지한다. 백슬래시의 문서 해석도 공개 LaTeX API와 구분한다.
pub(crate) fn tokenize(script: &str) -> Vec<Token> {
    tokenize_with_display(script, false)
}

/// 서명이 확인된 옛 OLE Contents는 인자 없는 레거시 명령도 해석한다.
pub(crate) fn tokenize_legacy_ole(script: &str) -> Vec<Token> {
    let normalized = super::legacy_hwpeq::normalize_ole(script);
    tokenize_with_display(normalized.as_deref().unwrap_or(script), false)
}

/// [#10147] 일반 문자로 인쇄되는 비정형 혼합 철자를 문서 명령 처리 전에 구분한다.
/// 소문자, 대문자, 첫 글자만 대문자인 기존 명령과 다른 계열의 철자 규칙은 유지한다.
fn mixed_literal(name: &str) -> bool {
    let bytes = name.as_bytes();
    matches!(bytes.len(), 2..=4)
        && bytes[1..].iter().any(u8::is_ascii_uppercase)
        && bytes.iter().any(u8::is_ascii_lowercase)
        && [
            "rm", "it", "over", "bar", "bold", "atop", "hat", "sqrt", "root",
        ]
        .iter()
        .any(|key| name.eq_ignore_ascii_case(key))
}

pub(super) fn tokenize_with_display(script: &str, legacy_display: bool) -> Vec<Token> {
    let normalized = super::legacy_hwpeq::normalize(script);
    let script = normalized.as_deref().unwrap_or(script);
    let lexer = if legacy_display {
        tokenizer::Tokenizer::for_legacy_document(script)
    } else {
        tokenizer::Tokenizer::for_document(script)
    };
    let mut tokens = lexer.tokenize();
    let chars: Vec<char> = script.chars().collect();
    let mut roman_literal = false;
    for token in &mut tokens {
        // 혼합 철자 iT는 백슬래시로 설정한 문자 표시 상태도 바꾸지 않는다.
        if !legacy_display
            && normalized.is_none()
            && token.ty == TokenType::Command
            && mixed_literal(&token.value)
        {
            token.ty = TokenType::Text;
        }
        // 한컴의 백슬래시 문자 전환은 그룹 닫힘을 넘어 유지되며
        // 명시적 it에서 변수 글리프로 복귀한다. 일반 rm/it의 그룹
        // 스타일과 섞지 않고 각 문자 토큰에 표시 속성으로 전달한다.
        if token.ty == TokenType::Text && chars.get(token.pos) == Some(&'\\') {
            roman_literal = true;
        } else if token.ty == TokenType::Command && token.value.eq_ignore_ascii_case("IT") {
            roman_literal = false;
        }
        token.roman_literal = roman_literal;
        if token.ty != TokenType::Command {
            continue;
        }
        match token.value.as_str() {
            "LEFTARROW" => token.value = "Leftarrow".to_owned(),
            "RIGHTARROW" => token.value = "Rightarrow".to_owned(),
            _ if token.value.eq_ignore_ascii_case("LINE") => {
                token.ty = TokenType::Symbol;
                token.value = "|".to_owned();
                continue;
            }
            _ => {}
        }
        let class = classify_command(&token.value);
        // 현대 문서는 위의 mixed_literal에서 SqRt/RoOt를 문자로 보존하고
        // Sqrt/Root는 명령으로 읽는다. 옛 OLE·정규화 경로의 계약은 유지한다.
        let mixed_root = (legacy_display || normalized.is_some())
            && class == EqCommandClass::Sqrt
            && token.value != token.value.to_ascii_uppercase()
            && token.value != token.value.to_ascii_lowercase();
        if mixed_root
            || matches!(
                class,
                EqCommandClass::LatexFraction
                    | EqCommandClass::RomanText
                    | EqCommandClass::LatexSpacing
                    | EqCommandClass::BeginEnv
                    | EqCommandClass::EndEnv
            )
            || token.value.eq_ignore_ascii_case("STACKREL")
        {
            token.ty = TokenType::Text;
        }
    }
    retain_escaped_underline_brace(tokens, &chars)
}

/// escaped UNDERLINE이 표시하는 첫 여는 괄호와 실제 인자 닫힘을 함께
/// 처리한다. 내부 그룹 및 바깥 그룹의 닫힘 소유는 그대로 보존한다.
fn retain_escaped_underline_brace(mut tokens: Vec<Token>, chars: &[char]) -> Vec<Token> {
    // 모든 짝을 한 번 계산한다. 중첩 입력마다 뒤 토큰을 다시 훑지 않는다.
    let mut closers = vec![None; tokens.len()];
    let mut opens = Vec::new();
    for (index, token) in tokens.iter().enumerate() {
        match token.ty {
            TokenType::LBrace => opens.push(index),
            TokenType::RBrace => {
                if let Some(open) = opens.pop() {
                    closers[open] = Some(index);
                }
            }
            _ => {}
        }
    }
    let mut removed_closers = vec![false; tokens.len()];
    for index in 0..tokens.len() {
        if tokens[index].ty != TokenType::Text
            || !tokens[index].value.eq_ignore_ascii_case("UNDERLINE")
            || chars.get(tokens[index].pos) != Some(&'\\')
            || tokens.get(index + 1).map(|token| token.ty) != Some(TokenType::LBrace)
        {
            continue;
        }
        if let Some(close) = closers[index + 1] {
            tokens[index + 1].ty = TokenType::Symbol;
            removed_closers[close] = true;
        }
    }
    tokens
        .into_iter()
        .enumerate()
        .filter_map(|(index, token)| (!removed_closers[index]).then_some(token))
        .collect()
}
