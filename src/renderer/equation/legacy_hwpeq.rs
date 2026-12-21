//! [#7105] 레거시 hwpeq5 OLE 수식 방언(`\CMD 인자 \TAB`)을 현행 문법으로 정규화한다.
//!
//! 한/글 5.x·97 계열이 `hwpeq5X.ocx` 로 저장한 수식은 native `$eqed` 컨트롤이 아니라
//! **OLE 개체**이고, 그 `Contents` 스트림(`Hwp 5.0 Equation Editor` 서명)에 담긴 스크립트는
//! 현행 수식 문법과 다른 방언이다. 두 가지가 다르다.
//!
//! 1. 명령이 역슬래시로 시작한다 — `\SUB` `\SUP` `\OVER` `\BAR` `\CDOT` `\RTN` `\(`.
//! 2. **`\TAB` 이 인자 종결자**다. 중괄호가 없고, 인자는 `\TAB` 이 닫는다.
//!
//! ```text
//! I \SUB E \TAB =I \SUB C \TAB +I \SUB B \TAB     →  I_{E}=I_{C}+I_{B}
//! \OVER 1.7-0.7 \TAB 20K \TAB =0.05mA             →  {1.7-0.7} over {20K}=0.05mA
//! \BAR  \BAR A \TAB  \TAB =A                      →  bar {bar {A}}=A
//! \( V \SUB GS \TAB - … \TAB  \TAB  \SUP 2 \TAB   →  left ( … right )^{2}
//! ```
//!
//! # 근거
//!
//! 신고 원본 `실험4 Transistor-MOSFET.hwp`(#7105) 의 OLE 22개에서 스크립트 42개를 뽑았고
//! 그중 30개가 이 방언을 쓴다(`\TAB` 78 · `\BAR` 43 · `\SUB` 27 · `\CDOT` 26 · `\RTN` 4 ·
//! `\OVER` 3 · `\SUP` 1). 신고자가 첨부한 한/글 22 출력(`Hwp 2022 12.0.0.4204`) 2쪽을
//! `pdftotext -bbox` 로 96dpi 환산해 재면
//!
//! | 대상 | 정본 |
//! | --- | --- |
//! | 본체 글리프 | y=464.0 h=16.8 |
//! | `\SUB` 인자 | y=472.1 **h=10.5** (0.625배·baseline +8.1px) |
//! | `\OVER` | y=518.0 / 528.0 / 536.0 세 단으로 쌓임 |
//! | `TAB` 글리프 | **없음** |
//!
//! 곧 한/글은 `\TAB` 을 소비하고, `\SUB` 를 앞 피연산자에 붙는 진짜 첨자로, `\OVER a \TAB
//! b \TAB` 을 분수로 조판한다. 정규화 전 rhwp 는 `\TAB` 을 식별자로 흘려 `TAB` 세 글자를
//! 찍고, 그 때문에 조판 폭이 저장 extent 의 2.3~2.9배가 되어 렌더러가 `scale(0.42,1.0)` 로
//! 압착했다.
//!
//! # 적용 범위
//!
//! 자동 판정은 `\TAB` 또는 `\RTN`이다. 출처가 옛 OLE Contents로 확인된
//! 스크립트는 인자 없는 `\CDOT`도 옛 명령으로 처리한다.
//!
//! #9858의 한컴 2024 Print에서 `\INT 0 \TAB t \TAB`은 적분 하한·상한이고,
//! `&=&` 또는 `&=-`로 시작하는 후속 `\RTN` 행은 등호를 공유하는 정렬식이다.

/// `\TAB` 을 쓰는 레거시 hwpeq5 스크립트면 현행 문법으로 옮긴 문자열을 준다.
///
/// 현행 문법 스크립트에는 `None` 을 주어 호출부가 원문을 그대로 쓰게 한다.
pub(crate) fn normalize(script: &str) -> Option<String> {
    normalize_with_origin(script, false)
}

pub(crate) fn normalize_ole(script: &str) -> Option<String> {
    normalize_with_origin(script, true)
}

fn normalize_with_origin(script: &str, legacy_ole: bool) -> Option<String> {
    let has_rows = has_command(script, "RTN");
    if !has_command(script, "TAB") && !has_rows && !(legacy_ole && has_command(script, "CDOT")) {
        return None;
    }
    let chars: Vec<char> = script.chars().collect();
    let mut cursor = Cursor {
        chars,
        pos: 0,
        has_rows,
        has_alignment: false,
    };
    let body = cursor.parse_sequence(false, 0)?;
    Some(if cursor.has_alignment {
        format!("eqalign {{{body}}}")
    } else {
        body
    })
}

/// 따옴표 밖의 완전한 레거시 명령을 찾는다. 더 긴 명령 이름은 세지 않는다.
fn has_command(script: &str, command: &str) -> bool {
    let bytes: Vec<char> = script.chars().collect();
    let command: Vec<char> = command.chars().collect();
    let mut quoted = false;
    let mut i = 0;
    while i + command.len() < bytes.len() {
        let end = i + 1 + command.len();
        if bytes[i] == '"' {
            quoted = !quoted;
        }
        if !quoted
            && bytes[i] == '\\'
            && bytes[i + 1..end] == command
            && bytes.get(end).is_none_or(|c| !c.is_ascii_alphanumeric())
        {
            return true;
        }
        i += 1;
    }
    false
}

struct Cursor {
    chars: Vec<char>,
    pos: usize,
    has_rows: bool,
    has_alignment: bool,
}

impl Cursor {
    fn at_end(&self) -> bool {
        self.pos >= self.chars.len()
    }

    /// 현재 위치의 `\NAME` 을 읽되 소비하지는 않는다.
    fn peek_command(&self) -> Option<String> {
        if self.chars.get(self.pos) != Some(&'\\') {
            return None;
        }
        let mut end = self.pos + 1;
        while self.chars.get(end).is_some_and(|c| c.is_ascii_alphabetic()) {
            end += 1;
        }
        if end == self.pos + 1 {
            return None;
        }
        Some(self.chars[self.pos + 1..end].iter().collect())
    }

    fn consume_command(&mut self, name: &str) {
        self.pos += 1 + name.chars().count();
    }

    /// `until_tab` 이면 `\TAB` 을 만날 때까지, 아니면 입력 끝까지 읽어 현행 문법으로 옮긴다.
    ///
    /// 인자 하나를 읽는 모든 경로가 이 함수를 `true` 로 부르므로, `\TAB` 의 종결 의미가
    /// 한 곳에서만 구현된다. 최상위(`false`)에서 만나는 `\TAB` 은 짝이 없으므로 버린다 —
    /// 원본 스크립트는 대부분 `\TAB` 으로 끝난다.
    fn parse_sequence(&mut self, until_tab: bool, depth: u32) -> Option<String> {
        // 정규화도 AST parser와 같은 중첩 예산을 사용한다. 초과 시 부분 변환을
        // 반환하지 않고 원문 tokenizer로 돌려보내 기존 parser의 제한을 적용한다.
        if depth >= super::parser::MAX_EQ_DEPTH {
            return None;
        }
        let mut out = String::new();
        while !self.at_end() {
            // 현행 tokenizer의 read_quoted와 같은 경계다. 방언 인자 안에서도
            // 따옴표 안의 \TAB, \BAR 등을 명령으로 소비하지 않는다.
            if self.chars[self.pos] == '"' {
                out.push('"');
                self.pos += 1;
                while !self.at_end() {
                    let ch = self.chars[self.pos];
                    out.push(ch);
                    self.pos += 1;
                    if ch == '"' {
                        break;
                    }
                }
                continue;
            }
            if depth == 0 && self.chars[self.pos] == '&' {
                if self.has_rows {
                    self.has_alignment = true;
                    out.push('&');
                }
                self.pos += 1;
                // 레거시 등호 양쪽 구분자는 등호의 공유 경계를 뜻한다.
                if self.chars.get(self.pos..self.pos + 2) == Some(&['=', '&']) {
                    out.push('=');
                    self.pos += 2;
                }
                continue;
            }
            let Some(name) = self.peek_command() else {
                // `\(` 는 알파벳이 아니라 위에서 안 걸린다.
                if self.chars[self.pos] == '\\' && self.chars.get(self.pos + 1) == Some(&'(') {
                    self.pos += 2;
                    let inner = self.parse_sequence(true, depth + 1)?;
                    out.push_str(" left ( ");
                    out.push_str(inner.trim());
                    out.push_str(" right ) ");
                    continue;
                }
                out.push(self.chars[self.pos]);
                self.pos += 1;
                continue;
            };

            match name.as_str() {
                "TAB" => {
                    self.consume_command(&name);
                    if until_tab {
                        return Some(out);
                    }
                    // 짝 없는 종결자 — 버린다.
                }
                "SUB" | "SUP" => {
                    self.consume_command(&name);
                    let arg = self.parse_sequence(true, depth + 1)?;
                    // 첨자는 **앞** 피연산자에 붙는다. 현행 토크나이저는 `_`/`^` 로만
                    // 결합하므로 사이의 공백을 지워 붙여 준다.
                    while out.ends_with(' ') {
                        out.pop();
                    }
                    out.push(if name == "SUB" { '_' } else { '^' });
                    out.push('{');
                    out.push_str(arg.trim());
                    out.push('}');
                }
                "OVER" => {
                    self.consume_command(&name);
                    let numerator = self.parse_sequence(true, depth + 1)?;
                    let denominator = self.parse_sequence(true, depth + 1)?;
                    out.push_str(" {");
                    out.push_str(numerator.trim());
                    out.push_str("} over {");
                    out.push_str(denominator.trim());
                    out.push_str("} ");
                }
                "SUM" => {
                    self.consume_command(&name);
                    let lower = self.parse_sequence(true, depth + 1)?;
                    let upper = self.parse_sequence(true, depth + 1)?;
                    let operand = self.parse_sequence(true, depth + 1)?;
                    out.push_str(" sum_{");
                    out.push_str(lower.trim());
                    out.push_str("}^{");
                    out.push_str(upper.trim());
                    out.push_str("} {");
                    out.push_str(operand.trim());
                    out.push_str("} ");
                }
                "SQRT" => {
                    self.consume_command(&name);
                    let operand = self.parse_sequence(true, depth + 1)?;
                    out.push_str(" sqrt {");
                    out.push_str(operand.trim());
                    out.push_str("} ");
                }
                "INT" => {
                    self.consume_command(&name);
                    let start = self.pos;
                    let lower = self.parse_sequence(true, depth + 1)?;
                    let lower_closed = self.pos >= 4
                        && self.chars[self.pos - 4..self.pos] == ['\\', 'T', 'A', 'B'];
                    let upper = self.parse_sequence(true, depth + 1)?;
                    let upper_closed = self.pos >= 4
                        && self.chars[self.pos - 4..self.pos] == ['\\', 'T', 'A', 'B'];
                    if lower_closed && upper_closed && !upper.trim().is_empty() {
                        out.push_str(" int_{");
                        out.push_str(lower.trim());
                        out.push_str("}^{");
                        out.push_str(upper.trim());
                        out.push_str("} ");
                    } else {
                        self.pos = start;
                        out.push_str(" int ");
                    }
                }
                "BAR" => {
                    self.consume_command(&name);
                    let arg = self.parse_sequence(true, depth + 1)?;
                    out.push_str(" bar {");
                    out.push_str(arg.trim());
                    out.push_str("} ");
                }
                "RTN" => {
                    self.consume_command(&name);
                    out.push_str(" # ");
                }
                // 나머지(`\CDOT` `\TIMES` …)는 이름만 넘긴다 — 현행 기호·장식표가 이미 안다.
                _ => {
                    self.consume_command(&name);
                    out.push(' ');
                    out.push_str(&name);
                    out.push(' ');
                }
            }
        }
        Some(out)
    }
}
