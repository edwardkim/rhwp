//! 한컴 수식 명령어 → Unicode 매핑 테이블
//!
//! 수식 스크립트 버전 6.0
//! 참조: openhwp/docs/hwpx/appendix-i-formula.md

use std::collections::HashMap;

/// 직접 Unicode로 쓴 논리 기호도 명령형과 같은 수학 원자다.
/// 이항/관계 연산자의 자동 간격 분류와는 구분한다.
pub(crate) fn is_logical_symbol(symbol: &str) -> bool {
    matches!(symbol, "∴" | "∵")
}

/// 이항 산술 기호는 직접 Unicode로 입력해도 문자 식별자와 분리한다.
pub(crate) fn is_binary_symbol(symbol: &str) -> bool {
    matches!(
        symbol,
        "+" | "-" | "−" | "±" | "∓" | "×" | "÷" | "∗" | "∙" | "⋅" | "∘"
    )
}

/// 피연산자를 비교하는 관계 기호. 명령 표기와 직접 Unicode 표기에 같은 간격을 준다.
pub(crate) fn is_relation_symbol(symbol: &str) -> bool {
    matches!(
        symbol,
        "=" | ":"
            | "<"
            | ">"
            | "≤"
            | "≥"
            | "≠"
            | "≈"
            | "≡"
            | "≺"
            | "≻"
            | "∼"
            | "∝"
            | "⊂"
            | "⊃"
            | "⊆"
            | "⊇"
            | "⊥"
            | "⊤"
            | "∥"
            | "⫽"
    )
}
use std::sync::LazyLock;

/// 그리스 문자 (소문자, 대소문자 구분)
static GREEK_LOWER: LazyLock<HashMap<&'static str, &'static str>> = LazyLock::new(|| {
    HashMap::from([
        ("alpha", "α"),
        ("beta", "β"),
        ("gamma", "γ"),
        ("delta", "δ"),
        ("epsilon", "ε"),
        ("varepsilon", "ϵ"),
        ("zeta", "ζ"),
        ("eta", "η"),
        ("theta", "θ"),
        ("vartheta", "ϑ"),
        ("iota", "ι"),
        ("kappa", "κ"),
        ("lambda", "λ"),
        ("mu", "μ"),
        ("nu", "ν"),
        ("xi", "ξ"),
        ("omicron", "ο"),
        ("pi", "π"),
        ("varpi", "ϖ"),
        ("rho", "ρ"),
        ("varrho", "ϱ"),
        ("sigma", "σ"),
        ("varsigma", "ς"),
        ("tau", "τ"),
        ("upsilon", "υ"),
        ("phi", "φ"),
        ("varphi", "ϕ"),
        ("chi", "χ"),
        ("psi", "ψ"),
        ("omega", "ω"),
    ])
});

/// 그리스 문자 (대문자, 대소문자 구분)
static GREEK_UPPER: LazyLock<HashMap<&'static str, &'static str>> = LazyLock::new(|| {
    HashMap::from([
        ("Alpha", "Α"),
        ("Beta", "Β"),
        ("Gamma", "Γ"),
        ("Delta", "Δ"),
        ("Epsilon", "Ε"),
        ("Zeta", "Ζ"),
        ("Eta", "Η"),
        ("Theta", "Θ"),
        ("Iota", "Ι"),
        ("Kappa", "Κ"),
        ("Lambda", "Λ"),
        ("Mu", "Μ"),
        ("Nu", "Ν"),
        ("Xi", "Ξ"),
        ("Omicron", "Ο"),
        ("Pi", "Π"),
        ("Rho", "Ρ"),
        ("Sigma", "Σ"),
        ("Tau", "Τ"),
        ("Upsilon", "Υ"),
        ("varupsilon", "ϒ"),
        ("Phi", "Φ"),
        ("Chi", "Χ"),
        ("Psi", "Ψ"),
        ("Omega", "Ω"),
    ])
});

/// 특수 문자 및 기호
static SPECIAL_SYMBOLS: LazyLock<HashMap<&'static str, &'static str>> = LazyLock::new(|| {
    HashMap::from([
        ("INF", "∞"),
        ("ALEPH", "ℵ"),
        ("HBAR", "ℏ"),
        ("IMATH", "ı"),
        ("JMATH", "ȷ"),
        ("ELL", "ℓ"),
        ("LITER", "ℓ"),
        ("WP", "℘"),
        ("IMAG", "ℑ"),
        ("image", "ℑ"),
        ("REIMAGE", "ℜ"),
        ("ANGSTROM", "Å"),
        ("MHO", "℧"),
        ("OHM", "Ω"),
        ("CDOTS", "⋯"),
        ("LDOTS", "…"),
        ("VDOTS", "⋮"),
        ("DDOTS", "⋱"),
        ("DOTS", "…"),
        // LaTeX spacing
        ("QUAD", "\u{2003}"),
        ("QQUAD", "\u{2003}\u{2003}"),
        ("THINSPACE", "\u{2009}"),
        ("MEDSPACE", "\u{205F}"),
        ("THICKSPACE", "\u{2004}"),
        ("NEGSPACE", ""),
        ("ENSPACE", "\u{2002}"),
        ("TRIANGLE", "△"),
        ("TRIANGLED", "▽"),
        ("ANGLE", "∠"),
        ("MSANGLE", "∡"),
        ("SANGLE", "∢"),
        ("RTANGLE", "⊾"),
        ("BOT", "⊥"),
        ("TOP", "⊤"),
        ("LAPLACE", "ℒ"),
        ("CENTIGRADE", "℃"),
        ("FAHRENHEIT", "℉"),
        ("DEG", "°"),
        ("prime", "′"),
        ("LSLANT", "/"),
        ("RSLANT", "\\"),
        ("ATT", "@"),
        ("HUND", "‰"),
        ("THOU", "‱"),
        ("WELL", "♯"),
        ("BASE", "△"),
        ("BENZENE", "⌬"),
    ])
});

/// 연산자 및 관계 기호
static OPERATORS: LazyLock<HashMap<&'static str, &'static str>> = LazyLock::new(|| {
    HashMap::from([
        // 산술
        ("TIMES", "×"),
        ("DIV", "÷"),
        ("DIVDE", "÷"),
        ("DIVIDE", "÷"),
        ("PLUSMINUS", "±"),
        ("MINUSPLUS", "∓"),
        ("CDOT", "⋅"),
        ("CIRC", "∘"),
        ("BULLET", "∙"),
        ("AST", "∗"),
        ("STAR", "★"),
        ("DSUM", "⊞"),
        // 비교/관계
        ("NEQ", "≠"),
        ("!=", "≠"),
        ("LE", "≤"),
        ("LEQ", "≤"),
        ("GE", "≥"),
        ("GEQ", "≥"),
        ("<=", "≤"),
        (">=", "≥"),
        ("<<", "≪"),
        (">>", "≫"),
        ("LLL", "⋘"),
        ("<<<", "⋘"),
        ("GGG", "⋙"),
        (">>>", "⋙"),
        ("APPROX", "≈"),
        ("SIM", "∼"),
        ("SIMEQ", "≃"),
        ("CONG", "≅"),
        ("EQUIV", "≡"),
        ("==", "≡"),
        ("ASYMP", "≍"),
        ("DOTEQ", "≐"),
        ("PROPTO", "∝"),
        // 집합/논리
        // 소형 이항 집합연산자 — 본문 크기로 렌더(#1342, BIG_OPERATORS 오분류 → 1.5배 확대 버그 수정)
        ("UNION", "∪"),
        ("SMALLUNION", "∪"),
        ("CUP", "∪"),
        ("INTER", "∩"),
        ("SMALLINTER", "∩"),
        ("CAP", "∩"),
        ("SUBSET", "⊂"),
        ("SUPERSET", "⊃"),
        ("SUBSETEQ", "⊆"),
        ("SUPSETEQ", "⊇"),
        ("SQSUBSET", "⊏"),
        ("SQSUPSET", "⊐"),
        ("SQSUBSETEQ", "⊑"),
        ("SQSUPSETEQ", "⊒"),
        ("IN", "∈"),
        ("NOTIN", "∉"),
        ("OWNS", "∋"),
        ("NI", "∋"),
        ("PREC", "≺"),
        ("SUCC", "≻"),
        ("FORALL", "∀"),
        ("EXIST", "∃"),
        ("LNOT", "¬"),
        ("WEDGE", "∧"),
        ("LAND", "∧"),
        ("VEE", "∨"),
        ("LOR", "∨"),
        ("XOR", "⊻"),
        // 기타
        ("PARTIAL", "∂"),
        ("EMPTYSET", "∅"),
        ("THEREFORE", "∴"),
        ("BECAUSE", "∵"),
        ("IDENTICAL", "∷"),
        ("VDASH", "⊢"),
        ("HLEFT", "⊣"),
        ("MODELS", "⊨"),
        ("DAGGER", "†"),
        ("DDAGGER", "‡"),
        ("BIGCIRC", "○"),
        ("DIAMOND", "◇"),
        ("ISO", "⋄"),
        // LaTeX aliases
        ("ne", "≠"),
        ("neq", "≠"),
        ("le", "≤"),
        ("leq", "≤"),
        ("ge", "≥"),
        ("geq", "≥"),
        ("ll", "≪"),
        ("gg", "≫"),
        ("approx", "≈"),
        ("sim", "∼"),
        ("simeq", "≃"),
        ("cong", "≅"),
        ("equiv", "≡"),
        ("propto", "∝"),
        ("subset", "⊂"),
        ("supset", "⊃"),
        ("subseteq", "⊆"),
        ("supseteq", "⊇"),
        ("in", "∈"),
        ("notin", "∉"),
        ("ni", "∋"),
        ("forall", "∀"),
        ("exists", "∃"),
        ("nexists", "∄"),
        ("lnot", "¬"),
        ("neg", "¬"),
        ("wedge", "∧"),
        ("land", "∧"),
        ("vee", "∨"),
        ("lor", "∨"),
        ("nabla", "∇"),
        ("partial", "∂"),
        ("emptyset", "∅"),
        ("infty", "∞"),
        ("aleph", "ℵ"),
        ("therefore", "∴"),
        ("because", "∵"),
        ("cdot", "⋅"),
        ("times", "×"),
        ("div", "÷"),
        ("cup", "∪"),
        ("cap", "∩"),
        ("vdash", "⊢"),
        ("models", "⊨"),
        ("oplus", "⊕"),
        ("otimes", "⊗"),
        ("dagger", "†"),
        ("ddagger", "‡"),
        ("star", "★"),
        ("circ", "∘"),
        ("perp", "⊥"),
    ])
});

/// 큰 연산자 (적분, 합, 곱, 집합)
static BIG_OPERATORS: LazyLock<HashMap<&'static str, &'static str>> = LazyLock::new(|| {
    HashMap::from([
        // 적분
        ("INT", "∫"),
        ("INTEGRAL", "∫"),
        ("SMALLINT", "∫"),
        ("DINT", "∬"),
        ("TINT", "∭"),
        ("OINT", "∮"),
        ("SMALLOINT", "∮"),
        ("ODINT", "∯"),
        ("OTINT", "∰"),
        // 합/곱
        ("SUM", "∑"),
        ("SMALLSUM", "Σ"),
        ("PROD", "∏"),
        ("SMALLPROD", "∏"),
        ("COPROD", "∐"),
        ("SMCOPROD", "∐"),
        ("AMALG", "∐"),
        // 집합 — 소형 이항 연산자(UNION/CUP/INTER/CAP 등)는 본문 크기 OPERATORS 로 분리(#1342).
        //         여기에는 위/아래 첨자를 받아 1.5배 확대되는 진짜 큰 형태(BIG*)만 남긴다.
        ("BIGCUP", "∪"),
        ("BIGCAP", "∩"),
        ("SQCUP", "⊔"),
        ("BIGSQCUP", "⊔"),
        ("SQCAP", "⊓"),
        ("BIGSQCAP", "⊓"),
        ("UPLUS", "⊎"),
        ("BIGUPLUS", "⊎"),
        ("BIGWEDGE", "⋀"),
        ("BIGVEE", "⋁"),
        // 원 연산자
        ("OPLUS", "⊕"),
        ("BIGOPLUS", "⊕"),
        ("OTIMES", "⊗"),
        ("BIGOTIMES", "⊗"),
        ("ODOT", "⊙"),
        ("BIGODOT", "⊙"),
        ("OMINUS", "⊖"),
        ("BIGOMINUS", "⊖"),
        ("ODIV", "⊘"),
        ("BIGODIV", "⊘"),
        ("OSLASH", "⊘"),
        // LaTeX lowercase aliases for big operators
        ("sum", "∑"),
        ("prod", "∏"),
        ("coprod", "∐"),
        ("bigcup", "∪"),
        ("bigcap", "∩"),
        ("bigwedge", "⋀"),
        ("bigvee", "⋁"),
        ("bigoplus", "⊕"),
        ("bigotimes", "⊗"),
        ("int", "∫"),
        ("iint", "∬"),
        ("iiint", "∭"),
        ("oint", "∮"),
    ])
});

/// 화살표 (대소문자 구분)
static ARROWS: LazyLock<HashMap<&'static str, &'static str>> = LazyLock::new(|| {
    HashMap::from([
        // 일반 화살표
        ("larrow", "←"),
        ("rarrow", "→"),
        ("uparrow", "↑"),
        ("downarrow", "↓"),
        ("lrarrow", "↔"),
        ("udarrow", "↕"),
        // 이중선 화살표
        ("LARROW", "⇐"),
        ("RARROW", "⇒"),
        ("UPARROW", "⇑"),
        ("DOWNARROW", "⇓"),
        ("LRARROW", "⇔"),
        ("UDARROW", "⇕"),
        // 대각선
        ("nwarrow", "↖"),
        ("nearrow", "↗"),
        ("swarrow", "↙"),
        ("searrow", "↘"),
        // HWP 변화표 수식은 대문자 대각 화살표 토큰을 사용한다.
        ("NWARROW", "↖"),
        ("NEARROW", "↗"),
        ("SWARROW", "↙"),
        ("SEARROW", "↘"),
        // 특수
        ("mapsto", "↦"),
        ("hookleft", "↩"),
        ("hookright", "↪"),
        // 특수 (continued)
        ("longrightarrow", "⟶"),
        ("longleftarrow", "⟵"),
        ("Longrightarrow", "⟹"),
        ("Longleftarrow", "⟸"),
        ("longmapsto", "⟼"),
        // LaTeX aliases
        ("leftarrow", "←"),
        ("rightarrow", "→"),
        ("to", "→"),
        ("gets", "←"),
        ("Leftarrow", "⇐"),
        ("Rightarrow", "⇒"),
        ("implies", "⇒"),
        ("iff", "⇔"),
        ("leftrightarrow", "↔"),
        ("Leftrightarrow", "⇔"),
        // 막대
        ("vert", "|"),
        ("VERT", "‖"),
        // [#10147] 한/글 2022는 첫 글자만 대문자인 `Vert`도 `VERT`와 같은 이중 세로선으로 그린다.
        ("Vert", "‖"),
    ])
});

/// 괄호 명령어
static BRACKETS: LazyLock<HashMap<&'static str, &'static str>> = LazyLock::new(|| {
    HashMap::from([
        ("LBRACE", "{"),
        ("RBRACE", "}"),
        ("LCEIL", "⌈"),
        ("RCEIL", "⌉"),
        ("LFLOOR", "⌊"),
        ("RFLOOR", "⌋"),
        // LaTeX angle brackets
        ("langle", "⟨"),
        ("rangle", "⟩"),
        ("LANGLE", "⟨"),
        ("RANGLE", "⟩"),
        // LaTeX aliases
        ("lbrace", "{"),
        ("rbrace", "}"),
        ("lceil", "⌈"),
        ("rceil", "⌉"),
        ("lfloor", "⌊"),
        ("rfloor", "⌋"),
        ("lvert", "|"),
        ("rvert", "|"),
        ("lVert", "‖"),
        ("rVert", "‖"),
    ])
});

/// 함수 (삼각함수, 로그 등) — 로만체로 렌더링
static FUNCTIONS: LazyLock<HashMap<&'static str, &'static str>> = LazyLock::new(|| {
    HashMap::from([
        ("sin", "sin"),
        ("cos", "cos"),
        ("tan", "tan"),
        ("cot", "cot"),
        ("sec", "sec"),
        ("csc", "csc"),
        ("arcsin", "arcsin"),
        ("arccos", "arccos"),
        ("arctan", "arctan"),
        ("sinh", "sinh"),
        ("cosh", "cosh"),
        ("tanh", "tanh"),
        ("coth", "coth"),
        ("log", "log"),
        ("ln", "ln"),
        ("lg", "lg"),
        ("exp", "exp"),
        ("det", "det"),
        ("dim", "dim"),
        ("ker", "ker"),
        ("hom", "hom"),
        ("arg", "arg"),
        ("deg", "deg"),
        ("gcd", "gcd"),
        ("lcm", "lcm"),
        ("max", "max"),
        ("min", "min"),
        ("mod", "mod"),
        // LaTeX additional functions
        ("sup", "sup"),
        ("inf", "inf"),
        ("lim", "lim"),
        ("limsup", "lim sup"),
        ("liminf", "lim inf"),
        ("Pr", "Pr"),
    ])
});

/// 글자 장식 명령어
pub static DECORATIONS: LazyLock<HashMap<&'static str, DecoKind>> = LazyLock::new(|| {
    HashMap::from([
        ("box", DecoKind::Box),
        ("hat", DecoKind::Hat),
        ("check", DecoKind::Check),
        ("tilde", DecoKind::Tilde),
        ("acute", DecoKind::Acute),
        ("grave", DecoKind::Grave),
        ("dot", DecoKind::Dot),
        ("ddot", DecoKind::DDot),
        ("bar", DecoKind::Bar),
        ("vec", DecoKind::Vec),
        ("dyad", DecoKind::Dyad),
        ("under", DecoKind::Under),
        ("arch", DecoKind::Arch),
        ("UNDERLINE", DecoKind::Underline),
        ("OVERLINE", DecoKind::Overline),
        ("NOT", DecoKind::StrikeThrough),
        // LaTeX 소문자 별칭
        ("underline", DecoKind::Underline),
        ("overline", DecoKind::Overline),
        ("not", DecoKind::StrikeThrough),
        ("widehat", DecoKind::Hat),
        ("widetilde", DecoKind::Tilde),
        ("overrightarrow", DecoKind::Vec),
        ("overleftarrow", DecoKind::Vec),
        ("overbrace", DecoKind::Arch),
        ("underbrace", DecoKind::Under),
    ])
});

/// 본문 아래에 가로로 늘어나는 중괄호. 관계식 노드의 가운데 기호로 쓴다.
pub(crate) const UNDER_BRACE: &str = "\u{23df}";

/// 글꼴 스타일 명령어
pub static FONT_STYLES: LazyLock<HashMap<&'static str, FontStyleKind>> = LazyLock::new(|| {
    HashMap::from([
        ("rm", FontStyleKind::Roman),
        ("it", FontStyleKind::Italic),
        ("bold", FontStyleKind::Bold),
        // LaTeX \math* 계열
        ("mathrm", FontStyleKind::Roman),
        ("mathit", FontStyleKind::Italic),
        ("mathbf", FontStyleKind::Bold),
        ("mathbb", FontStyleKind::Blackboard),
        ("mathcal", FontStyleKind::Calligraphy),
        ("mathfrak", FontStyleKind::Fraktur),
        ("mathsf", FontStyleKind::SansSerif),
        ("mathtt", FontStyleKind::Monospace),
        ("textbf", FontStyleKind::Bold),
        ("textrm", FontStyleKind::Roman),
        ("textit", FontStyleKind::Italic),
    ])
});

/// 구조 명령어 (파서에서 특별 처리)
pub fn is_structure_command(cmd: &str) -> bool {
    matches!(
        cmd,
        "OVER"
            | "ATOP"
            | "SQRT"
            | "ROOT"
            | "FRAC"
            | "DFRAC"
            | "TFRAC"
            | "TEXT"
            | "BEGIN"
            | "END"
            | "LEFT"
            | "RIGHT"
            | "BIGG"
            | "OPERATORNAME"
            | "PHANTOM"
            | "VPHANTOM"
            | "HPHANTOM"
            | "OVERSET"
            | "UNDERSET"
            | "STACKREL"
            | "QUAD"
            | "QQUAD"
            | "THINSPACE"
            | "MEDSPACE"
            | "THICKSPACE"
            | "NEGSPACE"
            | "ENSPACE"
            | "MATRIX"
            | "PMATRIX"
            | "BMATRIX"
            | "DMATRIX"
            | "VMATRIX"
            | "SMALLMATRIX"
            | "CASES"
            | "PILE"
            | "LPILE"
            | "RPILE"
            | "CHOOSE"
            | "BINOM"
            | "lim"
            | "Lim"
            | "REL"
            | "BUILDREL"
            | "LADDER"
            | "SLADDER"
            | "LONGDIV"
            | "COLOR"
            | "SUP"
            | "SUB"
            | "LSUB"
            | "LSUP"
    )
}

/// 큰 연산자인지 확인
pub fn is_big_operator(cmd: &str) -> bool {
    BIG_OPERATORS.contains_key(cmd)
}

/// 함수인지 확인
pub fn is_function(cmd: &str) -> bool {
    FUNCTIONS.contains_key(cmd)
}

/// 명령어에 대한 Unicode 기호 조회
///
/// 한컴 수식은 대소문자를 구분하지 않으므로 (예: `times` = `TIMES`),
/// 원래 대소문자로 먼저 찾고 실패하면 대문자 변환 후 재시도한다.
/// 그리스 이름은 소문자·첫 글자 대문자·전체 대문자를 구분하며 혼합 철자는 접지 않는다.
/// 화살표는 기호표에 등록된 원래 철자로만 조회한다.
/// 기호 표의 가장 긴 이름 길이. 이름 조회는 대소문자만 바꾸므로 이보다 긴 철자는 기호가 아니다.
pub(crate) fn max_symbol_name_len() -> usize {
    static MAX: LazyLock<usize> = LazyLock::new(|| {
        [
            &*GREEK_LOWER,
            &*GREEK_UPPER,
            &*SPECIAL_SYMBOLS,
            &*OPERATORS,
            &*BIG_OPERATORS,
            &*ARROWS,
            &*BRACKETS,
        ]
        .iter()
        .flat_map(|table| table.keys())
        .map(|name| name.len())
        .max()
        .unwrap_or(0)
    });
    *MAX
}

pub fn lookup_symbol(cmd: &str) -> Option<&'static str> {
    // 독립 한컴 Print에서 MINUSPLUS만 명령이며 minusplus는 min과 usplus다.
    if cmd != "MINUSPLUS" && cmd.eq_ignore_ascii_case("MINUSPLUS") {
        return None;
    }
    // 1차: 원래 대소문자로 조회
    if let Some(s) = GREEK_LOWER
        .get(cmd)
        .or_else(|| GREEK_UPPER.get(cmd))
        .or_else(|| SPECIAL_SYMBOLS.get(cmd))
        .or_else(|| OPERATORS.get(cmd))
        .or_else(|| BIG_OPERATORS.get(cmd))
        .or_else(|| ARROWS.get(cmd))
        .or_else(|| BRACKETS.get(cmd))
    {
        return Some(s);
    }

    // 독립 한컴 Print의 24개 이름에서 ALPHA/Alpha는 같은 대문자 기호다.
    // AlPhA 같은 혼합 철자는 문자이므로 전체 대문자 철자만 함께 수용한다.
    // tokenizer의 안전 접두사도 이 조회를 소비해 ALPHAX의 X를 보존한다.
    if cmd.bytes().all(|ch| ch.is_ascii_uppercase()) {
        if let Some(symbol) = GREEK_UPPER.iter().find_map(|(name, symbol)| {
            (name.starts_with(|ch: char| ch.is_ascii_uppercase()) && name.eq_ignore_ascii_case(cmd))
                .then_some(*symbol)
        }) {
            return Some(symbol);
        }
    }

    // 2차: 대문자 변환 후 재시도 (SPECIAL_SYMBOLS, OPERATORS, BIG_OPERATORS, BRACKETS)
    let upper = cmd.to_ascii_uppercase();
    if upper != cmd {
        if let Some(s) = SPECIAL_SYMBOLS
            .get(upper.as_str())
            .or_else(|| OPERATORS.get(upper.as_str()))
            .or_else(|| BIG_OPERATORS.get(upper.as_str()))
            .or_else(|| BRACKETS.get(upper.as_str()))
        {
            return Some(s);
        }
    }

    // 3차: [#7390] 전부 대문자로 쓴 그리스 문자 이름은 대문자 그리스 문자다.
    // 한/글 2020 Print 실측(`pdf/issue7390/eq-uppercase-greek-2020.pdf`): `SIGMA` → Σ,
    // `DELTA` → Δ, `OMEGA` → Ω, `PI` → Π, `ALPHA`·`GAMMA`·`THETA`·`LAMBDA`·`PHI`·`PSI`·`XI`
    // 모두 대문자 그리스 문자이고 `sigma`/`Sigma` 와 구별된다. 종전에는 표에 없어
    // 글자 그대로 「SIGMA」로 찍혔다(1790387 31쪽 `SIGMA _{k} y _{ik}`).
    if cmd.len() >= 2 && cmd == upper && cmd.bytes().all(|b| b.is_ascii_uppercase()) {
        let mut capitalized = String::with_capacity(cmd.len());
        capitalized.push_str(&cmd[..1]);
        capitalized.push_str(&cmd[1..].to_ascii_lowercase());
        if let Some(s) = GREEK_UPPER.get(capitalized.as_str()) {
            return Some(s);
        }
    }

    None
}

/// 함수 이름 조회
pub fn lookup_function(cmd: &str) -> Option<&'static str> {
    FUNCTIONS.get(cmd).copied()
}

/// HWP 수식 스크립트 PUA(사용자 정의 영역) 특수기호 → 표준 기호 매핑
///
/// 한컴 수식 편집기는 일부 기호를 PUA(U+E000~F8FF)로 저장한다. 매핑이 없으면
/// 글리프 미존재로 두부(▦)가 렌더된다.
/// - `U+E04D`: 조건부 확률 막대 `|` (예: `P(A|B)`) — #1343
static EQUATION_PUA: LazyLock<HashMap<char, &'static str>> =
    LazyLock::new(|| HashMap::from([('\u{E04D}', "|")]));

/// PUA 영역 수식 기호 조회 (#1343)
pub fn lookup_equation_pua(ch: char) -> Option<&'static str> {
    EQUATION_PUA.get(&ch).copied()
}

/// 글자 장식 종류
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub enum DecoKind {
    Box,           // 내용 전체를 감싸는 사각 테두리
    Hat,           // ^
    Check,         // ˇ
    Tilde,         // ~
    Acute,         // ´
    Grave,         // `
    Dot,           // ˙
    DDot,          // ¨
    Bar,           // ¯
    Vec,           // →
    Dyad,          // ↔
    Under,         // _
    Arch,          // ⌢
    Underline,     // ___
    Overline,      // ‾‾‾
    StrikeThrough, // /
}

/// 글꼴 스타일 종류
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub enum FontStyleKind {
    Roman,       // 로만체 (upright) — rm, \mathrm
    Italic,      // 이탤릭체 — it, \mathit
    Bold,        // 볼드체 — bold, \mathbf
    Blackboard,  // 흑판 볼드 — \mathbb (ℝ, ℤ, ℕ 등)
    Calligraphy, // 필기체 — \mathcal (ℒ, ℋ 등)
    Fraktur,     // 프락투르 — \mathfrak
    SansSerif,   // 산세리프 — \mathsf
    Monospace,   // 고정폭 — \mathtt
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_greek_lower() {
        assert_eq!(lookup_symbol("alpha"), Some("α"));
        assert_eq!(lookup_symbol("omega"), Some("ω"));
    }

    #[test]
    fn test_greek_upper() {
        assert_eq!(lookup_symbol("Gamma"), Some("Γ"));
        assert_eq!(lookup_symbol("Omega"), Some("Ω"));
    }

    #[test]
    fn test_operators() {
        assert_eq!(lookup_symbol("TIMES"), Some("×"));
        assert_eq!(lookup_symbol("PLUSMINUS"), Some("±"));
        assert_eq!(lookup_symbol("INF"), Some("∞"));
    }

    #[test]
    fn test_case_insensitive_operators() {
        // 소문자로 입력해도 대문자 연산자/기호 매핑
        assert_eq!(lookup_symbol("times"), Some("×"));
        assert_eq!(lookup_symbol("div"), Some("÷"));
        assert_eq!(lookup_symbol("neq"), Some("≠"));
        assert_eq!(lookup_symbol("leq"), Some("≤"));
        assert_eq!(lookup_symbol("geq"), Some("≥"));
        assert_eq!(lookup_symbol("inf"), Some("∞"));
        assert_eq!(lookup_symbol("pm"), None);
        // 그리스 문자는 대소문자 구분 유지
        assert_eq!(lookup_symbol("alpha"), Some("α"));
        assert_eq!(lookup_symbol("Alpha"), Some("Α"));
        assert_ne!(lookup_symbol("alpha"), lookup_symbol("Alpha"));
    }

    #[test]
    fn test_big_operators() {
        assert!(is_big_operator("INT"));
        assert!(is_big_operator("SUM"));
        assert!(is_big_operator("PROD"));
        assert!(!is_big_operator("alpha"));
    }

    /// #1342: 소형 집합연산자(∩/∪)는 큰 연산자가 아니어야 한다(1.5배 확대 방지).
    /// 큰 형태(BIG*)만 big operator 로 유지.
    #[test]
    fn test_set_operators_not_big() {
        // 소형 — 본문 크기로 렌더되어야 하므로 big 이 아님
        assert!(!is_big_operator("CAP"));
        assert!(!is_big_operator("CUP"));
        assert!(!is_big_operator("UNION"));
        assert!(!is_big_operator("INTER"));
        assert!(!is_big_operator("SMALLINTER"));
        assert!(!is_big_operator("SMALLUNION"));
        // 큰 형태는 유지
        assert!(is_big_operator("BIGCUP"));
        assert!(is_big_operator("BIGCAP"));
        // 제거 후에도 기호 매핑은 정상(OPERATORS 로 이동)
        assert_eq!(lookup_symbol("CAP"), Some("∩"));
        assert_eq!(lookup_symbol("CUP"), Some("∪"));
        assert_eq!(lookup_symbol("SMALLINTER"), Some("∩"));
        assert_eq!(lookup_symbol("SMALLUNION"), Some("∪"));
        assert_eq!(lookup_symbol("cap"), Some("∩"));
        assert_eq!(lookup_symbol("cup"), Some("∪"));
    }

    #[test]
    fn test_arrows() {
        assert_eq!(lookup_symbol("rarrow"), Some("→"));
        assert_eq!(lookup_symbol("RARROW"), Some("⇒"));
        assert_eq!(lookup_symbol("NEARROW"), Some("↗"));
        assert_eq!(lookup_symbol("SEARROW"), Some("↘"));
    }

    #[test]
    fn test_functions() {
        assert!(is_function("sin"));
        assert!(is_function("log"));
        assert!(!is_function("OVER"));
    }

    #[test]
    fn test_structure_commands() {
        assert!(is_structure_command("OVER"));
        assert!(is_structure_command("SQRT"));
        assert!(is_structure_command("lim"));
        assert!(!is_structure_command("alpha"));
    }
}
