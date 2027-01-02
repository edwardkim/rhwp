// Measured/manual metric overlay region — Task #4964 W6.
//
// These five entries are reconstructed from the tracked #2430 Hancom COM ladder evidence.
// They intentionally reuse selected Latin/Hangul tables from the historical generated region.
// Do not move them ahead of the generated entries or alter their order.

/// 기존 Wingdings PUA 표시 투영이 소유하는 원본 프로그램의 자연 전진폭.
/// `pdf/2912695_civil_petition_form-2020.pdf` p1의 Wingdings CID3 /W312와
/// 별도 한컴 Print의 일반·굵게·기울임 6크기 대조군이 같은 값을 보존한다.
/// 문서의 CJK face나 표시 Unicode·의 전각 폭으로 이 기호를 재지 않는다.
/// 확인하지 않은 기호는 기존 표시 폴백을 유지하며 글꼴 파일에 의존하지 않는다.
pub(crate) fn implicit_symbol_advance_em(character: char) -> Option<f64> {
    if let Some(advance) = super::implicit_symbol::advance_em(character) {
        return Some(advance);
    }
    match character {
        // 웹한글기안기 인쇄는 Wingdings 원문자·체크 상자를 문서 글꼴과
        // 상관없이 Haan Wings로 그린다. 내장 글꼴 폭: 0x80~0x95 /W891,
        // 0xFE /W892 (1000 단위). 표시용 ①·☑ 의 전각 폭을 빌리지 않는다.
        // 0xA1 고리는 독립 한컴 Print 윤곽(1825/2048)을 implicit_symbol이 소유한다.
        '\u{F080}'..='\u{F095}' => Some(891.0 / 1000.0),
        '\u{F0FE}' => Some(892.0 / 1000.0),
        // 문서 이슈 #800 141쪽 한컴 2020 Print: 차례 양옆의 Wingdings 꽃봉오리 장식.
        // 27.73px 글자에서 33.28px(1.2em)를 전진한다.
        '\u{F096}' | '\u{F097}' => Some(1.2),
        // Wingdings 의 빈칸은 전각이다. 문서 #779 15쪽 한컴 2020 Print: 13.33px 의 U+F09F(937/2048em)
        // 뒤 U+F020 다음 글자가 231.23 = 211.89 + 6.10 + 13.24px 에서 시작한다.
        '\u{F020}' => Some(1.0),
        // 독립 한컴 2020 Print issue8680: Wingdings-Regular CID9 /W385.
        // 표시용 U+1F8AD를 공급하는 Noto 글꼴의 356/1000 폭으로 바꾸지 않는다.
        '\u{F0FA}' => Some(385.0 / 1000.0),
        // 농업직업교육 보고서 77·211쪽: Wingdings-Regular CID9 /W1067.
        '\u{F0E7}' => Some(1067.0 / 1000.0),
        // 독립 한컴2020 Print의 원본 책괄호는 Haansoft Batang
        // A854/A855 프로그램을 사용한다. /W512, UPEM1024이며 표시용
        // 전각 흰 겹낫표의 폭으로 원본 반각 전진을 덮어쓰지 않는다.
        '\u{F0854}' | '\u{F0855}' => Some(0.5),
        // #10639 독립 한컴 2020 Print의 전각 큰따옴표는
        // Haansoft Batang 원 프로그램에서 1024/1024em을 전진한다.
        '\u{F0852}' | '\u{F0853}' => Some(1.0),
        // 한컴 PUA 선문자(가로선·관계도)는 표시할 때만 box drawing 으로 낮춘다(`map_pua_bullet_char`).
        // 원본 선 glyph의 전진은 0.5em 이다. 2009 교원능력평가 여론조사 응답자 특성표(굴림체 7.2pt,
        // 원본 A811·A81A 등)는 한컴 2020·2024 Print 모두 61자 윗줄이 x 255–547px(4.8px = 0.5em)다.
        // 표시용 ─ 의 GulimChe 전각 메트릭으로 원본 반각 전진을 덮어쓰지 않는다.
        // [#10524] F0811~F081B 묶음 전체가 HBATANG hmtx 512/1024 다.
        '\u{F080F}' | '\u{F0811}'..='\u{F081B}' => Some(0.5),
        // 편람의 한컴 2020·2024 Print는 원 PUA 삼각 기호를
        // Haansoft Batang CID13, /W500으로 출력한다. 실제 원 프로그램을
        // 준비한 경우의 전진은 앞선 native_pua_metrics가 소유하고,
        // 그 프로그램이 없을 때도 표시용 Unicode ►의 전각 폭을 빌리지 않는다.
        '\u{F02FC}' => Some(0.5),
        // 작은 흰 삼각형. 도로교통법 벌점 규제영향분석(docs#327) 13쪽의 한컴 2020 Print는
        // 문체부 바탕체 본문의 이 글자를 Haansoft Batang(1024/1024em)으로 공급한다.
        '\u{F02F0}' => Some(1.0),
        // #10657: 독립 Hancom 2020 Print 및 한컴바탕 1.21 GID49213, 1024/1024.
        '\u{F00DA}' => Some(1.0),
        // 한컴 2020 Print(지방공기업 사업별예산제도 보고서 8·155쪽)는 가운뎃점으로 쓴
        // U+10A50 과 U+10A52 를 문서 글꼴과 상관없이 함초롬바탕 확장(HCRBatangExt)으로
        // 그린다. PDF /W 와 HANBatangExt.ttf hmtx 가 모두 226·683/1000em 이다.
        // 본문 글꼴에 없는 글자라고 반각으로 추정하지 않는다.
        '\u{10A50}' => Some(226.0 / 1000.0),
        '\u{10A52}' => Some(683.0 / 1000.0),
        _ => None,
    }
}

/// #5793의 이중선과 PR #7091 변환본의 가로선은 한컴 Print에서 한컴바탕 반각이다.
/// 대체 글꼴로 그린 선의 폭이 누적되어 뒤의 인라인 그림까지 움직이지 않도록 한다.
/// 가로선이 실제 주 프로그램에 있거나 사용자가 대체 폭을 선택했으면 그 전진을 존중한다.
/// 일반 유니코드 ─ 와 ═ 는 이 경로에서 처리하지 않는다.
pub(crate) fn implicit_rule_advance_em(character: char, style: &super::TextStyle) -> Option<f64> {
    // 한컴 2020 인쇄본의 가·기호·가 대조에서 확인한 원 프로그램 폭.
    // 문서 #557의 두 태고딕도 같은 한컴 2020 인쇄 위치를 사용한다.
    // U+302A..U+302F는 앞 글자에 붙고 뒤 글자의 원점을 밀지 않는다.
    if style.source_font_is_hft
        && matches!(
            style.metric_font_family.as_deref(),
            Some(
                "신명 태그래픽 (HFT)" | "한양그래픽 (HFT)" | "신명 태고딕 (HFT)" | "#태고딕 (HFT)"
            )
        )
        && matches!(character, '\u{302a}'..='\u{302f}')
    {
        return Some(0.0);
    }
    if style.source_font_is_hft && !style.glyph_fallback_advance_explicit {
        match (style.metric_font_family.as_deref(), character) {
            (
                Some(
                    "신명 태그래픽 (HFT)"
                    | "한양그래픽 (HFT)"
                    | "신명 태고딕 (HFT)"
                    | "#태고딕 (HFT)",
                ),
                '\u{303f}' | '―',
            ) => return Some(1.0),
            (Some("한양그래픽 (HFT)" | "신명 태고딕 (HFT)"), '\u{3000}') => {
                return Some(0.5)
            }
            (Some("신명 태그래픽 (HFT)"), '…') => return Some(1.0),
            (Some("신명 태그래픽 (HFT)"), '‧') => return Some(0.5),
            _ => {}
        }
    }
    match character {
        '\u{A827}' | '\u{F0827}' => Some(0.5),
        '\u{F080F}'
            if !style.glyph_fallback_advance_explicit
                && style.native_pua_metrics.is_some()
                && !style
                    .native_otf_metrics
                    .as_ref()
                    .is_some_and(|font| font.primary_has_glyph(character) == Some(true)) =>
        {
            implicit_symbol_advance_em(character)
        }
        _ => None,
    }
}

/// 원본 face의 일부 글리프만 독립적으로 확인한 경우의 자연 전진폭.
/// 미확인 글자/스타일은 이 표로 추정하지 않고 기존 표시 폴백을 사용한다.
struct OriginalGlyphMetric {
    face: &'static str,
    bold: bool,
    italic: bool,
    character: char,
    advance_units: u16,
    em_units: u16,
}

// #7445: pdf/hwp3-sample16-hwp5-hwp-2024.pdf 23쪽의 HCI Poppy Type3.
// 슬래시 네 군데의 /Widths와 CharProc d1이 모두 605/1000이다.
// 표시 폴백 Palatino의 656/2048은 원본 HFT 글리프의 폭이 아니다.
static ORIGINAL_GLYPH_METRICS: &[OriginalGlyphMetric] = &[
    // 독립 한컴2024 Print issue4138-ascii-split의21쪽 T4(U+2264):
    // FontMatrix.001, Widths와 CharProc d1이 모두1000이다. 같은 원본 HFT를
    // 영문 family 별칭으로 공급해도 표시 face의 반각 추정으로 바꾸지 않는다.
    // 원본 선언을 확인한 경로만 소비하며 동명 대체 TTF에는 적용하지 않는다.
    OriginalGlyphMetric {
        face: "한양신명조",
        bold: false,
        italic: false,
        character: '≤',
        advance_units: 1000,
        em_units: 1000,
    },
    // 규제영향분석서 39191 9쪽의 독립 한컴2020 Print: 같은 선언의 U+2266 네 개는 모두
    // 17.33px·자간 -5%에서 다음 글자를 16.48px 뒤에 둔다. 자연 전진은 1em이다.
    OriginalGlyphMetric {
        face: "한양신명조",
        bold: false,
        italic: false,
        character: '≦',
        advance_units: 1000,
        em_units: 1000,
    },
    // 80168 구판 HWPX의 한컴2020 Print 30쪽 T10(Type3, xref348):
    // ToUnicode1630의 code79→00B7, Widths1629=384, FontMatrix.001.
    // 대체 TTF가 실제 선택되지 않은 type1도 이 원본 기호 폭을 유지한다.
    // 원본 후보의 존재만으로 전체 HCI ASCII 표를 선택하지 않는다.
    OriginalGlyphMetric {
        face: "HCI Poppy",
        bold: false,
        italic: false,
        character: '·',
        advance_units: 384,
        em_units: 1000,
    },
    // 별도 ASCII95 ×6크기 한컴2020 Print의 일반 HCI Poppy:
    // <=>도 각각 Widths605, FontMatrix.001, CharProc d1=605다.
    // 굵기별로 확인한 원 프로그램만 선택하며 명시 TTF의 폭은 유지한다.
    OriginalGlyphMetric {
        face: "HCI Poppy",
        bold: false,
        italic: false,
        character: '<',
        advance_units: 605,
        em_units: 1000,
    },
    OriginalGlyphMetric {
        face: "HCI Poppy",
        bold: false,
        italic: false,
        character: '>',
        advance_units: 605,
        em_units: 1000,
    },
    OriginalGlyphMetric {
        face: "HCI Poppy",
        bold: false,
        italic: false,
        character: '=',
        advance_units: 605,
        em_units: 1000,
    },
    // 수동 Hancom2024 Print sample16 p41 T5: ToUnicode003C/003E/003D,
    // Widths605·FontMatrix.001·각 CharProc d1=605. 굵은 원본 HCI Poppy를
    // 표시 폴백의 반각 기호로 재면 혼합 소제목의 뒤 한글이 당겨진다.
    OriginalGlyphMetric {
        face: "HCI Poppy",
        bold: true,
        italic: false,
        character: '<',
        advance_units: 605,
        em_units: 1000,
    },
    OriginalGlyphMetric {
        face: "HCI Poppy",
        bold: true,
        italic: false,
        character: '>',
        advance_units: 605,
        em_units: 1000,
    },
    OriginalGlyphMetric {
        face: "HCI Poppy",
        bold: true,
        italic: false,
        character: '=',
        advance_units: 605,
        em_units: 1000,
    },
    OriginalGlyphMetric {
        face: "HCI Poppy",
        bold: false,
        italic: false,
        character: '/',
        advance_units: 605,
        em_units: 1000,
    },
    // worklife_balance_index_156607916-2020.pdf p4/p5 T10의
    // ToUnicode 002B와 Widths605/FontMatrix.001. 대체 Palatino의
    // 0.5em으로 재면 괄호 안 다음 숫자가 기호마다 약1.75CSSpx 당겨진다.
    OriginalGlyphMetric {
        face: "HCI Poppy",
        bold: false,
        italic: false,
        character: '+',
        advance_units: 605,
        em_units: 1000,
    },
];

// HCI Tulip regular의 원본 HFT 전진폭(FontMatrix 0.001, /Widths = CharProc d1).
// 두 독립 한컴 Print의 Type3 ToUnicode·/Widths에서 확인한 글리프만 담는다.
// - samples/hwp3-empty-cell.hwp, 한컴 2020 pdf/hwp3-empty-cell-2020.pdf /T1:
//   ( ) , . 0~7 : N O [ ] — 한컴 재저장본 charPr 12의 '1. ' 등 번호 런.
// - samples/issue677/1480000-200900112-hci-tulip-table.hwp, 한컴 2022
//   pdf/issue677/1480000-200900112-hci-tulip-table-2022.pdf 7쪽 /T8(obj 132):
//   [표 3-1] 셀 영문(charPr 27·29~33, LATIN face HCI Tulip HFT) 59자.
//   겹치는 ( ) , . 0 1 4 5 6 N O는 위 표본과 같은 값이다.
// 표시 폴백 HY견명조의 영문 폭(M 0.96em 등)을 원본 폭으로 쓰면 숫자 뒤 한글이 밀리고
// 표 칸의 영문이 한컴보다 1.3배 넓어진다. 미확인 문자(8·9·대문자 J K Q V 등)와
// 굵기/기울임은 기존 폴백에 맡긴다. 확인하지 않은 글자를 추정해 채우지 않는다.
// useFontSpace=false의 일반 공백은 문서의 반각 공백 계약이 소유한다.
// 두 Print의 공백 글리프 폭 250을 그 문서 전진폭으로 덮어쓰지 않는다.
static HCI_TULIP_REGULAR_ADVANCES: &[(char, u16)] = &[
    ('%', 832),
    ('(', 332),
    (')', 332),
    (',', 248),
    ('-', 332),
    ('.', 248),
    ('0', 498),
    ('1', 498),
    ('2', 498),
    ('3', 498),
    ('4', 498),
    ('5', 498),
    ('6', 498),
    ('7', 498),
    (':', 277),
    ('>', 564),
    ('A', 722),
    ('B', 667),
    ('C', 667),
    ('D', 722),
    ('E', 609),
    ('F', 554),
    ('G', 722),
    ('H', 722),
    ('I', 332),
    ('L', 609),
    ('M', 888),
    ('N', 722),
    ('O', 722),
    ('P', 554),
    ('R', 667),
    ('S', 554),
    ('T', 609),
    ('U', 722),
    ('W', 943),
    ('X', 722),
    ('Y', 722),
    ('Z', 609),
    ('[', 332),
    (']', 332),
    ('a', 443),
    ('b', 498),
    ('c', 443),
    ('d', 498),
    ('e', 443),
    ('f', 332),
    ('g', 498),
    ('h', 498),
    ('i', 277),
    ('k', 498),
    ('l', 277),
    ('m', 777),
    ('n', 498),
    ('o', 498),
    ('p', 498),
    ('q', 498),
    ('r', 332),
    ('s', 388),
    ('t', 277),
    ('u', 498),
    ('v', 498),
    ('w', 722),
    ('x', 498),
    ('y', 498),
];

// 독립 Print의 원본 HFT 자연 폭. 호출자가 선언 프로그램을 확인한 경우만 쓴다.
// worklife_balance_index_156607916-2020.pdf p4 T16 ToUnicode2019:
// Widths225, FontMatrix.001, CharProc d1=225. 국립국어원2022 p3 T9에서도
// 좌우2018/2019는225/1000. 동명 TTF나 표시 대체의 전각 폭으로 확장하지 않는다.
pub(crate) fn has_declared_original_glyph_metrics(face: &str) -> bool {
    has_original_glyph_metrics(face)
        || matches!(
            face,
            "한양신명조"
                | "한양중고딕"
                | "고딕"
                | "명조"
                | "산세리프"
                | "필기"
                | "HCI Hollyhock"
                | "양재 튼튼B"
        )
}

/// 원본 HFT인 슬롯의 별도 실측 전진이다. 동명 TTF 선언이나 표시 대체 폭에는 쓰지 않는다.
pub(crate) fn declared_hft_glyph_advance_em(
    face: &str,
    bold: bool,
    italic: bool,
    character: char,
) -> Option<f64> {
    match (face, bold, italic, character) {
        // 문화재 보존관리 권고문 13·19쪽 굵은 한양중고딕의 반각 사각형.
        // 2020 Print T14와 2024 Print T16 모두 ToUnicode 01=FFED,
        // Widths 1000, FontMatrix .001. 뒤 공백을 포함해 첫 글자까지 24.6px.
        // 23쪽 일반체도 2020 T7의 00과 2024 T5의 03이 FFED이며 같은 전각이다.
        ("한양중고딕", _, false, '\u{FFED}') => Some(1.0),
        // 156641243 보도자료 한컴 2020 Print 2쪽 T7에서 두 괘선 글자는 Widths 1000,
        // FontMatrix .001이다. 13pt에서 다음 한글 원점까지 공백을 포함해 25.9px다.
        // 규제영향분석서 59043 한컴 2020 Print 9쪽 T14(11pt)의 └ ─ ┘도 Widths 1000이다.
        ("한양중고딕", false, false, '┌' | '└' | '─' | '┘') => Some(1.0),
        // #8481 재해병사 보고서 한컴 2024 Print 2쪽 T3(19 0 R).
        // ToUnicode와 Widths, 각 CharProc의 d1 및 FontMatrix 0.001이
        // 일치하는 보통체 글자만 사용한다. 공백은 문서의 공백 설정을 따른다.
        ("양재 튼튼B", false, false, ch) => {
            let width = match ch {
                '0' | '1' | '2' | '7' => 597,
                '“' | '”' => 461,
                '(' | ')' => 346,
                ':' => 330,
                '.' => 307,
                _ => return None,
            };
            Some(f64::from(width) / 1000.0)
        }
        // #8480 06978 한컴 Print 145쪽 T18(Type3 508)의 ToUnicode(2298)와
        // Widths(2297), FontMatrix=.001. 보통체에서 확인한 문자만 사용한다.
        // 공백은 줄 정렬과 HFT 공백 폭 경로에 맡긴다.
        ("HCI Hollyhock", false, false, ch) => {
            let width = match ch {
                'i' | 'j' | 'l' | '\'' | '‘' | '’' => 220,
                'f' | 't' | 'I' | ',' | ':' | '.' | ';' | '/' => 277,
                '(' | ')' | '-' | 'r' | '“' | '”' => 332,
                '"' => 353,
                '*' => 388,
                'c' | 'v' | 's' | 'k' | 'y' | 'z' | 'x' | 'J' => 498,
                'a'
                | 'b'
                | 'd'
                | 'e'
                | 'g'
                | 'h'
                | 'n'
                | 'o'
                | 'p'
                | 'q'
                | 'u'
                | 'L'
                | '0'..='9'
                | '?'
                | '$' => 554,
                '~' | '<' | '>' | '=' | '+' => 582,
                'F' | 'T' => 609,
                'A' | 'P' | 'E' | 'K' | 'S' | 'B' | 'V' | '&' | 'X' => 667,
                'D' | 'N' | 'w' | 'C' | 'U' | 'R' | 'H' => 722,
                'O' | 'G' | 'Q' => 777,
                'M' | 'm' => 832,
                '%' => 888,
                'W' => 943,
                _ => return None,
            };
            Some(f64::from(width) / 1000.0)
        }
        // 농촌진흥청 원본 14쪽과 같은 charPr의 별도 한컴 2020 Print에서
        // 15pt와 30pt의 다음 한글 원점은 점 한 개·여덟 개 모두 각각 0.384em 전진했다.
        ("한양신명조", false, false, '·') => {
            Some(f64::from(HANYANGSINMYEONGJO_B7[0]) / 1024.0)
        }
        // exam_kor-hwp-2020.pdf 8쪽 Type3 T6의 <26>은 U+2026이다.
        // HFT821의 /Widths와 CharProc 전진은 1000/1000em이며 다음 쉼표도
        // 그 전진을 따른다. 표시용 글꼴을 공급해도 원본 HFT 슬롯이 폭을 소유한다.
        ("한양신명조", false, false, '…') => Some(1.0),
        // #8480 한컴 2022 Print 87~88쪽 T11의 ToUnicode 3C·3D·3E·E9·EA는
        // 모두 Widths 1000, FontMatrix .001이다. HNC 반각 괘선과 구분한다.
        ("한양신명조", false, false, '┏' | '├' | '┗' | '┬' | '┕') => Some(1.0),
        // #7091 한컴 2020 Print의 명조 HFT T5에서 U+252C·U+2534는 │와 같은
        // 전각이다. /Widths와 CharProc d1이 각각 1000이고 FontMatrix는 .001이다.
        // 대체 표시 문자로 변환하기 전의 원본 Unicode 기호만 이 폭을 쓴다.
        ("명조", false, false, '┬' | '┴') => Some(1.0),
        _ => None,
    }
}

pub(crate) fn declared_original_glyph_advance_em(
    face: &str,
    bold: bool,
    italic: bool,
    character: char,
) -> Option<f64> {
    // SO-SUEOP HWP3 원본의 독립 한컴 2020 Print 27쪽 T13과 필기 HFT의
    // 원본 계열 프로그램에서 확인한 구두점 폭이다. /Widths와 CharProc d1은
    // 모두 500/1000em이며 확인한 정체의 이 글리프에만 적용한다.
    if face == "필기" && !bold && !italic && matches!(character, ',' | '.' | '(' | ')' | '‘' | '’')
    {
        return Some(0.5);
    }
    // 독립 화학 원본 92쪽의 한양신명조 HFT U+257A는 Type3 T11의
    // /Widths=1000, FontMatrix=.001, CharProc d1=1000이다. 표시 프로그램의
    // cmap 결측을 반각 추정으로 재면 fallback 잉크도 절반 폭에 맞춰 눌린다.
    // 원본 선언을 확인한 regular HFT만 전각으로 소비하며 동명 TTF에는 옮기지 않는다.
    if face == "한양신명조" && !bold && !italic && character == '\u{257A}' {
        return Some(1.0);
    }
    // 화학 원본의 독립 한컴2020 Print T11 U+2022는 /Widths와 d1이
    // 모두1000/1000em이다. 표시용 중고딕 프로그램의 cmap 결측 때문에
    // 이 원본 전진을 반각으로 추정하지 않는다. 동명 TTF·다른 style은 별개다.
    // #9217 한컴2024 Print 3쪽 T10의 U+2023도 /Widths=1000, FontMatrix=.001이다.
    // 세 문단에서 삼각형 원점부터 뒤 한글 원점까지 실제로 1em 전진한다.
    if face == "한양중고딕" && !bold && !italic && matches!(character, '\u{2022}' | '\u{2023}')
    {
        return Some(1.0);
    }
    // 10k 오라클 547(`pdf/issue547/online-search-rfp-2022.pdf`) 14·15쪽의 기호 슬롯
    // 한양중고딕 HFT U+2219는 Type3 /T14(obj 129)의 ToUnicode <02>=2219, /Widths 1000,
    // FontMatrix .001, CharProc d1 1000이다. 잉크(HFT115)는 x 335~665로 칸 가운데다.
    // 표시용 HY중고딕(H2GTRM) 표의 U+2219 결측(0)을 반각으로 추정하지 않는다.
    if face == "한양중고딕" && !bold && !italic && character == '\u{2219}' {
        return Some(1.0);
    }
    // 문서 #619 191쪽 한컴 2020 Print 는 한양중고딕 HFT 의 결합 네모 U+20DE 를 Type3 /T10
    // HFT381 로 그린다. ToUnicode <03>=20de, /Widths 1000, d1 1000, 잉크는 x 92~920 이다.
    // 이 글리프가 없는 한양신명조는 한컴바탕의 전진 0 글리프로 대체한다(#8382 66쪽).
    if face == "한양중고딕" && !bold && !italic && character == '\u{20DE}' {
        return Some(1.0);
    }
    // 농업직업교육 보고서 71쪽의 독립 한컴 2020 Print는 굴림으로 찍은
    // 작은따옴표도 원본 한양신명조의 전진을 유지한다. 11pt에서 다음 한글
    // 원점까지 약 3.2px이며 원본 HFT의 폭은 230/1000em이다.
    if face == "한양신명조" && !bold && !italic && matches!(character, '\u{2018}' | '\u{2019}')
    {
        return Some(0.23);
    }
    // HFT 한양신명조 U+2027은 Windows 한컴 2020(Hwp 11.0.0.9172) Print에서 Haansoft
    // Batang CID 글꼴로 출력되고 HBATANG hmtx 178/1024em만큼 전진한다. 표시용 OTF의
    // cmap 결측에서 일반 구두점 폭으로 내려가면 뒤 글자가 밀리거나 당겨진다.
    // 굵은 제목 줄도 같은 공급자·전진이다. 명시 TTF/OTF는 비대상이다.
    if face == "한양신명조" && !italic && character == '\u{2027}' {
        return Some(f64::from(HANYANGSINMYEONGJO_HYPHENATION_POINT[0]) / 1024.0);
    }
    // [#10365] 기호 슬롯 한양신명조 HFT의 수정자 글자(U+02B0–02FF). 한컴 2020(Hwp 11.0.0.9172)·
    // 2024 Print 는 이 글자들을 Haansoft Batang/굴림 CID 글꼴로 그리지만 다음 글자 원점은
    // 그 hmtx·/W 가 아니라 원본 HFT 전진만큼 간다(`ʼ`: hmtx 183/1024, /W 178, 실제 0.160em).
    // 같은 글자를 20개 이어 쓴 합성 입력(기호 슬롯만 한양신명조)의 첫·끝 원점 차를 20으로
    // 나눈 값이며, 10·11·14pt 에서 ±0.0015em 안으로 같다. 두 엔진의 값도 같다.
    if face == "한양신명조" && !bold && !italic {
        if let Some(&(_, width)) = HANYANGSINMYEONGJO_SPACING_MODIFIERS
            .iter()
            .find(|(ch, _)| *ch == character)
        {
            return Some(f64::from(width) / 1000.0);
        }
    }
    // [#10343] 상주시 사업계획서 1쪽의 한컴 2024 Print 는 한양신명조 HFT `ø`(U+00F8)를
    // Type3 로 그리고 /Widths 519/1000em 만큼 전진한다. 폭 표에 없는 글자를 표시용
    // 대체 프로그램의 전각으로 재지 않는다.
    if face == "한양신명조" && !bold && !italic && character == '\u{00F8}' {
        return Some(0.519);
    }
    // 농업직업교육 보고서 274쪽의 기호 슬롯 U+2023은 한컴바탕으로 그린다.
    // 원본에 공백이 없고 Print의 첫 한글 원점까지는 기호 자간을 적용한 1em이다.
    if face == "한양신명조" && !bold && !italic && character == '\u{2023}' {
        return Some(1.0);
    }
    // SQL 변환본의 한컴 2024 Print는 명조 굵은 기울임 대괄호를 0.5em으로
    // 전진시킨다. 표시용 CFF의 전각 hmtx와 구분해 원본 폭을 소비한다.
    if face == "명조" && bold && italic && matches!(character, '[' | ']') {
        return Some(0.5);
    }
    // 독립 한컴 Print의 중첩 표 6·12·16쪽은 굵은 HCI Poppy의 가운뎃점을
    // 같은 Type 3 글리프로 그린다. /Widths와 CharProc의 전진은 모두 384/1000em이다.
    // 문서가 선언한 원본 폭을 적용하며 표시용 글꼴의 hmtx와 구분한다.
    if face == "HCI Poppy" && bold && !italic && character == '·' {
        return original_glyph_advance_em(face, false, false, character);
    }
    // 독립 전체 ASCII 표본의 한컴2020 Print Type3는 95자 모두500/1000em이다.
    // 원본 HFT 선언을 확인한 호출자만 이 부분 표를 받는다. 실제 TrueType,
    // 미검증 italic·비ASCII에는 전달하지 않는다. 알 수 없는 고딕의 점·쉼표를
    // 일반 비례 구두점0.3em으로 추정하면 그 뒤 원점이 기호마다 당겨진다.
    // 산세리프도 별도 ASCII95자 표본의 HFT Print에서 전부500/1000em이다.
    // 앞 구두점의 반각 전진을 잃으면 같은 줄의 뒤 필드 원점도 당겨진다.
    if matches!(face, "고딕" | "명조" | "산세리프") && !italic && (' '..='~').contains(&character)
    {
        // 독립 ASCII95 × 세 face × 일반/굵게 Print의 /Widths는 모두500이다.
        // 굵게의 추가 원점 전진은 legacy_font_advances가 별도로 소유한다.
        return Some(0.5);
    }
    // 원본 HNC 반각 괘선과 Unicode 전각 괘선은 같은 표시 모양이어도
    // 다른 프로그램이다. 원본 sample11의 한컴 2020 Print는 가는 선을 반각으로
    // 출력한다. sample10의 690·732·746·761쪽과 #5793 Print도 원본 이중선을
    // 반각으로 확인한다. BMP HWP5 표기도 같은 원본 기호다.
    if face == "명조"
        && !bold
        && !italic
        && matches!(
            character,
            '\u{F080F}' | '\u{A80F}' | '\u{F0827}' | '\u{A827}'
        )
    {
        return Some(0.5);
    }
    // 별도 빈 HWPX의 명조 HFT ASCII/선문자 표본을 한컴2020 Print:
    // ASCII95자는500/1000em, 확인한 ─│═는1000/1000em이다.
    // 미확인 선문자·다른 프로그램·style에는 반영하지 않는다. 대상 본문의
    // 연결선 길이나 원점을 늘리는 대신 같은 원본 문자 전진을 측정·paint가 쓴다.
    if face == "명조" && !bold && !italic && matches!(character, '─' | '│' | '═') {
        return Some(1.0);
    }
    // 독립 한컴 Print 26쪽의 HWP3 T18과 HWPX T14에서 원본 명조
    // HFT 정체의 U+2024는 Widths와 CharProc d1 모두 1000/1000em이다.
    // 뒤 한글의 원점은 같은 원본 글꼴의 한 글자 폭만큼 전진한다.
    if face == "명조" && !bold && !italic && character == '\u{2024}' {
        return Some(1.0);
    }
    // 원본 명조의 글머리표는 한컴 Print에서 한 글자 폭을 점유한다.
    // 원본 프로그램이 해당 글리프를 제공하면 호출자가 그 실제 폭을 우선한다.
    if face == "명조" && !bold && !italic && character == '•' {
        return Some(1.0);
    }
    original_glyph_advance_em(face, bold, italic, character).or_else(|| {
        (face == "한양중고딕" && !bold && !italic && matches!(character, '\u{2018}' | '\u{2019}'))
            .then_some(225.0 / 1000.0)
    })
}

/// 독립 Print의 CharProc 잉크가 원본 em 칸 가운데에 있는 HFT 기호의 전진(em)이다.
/// 표시용 대체 glyph는 모양을 바꾸지 않고 이 칸 가운데에 둔다.
///
/// - 한양중고딕 U+2219: `pdf/issue547/online-search-rfp-2022.pdf` /T14 HFT115의
///   `d1 1000`, 잉크 x 335~665(중심 500/1000).
pub(crate) fn declared_original_centered_glyph_advance_em(
    face: &str,
    bold: bool,
    italic: bool,
    character: char,
) -> Option<f64> {
    (face == "한양중고딕" && character == '\u{2219}')
        .then(|| declared_original_glyph_advance_em(face, bold, italic, character))
        .flatten()
}

// 윤고딕 110(`YDIYGO110`)의 전진폭(1/1000em). 한컴 2020 Print 가 이 TrueType 을 CID 글꼴로
// 넣고 /W 와 ToUnicode 를 남긴다. 그 PDF 에서 실제로 쓰인 보통체 글자만 적는다. 한글은
// 모두 1em 이라 기존 전각 폭과 같다. 표에 없는 글자는 종전 폴백을 따른다.
// 이 글꼴에 없는 `•`는 같은 Print 가 한컴바탕 글리프(474/1024em)로 찍으므로 그 폭을 적는다.
static YOON_GOTHIC_110_ADVANCES: &[(char, u16)] = &[
    ('&', 683),
    ('(', 332),
    (')', 325),
    (',', 293),
    ('-', 656),
    ('.', 293),
    ('/', 448),
    ('0', 610),
    ('1', 391),
    ('2', 547),
    ('3', 569),
    ('4', 576),
    ('5', 569),
    ('6', 578),
    ('7', 515),
    ('8', 586),
    ('9', 578),
    (':', 283),
    ('?', 613),
    ('A', 673),
    ('B', 651),
    ('C', 695),
    ('D', 695),
    ('E', 634),
    ('F', 596),
    ('G', 728),
    ('H', 701),
    ('I', 238),
    ('K', 661),
    ('L', 583),
    ('M', 800),
    ('N', 705),
    ('O', 733),
    ('P', 652),
    ('Q', 733),
    ('R', 670),
    ('S', 626),
    ('T', 589),
    ('U', 683),
    ('V', 688),
    ('W', 878),
    ('X', 616),
    ('[', 361),
    (']', 361),
    ('a', 578),
    ('b', 600),
    ('c', 563),
    ('d', 599),
    ('e', 580),
    ('f', 283),
    ('g', 599),
    ('h', 591),
    ('i', 238),
    ('j', 243),
    ('k', 571),
    ('l', 238),
    ('m', 806),
    ('n', 591),
    ('o', 580),
    ('p', 600),
    ('q', 599),
    ('r', 376),
    ('s', 523),
    ('t', 283),
    ('u', 589),
    ('v', 561),
    ('w', 754),
    ('x', 526),
    ('y', 540),
    ('·', 1000),
    ('\u{2022}', 463),
];

pub(crate) fn has_original_glyph_metrics(face: &str) -> bool {
    face == "HCI Tulip"
        || ORIGINAL_GLYPH_METRICS
            .iter()
            .any(|metric| metric.face == face)
}

/// 한컴 Print에서 원본 TrueType의 글리프 폭을 확인한 face다.
/// 그 프로그램이 없는 환경에서 다른 TTF로 그려도 이 폭을 쓴다.
pub(crate) fn has_measured_ttf_glyph_metrics(face: &str) -> bool {
    face == "-윤고딕110"
}

pub(crate) fn original_glyph_advance_em(
    face: &str,
    bold: bool,
    italic: bool,
    character: char,
) -> Option<f64> {
    // HMFMMUEX.TTC(Expo M) hmtx 의 가운뎃점과 따옴표는 1em 이다. 한컴 2020 Print
    // (`pr8036-seoul-official.hwpx` 10쪽 `공정·갈등`, 19pt·장평 95%)도 같은 폭으로 전진한다.
    // 좁은 문장부호로 어림한 0.3em 을 쓰면 뒤 글자가 16px 당겨진다.
    if matches!(face, "휴먼엑스포" | "Expo M")
        && !italic
        && matches!(character, '·' | '‘' | '’' | '“' | '”')
    {
        return Some(1.0);
    }
    // 같은 TTC 첫 face(MoeumT R)의 줄임표도 hmtx 가 1em 이다. 문서 #268 38쪽의 한컴 2020 Print는
    // 이 글꼴의 `…』`를 온 폭으로 전진시킨다.
    if matches!(face, "휴먼모음T" | "MoeumT R") && !italic && matches!(character, '‥' | '…')
    {
        return Some(1.0);
    }
    if face == "HCI Tulip" && !bold && !italic {
        return HCI_TULIP_REGULAR_ADVANCES
            .iter()
            .find(|(ch, _)| *ch == character)
            .map(|(_, advance)| f64::from(*advance) / 1000.0);
    }
    if has_measured_ttf_glyph_metrics(face) && !bold && !italic {
        return YOON_GOTHIC_110_ADVANCES
            .iter()
            .find(|(ch, _)| *ch == character)
            .map(|(_, advance)| f64::from(*advance) / 1000.0);
    }
    ORIGINAL_GLYPH_METRICS
        .iter()
        .find(|metric| {
            metric.face == face
                && metric.bold == bold
                && metric.italic == italic
                && metric.character == character
        })
        .map(|metric| f64::from(metric.advance_units) / f64::from(metric.em_units))
}

pub // [#2430] 한양신명조 실측 ASCII (한글 COM 무신축 래더 2026-07-20, 93/95 실측·2 보간 med=0.942).
// 한글은 한양신명조 를 HYSinMyeongJo-Medium 와 다른 실폭으로 렌더한다 — LATIN_0 만 교체, 이외 범위·한글 메트릭은 HYSinMyeongJo-Medium 공유.
// U+0022는 독립 한컴2024 Print의 Type3 /Widths 42.3/100 em → 433/1024로 정정한다.
// 원본115쪽 pdf/issue1949_giant_cell_nested_tables_perf-hwp-2024.pdf 8/9쪽의30개와
// 분할197쪽 로컬 Print issue4138-picture-liter-20261014-2024.pdf 13쪽의 실제 줄 소속이 근거다.
// PDF SHA256: c6055ab303d693ba2a403ca3484d082bd7f8642a3958bbfb6a112cb351b9558d.
// 보관 경로는 task_m100_7445_rebase_repair_stage5.md를 따른다.
// HFT 한양신명조의 Latin/Symbol 슬롯이며, 대체 Batang의0.416em이나 TTF hmtx를 사용하지 않는다.
// U+002E는 독립 Print 원본 8/9쪽 88개·분할 148쪽 31개의 Type3 전진폭
// 0.244em을 250/1024로 양자화한다. 246/1024는 물리 폭 경계에서 문단 끝
// `다.`를 앞줄에 잘못 수용했다. 표시 대체 글꼴의 hmtx는 근거로 쓰지 않는다.
// 독립 원본115쪽·같은 입력의 분할197쪽 Print에서 CharProc SHA와 자연 폭이
// 일치하는 비공백 ASCII77개를 교차 검증했다. 1000em 자연 폭을 이 표의1024em으로
// 최근접 양자화한다. 공백·미확인17개·별도 HY신명조·휴먼명조 메트릭은 보존한다.
// 출처와 glyph별 SHA/old/new는 stage5 C31의 cross-verified HFT 증거를 따른다.
static HANYANGSINMYEONGJO_LATIN_0: [u16; 95] = [518, 333, 433, 465, 614, 939, 833, 395, 404, 383, 537, 581, 241, 586, 250, 399, 512, 512, 512, 512, 512, 512, 512, 512, 512, 512, 283, 299, 746, 584, 752, 526, 939, 813, 721, 707, 767, 693, 670, 760, 803, 345, 465, 811, 660, 982, 796, 766, 644, 773, 720, 664, 793, 790, 799, 1062, 772, 787, 613, 371, 404, 360, 439, 509, 395, 521, 569, 497, 556, 494, 360, 602, 573, 284, 322, 570, 281, 879, 578, 528, 547, 561, 415, 498, 359, 575, 595, 860, 604, 588, 485, 430, 290, 430, 509];
/// [#7092] 한양신명조의 `·`(U+00B7) — 한컴 정본 실측 393/1024 = 0.384 em.
///
/// 한양중고딕(`HANYANGJUNGGOTHIC_B7`)과 같은 갈래다. 아래 `0x00A0-0x00FF` 구간을
/// `FONT_276_LATIN_1`(= `HYSinMyeongJo-Medium`, 윈도우 `H2MJSM.TTF`)에서 빌려 오는데,
/// 그 글꼴의 `periodcentered` 는 1024/1024 = 전각이라 이 글자만 한양 실제값과 어긋난다.
///
/// 문서 둘이 독립적으로 같은 값을 준다. 두 문서 모두 `·` 런의 글꼴을 rhwp 가
/// `한양신명조` 로만 풀고, 첫 문서는 **개수까지 1:1 로 맞는다**(rhwp 38개 ↔ 정본 38개).
///
/// ```text
///   samples/21868765_별표2_보건소_분장사무.pdf         Type3 n=38  /W 0.3842  (393.4/1024)
///     p1 '.일반서무·복무·보안' · '서무·복무·보안및공인' · '보건의지도·감독'
///   pdf/task2097/21298295_byeolpyo5_disaster-hwp-2020.pdf
///                                                   Type3 n=19  /W 0.3840  (393.2/1024)
/// ```
///
/// 한양중고딕이 390 인 것과 값이 다르다 — 서로 다른 글꼴이니 각자 실측을 쓴다.
static HANYANGSINMYEONGJO_B7: [u16; 1] = [393];
// 한컴 HFT U+2219 불릿의 전진폭은 1em이다. 독립 PDF Type3 /HFT8의 /W=1000.
// U+2218도 같은 전각이다. 로드맵 독립 Print PDF 44쪽의 /T8은
// ToUnicode <08> <2218>, 같은 코드의 /Widths 1000, FontMatrix 0.001을 명시한다.
// 둘을 같은 문자로 바꾸지 않고 각 코드의 자연 전진폭만 보존한다.
static HANYANGSINMYEONGJO_BULLET: [u16; 1] = [1024];
// 독립 한컴 Print의 Type3 자연 전진폭: 분할149/153쪽의 “/”는0.441em,
// 149/187쪽의 ±는0.617em이다. 같은 HFT 소유의 glyph를 TTF 전각 표나
// 일반 구두점0.5em 휴리스틱으로 재지 않는다. 1024HU표의 최근접 값만 쓴다.
static HANYANGSINMYEONGJO_DOUBLE_QUOTES: [u16; 2] = [452, 452];
static HANYANGSINMYEONGJO_PLUS_MINUS: [u16; 1] = [632];
// 독립 원본83쪽·분할140쪽 Print의 같은 HFT 곱셈 글리프는616/1000em이다.
// 대체 H2MJSM의 전각 폭을 재사용하지 않고 확인한 이 기호만631/1024로 보존한다.
static HANYANGSINMYEONGJO_MULTIPLICATION: [u16; 1] = [631];
// 두 독립 Print의 섭씨/화씨 단위는 서로 다른 원문 문자를 보존하며 각각1em이다.
// U+2109는 기존 범위 누락으로 반각 fallback이었으므로 확인한 이 glyph만 보충한다.
static HANYANGSINMYEONGJO_FAHRENHEIT: [u16; 1] = [1024];
// HFT 한양신명조 U+2027의 공급자는 Haansoft Batang이고 전진은 HBATANG hmtx 178/1024em이다.
// Windows 한컴 2020(Hwp 11.0.0.9172) Print에서 기호 슬롯을 한양신명조로 둔 안양 동의서와
// 일·생활 균형 지수 재출력이 같은 공급자·전진을 쓴다. 한글·영문 슬롯을 바꾼 변형도 같고,
// 기호 슬롯만 바꾸면 공급자가 바뀐다(#10151). 이전 값 500/1000em은 공식 2020 profile이
// 아닌 `Hwp 2020 0.34.0.0` 출력의 Type3 폭이었다.
static HANYANGSINMYEONGJO_HYPHENATION_POINT: [u16; 1] = [178];
// [#10365] HFT 한양신명조 수정자 글자의 원본 전진(1/1000em). 측정 방법은
// `declared_original_glyph_advance_em` 의 해당 분기를 본다. 측정하지 않은 글자는 넣지 않는다.
static HANYANGSINMYEONGJO_SPACING_MODIFIERS: [(char, u16); 19] = [
    ('\u{02B0}', 315),
    ('\u{02B9}', 148),
    ('\u{02BA}', 316),
    ('\u{02BB}', 168),
    ('\u{02BC}', 160),
    ('\u{02BD}', 164),
    ('\u{02C6}', 411),
    ('\u{02C7}', 400),
    ('\u{02C8}', 149),
    ('\u{02C9}', 304),
    ('\u{02CA}', 255),
    ('\u{02CB}', 255),
    ('\u{02D0}', 203),
    ('\u{02D8}', 316),
    ('\u{02D9}', 200),
    ('\u{02DA}', 272),
    ('\u{02DB}', 240),
    ('\u{02DC}', 384),
    ('\u{02DD}', 324),
];
// [#10330] HFT 한양신명조 U+22C5도 Windows 한컴 2020(Hwp 11.0.0.9172) Print에서
// Haansoft Batang CID 글꼴로 출력되고 HBATANG hmtx 1024/1024em만큼 전진한다.
// 정책연구용역심의 결과 보고 1쪽: `⋅` 원점 339.4px → 다음 한글 원점 354.6px(15.2px = 1em).
// 빌려 오는 HY신명조 표(`FONT_276_LATIN_3`)의 이 글자는 0(cmap 결측)이라 반각으로 추정됐다.
static HANYANGSINMYEONGJO_DOT_OPERATOR: [u16; 1] = [1024];
static HANYANGSINMYEONGJO_LATIN_RANGES: [LatinRange; 17] = [
    LatinRange {
        start: 0x22C5,
        end: 0x22C5,
        widths: &HANYANGSINMYEONGJO_DOT_OPERATOR,
    },
    LatinRange {
        start: 0x2027,
        end: 0x2027,
        widths: &HANYANGSINMYEONGJO_HYPHENATION_POINT,
    },
    LatinRange {
        start: 0x00D7,
        end: 0x00D7,
        widths: &HANYANGSINMYEONGJO_MULTIPLICATION,
    },
    // 독립 HWP5 변환본 Print 5쪽의 •도 HFT 전각 글리프다.
    // 굵은 글줄은 이 기본 폭에 한글과 같은 상대 굵은 전진을 적용한다.
    LatinRange {
        start: 0x2022,
        end: 0x2022,
        widths: &HANYANGSINMYEONGJO_BULLET,
    },
    LatinRange {
        start: 0x2109,
        end: 0x2109,
        widths: &HANYANGSINMYEONGJO_FAHRENHEIT,
    },
    LatinRange {
        start: 0x201C,
        end: 0x201D,
        widths: &HANYANGSINMYEONGJO_DOUBLE_QUOTES,
    },
    LatinRange {
        start: 0x00B1,
        end: 0x00B1,
        widths: &HANYANGSINMYEONGJO_PLUS_MINUS,
    },
    LatinRange {
        start: 0x2218,
        end: 0x2218,
        widths: &HANYANGSINMYEONGJO_BULLET,
    },
    LatinRange {
        start: 0x2219,
        end: 0x2219,
        widths: &HANYANGSINMYEONGJO_BULLET,
    },
    LatinRange {
        start: 0x00B7,
        end: 0x00B7,
        widths: &HANYANGSINMYEONGJO_B7,
    },
    LatinRange {
        start: 0x0020,
        end: 0x007E,
        widths: &HANYANGSINMYEONGJO_LATIN_0,
    },
    LatinRange {
        start: 0x00A0,
        end: 0x00FF,
        widths: &FONT_276_LATIN_1,
    },
    LatinRange {
        start: 0x2000,
        end: 0x206F,
        widths: &FONT_276_LATIN_2,
    },
    LatinRange {
        start: 0x2200,
        end: 0x22FF,
        widths: &FONT_276_LATIN_3,
    },
    LatinRange {
        start: 0x3000,
        end: 0x303F,
        widths: &FONT_276_LATIN_4,
    },
    LatinRange {
        start: 0x3130,
        end: 0x318F,
        widths: &FONT_276_LATIN_5,
    },
    LatinRange {
        start: 0xFF00,
        end: 0xFF5E,
        widths: &FONT_276_LATIN_6,
    },
];

// [#2430] 한양중고딕 실측 ASCII (한글 COM 무신축 래더 2026-07-20, 93/95 실측·2 보간 med=0.871).
// 한글은 한양중고딕 를 HYGothic-Medium 와 다른 실폭으로 렌더한다 — LATIN_0 만 교체, 이외 범위·한글 메트릭은 HYGothic-Medium 공유.
// 한컴 2020·2024의 독립 `80168` PDF에서 이 face의 Type3 /Widths는 숫자
// 0~9 모두 500/1000em이다. COM 래더의 509/1024em은 측정 반올림 오차이며,
// 여러 숫자가 있는 줄에서는 누적되어 PDF의 줄 경계를 넘긴다.
static HANYANGJUNGGOTHIC_LATIN_0: [u16; 95] = [
    518, 254, 371, 544, 544, 886, 658, 223, 298, 290, 377, 526, 254, 526, 254, 272, 512, 512, 512,
    512, 512, 512, 512, 512, 512, 512, 254, 254, 596, 535, 596, 535, 1026, 649, 640, 719, 711, 667,
    605, 772, 702, 254, 483, 649, 553, 825, 711, 763, 649, 772, 711, 649, 596, 702, 649, 921, 632,
    632, 596, 263, 290, 263, 456, 509, 263, 544, 535, 491, 544, 544, 263, 544, 544, 202, 202, 483,
    202, 825, 544, 553, 544, 544, 316, 491, 263, 544, 491, 711, 483, 474, 500, 316, 246, 316, 509,
];
/// [#7092] 한양중고딕의 `·`(U+00B7) — 한컴 정본 실측 390/1024 = 0.381 em.
///
/// 아래 `0x00A0-0x00FF` 구간은 `FONT_267_LATIN_1`(= `HYGothic-Medium`, 윈도우
/// `H2GTRM.TTF`)에서 **빌려 온다.** 그 글꼴의 `periodcentered` 는 1024/1024 = 전각이라
/// 이 글자만 한양 실제값과 어긋난다. 한/글은 한양 계열을 자기 글꼴로 그리고(정본 PDF 의
/// Type3 자원), 그 `/W` 가 0.381 em 이다.
///
/// 근거는 문서 둘이 독립적으로 같은 값을 준다 — 두 문서 모두 `·` 런의 글꼴을 rhwp 가
/// `한양중고딕` 으로 풀고, 같은 줄이 정본에서 Type3 로 그려진다.
///
/// ```text
///   76076_regulatory_analysis  p18  '가피하게덮개·울을개방하고'   /W 0.381  전진 0.391
///   76076_regulatory_analysis  p18  '로덮개·울등을설치하'         /W 0.381  전진 0.380
///   80168_regulatory_analysis  Type3 n=54                       /W 0.381  전진 중앙 0.386
/// ```
///
/// 같은 문서의 `휴먼명조` 는 정본에서 TrueType(`INPILL+휴먼명조`)으로 나가고 `/W` 가
/// 1.001 em 이다 — 빌려 온 전각값이 그쪽에는 맞는다. 그래서 이 정정은 U+00B7 한 글자,
/// 한양중고딕 한 글꼴로 한정한다. 나머지 한양 셋은 앵커된 실측이 없어 손대지 않는다.
///
/// 이 표는 한/글이 **자기 HFT 글리프로 그리는 실현**(위 두 문서 모두 FACE_NAME 대체 글꼴이
/// HFT `한양중고딕`)의 값이다. 문서가 대체 글꼴로 TTF `HY중고딕` 을 적으면 한/글은 그
/// TrueType(정본 자원 `H2gtrM`)으로 그리고 `·` 도 1024/1024 라, 그 경우는
/// `style_resolver::verified_ttf_substitute` 가 측정 face 를 `HY중고딕` 으로 돌려 이 표를
/// 타지 않는다(#7092 78494·75544·issue1891_external_bindata_link).
static HANYANGJUNGGOTHIC_B7: [u16; 1] = [390];
static HANYANGJUNGGOTHIC_LATIN_RANGES: [LatinRange; 8] = [
    LatinRange {
        start: 0x00B7,
        end: 0x00B7,
        widths: &HANYANGJUNGGOTHIC_B7,
    },
    LatinRange {
        start: 0x0020,
        end: 0x007E,
        widths: &HANYANGJUNGGOTHIC_LATIN_0,
    },
    LatinRange {
        start: 0x00A0,
        end: 0x00FF,
        widths: &FONT_267_LATIN_1,
    },
    LatinRange {
        start: 0x2000,
        end: 0x206F,
        widths: &FONT_267_LATIN_2,
    },
    LatinRange {
        start: 0x2200,
        end: 0x22FF,
        widths: &FONT_267_LATIN_3,
    },
    LatinRange {
        start: 0x3000,
        end: 0x303F,
        widths: &FONT_267_LATIN_4,
    },
    LatinRange {
        start: 0x3130,
        end: 0x318F,
        widths: &FONT_267_LATIN_5,
    },
    LatinRange {
        start: 0xFF00,
        end: 0xFF5E,
        widths: &FONT_267_LATIN_6,
    },
];

// [#2430] 한양견명조 실측 ASCII (한글 COM 무신축 래더 2026-07-20, 93/95 실측·2 보간 med=0.911).
// 한글은 한양견명조 를 HYMyeongJo-Extra 와 다른 실폭으로 렌더한다 — LATIN_0 만 교체, 이외 범위·한글 메트릭은 HYMyeongJo-Extra 공유.
static HANYANGKYUNMYEONGJO_LATIN_0: [u16; 95] = [
    509, 412, 544, 474, 649, 974, 860, 388, 412, 395, 544, 649, 290, 658, 325, 430, 579, 579, 579,
    579, 579, 579, 579, 579, 579, 579, 342, 351, 754, 658, 754, 579, 956, 833, 825, 772, 816, 737,
    719, 833, 851, 386, 526, 877, 711, 1009, 833, 816, 693, 833, 763, 702, 842, 833, 825, 1097,
    816, 816, 667, 404, 430, 395, 430, 509, 395, 561, 605, 535, 596, 535, 447, 640, 614, 316, 333,
    614, 316, 912, 632, 570, 596, 596, 456, 535, 395, 614, 640, 886, 649, 623, 526, 465, 316, 465,
    509,
];
static HANYANGKYUNMYEONGJO_LATIN_RANGES: [LatinRange; 7] = [
    LatinRange {
        start: 0x0020,
        end: 0x007E,
        widths: &HANYANGKYUNMYEONGJO_LATIN_0,
    },
    LatinRange {
        start: 0x00A0,
        end: 0x00FF,
        widths: &FONT_271_LATIN_1,
    },
    LatinRange {
        start: 0x2000,
        end: 0x206F,
        widths: &FONT_271_LATIN_2,
    },
    LatinRange {
        start: 0x2200,
        end: 0x22FF,
        widths: &FONT_271_LATIN_3,
    },
    LatinRange {
        start: 0x3000,
        end: 0x303F,
        widths: &FONT_271_LATIN_4,
    },
    LatinRange {
        start: 0x3130,
        end: 0x318F,
        widths: &FONT_271_LATIN_5,
    },
    LatinRange {
        start: 0xFF00,
        end: 0xFF5E,
        widths: &FONT_271_LATIN_6,
    },
];

// [#2430] 한양견고딕 실측 ASCII (한글 COM 무신축 래더 2026-07-20, 93/95 실측·2 보간 med=0.905).
// 한글은 한양견고딕 를 HYGothic-Extra 와 다른 실폭으로 렌더한다 — LATIN_0 만 교체, 이외 범위·한글 메트릭은 HYGothic-Extra 공유.
static HANYANGKYUNGOTHIC_LATIN_0: [u16; 95] = [
    509, 342, 540, 596, 570, 930, 728, 308, 377, 386, 430, 535, 333, 526, 333, 351, 579, 579, 579,
    579, 579, 579, 579, 579, 579, 579, 333, 333, 737, 535, 719, 623, 1026, 737, 737, 737, 737, 684,
    623, 798, 737, 281, 570, 737, 623, 851, 737, 798, 684, 790, 737, 684, 623, 737, 684, 965, 684,
    684, 623, 342, 351, 342, 439, 509, 272, 570, 623, 570, 623, 570, 342, 623, 623, 281, 281, 570,
    281, 912, 623, 623, 623, 623, 395, 570, 342, 623, 570, 798, 570, 570, 509, 412, 307, 412, 509,
];
static HANYANGKYUNGOTHIC_LATIN_RANGES: [LatinRange; 7] = [
    LatinRange {
        start: 0x0020,
        end: 0x007E,
        widths: &HANYANGKYUNGOTHIC_LATIN_0,
    },
    LatinRange {
        start: 0x00A0,
        end: 0x00FF,
        widths: &FONT_266_LATIN_1,
    },
    LatinRange {
        start: 0x2000,
        end: 0x206F,
        widths: &FONT_266_LATIN_2,
    },
    LatinRange {
        start: 0x2200,
        end: 0x22FF,
        widths: &FONT_266_LATIN_3,
    },
    LatinRange {
        start: 0x3000,
        end: 0x303F,
        widths: &FONT_266_LATIN_4,
    },
    LatinRange {
        start: 0x3130,
        end: 0x318F,
        widths: &FONT_266_LATIN_5,
    },
    LatinRange {
        start: 0xFF00,
        end: 0xFF5E,
        widths: &FONT_266_LATIN_6,
    },
];

// [#2430] 휴먼명조 ASCII. 한글은 휴먼명조 를 HYSinMyeongJo-Medium 와 다른 실폭으로 렌더한다 —
// LATIN_0 만 교체, 이외 범위·한글 메트릭은 HYSinMyeongJo-Medium 공유.
//
// 값은 휴먼명조 TrueType(`HMKMM.TTF`, upm 512)의 hmtx 전진폭 × 2 다. #2430 의 COM 래더 실측표는
// 이 값과 −6~+152/1024 어긋나 `,` `.` `(` `)` 가 장치 반올림 경계 아래로 떨어졌다(10pt 에서
// 한 단위 좁음). 한/글 2024 PDF 의 `가c` 사다리(94자 × 10pt·자간 −10% / 10pt / 13pt)는
// 이 표로 셈한 #7702 장치 전진폭과 94/94 모두 같고, 종전 표는 37·58·70자가 다르다.
static HUMANMYEONGJO_LATIN_0: [u16; 95] = [
    512, 208, 512, 672, 516, 768, 788, 296, 320, 320, 512, 512, 276, 512, 276, 320, 512, 512, 512,
    512, 512, 512, 512, 512, 512, 512, 276, 276, 512, 512, 512, 440, 796, 676, 616, 656, 696, 640,
    596, 720, 696, 264, 404, 660, 592, 800, 708, 732, 588, 704, 668, 508, 640, 692, 680, 956, 728,
    688, 612, 328, 320, 328, 372, 512, 332, 520, 556, 496, 520, 536, 400, 528, 568, 256, 272, 536,
    256, 816, 564, 524, 552, 552, 412, 420, 348, 552, 552, 740, 500, 524, 464, 300, 208, 300, 512,
];
// [#7092] 휴먼명조 전용 Latin-1 — `·`(U+00B7) 슬롯만 갈라 놓는다.
//
// 이 오버레이는 #2430 에서 LATIN_0(ASCII)만 실측으로 갈고 나머지 범위는
// `HYSinMyeongJo-Medium`(FONT_276) 표를 **공유**했다. 그런데 두 글꼴은 가운뎃점에서
// 갈린다. HY신명조는 글꼴 파일이 전각(`H2MJSM.TTF` `periodcentered` 1024/1024)이고
// 한/글 정본도 0.999em 이다(#7092). 휴먼명조는 선행 가드(9d006fd03)가 한/글 PDF 좌표로
// 0.33em 을 실측했다. 표를 공유하는 한 두 값을 함께 줄 수 없어 슬롯 하나만 분리한다.
//
// 값 307 = `1024 × 0.3` — 종전 전역 가드가 이 글꼴에 내던 폭과 같아 휴먼명조 조판은
// 달라지지 않는다.
//
// [#7092] ⚠ 이 슬롯은 **정본이 둘로 갈려** 아직 움직이지 않는다. 저장소 정본을 전수로
// 재면 같은 이름이 두 realization 으로 나온다.
//
// ```text
//   한/글이 TrueType `휴먼명조` 로 그린 쪽   `·` 전각비 1.000 (n=36, 전각 100%)
//     예) pdf/80168_regulatory_analysis-2022.pdf p99·p134 '피규제 기업·소상공인'
//   한/글이 Type3 서브셋(HFT)으로 그린 쪽     `·` 전각비 0.384
//     예) pdf/pr6481-visual/pr6481-issue6310-…-2020.pdf p3 차례 '2. 성·연령별 사망' (T5)
//   두 문서 모두 `휴먼명조` 를 alt_type=1(TTF)로 선언한다 — 선언만으로는 갈리지 않는다.
//   설치 글꼴 `ttfs/hwp/HMKMM.TTF`(휴먼명조, upm 512)의 `periodcentered` 는 512 = 1.000 em.
// ```
//
// 어느 realization 을 기준으로 삼을지는 출력 환경 판정이 필요하고, 값을 1024 로 올리면
// `issue6310` 차례 줄이 오른쪽 탭 쪽번호와 겹친다(실측 text-overlap 4 → 5). 그래서 이
// 슬롯은 그대로 두고, 같은 이슈에서 **고정폭 표의 작은따옴표**만 닫았다
// (`text_measurement.rs` 의 `quote_width_is_authentic`). 비고정폭 face 의 `·`·따옴표는
// realization 판정과 기호 슬롯 선택이 함께 필요해 #7092 잔여로 남는다.
static HUMANMYEONGJO_LATIN_1: [u16; 96] = [
    512, 1024, 512, 512, 1024, 512, 512, 1024, 1024, 512, 1024, 512, 512, 1024, 512, 512, 1024,
    1024, 1024, 1024, 1024, 512, 1024, 307, 1024, 1024, 1024, 512, 1024, 1024, 1024, 1024, 512,
    512, 512, 512, 512, 512, 1024, 512, 512, 512, 512, 512, 512, 512, 512, 512, 1024, 512, 512,
    512, 512, 512, 512, 1024, 1024, 512, 512, 512, 512, 512, 1024, 1024, 512, 512, 512, 512, 512,
    512, 1024, 512, 512, 512, 512, 512, 512, 512, 512, 512, 1024, 512, 512, 512, 512, 512, 512,
    1024, 1024, 512, 512, 512, 512, 512, 1024, 512,
];

static HUMANMYEONGJO_LATIN_RANGES: [LatinRange; 7] = [
    LatinRange {
        start: 0x0020,
        end: 0x007E,
        widths: &HUMANMYEONGJO_LATIN_0,
    },
    LatinRange {
        start: 0x00A0,
        end: 0x00FF,
        widths: &HUMANMYEONGJO_LATIN_1,
    },
    LatinRange {
        start: 0x2000,
        end: 0x206F,
        widths: &FONT_276_LATIN_2,
    },
    LatinRange {
        start: 0x2200,
        end: 0x22FF,
        widths: &FONT_276_LATIN_3,
    },
    LatinRange {
        start: 0x3000,
        end: 0x303F,
        widths: &FONT_276_LATIN_4,
    },
    LatinRange {
        start: 0x3130,
        end: 0x318F,
        widths: &FONT_276_LATIN_5,
    },
    LatinRange {
        start: 0xFF00,
        end: 0xFF5E,
        widths: &FONT_276_LATIN_6,
    },
];

// [#6036] 한컴 윤고딕 720 — 한컴오피스 동봉 실폰트(HANYoonGothic720.ttf, upem 1000)
// hmtx 직접 추출. 한글 음절 지배 폭 880/1000em (11168/11172, 예외 4자는
// ±6 이내라 단일 폭으로 수렴). ASCII 는 hmtx 전량. 보도자료 기관명 머리에 흔한
// 글꼴인데 메트릭 부재로 맑은 고딕 대체 폭(과대)으로 측정돼 글상자 clip 이
// 글자를 깎았다(156509073 "경찰청" 한글 50.2pt vs rhwp 64.0pt, clip 55.1pt).
static HANYOONGOTHIC720_LATIN_0: [u16; 95] = [
    290, 262, 328, 587, 511, 784, 686, 201, 350, 350, 440, 586, 247, 531, 247, 423, 578, 347, 529,
    525, 542, 535, 555, 500, 568, 555, 291, 291, 593, 554, 593, 495, 854, 659, 624, 652, 687, 588,
    553, 695, 670, 246, 453, 599, 536, 803, 676, 734, 601, 734, 628, 546, 572, 674, 639, 856, 569,
    572, 576, 366, 423, 366, 431, 431, 368, 527, 601, 499, 601, 530, 319, 601, 583, 234, 249, 495,
    234, 860, 583, 580, 601, 601, 343, 416, 317, 597, 482, 707, 469, 485, 480, 396, 330, 396, 604,
];
static HANYOONGOTHIC720_LATIN_RANGES: [LatinRange; 1] = [LatinRange {
    start: 0x0020,
    end: 0x007E,
    widths: &HANYOONGOTHIC720_LATIN_0,
}];
static HANYOONGOTHIC720_HANGUL_WIDTHS: [u16; 1] = [880];
static HANYOONGOTHIC720_HANGUL: HangulMetric = HangulMetric {
    cho_groups: 1,
    jung_groups: 1,
    jong_groups: 1,
    cho_map: &FONT_0_HANGUL_CHO,
    jung_map: &FONT_0_HANGUL_JUNG,
    jong_map: &FONT_0_HANGUL_JONG,
    widths: &HANYOONGOTHIC720_HANGUL_WIDTHS,
};

// [#6036] 한컴 윤고딕 740 — 한컴오피스 동봉 실폰트(HANYoonGothic740.ttf, upem 1000)
// hmtx 직접 추출. 한글 음절 지배 폭 920/1000em (11172/11172, 예외 0자는
// ±6 이내라 단일 폭으로 수렴). ASCII 는 hmtx 전량. 보도자료 기관명 머리에 흔한
// 글꼴인데 메트릭 부재로 맑은 고딕 대체 폭(과대)으로 측정돼 글상자 clip 이
// 글자를 깎았다(156509073 "경찰청" 한글 50.2pt vs rhwp 64.0pt, clip 55.1pt).
static HANYOONGOTHIC740_LATIN_0: [u16; 95] = [
    290, 276, 345, 618, 538, 825, 722, 211, 369, 369, 462, 617, 259, 558, 259, 445, 588, 370, 548,
    554, 562, 554, 575, 517, 589, 575, 306, 306, 624, 583, 624, 521, 899, 686, 649, 679, 715, 611,
    575, 724, 698, 252, 470, 654, 557, 837, 704, 765, 625, 765, 653, 567, 595, 702, 665, 893, 591,
    595, 599, 385, 445, 385, 453, 453, 388, 546, 621, 527, 621, 571, 342, 621, 600, 232, 245, 538,
    232, 881, 600, 609, 621, 621, 364, 435, 342, 600, 504, 741, 491, 497, 492, 417, 347, 417, 635,
];
static HANYOONGOTHIC740_LATIN_RANGES: [LatinRange; 1] = [LatinRange {
    start: 0x0020,
    end: 0x007E,
    widths: &HANYOONGOTHIC740_LATIN_0,
}];
static HANYOONGOTHIC740_HANGUL_WIDTHS: [u16; 1] = [920];
static HANYOONGOTHIC740_HANGUL: HangulMetric = HangulMetric {
    cho_groups: 1,
    jung_groups: 1,
    jong_groups: 1,
    cho_map: &FONT_0_HANGUL_CHO,
    jung_map: &FONT_0_HANGUL_JUNG,
    jong_map: &FONT_0_HANGUL_JONG,
    widths: &HANYOONGOTHIC740_HANGUL_WIDTHS,
};

// [#6036] 한컴 윤고딕 760 — 한컴오피스 동봉 실폰트(HANYoonGothic760.ttf, upem 1000)
// hmtx 직접 추출. 한글 음절 지배 폭 960/1000em (11172/11172, 예외 0자는
// ±6 이내라 단일 폭으로 수렴). ASCII 는 hmtx 전량. 보도자료 기관명 머리에 흔한
// 글꼴인데 메트릭 부재로 맑은 고딕 대체 폭(과대)으로 측정돼 글상자 clip 이
// 글자를 깎았다(156509073 "경찰청" 한글 50.2pt vs rhwp 64.0pt, clip 55.1pt).
static HANYOONGOTHIC760_LATIN_0: [u16; 95] = [
    300, 293, 380, 655, 570, 874, 765, 223, 391, 391, 490, 654, 274, 591, 274, 471, 628, 397, 590,
    596, 605, 596, 619, 557, 634, 619, 324, 324, 661, 617, 661, 552, 953, 740, 701, 732, 770, 660,
    622, 780, 753, 280, 511, 706, 603, 900, 759, 823, 675, 823, 705, 613, 644, 757, 717, 959, 639,
    644, 648, 408, 471, 408, 479, 479, 411, 594, 660, 573, 660, 615, 381, 660, 651, 261, 275, 586,
    261, 949, 651, 648, 660, 660, 401, 472, 373, 651, 544, 780, 536, 542, 538, 442, 367, 442, 672,
];
static HANYOONGOTHIC760_LATIN_RANGES: [LatinRange; 1] = [LatinRange {
    start: 0x0020,
    end: 0x007E,
    widths: &HANYOONGOTHIC760_LATIN_0,
}];
static HANYOONGOTHIC760_HANGUL_WIDTHS: [u16; 1] = [960];
static HANYOONGOTHIC760_HANGUL: HangulMetric = HangulMetric {
    cho_groups: 1,
    jung_groups: 1,
    jong_groups: 1,
    cho_map: &FONT_0_HANGUL_CHO,
    jung_map: &FONT_0_HANGUL_JUNG,
    jong_map: &FONT_0_HANGUL_JONG,
    widths: &HANYOONGOTHIC760_HANGUL_WIDTHS,
};
// 휴먼엑스포 — HMFMMUEX.TTC 의 두 번째 face(Expo M, upem 512) hmtx 의 ASCII 전량. 숫자 1 과
// 마침표가 반각보다 훨씬 좁다. 한/글 2020 Print(문서 #646 9쪽 차례, 24px)의 `1`·`.`·`2` 원점
// 간격 8.8·4.8·15.2px 가 188·104·325/512 em 과 같다. 한글 음절은 모두 1em 이라 표가 없다.
static HUMAN_EXPO_LATIN_0: [u16; 95] = [
    205, 154, 161, 394, 313, 468, 367, 84, 122, 122, 197, 274, 104, 280, 104, 207, 442, 188, 325,
    319, 322, 314, 318, 307, 324, 315, 117, 117, 175, 303, 175, 295, 393, 428, 343, 445, 396, 338,
    333, 456, 390, 126, 324, 352, 328, 481, 389, 456, 343, 451, 344, 309, 333, 371, 416, 479, 410,
    379, 319, 154, 232, 154, 256, 256, 84, 364, 361, 328, 366, 333, 203, 364, 343, 117, 137, 337,
    123, 482, 350, 338, 358, 366, 210, 250, 203, 353, 313, 436, 322, 312, 289, 163, 117, 163, 406,
];
static HUMAN_EXPO_LATIN_RANGES: [LatinRange; 1] = [LatinRange {
    start: 0x0020,
    end: 0x007E,
    widths: &HUMAN_EXPO_LATIN_0,
}];
// [#7293] 신명 중명조 — 한/글 2020 정본(engine 2020)의 Type3 `/Widths` 실측.
//
// 이 face 는 `layout-name`·`paint` 평면에는 규칙이 있는데 **metric 평면에만 없어서**,
// 측정이 미등록 글꼴 폴백(라틴 `font_size * 0.5`)으로 떨어졌다. 차례 줄
// `Ⅲ. EU법` 에서 `E`·`U` 전진이 정확히 0.5em 이 되어 줄 글자부가 좁았다.
//
// 근거: `1170000-200500003_…(최종본).hwp`(HWP3·법제처, 이 face 가 197,257자 = 98.6%)의
// 정본 PDF. 한/글은 이 글꼴을 Type3 로 그리므로 `/Widths`(FontMatrix .001)가 실측 폭
// 표 그 자체다. 문서 안 Type3 25개 중 이 face 의 것 2개(공유 ASCII 51자 일치율 0.98,
// 한글 전부 1000/1000)를 병합해 66자를 얻었다.
//
// ⚠ `U+0020`(공백)은 **뺐다** — `/Widths` 는 1000 이라고 적지만 실제 배치 전진은
// 241/1000 이다(표본 68). 나머지 52자는 배치 전진과 2% 안에서 일치한다.
// ⚠ 실측하지 않은 글자는 구간에 넣지 않았다 — 조회가 `None` 으로 떨어져 종전 폴백을
// 그대로 쓴다(없는 값을 지어내지 않는다).
// ⚠ 한글은 `hangul: None` 이다. 정본이 전부 1000/1000(=1.0em)이고 그것은 미등록
// 폴백과 같은 값이라, 별도 표를 만들 근거가 없다.
static SINMYEONG_JUNGMYEONGJO_L0: [u16; 3] = [410, 512, 512];
static SINMYEONG_JUNGMYEONGJO_L1: [u16; 15] = [
    410, 512, 410, 512, 635, 635, 635, 635, 635, 635, 635, 635, 635, 635, 512,
];
static SINMYEONG_JUNGMYEONGJO_L2: [u16; 1] = [635];
static SINMYEONG_JUNGMYEONGJO_L3: [u16; 14] = [
    841, 836, 843, 909, 839, 808, 900, 961, 473, 663, 882, 788, 1082, 941,
];
static SINMYEONG_JUNGMYEONGJO_L4: [u16; 1] = [788];
static SINMYEONG_JUNGMYEONGJO_L5: [u16; 6] = [849, 745, 783, 940, 841, 1110];
static SINMYEONG_JUNGMYEONGJO_L6: [u16; 1] = [725];
static SINMYEONG_JUNGMYEONGJO_L7: [u16; 9] = [670, 670, 552, 690, 608, 395, 642, 727, 389];
static SINMYEONG_JUNGMYEONGJO_L8: [u16; 16] = [
    714, 391, 1022, 726, 611, 690, 664, 527, 574, 498, 727, 651, 899, 651, 650, 594,
];

static SINMYEONG_JUNGMYEONGJO_LATIN_RANGES: [LatinRange; 9] = [
    LatinRange {
        start: 0x0027,
        end: 0x0029,
        widths: &SINMYEONG_JUNGMYEONGJO_L0,
    },
    LatinRange {
        start: 0x002C,
        end: 0x003A,
        widths: &SINMYEONG_JUNGMYEONGJO_L1,
    },
    LatinRange {
        start: 0x003F,
        end: 0x003F,
        widths: &SINMYEONG_JUNGMYEONGJO_L2,
    },
    LatinRange {
        start: 0x0041,
        end: 0x004E,
        widths: &SINMYEONG_JUNGMYEONGJO_L3,
    },
    LatinRange {
        start: 0x0050,
        end: 0x0050,
        widths: &SINMYEONG_JUNGMYEONGJO_L4,
    },
    LatinRange {
        start: 0x0052,
        end: 0x0057,
        widths: &SINMYEONG_JUNGMYEONGJO_L5,
    },
    LatinRange {
        start: 0x005A,
        end: 0x005A,
        widths: &SINMYEONG_JUNGMYEONGJO_L6,
    },
    LatinRange {
        start: 0x0061,
        end: 0x0069,
        widths: &SINMYEONG_JUNGMYEONGJO_L7,
    },
    LatinRange {
        start: 0x006B,
        end: 0x007A,
        widths: &SINMYEONG_JUNGMYEONGJO_L8,
    },
];

// 한컴 고딕 설치 TTF hmtx에서 읽은 폭. 같은 원 face를 측정과 SVG 내장이 공유한다.
static HANCOM_GOTHIC_REGULAR_0: [u16; 95] = [
    264, 446, 297, 583, 583, 892, 892, 297, 446, 446, 446, 583, 297, 583, 297, 446, 583, 583, 583,
    583, 583, 583, 583, 583, 583, 583, 297, 297, 446, 583, 446, 669, 1052, 644, 627, 639, 721, 596,
    554, 710, 718, 247, 410, 626, 529, 884, 710, 752, 586, 752, 610, 592, 621, 696, 635, 961, 617,
    611, 594, 446, 961, 446, 434, 446, 297, 560, 588, 490, 588, 559, 340, 588, 592, 244, 301, 530,
    244, 892, 592, 577, 588, 588, 383, 475, 357, 592, 530, 788, 528, 530, 473, 446, 446, 446, 669,
];
static HANCOM_GOTHIC_REGULAR_1: [u16; 96] = [
    0, 446, 0, 0, 892, 0, 0, 446, 800, 0, 378, 0, 0, 478, 892, 0, 446, 800, 260, 260, 300, 0, 800,
    446, 446, 260, 385, 0, 892, 892, 892, 669, 0, 0, 0, 0, 0, 0, 892, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    892, 0, 0, 0, 0, 0, 0, 800, 892, 0, 0, 0, 0, 0, 892, 892, 0, 0, 0, 0, 0, 0, 892, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 892, 0, 0, 0, 0, 0, 0, 800, 800, 0, 0, 0, 0, 0, 800, 0,
];
static HANCOM_GOTHIC_REGULAR_2: [u16; 112] = [
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 672, 0, 0, 303, 303, 0, 0, 446,
    446, 0, 0, 892, 892, 586, 0, 0, 932, 892, 0, 0, 0, 0, 0, 0, 0, 0, 0, 892, 0, 486, 486, 0, 0, 0,
    0, 0, 0, 0, 932, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 436, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
];
static HANCOM_GOTHIC_REGULAR_3: [u16; 64] = [
    932, 486, 486, 932, 0, 0, 0, 0, 486, 486, 486, 486, 486, 486, 486, 486, 486, 486, 0, 932, 486,
    486, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
];
static HANCOM_GOTHIC_REGULAR_4: [u16; 240] = [
    0, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932,
    932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932,
    932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932,
    932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932,
    932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 932, 932, 932, 932, 0, 932, 932, 0, 0, 0, 0, 0, 0, 0, 0, 0,
];
static HANCOM_GOTHIC_REGULAR_RANGES: [LatinRange; 5] = [
    LatinRange {
        start: 32,
        end: 126,
        widths: &HANCOM_GOTHIC_REGULAR_0,
    },
    LatinRange {
        start: 160,
        end: 255,
        widths: &HANCOM_GOTHIC_REGULAR_1,
    },
    LatinRange {
        start: 8192,
        end: 8303,
        widths: &HANCOM_GOTHIC_REGULAR_2,
    },
    LatinRange {
        start: 12288,
        end: 12351,
        widths: &HANCOM_GOTHIC_REGULAR_3,
    },
    LatinRange {
        start: 65280,
        end: 65519,
        widths: &HANCOM_GOTHIC_REGULAR_4,
    },
];
static HANCOM_GOTHIC_BOLD_0: [u16; 95] = [
    264, 446, 297, 583, 583, 892, 892, 297, 446, 446, 446, 583, 297, 583, 297, 446, 583, 583, 583,
    583, 583, 583, 583, 583, 583, 583, 297, 297, 446, 583, 446, 669, 1052, 644, 627, 639, 721, 596,
    554, 710, 718, 247, 410, 626, 529, 884, 710, 752, 586, 752, 610, 592, 621, 696, 635, 961, 617,
    611, 594, 446, 961, 446, 434, 446, 297, 560, 588, 490, 588, 559, 340, 588, 592, 244, 301, 530,
    244, 892, 592, 577, 588, 588, 383, 475, 357, 592, 530, 788, 528, 530, 473, 446, 446, 446, 669,
];
static HANCOM_GOTHIC_BOLD_1: [u16; 96] = [
    0, 446, 0, 0, 892, 0, 0, 446, 800, 0, 378, 0, 0, 478, 892, 0, 446, 800, 260, 260, 300, 0, 800,
    446, 446, 260, 385, 0, 892, 892, 892, 669, 0, 0, 0, 0, 0, 0, 892, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    892, 0, 0, 0, 0, 0, 0, 800, 892, 0, 0, 0, 0, 0, 892, 892, 0, 0, 0, 0, 0, 0, 892, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 892, 0, 0, 0, 0, 0, 0, 800, 800, 0, 0, 0, 0, 0, 800, 0,
];
static HANCOM_GOTHIC_BOLD_2: [u16; 112] = [
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 672, 0, 0, 303, 303, 0, 0, 446,
    446, 0, 0, 892, 892, 586, 0, 0, 932, 892, 0, 0, 0, 0, 0, 0, 0, 0, 0, 892, 0, 486, 486, 0, 0, 0,
    0, 0, 0, 0, 932, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 436, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
];
static HANCOM_GOTHIC_BOLD_3: [u16; 64] = [
    932, 486, 486, 932, 0, 0, 0, 0, 486, 486, 486, 486, 486, 486, 486, 486, 486, 486, 0, 932, 486,
    486, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
];
static HANCOM_GOTHIC_BOLD_4: [u16; 240] = [
    0, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932,
    932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932,
    932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932,
    932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932,
    932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932, 932,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 932, 932, 932, 932, 0, 932, 932, 0, 0, 0, 0, 0, 0, 0, 0, 0,
];
static HANCOM_GOTHIC_BOLD_RANGES: [LatinRange; 5] = [
    LatinRange {
        start: 32,
        end: 126,
        widths: &HANCOM_GOTHIC_BOLD_0,
    },
    LatinRange {
        start: 160,
        end: 255,
        widths: &HANCOM_GOTHIC_BOLD_1,
    },
    LatinRange {
        start: 8192,
        end: 8303,
        widths: &HANCOM_GOTHIC_BOLD_2,
    },
    LatinRange {
        start: 12288,
        end: 12351,
        widths: &HANCOM_GOTHIC_BOLD_3,
    },
    LatinRange {
        start: 65280,
        end: 65519,
        widths: &HANCOM_GOTHIC_BOLD_4,
    },
];
static HANCOM_GOTHIC_WIDTHS: [u16; 1] = [932];
static HANCOM_GOTHIC_HANGUL: HangulMetric = HangulMetric {
    cho_groups: 1,
    jung_groups: 1,
    jong_groups: 1,
    cho_map: &FONT_0_HANGUL_CHO,
    jung_map: &FONT_0_HANGUL_JUNG,
    jong_map: &FONT_0_HANGUL_JONG,
    widths: &HANCOM_GOTHIC_WIDTHS,
};

// 한컴 윤고딕 240: HANYGO240.ttf의 hmtx 원 전진폭. 한글 11172음절은 모두 900/1000em.
// 독립 한컴 PDF의 12pt 한글 전진폭과 일치하며, 결측 글리프는 0으로 보존한다.
static HANYGODIC240_0: [u16; 95] = [
    350, 408, 415, 611, 602, 857, 748, 270, 380, 380, 480, 680, 350, 660, 350, 480, 750, 479, 601,
    619, 621, 619, 628, 558, 636, 628, 350, 350, 500, 660, 500, 689, 860, 733, 702, 773, 733, 664,
    635, 792, 743, 308, 543, 714, 611, 859, 752, 794, 680, 800, 693, 664, 645, 733, 743, 913, 684,
    680, 634, 400, 480, 400, 530, 500, 276, 678, 675, 616, 678, 629, 354, 675, 650, 308, 318, 621,
    308, 883, 649, 629, 672, 675, 429, 575, 354, 640, 600, 799, 578, 600, 566, 450, 400, 450, 900,
];
static HANYGODIC240_1: [u16; 96] = [
    350, 900, 616, 611, 629, 680, 400, 575, 900, 906, 374, 742, 685, 515, 900, 500, 265, 672, 360,
    360, 340, 640, 577, 340, 340, 360, 438, 742, 900, 900, 900, 900, 733, 733, 733, 733, 733, 733,
    1027, 773, 664, 664, 664, 664, 308, 308, 308, 308, 782, 752, 794, 794, 794, 794, 794, 661, 794,
    733, 733, 733, 733, 680, 680, 702, 678, 678, 678, 678, 678, 678, 1027, 616, 629, 629, 629, 629,
    308, 308, 308, 308, 628, 649, 629, 629, 629, 629, 629, 660, 629, 640, 640, 640, 640, 600, 675,
    600,
];
static HANYGODIC240_2: [u16; 112] = [
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 900, 0, 0, 240, 240, 0, 0, 410,
    410, 0, 0, 900, 900, 0, 0, 0, 630, 900, 0, 0, 0, 0, 0, 0, 0, 0, 0, 900, 0, 252, 423, 0, 0, 0,
    0, 0, 0, 0, 900, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
];
static HANYGODIC240_3: [u16; 256] = [
    900, 0, 414, 900, 0, 0, 0, 900, 900, 0, 0, 900, 0, 0, 0, 900, 0, 900, 0, 0, 0, 0, 0, 0, 0, 0,
    900, 0, 0, 900, 900, 0, 900, 0, 0, 0, 0, 900, 0, 900, 900, 900, 900, 900, 900, 0, 900, 0, 0, 0,
    0, 0, 900, 900, 0, 0, 0, 0, 0, 0, 900, 900, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 900, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 900, 900, 0, 0, 900, 900, 0, 0, 0, 0, 900,
    900, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 900, 900, 0, 0, 900,
    900, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 900, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    900, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
];
static HANYGODIC240_4: [u16; 64] = [
    900, 900, 900, 900, 0, 0, 0, 0, 430, 430, 450, 450, 360, 360, 360, 360, 450, 450, 0, 900, 297,
    297, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
];
static HANYGODIC240_5: [u16; 96] = [
    0, 900, 900, 900, 900, 900, 900, 900, 900, 900, 900, 900, 900, 1000, 900, 900, 900, 900, 900,
    900, 900, 900, 900, 900, 900, 900, 900, 900, 900, 900, 900, 900, 900, 900, 900, 900, 900, 900,
    900, 900, 900, 900, 900, 900, 900, 900, 900, 900, 900, 900, 900, 900, 0, 900, 900, 900, 900,
    900, 900, 900, 900, 900, 900, 900, 900, 900, 900, 900, 900, 900, 900, 900, 900, 900, 900, 900,
    900, 900, 900, 900, 900, 900, 900, 900, 900, 900, 900, 900, 900, 900, 900, 900, 900, 900, 900,
    0,
];
static HANYGODIC240_6: [u16; 240] = [
    0, 900, 900, 900, 900, 900, 900, 900, 390, 390, 900, 900, 900, 900, 900, 480, 900, 900, 900,
    900, 900, 900, 900, 900, 900, 900, 900, 900, 900, 900, 900, 900, 900, 900, 900, 900, 900, 900,
    900, 900, 900, 900, 900, 900, 900, 900, 900, 900, 900, 900, 900, 900, 900, 900, 900, 900, 900,
    900, 900, 390, 900, 390, 900, 900, 900, 900, 900, 900, 900, 900, 900, 900, 900, 900, 900, 900,
    900, 900, 900, 900, 900, 900, 900, 900, 900, 900, 900, 900, 900, 900, 900, 450, 900, 450, 900,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 900, 900, 900, 900, 0, 900, 900, 0, 0, 0, 0, 0, 0, 0, 0, 0,
];
static HANYGODIC240_RANGES: [LatinRange; 7] = [
    LatinRange {
        start: 32,
        end: 126,
        widths: &HANYGODIC240_0,
    },
    LatinRange {
        start: 160,
        end: 255,
        widths: &HANYGODIC240_1,
    },
    LatinRange {
        start: 8192,
        end: 8303,
        widths: &HANYGODIC240_2,
    },
    LatinRange {
        start: 8704,
        end: 8959,
        widths: &HANYGODIC240_3,
    },
    LatinRange {
        start: 12288,
        end: 12351,
        widths: &HANYGODIC240_4,
    },
    LatinRange {
        start: 12592,
        end: 12687,
        widths: &HANYGODIC240_5,
    },
    LatinRange {
        start: 65280,
        end: 65519,
        widths: &HANYGODIC240_6,
    },
];
static HANYGODIC240_WIDTHS: [u16; 1] = [900];
static HANYGODIC240_HANGUL: HangulMetric = HangulMetric {
    cho_groups: 1,
    jung_groups: 1,
    jong_groups: 1,
    cho_map: &FONT_0_HANGUL_CHO,
    jung_map: &FONT_0_HANGUL_JUNG,
    jong_map: &FONT_0_HANGUL_JONG,
    widths: &HANYGODIC240_WIDTHS,
};

/// [#7702] `HCI Poppy` 의 `·`(U+00B7) — 한컴 정본 실측 786/2048 = 0.384 em.
///
/// `HCI Poppy` 는 한/글이 자기 HFT 글리프로 그리는 영문 글꼴이고, rhwp 에서는 표시와 폭
/// 모두 `Palatino Linotype` 으로 대신한다. ASCII 는 그 표가 이미 맞지만(정본 24,662자, 중앙
/// 오차 0.004 em — #7391) 가운뎃점만 다르다. `Palatino Linotype` 의 `periodcentered` 는
/// 512/2048 = 0.25 em 인데, 한컴 PDF 의 HFT Type3 영문 글꼴(같은 글꼴이 ASCII·`“”`·`·` 를
/// 함께 그린다)은 `·` 를 0.38 em 으로 전진시킨다.
///
/// ```text
///   pdf/**  한글 휴먼명조 뒤 Type3 영문 글꼴의 `·`   60문서 n=381   전진 중앙 0.381 em
///           같은 Type3 의 `/W` 비 `·`/`0` = 3.200/4.1667 = 0.768 → 0.384 em (`0` = 0.5 em)
///           같은 글꼴의 `“` 0.49 · `‘` 0.27 em        ← Palatino 1024·569/2048 과 일치
/// ```
///
/// 한양신명조의 `·`(393/1024)와 같은 값이다. 굵은·기울인 변형은 실측이 없어 Palatino 표를
/// 그대로 쓴다.
static HCI_POPPY_B7: [u16; 1] = [786];
static HCI_POPPY_LATIN_RANGES: [LatinRange; 5] = [
    LatinRange {
        start: 0x00B7,
        end: 0x00B7,
        widths: &HCI_POPPY_B7,
    },
    LatinRange {
        start: 0x0020,
        end: 0x007E,
        widths: &FONT_455_LATIN_0,
    },
    LatinRange {
        start: 0x00A0,
        end: 0x00FF,
        widths: &FONT_455_LATIN_1,
    },
    LatinRange {
        start: 0x2000,
        end: 0x206F,
        widths: &FONT_455_LATIN_2,
    },
    LatinRange {
        start: 0x2200,
        end: 0x22FF,
        widths: &FONT_455_LATIN_3,
    },
];

// 공개 OFL 프로그램의 SFNT cmap/hmtx 직접 추출. 화면 위치에서 역산하지 않는다.
// Noto Sans Symbols2 Regular, em1000, SHA-256:
// 876598db5f1e3bef2bc77c4d94c5b0d5d2c1620be4878a06f18fb5434e331688.
// 전체 증거: mydocs/pr/assets/planet6897_followup_20261011/shadow-circle-font/font-program-evidence.json.
static NOTO_SYMBOLS2_SHADOWED_CIRCLES: [u16; 2] = [916, 916];
static NOTO_SYMBOLS2_CIRCLE_RANGES: [LatinRange; 1] = [LatinRange {
    start: 0x1F53E,
    end: 0x1F53F,
    widths: &NOTO_SYMBOLS2_SHADOWED_CIRCLES,
}];

static MEASURED_FONT_METRIC_OVERLAYS: [FontMetric; 20] = [
    FontMetric {
        name: "HanyangSinMyeongJo",
        bold: false,
        italic: false,
        em_size: 1024,
        latin_ranges: &HANYANGSINMYEONGJO_LATIN_RANGES,
        hangul: Some(&FONT_276_HANGUL),
    },
    FontMetric {
        name: "HanyangJungGothic",
        bold: false,
        italic: false,
        em_size: 1024,
        latin_ranges: &HANYANGJUNGGOTHIC_LATIN_RANGES,
        hangul: Some(&FONT_267_HANGUL),
    },
    FontMetric {
        name: "HanyangKyunMyeongJo",
        bold: false,
        italic: false,
        em_size: 1024,
        latin_ranges: &HANYANGKYUNMYEONGJO_LATIN_RANGES,
        hangul: Some(&FONT_271_HANGUL),
    },
    FontMetric {
        name: "HanyangKyunGothic",
        bold: false,
        italic: false,
        em_size: 1024,
        latin_ranges: &HANYANGKYUNGOTHIC_LATIN_RANGES,
        hangul: Some(&FONT_266_HANGUL),
    },
    FontMetric {
        name: "HumanMyeongJo",
        bold: false,
        italic: false,
        em_size: 1024,
        latin_ranges: &HUMANMYEONGJO_LATIN_RANGES,
        hangul: Some(&FONT_276_HANGUL),
    },
    // [#6036] 한컴 윤고딕 계열 — 동봉 TTF hmtx 실측(upem 1000). 이름은 HWPX
    // 저장 원문("한컴 윤고딕 NNN")으로 두어 별칭 사영 없이 직접 매칭된다.
    FontMetric {
        name: "한컴 윤고딕 720",
        bold: false,
        italic: false,
        em_size: 1000,
        latin_ranges: &HANYOONGOTHIC720_LATIN_RANGES,
        hangul: Some(&HANYOONGOTHIC720_HANGUL),
    },
    FontMetric {
        name: "한컴 윤고딕 740",
        bold: false,
        italic: false,
        em_size: 1000,
        latin_ranges: &HANYOONGOTHIC740_LATIN_RANGES,
        hangul: Some(&HANYOONGOTHIC740_HANGUL),
    },
    FontMetric {
        name: "한컴 윤고딕 760",
        bold: false,
        italic: false,
        em_size: 1000,
        latin_ranges: &HANYOONGOTHIC760_LATIN_RANGES,
        hangul: Some(&HANYOONGOTHIC760_HANGUL),
    },
    FontMetric {
        name: "휴먼엑스포",
        bold: false,
        italic: false,
        em_size: 512,
        latin_ranges: &HUMAN_EXPO_LATIN_RANGES,
        hangul: None,
    },
    FontMetric {
        name: "Expo M",
        bold: false,
        italic: false,
        em_size: 512,
        latin_ranges: &HUMAN_EXPO_LATIN_RANGES,
        hangul: None,
    },
    FontMetric {
        name: "신명 중명조",
        bold: false,
        italic: false,
        em_size: 1024,
        latin_ranges: &SINMYEONG_JUNGMYEONGJO_LATIN_RANGES,
        hangul: None,
    },
    FontMetric {
        name: "한컴 고딕",
        bold: false,
        italic: false,
        em_size: 1000,
        latin_ranges: &HANCOM_GOTHIC_REGULAR_RANGES,
        hangul: Some(&HANCOM_GOTHIC_HANGUL),
    },
    FontMetric {
        name: "한컴 고딕",
        bold: true,
        italic: false,
        em_size: 1000,
        latin_ranges: &HANCOM_GOTHIC_BOLD_RANGES,
        hangul: Some(&HANCOM_GOTHIC_HANGUL),
    },
    FontMetric {
        name: "한컴 윤고딕 240",
        bold: false,
        italic: false,
        em_size: 1000,
        latin_ranges: &HANYGODIC240_RANGES,
        hangul: Some(&HANYGODIC240_HANGUL),
    },
    FontMetric {
        name: "Haan YGodic 240",
        bold: false,
        italic: false,
        em_size: 1000,
        latin_ranges: &HANYGODIC240_RANGES,
        hangul: Some(&HANYGODIC240_HANGUL),
    },
    // [#7702] HCI Poppy — Palatino Linotype 표에 실측 `·` 만 얹는다(위 `HCI_POPPY_B7`).
    FontMetric {
        name: "HCI Poppy",
        bold: false,
        italic: false,
        em_size: 2048,
        latin_ranges: &HCI_POPPY_LATIN_RANGES,
        hangul: None,
    },
    FontMetric {
        name: "HCI Poppy",
        bold: false,
        italic: true,
        em_size: 2048,
        latin_ranges: &FONT_456_LATIN_RANGES,
        hangul: None,
    },
    FontMetric {
        name: "HCI Poppy",
        bold: true,
        italic: false,
        em_size: 2048,
        latin_ranges: &FONT_457_LATIN_RANGES,
        hangul: None,
    },
    FontMetric {
        name: "HCI Poppy",
        bold: true,
        italic: true,
        em_size: 2048,
        latin_ranges: &FONT_458_LATIN_RANGES,
        hangul: None,
    },
    FontMetric {
        name: "Noto Sans Symbols2",
        bold: false,
        italic: false,
        em_size: 1000,
        latin_ranges: &NOTO_SYMBOLS2_CIRCLE_RANGES,
        hangul: None,
    },
];
