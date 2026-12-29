//! 관계형·고정형 회귀. 붙여 쓴 수식 연산자와 정체 기호의 토큰 경계만 확인한다.
//! 주석 갱신 2026-12-29T01:20:12+09:00. 직전 변경 2026-10-27T21:42:21+09:00 d31221e9ac1f9c18cd7081bba695a21fa6ffe32b.
use rhwp::renderer::equation::tokenizer::{tokenize, Token, TokenType};

fn values(tokens: &[Token]) -> Vec<&str> {
    tokens
        .iter()
        .filter(|t| t.ty != TokenType::Eof)
        .map(|t| t.value.as_str())
        .collect()
}

#[test]
fn long_identifier_checks_only_keyword_length_prefixes() {
    // 긴 식별자는 키워드 접두사가 아니므로 한 토큰이다. 모든 접두사를 해시하면 길이의
    // 제곱만큼 느려져 이 길이에서는 수십 초가 걸린다.
    let script = "x".repeat(40_000);
    let started = std::time::Instant::now();
    let tokens = tokenize(&script);
    assert_eq!(values(&tokens), vec![script.as_str()]);
    assert!(started.elapsed() < std::time::Duration::from_secs(2));
    // 키워드 길이 안의 접두사 분리는 그대로다.
    assert_eq!(values(&tokenize("alphabet")), vec!["alpha", "bet"]);
}

#[test]
fn ast_operator_accepts_an_adjacent_operand_without_splitting_long_names() {
    assert_eq!(values(&tokenize("A astB")), values(&tokenize("A ast B")));
    assert_eq!(values(&tokenize("astral")), vec!["astral"]);
}

#[test]
fn square_and_asterisk_are_symbols_between_text_operands() {
    for symbol in ["□", "∗"] {
        let tokens = tokenize(&format!("가{symbol}나"));
        assert_eq!(values(&tokens), vec!["가", symbol, "나"]);
        assert_eq!(tokens[1].ty, TokenType::Symbol);
    }
}
