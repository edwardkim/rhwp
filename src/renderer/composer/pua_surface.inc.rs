/// [Task #555] 폰트 매트릭스 (글자폭/줄간격) 계산용 effective text 반환.
///
/// PUA 옛한글 변환 (Task #528) 후 `run.display_text` 가 자모 시퀀스를 보유하면
/// 본 함수는 그 자모 시퀀스를 반환한다. 그렇지 않으면 `run.text` (PUA char 1글자
/// 또는 일반 텍스트) 를 그대로 반환.
///
/// 사용처: `estimate_text_width` / `estimate_composed_line_width` 등 폰트 매트릭스
/// 측정 함수의 caller. visual 출력 (svg/web_canvas) 은 이미 `display_text` 사용.
///
/// 단일 룰 (분기/허용오차 없음): 비-PUA 텍스트는 fallback 으로 동일 동작.
pub fn effective_text_for_metrics(run: &ComposedTextRun) -> &str {
    display_projection_metric_text(
        &run.text,
        run.display_text.as_deref().unwrap_or(&run.text),
        run.literal_soft_hyphen,
    )
}

/// 일대일 표시 투영은 source 프로그램의 메트릭을 유지한다. 필드 값·옛한글
/// 확장처럼 별도 표시 문자열인 경우는 표시 문자열 자체의 폭을 사용한다.
pub(crate) fn display_projection_metric_text<'a>(
    source: &'a str,
    display: &'a str,
    literal_soft_hyphen: bool,
) -> &'a str {
    // 직선 조각은 표시 문자열에서 사라져도 원래의 전진 폭을 차지한다 (#7017).
    if source.contains('\u{F081C}') {
        return source;
    }
    if source
        .chars()
        .map(|ch| {
            if literal_soft_hyphen && ch == '\u{00AD}' {
                '-'
            } else {
                single_scalar_display_char(ch)
            }
        })
        .eq(display.chars())
    {
        source
    } else {
        display
    }
}

/// 겹침 숫자 글자의 평면 15 코드. 사용자 정의 기호가 아니면 원래 코드다.
fn pua_overlap_plane15(ch: char) -> u32 {
    let cp = u32::from(ch);
    u16::try_from(cp)
        .ok()
        .and_then(crate::parser::tags::hancom_symbol_to_plane15)
        .unwrap_or(cp)
}

/// PUA Supplementary 영역(U+F0000~) 문자가 테두리 숫자인지 판별한다.
///
/// HWP 특수문자표에서 표준 Unicode가 없는 테두리 숫자를 PUA로 인코딩한다.
/// - U+F02B1~U+F02C4: map_pua_bullet_char 에서 ①~⑳ 으로 매핑 (CharOverlap 제외)
/// - U+F02CE~U+F02E1: 반전 사각형 안의 숫자 1~20 (border_type=4)
///
/// 반환: Some(border_type) 또는 None
/// PUA 문자 자체는 변환하지 않고, 렌더러(draw_char_overlap)에서 표시 문자열로 변환한다.
/// 이렇게 하면 PUA 문자가 항상 1글자로 유지되어 font_size 기반 폭 계산이 정확하다.
/// PUA 글자겹침용 숫자 컴포넌트 디코딩
///
/// HWP tcps 컨트롤의 2~3자리 숫자는 자릿수별 PUA 코드포인트로 저장된다.
/// 각 PUA 문자를 (자릿수_그룹, 숫자값) 쌍으로 디코딩한다.
///
/// 2자리 블록 (U+F0288 base):
///   십의자리: F0289~F0291 (1-9)
///   일의자리: F0292~F029B (0-9)
///
/// 반전 원·사각형·반전 사각형의 2자리 블록도 같은 배치다. 한컴 12.30은 이 모양에
/// 두 자리 숫자를 넣으면 테두리 글자 없이 이 PUA 두 글자만 저장한다.
///   반전 원: 십의자리 F029D~F02A5, 일의자리 F02A6~F02AF
///   사각형: 십의자리 F02BA~F02C2, 일의자리 F02C3~F02CC
///   반전 사각형: 십의자리 F02D7~F02DF, 일의자리 F02E0~F02E9
///
/// 3자리 블록 (U+F0490 base):
///   백의자리: F0491~F0499 (1-9)
///   십의자리: F049A~F04A3 (0-9)
///   일의자리: F04A4~F04AD (0-9)
///
/// HWP5 원문은 같은 글자를 `0xA000 | X` 사용자 정의 기호로 저장하기도 한다(문서 #554의
/// 사각 안 숫자 64~69). HWPX가 저장하는 평면 15 코드로 먼저 옮겨 같은 표로 읽는다.
fn pua_overlap_digit(ch: char) -> Option<(u8, u8)> {
    let cp = pua_overlap_plane15(ch);
    // 2자리 블록: 원·반전 원·사각형·반전 사각형
    for tens_base in [0xF0288, 0xF029C, 0xF02B9, 0xF02D6] {
        if (tens_base + 1..=tens_base + 9).contains(&cp) {
            return Some((0, (cp - tens_base) as u8));
        } // tens 1-9
        if (tens_base + 10..=tens_base + 19).contains(&cp) {
            return Some((1, (cp - tens_base - 10) as u8));
        } // ones 0-9
    }
      // 3자리 블록
    if (0xF0491..=0xF0499).contains(&cp) {
        return Some((0, (cp - 0xF0490) as u8));
    } // hundreds 1-9
    if (0xF049A..=0xF04A3).contains(&cp) {
        return Some((1, (cp - 0xF049A) as u8));
    } // tens 0-9
    if (0xF04A4..=0xF04AD).contains(&cp) {
        return Some((2, (cp - 0xF04A4) as u8));
    } // ones 0-9
    None
}

/// CharOverlap의 PUA 문자 배열을 숫자 문자열로 디코딩한다.
///
/// 모든 문자가 PUA 겹침용 숫자인 경우에만 디코딩 성공 (Some).
/// 그룹 번호(0=최상위자리, 1=중간, 2=최하위)로 정렬하여 올바른 자릿수 순서를 보장한다.
pub fn decode_pua_overlap_number(chars: &[char]) -> Option<String> {
    if chars.is_empty() {
        return None;
    }
    let mut groups: Vec<(u8, u8)> = Vec::with_capacity(chars.len());
    for &ch in chars {
        groups.push(pua_overlap_digit(ch)?);
    }
    // 그룹 번호 순 정렬 (최상위 자리 → 최하위 자리)
    groups.sort_by_key(|(g, _)| *g);
    let s: String = groups.iter().map(|(_, d)| char::from(b'0' + d)).collect();
    Some(s)
}

/// 자릿수별 PUA 숫자가 속한 블록의 모양. 테두리 종류가 0인 저장본도 블록이 모양을 정한다
/// (table-vpos-01의 사각형 10/11/12 표지는 테두리 0에 사각형 블록 글자를 쓴다).
pub fn pua_overlap_number_border(chars: &[char]) -> u8 {
    match chars.first().map(|c| pua_overlap_plane15(*c)) {
        Some(0xF029C..=0xF02AF) => 2,
        Some(0xF02B9..=0xF02CC) => 3,
        Some(0xF02D6..=0xF02E9) => 4,
        _ => 1,
    }
}

/// 겹칠 글자를 사람이 친 글로 돌린다. HWPX `composeText`와 겹치기 창이 쓰는 형태다.
///
/// HWP 원문 배열은 맨 앞 표지(테두리 글자·전각 공백)와 자릿수별 PUA 숫자를 담는다.
/// 둘을 걷어 내야 HWPX 저장본과 고치기 창이 한컴과 같은 글을 쓴다.
pub fn char_overlap_plain_text(co: &crate::model::control::CharOverlap) -> String {
    let mut chars = co.chars.as_slice();
    if co.hwp_wire_chars {
        if let Some((first, rest)) = chars.split_first() {
            if *first == '\0' || Some(*first) == co.hwp_prefix() {
                chars = rest;
            }
        }
        // 테두리 0인 옛 저장본은 PUA 글자 자체가 테두리를 그리므로 그대로 둔다.
        if co.border_type != 0 {
            if let Some(number) = decode_pua_overlap_number(chars) {
                return number;
            }
        }
    }
    chars.iter().collect()
}

/// 구성 글자의 수와 별개로 글자 겹침 컨트롤은 한 글줄·편집 프레임을 점유한다.
/// 여러 PUA 구성의 두 자리 번호뿐 아니라 빈 HWPX compose도 같은 계약이다.
/// 독립 한컴 저장본은 빈 compose를 전각 공백 프레임으로 보존한다.
pub fn char_overlap_advance_units(_chars: &[char]) -> usize {
    1
}

/// 빈 구성의 물리 프레임을 파생 run에 남긴다. 문서의 원문 배열은 바꾸지 않는다.
/// 한컴 저장본의 전각 공백과 같은 캐리어를 기존 겹침 배치·paint 경로가 소비한다.
pub(crate) fn char_overlap_flow_text<S: crate::storage::Storage>(
    chars: &[char],
    storage: &S,
) -> Result<String, S::Error> {
    if chars.is_empty() {
        storage.string("\u{3000}")
    } else {
        storage.chars(chars.iter().copied())
    }
}

/// 글자겹침(CharOverlap) 내부 글자의 크기 비율.
///
/// `charSz` 는 OWPML 상 **"테두리 내부 글자의 크기 비율. 단위 %"**
/// (`mydocs/manual/OWPML SCHEMA/ParaList XML schema.xml:571`) 다. 따라서 테두리를
/// 그리지 않는 겹침에는 적용하지 않는다 — 축소할 "테두리 내부"가 없다.
///
/// `effective_border` 는 raw `border_type` 이 아니라 **실제로 테두리를 그리는지** 다.
/// PUA 다자리 숫자는 `border_type=0` 이어도 원형 테두리로 승격되므로(각 렌더 경로의
/// combined 분기) 그 경우는 축소가 정당하다.
///
/// 한컴 실측 두 건이 이 규칙을 함께 만족한다 (#4085):
/// - `samples/hwpx/k-water-rfp.hwpx` p13 — 반전 사각형(4), `charSz=-2` → 0.80 (PR #1101)
/// - 관세청 월간 수출입 현황 p1 — 테두리 없음(0), `charSz=-4` → 축소 없음. 한컴 PDF
///   content stream 에서 마커와 본문이 같은 `101 Tf`, 같은 baseline 으로 나온다.
///
/// 독립 한컴 Print에서 양수도 같은 부호 있는 10% 단계임을 확인했다.
/// 본문 10pt에 -3/0/10/20/50을 적용하면 약 7/10/20/30/60pt다.
/// 양수 값을 절대 백분율로 읽으면 확대가 축소로 바뀐다.
pub fn char_overlap_size_ratio(effective_border: u8, inner_char_size: i8) -> f64 {
    if effective_border == 0 {
        return 1.0;
    }
    1.0 + f64::from(inner_char_size) * 0.10
}

/// 글자겹침(CharOverlap) 한 글자의 **표시 문자열**을 정한다.
///
/// `border_drawn` 은 그 겹침을 그릴 때 렌더러가 **실제로 원/사각 테두리를 따로 그리는지**다.
///
/// - 테두리를 그리는 경우: 원문자 `①`~`⑳`(U+2460~U+2473)는 안쪽 숫자로 풀어 쓴다.
///   테두리를 그려 놓고 원문자 글리프까지 찍으면 동그라미가 이중으로 나온다.
/// - 테두리를 안 그리는 경우(`circleType="CHAR"` → `border_type=0`): `composeText` 를
///   **그대로** 그린다. 이때 숫자로 풀면 그릴 동그라미가 아무 데도 없어 `①` 이 맨 `1` 로
///   나간다 (#5790).
///
/// 한컴은 `circleType="CHAR"` + `composeText="①"` 을 전각 한 칸에 `①` 한 글자로 찍는다.
pub fn char_overlap_display_text(ch: char, border_drawn: bool) -> String {
    let cp = ch as u32;
    if border_drawn && (0x2460..=0x2473).contains(&cp) {
        return (cp - 0x2460 + 1).to_string();
    }
    if let Some(display) = pua_to_display_text(ch) {
        return display;
    }
    ch.to_string()
}

fn pua_enclosed_border_type(ch: char) -> Option<u8> {
    let cp = ch as u32;
    // U+F02B1~F02C4 (①~⑳): map_pua_bullet_char 에서 표준 원문자로 매핑 — CharOverlap 제외
    // 반전 사각형 안의 숫자: U+F02CE(1) ~ U+F02E1(20)
    if (0xF02CE..=0xF02E1).contains(&cp) {
        return Some(4); // border_type=4: 반전 사각형
    }
    None
}

fn pua_plain_text_display(ch: char) -> Option<&'static str> {
    super::hancom_pua::verified_hancom_pua_display(ch)
}

/// TAC 흐름에서만 채움 기호를 빈 표시로 분류한다. 실제 paint와 구분한다.
fn pua_flow_text_display(ch: char) -> Option<&'static str> {
    if ch == '\u{F081C}' {
        Some("")
    } else {
        pua_plain_text_display(ch)
    }
}

/// 원본 한 문자와 표시 한 문자의 대응만 replay 경계에 공유한다.
/// 여러 글자 확장·미등록 PUA의 기존 계약은 바꾸지 않는다.
fn verified_pua_replay_scalar(ch: char) -> Option<char> {
    let display = pua_plain_text_display(ch)?;
    let mut scalars = display.chars();
    let scalar = scalars.next()?;
    (scalars.next().is_none() && scalar != ch).then_some(scalar)
}

/// 원문 scalar 수를 유지하는 표시 투영만 문자 경계 조회에 사용한다.
pub(crate) fn one_to_one_pua_replay_text(text: &str) -> std::borrow::Cow<'_, str> {
    if !text
        .chars()
        .any(|ch| verified_pua_replay_scalar(ch).is_some())
    {
        return std::borrow::Cow::Borrowed(text);
    }
    std::borrow::Cow::Owned(
        text.chars()
            .map(|ch| verified_pua_replay_scalar(ch).unwrap_or(ch))
            .collect(),
    )
}

/// Compatibility lookup for callers explicitly interpreting raw Hancom symbols.
/// Ordinary paragraph text was decoded at composition using its file version.
pub(crate) fn hancom_symbol_display_key(ch: char) -> char {
    let Ok(unit) = u16::try_from(ch as u32) else {
        return ch;
    };
    let Some(plane15) =
        crate::parser::tags::hancom_symbol_to_plane15(unit).and_then(char::from_u32)
    else {
        return ch;
    };
    let has_mapping = pua_plain_text_display(plane15).is_some()
        || super::layout::map_pua_bullet_char(plane15) != plane15;
    if has_mapping {
        plane15
    } else {
        ch
    }
}

/// 이미 확정한 단일 표시 기호를 원문 폭 측정에도 전달한다.
/// 다문자 확장과 글자겹침 숫자는 각 구성 owner의 계약을 유지한다.
pub(crate) fn single_scalar_display_char(ch: char) -> char {
    // 합성 기호는 정규화한 원 키 자체가 표시 기호다. paint가 테두리와 안쪽 글자를 그린다.
    if super::enclosed_pua(ch).is_some() {
        return ch;
    }
    if let Some(display) = pua_plain_text_display(ch) {
        let mut chars = display.chars();
        if let Some(first) = chars.next() {
            if chars.next().is_none() {
                return first;
            }
        }
        return ch;
    }
    super::layout::map_pua_bullet_char(ch)
}

/// 한글 방점(U+302E/U+302F)을 렌더용 spacing 가운데 점 글리프로 치환한다. (Task #1735)
///
/// U+302E/U+302F 는 유니코드 결합문자(combining mark)라, 유효한 base 없이
/// (줄 시작·공백 뒤) 셰이핑되면 브라우저/엔진이 dotted-circle(U+25CC)
/// placeholder 를 삽입하고 톤 점을 그 위에 쌓아 한컴과 다르게 표기된다.
/// 한컴은 방점을 독립 spacing 점으로 렌더하므로, 렌더 경로에서 결합 성질이
/// 없는 spacing 점 글리프로 치환한다. IR 텍스트는 불변(측정/캐럿/텍스트추출
/// 보존)이며, 측정 폭 정합은 text_measurement 의 전각 분류로 맞춘다.
fn tone_mark_display(ch: char) -> Option<char> {
    match ch {
        '\u{302E}' => Some('\u{00B7}'), // 방점 → · MIDDLE DOT
        '\u{302F}' => Some('\u{205A}'), // 쌍방점 → ⁚ TWO DOT PUNCTUATION (세로 두 점)
        _ => None,
    }
}

/// TAC 흐름 판정용 표시 문자열. 채움 기호가 흐름의 가시 본문이 되지 않는다.
///
/// 원문·측정 폭은 별도로 보존하며 실제 출력은 expand_pua_render_text를 쓴다.
///
/// Hanyang-PUA 옛한글은 KS X 1026-1:2007 자모 시퀀스로 확장한다.
///
/// CharOverlap 전용 숫자(`U+F02CE..=U+F02E1`)는 여기서 확장하지 않는다.
/// 해당 문자는 `pua_to_display_text()`가 글자겹침 렌더러에서만 처리한다.
pub fn expand_pua_display_text(text: &str) -> String {
    match try_expand_pua_surface(text.chars().map(hancom_symbol_display_key), None, true, &crate::storage::Unbounded) {
        Ok(value) => value,
        Err(never) => match never {},
    }
}

pub(crate) fn expand_pua_display_text_with_storage<S: crate::storage::Storage>(
    chars: impl Iterator<Item = char>,
    storage: &S,
) -> Result<String, S::Error> {
    try_expand_pua_surface(chars, None, true, storage)
}

/// 원본 글리프를 유지할지, 표시 문자로 바꿀지는 기존 변환기에서 결정한다.
/// 일반 문자열은 변환 결과가 원문과 같으므로 그대로 빌린다.
pub(crate) fn styled_render_text<'a>(
    text: &'a str,
    style: &TextStyle,
) -> std::borrow::Cow<'a, str> {
    if text.chars().any(|ch| {
        matches!(ch, '\u{E000}'..='\u{F8FF}' | '\u{F0000}'..)
            || tone_mark_display(ch).is_some()
            || (style.literal_soft_hyphen && ch == '\u{00AD}')
    }) {
        std::borrow::Cow::Owned(expand_pua_render_text_in_style(text, style))
    } else {
        std::borrow::Cow::Borrowed(text)
    }
}

/// SVG와 Canvas에서는 인라인 개체를 별도로 그린다(#1067).
/// Skia는 원본 인덱스를 쓰므로 개체 문자를 제거하지 않는다.
pub(crate) fn svg_canvas_text<'a>(
    text: &'a str,
    style: &TextStyle,
) -> (std::borrow::Cow<'a, str>, std::borrow::Cow<'a, str>) {
    use super::pua_oldhangul::map_pua_old_hangul;
    use std::borrow::Cow;

    let (source, display) = if text.contains('\u{FFFC}') {
        let source = text.replace('\u{FFFC}', "");
        let display = expand_pua_render_text_in_style(&source, style);
        (Cow::Owned(source), Cow::Owned(display))
    } else {
        (Cow::Borrowed(text), styled_render_text(text, style))
    };
    // #528 원본 글꼴이 보존한 한양 PUA도 이 두 경로에서는 자모로 그린다.
    if let Cow::Owned(ref expanded) = display {
        if expanded.chars().any(|ch| map_pua_old_hangul(ch).is_some()) {
            let mut out = String::with_capacity(expanded.len());
            for ch in expanded.chars() {
                if let Some(jamos) = map_pua_old_hangul(ch) {
                    out.extend(jamos.iter().copied());
                } else {
                    out.push(ch);
                }
            }
            return (source, Cow::Owned(out));
        }
    }
    (source, display)
}

pub fn expand_pua_render_text_in_style(text: &str, style: &TextStyle) -> String {
    if style.literal_soft_hyphen && text.contains('\u{00AD}') {
        let visible = text.replace('\u{00AD}', "-");
        expand_pua_surface(visible.chars(), style.native_pua_metrics.as_deref(), false)
    } else {
        expand_pua_surface(text.chars(), style.native_pua_metrics.as_deref(), false)
    }
}

fn expand_pua_surface(
    chars: impl Iterator<Item = char>,
    program: Option<&super::native_pua_fonts::NativePuaMetrics>,
    flow: bool,
) -> String {
    match try_expand_pua_surface(chars, program, flow, &crate::storage::Unbounded) {
        Ok(value) => value,
        Err(never) => match never {},
    }
}

fn try_expand_pua_surface<S: crate::storage::Storage>(
    chars: impl Iterator<Item = char>,
    program: Option<&super::native_pua_fonts::NativePuaMetrics>,
    flow: bool,
    storage: &S,
) -> Result<String, S::Error> {
    use super::pua_oldhangul::map_pua_old_hangul;

    let mut out = storage.string("")?;
    for ch in chars {
        // 실제 공급 원 glyph와 렌더러 합성 기호(#8201)는 Unicode 표시 대체보다 우선한다.
        if program.is_some_and(|program| program.advance_em(ch).is_some())
            || super::enclosed_pua(ch).is_some()
        {
            storage.push_char(&mut out, ch)?;
        } else if let Some(dot) = tone_mark_display(ch) {
            storage.push_char(&mut out, dot)?;
        } else if let Some(replacement) = if flow {
            pua_flow_text_display(ch)
        } else {
            pua_plain_text_display(ch)
        } {
            storage.push_str(&mut out, replacement)?;
        } else if let Some(jamos) = map_pua_old_hangul(ch) {
            for &jamo in jamos {
                storage.push_char(&mut out, jamo)?;
            }
        } else {
            storage.push_char(&mut out, super::layout::map_pua_bullet_char(ch))?;
        }
    }
    Ok(out)
}

/// 실제 paint는 원본 점선 U+F081C도 표시한다. 흐름이 비어도 잉크는 남는다.
pub fn expand_pua_render_text(text: &str) -> String {
    expand_pua_surface(text.chars().map(hancom_symbol_display_key), None, false)
}

/// Body text has already been decoded when the composed runs were built.
pub(crate) fn expand_body_render_text(text: &str) -> String {
    expand_pua_surface(text.chars(), None, false)
}

/// PUA 테두리 숫자와 한컴 PUA 기호를 표시 문자열로 변환한다. (렌더러 전용)
///
/// draw_char_overlap()에서 호출하여, 실제 렌더링 시에만 변환한다.
pub fn pua_to_display_text(ch: char) -> Option<String> {
    pua_display_for_key(hancom_symbol_display_key(ch))
}

fn pua_display_for_key(ch: char) -> Option<String> {
    let cp = ch as u32;
    if let Some(replacement) = pua_plain_text_display(ch) {
        return Some(replacement.to_string());
    }
    // U+F02B1~F02C4 는 렌더러의 boxed_pua_char_overlap_semantics 가 먼저 처리한다 (#4158).
    // 반전 사각형 안의 숫자: U+F02CE(1) ~ U+F02E1(20)
    if (0xF02CE..=0xF02E1).contains(&cp) {
        let num = cp - 0xF02CD;
        return Some(format!("{}", num));
    }
    None
}

/// [#3385] **텍스트 추출 전용** PUA 표시 변환.
///
/// IR은 U+F02B1~F02C4(사각 안 숫자) 원문을 보존하고, 렌더러는 폰트 글리프 대신 결정적인
/// 사각형+숫자를 합성한다(#4158). 표준 ①~⑳ 로 직접 렌더하면 1순위 폰트의 *원 안* 글리프가
/// 잡혀 한컴 정답지의 *사각 안* 의미와 달라지므로 렌더 표시 문자열로는 사용하지 않는다.
///
/// 그러나 **텍스트 표면은 사정이 다르다.** 추출 결과는 폰트가 없는 소비자(RAG·LLM·grep)
/// 에게 가므로 원문 PUA 는 읽을 수 없는 코드포인트일 뿐이다. 그래서 렌더 결정은 그대로
/// 두고 텍스트 표면에서만 읽을 수 있는 문자로 바꾼다.
///
/// 의미를 모르는 PUA 는 **매핑을 지어내지 않고 그대로 둔다.**
pub fn pua_to_text_surface(text: &str) -> std::borrow::Cow<'_, str> {
    extract_pua_text(text, hancom_symbol_display_key)
}

/// Extract semantic text from composed runs or PDF ToUnicode entries. Both carry Unicode.
pub(crate) fn body_text_surface(text: &str) -> std::borrow::Cow<'_, str> {
    extract_pua_text(text, std::convert::identity)
}

fn extract_pua_text(text: &str, key: impl Fn(char) -> char) -> std::borrow::Cow<'_, str> {
    if !text
        .chars()
        .any(|ch| text_surface_replacement(key(ch)).is_some())
    {
        return std::borrow::Cow::Borrowed(text);
    }
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match text_surface_replacement(key(ch)) {
            Some(rep) => out.push_str(&rep),
            None => out.push(ch),
        }
    }
    std::borrow::Cow::Owned(out)
}

fn text_surface_replacement(ch: char) -> Option<String> {
    let cp = ch as u32;
    // 사각 안 숫자 1~20 — IR은 원문을 유지하고 렌더는 사각형+숫자를 합성하지만, 텍스트
    // 표면에서는 둘러싸인 숫자라는 뜻이 전달되면 충분하다.
    if (0xF02B1..=0xF02C4).contains(&cp) {
        let n = cp - 0xF02B1; // 0-based
        return char::from_u32(0x2460 + n).map(|c| c.to_string());
    }
    // [#6127] U+F02B0 = 네모 안 0 (2599643 신청 번호란 "②⓪⓪") — 0 은 U+2460
    // 연속열 밖이라 ⓪(U+24EA) 를 따로 짝짓는다.
    if cp == 0xF02B0 {
        return Some('\u{24EA}'.to_string());
    }
    // [#5599] U+F02C5 는 연속 구간의 21이 아니라 **네모 12** 다 — 한글 2022 오라클
    // 실측(mel-001 p18 국정과제 bullet, PDF 좌표 절단 판정). 렌더는 위 대역과 같은
    // 원문 유지 계약이고, 텍스트 표면만 ⑫ 로 읽을 수 있게 바꾼다.
    if cp == 0xF02C5 {
        return Some('\u{246B}'.to_string());
    }
    // 렌더가 이미 표시 문자열을 갖고 있는 대역은 같은 답을 쓴다.
    if let Some(replacement) = pua_display_for_key(ch) {
        return Some(replacement);
    }
    // 렌더의 글리프 치환 표(`map_pua_bullet_char`)를 텍스트 표면에도 적용한다.
    //
    // 새 매핑을 지어내지 않고 **렌더가 이미 쓰는 표를 재사용**한다 — 근거(한컴 정답지
    // 실측)가 그 표에 붙어 있다. 사각 안 숫자(U+F02B1~F02C4)는 그 표와 별도로 위 분기가
    // 계속 담당한다.
    //
    // 규모: 저장소 샘플 346건 중 50건이 추출 텍스트에 PUA 를 흘렸고, 그중 U+F080F
    // (굵은 가로선 ━)만 155,709자다. hwp3-sample11.hwp 는 한 쪽 1,398자 중 181자가
    // 이 문자이고 최장 96자 연속 — 머리말/꼬리말 가로선이 본문 텍스트로 나갔다.
    let mapped = super::layout::map_pua_bullet_char(ch);
    if mapped != ch {
        return Some(mapped.to_string());
    }
    None
}
/// 조합된 텍스트 런에서 PUA 테두리 숫자 문자를 찾아 CharOverlap 런으로 변환한다.
///
/// PUA 문자는 원본 그대로 유지하되 CharOverlapInfo만 부착한다.
/// 이렇게 하면 PUA 문자가 항상 1글자로 유지되어:
/// - reflow_line_segs()의 텍스트 측정과 레이아웃 폭 계산이 일치
/// - 두 자리 숫자(10~20)도 1글자 = 1박스 = font_size 폭
///   실제 표시 문자열(PUA → "1", "10" 등) 변환은 draw_char_overlap()에서 수행한다.
fn try_convert_pua_enclosed_numbers<S: crate::storage::Storage>(
    composed: &mut ComposedParagraph,
    storage: &S,
) -> Result<(), S::Error> {
    for line in composed.lines.iter_mut() {
        if !line.runs.iter().any(|run| {
            run.char_overlap.is_none()
                && run
                    .text
                    .chars()
                    .any(|ch| pua_enclosed_border_type(ch).is_some())
        }) {
            continue;
        }
        let mut new_runs: Vec<ComposedTextRun> = storage.vec(0)?;
        let mut changed = false;

        for run in line.runs.iter() {
            // 이미 CharOverlap인 런은 그대로 유지
            if run.char_overlap.is_some() {
                storage.push(&mut new_runs, run.try_clone(storage)?)?;
                continue;
            }

            // PUA 테두리 숫자 문자가 있는지 확인
            let has_pua = run
                .text
                .chars()
                .any(|ch| pua_enclosed_border_type(ch).is_some());
            if !has_pua {
                storage.push(&mut new_runs, run.try_clone(storage)?)?;
                continue;
            }

            changed = true;
            let mut buf = String::new();

            for ch in run.text.chars() {
                if let Some(border_type) = pua_enclosed_border_type(ch) {
                    // buf에 쌓인 일반 텍스트를 먼저 런으로 추가
                    if !buf.is_empty() {
                        storage.push(
                            &mut new_runs,
                            ComposedTextRun {
                                text: storage.string(&buf)?,
                                char_style_id: run.char_style_id,
                                lang_index: run.lang_index,
                                neutral_space_origin: None,
                                char_overlap: None,
                                footnote_marker: None,
                                display_text: None,
                                supplemental_metrics_blocked: run.supplemental_metrics_blocked,
                                inserted_control_text: run.inserted_control_text,
                                space_metric: run.space_metric,
                                regenerated_font_metrics: run.regenerated_font_metrics,
                                literal_figure_space: run.literal_figure_space,
                                unpaired_low_surrogate: run.unpaired_low_surrogate,
                                literal_soft_hyphen: run.literal_soft_hyphen,
                            },
                        )?;
                        buf.clear();
                    }
                    // PUA 문자 그대로 유지 + CharOverlapInfo 부착
                    storage.push(
                        &mut new_runs,
                        ComposedTextRun {
                            text: storage.chars(std::iter::once(ch))?,
                            char_style_id: run.char_style_id,
                            lang_index: run.lang_index,
                            neutral_space_origin: None,
                            char_overlap: Some(CharOverlapInfo {
                                border_type,
                                inner_char_size: 0,
                                composition: None,
                                empty_ink: false,
                            }),
                            footnote_marker: None,
                            display_text: None,
                            supplemental_metrics_blocked: run.supplemental_metrics_blocked,
                            inserted_control_text: run.inserted_control_text,
                            space_metric: run.space_metric,
                            regenerated_font_metrics: run.regenerated_font_metrics,
                            literal_figure_space: run.literal_figure_space,
                            unpaired_low_surrogate: run.unpaired_low_surrogate,
                            literal_soft_hyphen: run.literal_soft_hyphen,
                        },
                    )?;
                } else {
                    storage.push_char(&mut buf, ch)?;
                }
            }

            // 남은 일반 텍스트
            if !buf.is_empty() {
                storage.push(
                    &mut new_runs,
                    ComposedTextRun {
                        text: buf,
                        char_style_id: run.char_style_id,
                        lang_index: run.lang_index,
                        neutral_space_origin: None,
                        char_overlap: None,
                        footnote_marker: None,
                        display_text: None,
                        supplemental_metrics_blocked: run.supplemental_metrics_blocked,
                        inserted_control_text: run.inserted_control_text,
                        space_metric: run.space_metric,
                        regenerated_font_metrics: run.regenerated_font_metrics,
                        literal_figure_space: run.literal_figure_space,
                        unpaired_low_surrogate: run.unpaired_low_surrogate,
                        literal_soft_hyphen: run.literal_soft_hyphen,
                    },
                )?;
            }
        }

        if changed {
            line.runs = new_runs;
        }
    }
    Ok(())
}
