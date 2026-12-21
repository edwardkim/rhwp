//! 고정형: 공개 수식 파서에서 중첩 TAB 인자와 현행 문법의 AST가 일치해야 한다.
//! 주석 갱신: 2026-12-21T21:50:00+09:00.
//! 근거: mydocs/pr/assets/issues-oldest-batch14-20261221/10383/analysis.md.
//! AST 구조의 계약을 검사하며 실제 OLE 합성 문서 4쪽 한컴 2020 Print 대조 최저 Native/fresh WASM 각각 99.60%.
use rhwp::renderer::equation::parser::parse;

#[test]
fn legacy_sum_and_sqrt_consume_nested_tab_arguments() {
    for (legacy, modern) in [
        (
            r"\SUM t=1 \TAB T \TAB X \SUB i \TAB \TAB",
            "sum_{t=1}^{T}{X_{i}}",
        ),
        (
            r"\SQRT \OVER 1 \TAB T-1 \TAB \SUM t=1 \TAB T \TAB X \TAB \TAB",
            "sqrt {{1} over {T-1} sum_{t=1}^{T}{X}}",
        ),
        (
            r"\OVER 1 \TAB T \TAB \SUM t=1 \TAB T \TAB X \SUB i \TAB \TAB",
            "{1} over {T} sum_{t=1}^{T}{X_{i}}",
        ),
        (r"\SQRT 2 \TAB", "sqrt {2}"),
    ] {
        assert_eq!(parse(legacy), parse(modern), "{legacy}");
    }
}
