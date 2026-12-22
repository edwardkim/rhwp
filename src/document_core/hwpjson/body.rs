//! 본문(`Contents/section0.xml`) 생성기.
//!
//! 파이썬 정본 `hj/conv/body.py` 를 옮긴 것이다. 클립보드 문서모델의 `ro`/`sl`/`cs` 풀을
//! HWPX `<hs:sec>` 로 직렬화한다(원본 대조 실적: 문단 259/259·표 15/15·셀 63/63,
//! 마스킹 후 원시 문자열 153,523자 동일).
//!
//! 사양서 `hj/schema-map.md` 의 "문단·문자 ro/cs" · "개체 sl/bi/bidt" 절을 따른다.

use serde_json::{Map, Value};

use super::ctx::{
    attrs, av, b01, enum_raw, esc_attr, esc_text, getarr, getb, geti, getobj, gets, issue, nullv,
    sorted_items, sub, u32v, Ids, Model,
};

// ---------------------------------------------------------------- 상수

pub const SEC_XML_DECL: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\" ?>";

const SEC_OPEN: &str = concat!(
    "<hs:sec",
    " xmlns:ha=\"http://www.hancom.co.kr/hwpml/2011/app\"",
    " xmlns:hp=\"http://www.hancom.co.kr/hwpml/2011/paragraph\"",
    " xmlns:hp10=\"http://www.hancom.co.kr/hwpml/2016/paragraph\"",
    " xmlns:hs=\"http://www.hancom.co.kr/hwpml/2011/section\"",
    " xmlns:hc=\"http://www.hancom.co.kr/hwpml/2011/core\"",
    " xmlns:hh=\"http://www.hancom.co.kr/hwpml/2011/head\"",
    " xmlns:hhs=\"http://www.hancom.co.kr/hwpml/2011/history\"",
    " xmlns:hm=\"http://www.hancom.co.kr/hwpml/2011/master-page\"",
    " xmlns:hpf=\"http://www.hancom.co.kr/schema/2011/hpf\"",
    " xmlns:dc=\"http://purl.org/dc/elements/1.1/\"",
    " xmlns:opf=\"http://www.idpf.org/2007/opf/\"",
    " xmlns:ooxmlchart=\"http://www.hancom.co.kr/hwpml/2016/ooxmlchart\"",
    " xmlns:hwpunitchar=\"http://www.hancom.co.kr/hwpml/2016/HwpUnitChar\"",
    " xmlns:epub=\"http://www.idpf.org/2007/ops\"",
    " xmlns:config=\"urn:oasis:names:tc:opendocument:xmlns:config:1.0\">",
);

// `ch[].ci` — 컨트롤 4CC(big-endian ASCII) → 종류
const CI_SECD: i64 = 1_936_024_420; // b"secd"
const CI_COLD: i64 = 1_668_246_628; // b"cold"
const CI_PGNP: i64 = 1_885_826_672; // b"pgnp"
const CI_TBL: i64 = 1_952_607_264; // b"tbl "
const CI_GSO: i64 = 1_735_618_336; // b"gso "
const CI_MEMO: i64 = 623_209_829; // b"%%me" 메모 시작
const CI_CLK: i64 = 627_272_811; // b"%clk" — 누름틀 시작
const CI_FIELD_END: i64 = 157_510_763; // b"\tclk" — 필드 끝(`fo` 가 시작 개체를 가리킨다)
const CI_FN: i64 = 1_718_493_216; // b"fn  " 각주
const CI_EN: i64 = 1_701_716_000; // b"en  " 미주
const CI_ATNO: i64 = 1_635_020_399; // b"atno" 자동 번호
const CI_HEAD: i64 = 1_751_474_532; // b"head" 머리말
const CI_FOOT: i64 = 1_718_579_060; // b"foot" 꼬리말
const CI_EQED: i64 = 1_701_930_340; // b"eqed" 수식
const CI_BOKM: i64 = 1_651_469_165; // b"bokm" 책갈피
const CI_TCPS: i64 = 1_952_673_907; // b"tcps" 글자 겹치기
const CI_PGHD: i64 = 1_885_825_124; // b"pghd" 감추기
/// 글자 안 탭의 제어 코드.
const CC_TAB: i64 = 9;
/// 개체 매개변수(`ps.pa`)에서 필드 이름을 담는 항목 번호(CTRL_DATA 의 이름).
const PS_FIELD_NAME: i64 = 16_384;

// `cs[gso].rc.ci` — 도형 레코드 종류(별도 네임스페이스)
const RC_REC: i64 = 611_476_835; // b"$rec"

// --- 열거표 (사양서에서 확정된 쌍은 주석에 원본 근거를 적었다) -------------
const E_NUMBERING: [&str; 4] = ["NONE", "PICTURE", "TABLE", "EQUATION"]; // 1·2 확정
const E_TEXTWRAP: [&str; 4] = [
    "SQUARE",
    "TOP_AND_BOTTOM",
    "BEHIND_TEXT",
    "IN_FRONT_OF_TEXT",
]; // 1 확정
const E_TEXTFLOW: [&str; 4] = ["BOTH_SIDES", "LEFT_ONLY", "RIGHT_ONLY", "LARGEST_ONLY"]; // 0 확정
const E_WREL: [&str; 5] = ["PAPER", "PAGE", "COLUMN", "PARA", "ABSOLUTE"]; // 4 확정
const E_HREL: [&str; 3] = ["PAPER", "PAGE", "ABSOLUTE"]; // 2 확정
const E_VRELTO: [&str; 3] = ["PAPER", "PAGE", "PARA"]; // 2 확정
const E_HRELTO: [&str; 4] = ["PAPER", "PAGE", "COLUMN", "PARA"]; // 0·3 확정
const E_VALIGN: [&str; 5] = ["TOP", "CENTER", "BOTTOM", "INSIDE", "OUTSIDE"]; // 0·1 확정
const E_HALIGN: [&str; 5] = ["LEFT", "CENTER", "RIGHT", "INSIDE", "OUTSIDE"]; // 0 확정
const E_TEXTDIR: [&str; 2] = ["HORIZONTAL", "VERTICAL"]; // 0 확정
const E_LINEWRAP: [&str; 3] = ["BREAK", "SQUEEZE", "KEEP"]; // 0 확정
const E_TBLBREAK: [&str; 3] = ["NONE", "TABLE", "CELL"]; // 2 확정(나머지 미검증)
const E_IMGEFFECT: [&str; 4] = ["REAL_PIC", "GRAY_SCALE", "BLACK_WHITE", "PATTERN8x8"]; // 0 확정
const E_PAGENUMPOS: [&str; 11] = [
    "NONE",
    "TOP_LEFT",
    "TOP_CENTER",
    "TOP_RIGHT",
    "BOTTOM_LEFT",
    "BOTTOM_CENTER",
    "BOTTOM_RIGHT",
    "OUTSIDE_TOP",
    "OUTSIDE_BOTTOM",
    "INSIDE_TOP",
    "INSIDE_BOTTOM",
]; // 5 확정
const E_NUMFORMAT: [&str; 6] = [
    "DIGIT",
    "CIRCLED_DIGIT",
    "ROMAN_CAPITAL",
    "ROMAN_SMALL",
    "LATIN_CAPITAL",
    "LATIN_SMALL",
]; // 0 확정
const E_NOTENUM: [&str; 3] = ["CONTINUOUS", "ON_SECTION", "ON_PAGE"]; // 0 확정
const E_FN_PLACE: [&str; 3] = ["EACH_COLUMN", "MERGED_COLUMN", "RIGHT_MOST_COLUMN"];
const E_EN_PLACE: [&str; 2] = ["END_OF_DOCUMENT", "END_OF_SECTION"];
// 자동 번호 종류 — 파서 `parse_num_type` 의 역(0 쪽·1 각주·2 미주·3 그림·4 표·5 수식·6 전체 쪽수)
const E_AUTONUM_TYPE: [&str; 7] = [
    "PAGE",
    "FOOTNOTE",
    "ENDNOTE",
    "PICTURE",
    "TABLE",
    "EQUATION",
    "TOTAL_PAGE",
];
// 자동 번호 모양 — 파서 `<hp:autoNumFormat type>` 의 역(0~7, 18=사용자 기호)
const E_AUTONUM_FMT: [&str; 8] = [
    "DIGIT",
    "CIRCLED_DIGIT",
    "ROMAN_CAPITAL",
    "ROMAN_SMALL",
    "LATIN_CAPITAL",
    "LATIN_SMALL",
    "HANGUL",
    "HANJA",
];
const E_APPLYPAGE: [&str; 3] = ["BOTH", "EVEN", "ODD"]; // 파서 `parse_apply_page_type` 의 역

// 글자 겹치기 — 파서 `parse_compose` 의 역
const E_CIRCLETYPE: [&str; 7] = [
    "CHAR",
    "SHAPE_CIRCLE",
    "SHAPE_REVERSAL_CIRCLE",
    "SHAPE_RECTANGLE",
    "SHAPE_REVERSAL_RECTANGLE",
    "SHAPE_TRIANGLE",
    "SHAPE_REVERSAL_TIRANGLE", // 한컴 표기 그대로(오탈자)
];
const E_COMPOSETYPE: [&str; 2] = ["SPREAD", "OVERLAP"];
const E_LINETYPE: [&str; 12] = [
    "NONE",
    "SOLID",
    "DASH",
    "DOT",
    "DASH_DOT",
    "DASH_DOT_DOT",
    "LONG_DASH",
    "CIRCLE",
    "DOUBLE_SLIM",
    "SLIM_THICK",
    "THICK_SLIM",
    "SLIM_THICK_SLIM",
]; // 0·1 확정
const E_LINEWIDTH: [&str; 16] = [
    "0.1 mm", "0.12 mm", "0.15 mm", "0.2 mm", "0.25 mm", "0.3 mm", "0.4 mm", "0.5 mm", "0.6 mm",
    "0.7 mm", "1.0 mm", "1.5 mm", "2.0 mm", "3.0 mm", "4.0 mm", "5.0 mm",
]; // 0 확정
const E_ENDCAP: [&str; 3] = ["ROUND", "FLAT", "SQUARE"]; // 1 확정
const E_ARROW: [&str; 7] = [
    "NORMAL",
    "ARROW",
    "SPEAR",
    "CONCAVE_ARROW",
    "EMPTY_DIAMOND",
    "EMPTY_CIRCLE",
    "EMPTY_BOX",
]; // 0 확정
const E_ARROWSZ: [&str; 9] = [
    "SMALL_SMALL",
    "SMALL_MEDIUM",
    "SMALL_LARGE",
    "MEDIUM_SMALL",
    "MEDIUM_MEDIUM",
    "MEDIUM_LARGE",
    "LARGE_SMALL",
    "LARGE_MEDIUM",
    "LARGE_LARGE",
]; // 0 확정
const E_OUTLINE: [&str; 3] = ["NORMAL", "OUTER", "INNER"]; // 0 확정
const E_SHADOW: [&str; 5] = [
    "NONE",
    "LEFT_TOP",
    "RIGHT_TOP",
    "LEFT_BOTTOM",
    "RIGHT_BOTTOM",
]; // 0 확정
const E_GUTTER: [&str; 3] = ["LEFT_ONLY", "LEFT_RIGHT", "TOP_BOTTOM"]; // 0 확정
const E_PAGESTART: [&str; 3] = ["BOTH", "EVEN", "ODD"]; // 0 확정
const E_PBF_TYPE: [&str; 3] = ["BOTH", "EVEN", "ODD"]; // 0·1·2 확정
const E_FILLAREA: [&str; 3] = ["PAPER", "PAGE", "BORDER"]; // 0 확정
const E_COLTYPE: [&str; 3] = ["NEWSPAPER", "BALANCED_NEWSPAPER", "PARALLEL"]; // 0 확정
const E_COLLAYOUT: [&str; 3] = ["LEFT", "RIGHT", "MIRROR"]; // 0 확정

// ---------------------------------------------------------------- 유틸

/// JSON 색 정수는 COLORREF `0x00BBGGRR` — 바이트를 뒤집어 `#RRGGBB` 로.
///
/// 🔴 `fonts_charpr::color` 와 다르다 — 본문 쪽은 음수와 `0xFFFFFFFF` 를 모두 `none` 으로 보고,
///    8자리 표기를 쓰지 않는다(파이썬 정본이 두 갈래로 갈라져 있었고 그대로 검증됐다).
fn color(v: i64) -> String {
    if v == 0xFFFF_FFFF || v < 0 {
        return "none".to_string();
    }
    let (r, g, b) = (v & 0xFF, (v >> 8) & 0xFF, (v >> 16) & 0xFF);
    format!("#{:02X}{:02X}{:02X}", r, g, b)
}

/// 행렬 실수 표기 — 정수값이면 정수로(원본이 `e1="1"` 처럼 적는다).
fn num(v: Option<&Value>) -> String {
    match v {
        None | Some(Value::Null) => "0".to_string(),
        Some(Value::Bool(b)) => b01(*b).to_string(),
        Some(Value::Number(n)) => {
            if let Some(i) = n.as_i64() {
                i.to_string()
            } else if let Some(u) = n.as_u64() {
                u.to_string()
            } else if let Some(f) = n.as_f64() {
                if f.is_finite() && f == f.trunc() {
                    format!("{}", f as i64)
                } else {
                    format!("{f}")
                }
            } else {
                n.to_string()
            }
        }
        Some(Value::String(s)) => s.clone(),
        Some(other) => other.to_string(),
    }
}

/// 파이썬 `'%s' % value` 를 그대로 흉내 낸다 — 정본이 `hp:integerParam/@value` 한 자리에서만
/// 이런 날 것 포맷을 쓴다(표본에는 이 분기가 등장하지 않지만 출력이 갈리지 않게 맞춰 둔다).
fn pyfmt(v: Option<&Value>) -> String {
    match v {
        None | Some(Value::Null) => "None".to_string(),
        Some(Value::Bool(b)) => if *b { "True" } else { "False" }.to_string(),
        Some(Value::Number(n)) => {
            if let Some(i) = n.as_i64() {
                i.to_string()
            } else if let Some(u) = n.as_u64() {
                u.to_string()
            } else if let Some(f) = n.as_f64() {
                let s = format!("{f}");
                // 파이썬 repr 은 정수값 실수도 소수점을 남긴다(1.0 → "1.0")
                if s.contains(['.', 'e', 'E']) || !f.is_finite() {
                    s
                } else {
                    format!("{s}.0")
                }
            } else {
                n.to_string()
            }
        }
        Some(Value::String(s)) => s.clone(),
        Some(other) => other.to_string(),
    }
}

/// 파이썬 truthiness 로 본 '비지 않은 객체'.
fn is_truthy_obj(v: &Value) -> bool {
    v.as_object().is_some_and(|o| !o.is_empty())
}

// ---------------------------------------------------------------- id 발급

fn charpr_ref(ids: &mut Ids, objid: &str) -> Option<i64> {
    issue(&mut ids.charpr_id, objid)
}

fn parapr_ref(ids: &mut Ids, objid: &str) -> Option<i64> {
    issue(&mut ids.parapr_id, objid)
}

fn style_ref(ids: &mut Ids, objid: &str) -> Option<i64> {
    issue(&mut ids.style_id, objid)
}

fn borderfill_ref(ids: &mut Ids, objid: &str) -> Option<i64> {
    issue(&mut ids.borderfill_id, objid)
}

/// `img.bi`(저장소 이름) → `imageN`. `bin_id` 가 비면 `bi` 배열 순서로 채운다.
fn bin_ref(m: &Model, ids: &mut Ids, key: &str) -> String {
    if ids.bin_id.is_empty() {
        for (i, item) in m.bi().iter().enumerate() {
            let sr = match item {
                Value::String(s) => s.as_str(),
                other => other.get("sr").and_then(Value::as_str).unwrap_or(""),
            };
            if !sr.is_empty() {
                ids.bin_id.insert(sr.to_string(), (i + 1) as u16);
            }
        }
    }
    let n = match ids.bin_id.get(key) {
        Some(n) => *n,
        None => {
            // 못 찾으면 등장 순서로 뒤에 붙인다
            let n = (ids.bin_id.len() + 1) as u16;
            ids.bin_id.insert(key.to_string(), n);
            n
        }
    };
    format!("image{n}")
}

/// `nu`(개요)·`mp`(메모) 처럼 별도 발급표가 없는 풀 — 정의표와 같은 순서(id)로 1부터.
fn pool_ref(pool: &Map<String, Value>, objid: &str) -> Option<i64> {
    if objid.is_empty() {
        return None;
    }
    for (i, (k, _)) in sorted_items(pool).into_iter().enumerate() {
        if k == objid {
            return Some(1 + i as i64);
        }
    }
    Some(1)
}

// ---------------------------------------------------------------- 구역 정의

fn emit_secpr(m: &Model, ids: &mut Ids, o: &Value) -> String {
    let a = attrs(&[
        ("id", av("")),
        ("textDirection", av(enum_raw(&E_TEXTDIR, geti(o, "td", 0)))),
        ("spaceColumns", av(geti(o, "sc", 0))),
        // ts 는 HWPUNIT 의 2배 스케일 — tabStop=ts, tabStopVal=ts/2 (사양서 반증)
        ("tabStop", av(geti(o, "ts", 0))),
        ("tabStopVal", av(geti(o, "ts", 0) / 2)),
        ("tabStopUnit", av("HWPUNIT")),
        (
            "outlineShapeIDRef",
            pool_ref(m.table("nu"), gets(o, "os")).map(|v| v.to_string()),
        ),
        (
            "memoShapeIDRef",
            pool_ref(m.table("mp"), gets(o, "ms")).map(|v| v.to_string()),
        ),
        ("textVerticalWidthHead", av(b01(getb(o, "tv")))),
        ("masterPageCnt", av(getarr(o, "mp").len())),
    ]);
    let mut out = format!("<hp:secPr{a}>");
    out.push_str(&format!(
        "<hp:grid lineGrid=\"{}\" charGrid=\"{}\" wonggojiFormat=\"{}\"/>",
        geti(o, "gl", 0),
        geti(o, "gc", 0),
        b01(getb(o, "gw"))
    ));
    out.push_str(&format!(
        "<hp:startNum pageStartsOn=\"{}\" page=\"{}\" pic=\"{}\" tbl=\"{}\" equation=\"{}\"/>",
        enum_raw(&E_PAGESTART, geti(o, "ns", 0)),
        geti(o, "np", 0),
        geti(o, "ni", 0),
        geti(o, "nt", 0),
        geti(o, "ne", 0)
    ));
    // border/fill 은 JSON bool 4개(fb·hb·fi·hi) ↔ HWPX 열거 2개의 대응이 미확정.
    // 표본이 전부 false/SHOW_ALL 이라 SHOW_ALL 고정으로 낸다(사양서 미해결 항목).
    out.push_str(&format!(
        "<hp:visibility hideFirstHeader=\"{}\" hideFirstFooter=\"{}\" \
 hideFirstMasterPage=\"{}\" border=\"SHOW_ALL\" fill=\"SHOW_ALL\" \
 hideFirstPageNum=\"{}\" hideFirstEmptyLine=\"{}\" showLineNumber=\"{}\"/>",
        b01(getb(o, "hh")),
        b01(getb(o, "hf")),
        b01(getb(o, "hm")),
        b01(getb(o, "hp")),
        b01(getb(o, "he")),
        b01(getb(o, "sl"))
    ));
    out.push_str(&format!(
        "<hp:lineNumberShape restartType=\"{}\" countBy=\"{}\" distance=\"{}\" \
 startNumber=\"{}\"/>",
        geti(o, "lr", 0),
        geti(o, "lc", 0),
        geti(o, "ld", 0),
        geti(o, "ls", 0)
    ));
    let pp = sub(o, "pp");
    out.push_str(&format!(
        "<hp:pagePr landscape=\"{}\" width=\"{}\" height=\"{}\" gutterType=\"{}\">",
        if getb(pp, "ls") { "NARROWLY" } else { "WIDELY" },
        geti(pp, "wi", 0),
        geti(pp, "he", 0),
        enum_raw(&E_GUTTER, geti(pp, "gt", 0))
    ));
    out.push_str(&format!(
        "<hp:margin header=\"{}\" footer=\"{}\" gutter=\"{}\" left=\"{}\" \
 right=\"{}\" top=\"{}\" bottom=\"{}\"/>",
        geti(pp, "mh", 0),
        geti(pp, "mf", 0),
        geti(pp, "mg", 0),
        geti(pp, "ml", 0),
        geti(pp, "mr", 0),
        geti(pp, "mt", 0),
        geti(pp, "mb", 0)
    ));
    out.push_str("</hp:pagePr>");
    out.push_str(&emit_notepr(sub(o, "fn"), "footNotePr", &E_FN_PLACE));
    out.push_str(&emit_notepr(sub(o, "en"), "endNotePr", &E_EN_PLACE));
    for pb in getarr(o, "pb") {
        out.push_str(&format!(
            "<hp:pageBorderFill type=\"{}\" borderFillIDRef=\"{}\" \
 textBorder=\"{}\" headerInside=\"{}\" footerInside=\"{}\" fillArea=\"{}\">",
            enum_raw(&E_PBF_TYPE, geti(pb, "ty", 0)),
            opt_str(borderfill_ref(ids, gets(pb, "bf"))),
            if getb(pb, "tb") { "PAPER" } else { "CONTENT" },
            b01(getb(pb, "hi")),
            b01(getb(pb, "fi")),
            enum_raw(&E_FILLAREA, geti(pb, "fa", 0))
        ));
        out.push_str(&format!(
            "<hp:offset left=\"{}\" right=\"{}\" top=\"{}\" bottom=\"{}\"/>",
            geti(pb, "ol", 0),
            geti(pb, "or", 0),
            geti(pb, "ot", 0),
            geti(pb, "ob", 0)
        ));
        out.push_str("</hp:pageBorderFill>");
    }
    out.push_str("</hp:secPr>");
    out
}

/// 파이썬은 `%s` 로 `None` 을 "None" 이라 적는다. 여기서도 같은 자리(속성 생략이 아닌 곳)에서만
/// 쓰이며, 실제 모델에서는 항상 값이 있다.
fn opt_str(v: Option<i64>) -> String {
    match v {
        Some(v) => v.to_string(),
        None => "None".to_string(),
    }
}

fn emit_notepr(n: &Value, tag: &str, place_table: &[&'static str]) -> String {
    let mut out = format!("<hp:{tag}>");
    out.push_str(&format!(
        "<hp:autoNumFormat type=\"{}\" userChar=\"{}\" prefixChar=\"{}\" \
 suffixChar=\"{}\" supscript=\"{}\"/>",
        enum_raw(&E_NUMFORMAT, geti(n, "at", 0)),
        esc_attr(gets(n, "au")),
        esc_attr(gets(n, "ap")),
        esc_attr(gets(n, "ac")),
        b01(getb(n, "as"))
    ));
    out.push_str(&format!(
        "<hp:noteLine length=\"{}\" type=\"{}\" width=\"{}\" color=\"{}\"/>",
        geti(n, "ll", -1),
        enum_raw(&E_LINETYPE, geti(n, "lt", 1)),
        enum_raw(&E_LINEWIDTH, geti(n, "lw", 0)),
        color(geti(n, "lc", 0))
    ));
    out.push_str(&format!(
        "<hp:noteSpacing betweenNotes=\"{}\" belowLine=\"{}\" aboveLine=\"{}\"/>",
        geti(n, "st", 0),
        geti(n, "sb", 0),
        geti(n, "sa", 0)
    ));
    out.push_str(&format!(
        "<hp:numbering type=\"{}\" newNum=\"{}\"/>",
        enum_raw(&E_NOTENUM, geti(n, "nt", 0)),
        geti(n, "nn", 1)
    ));
    out.push_str(&format!(
        "<hp:placement place=\"{}\" beneathText=\"{}\"/>",
        enum_raw(place_table, geti(n, "pp", 0)),
        b01(getb(n, "pb"))
    ));
    out.push_str(&format!("</hp:{tag}>"));
    out
}

fn emit_colpr(o: &Value) -> String {
    format!(
        "<hp:ctrl><hp:colPr id=\"\" type=\"{}\" layout=\"{}\" colCount=\"{}\" \
 sameSz=\"{}\" sameGap=\"{}\"/></hp:ctrl>",
        enum_raw(&E_COLTYPE, geti(o, "ty", 0)),
        enum_raw(&E_COLLAYOUT, geti(o, "la", 0)),
        geti(o, "co", 1),
        b01(getb(o, "ss")),
        b01(getb(o, "sg"))
    )
}

fn emit_pagenum(o: &Value) -> String {
    let pn = sub(o, "pn");
    format!(
        "<hp:ctrl><hp:pageNum pos=\"{}\" formatType=\"{}\" sideChar=\"{}\"/></hp:ctrl>",
        enum_raw(&E_PAGENUMPOS, geti(pn, "po", 0)),
        enum_raw(&E_NUMFORMAT, geti(pn, "ft", 0)),
        esc_attr(gets(pn, "sc"))
    )
}

// ---------------------------------------------------------------- 개체 공통

fn emit_sz(o: &Value) -> String {
    format!(
        "<hp:sz width=\"{}\" widthRelTo=\"{}\" height=\"{}\" heightRelTo=\"{}\" \
 protect=\"{}\"/>",
        geti(o, "swi", 0),
        enum_raw(&E_WREL, geti(o, "swr", 4)),
        geti(o, "she", 0),
        enum_raw(&E_HREL, geti(o, "shr", 2)),
        b01(getb(o, "spr"))
    )
}

fn emit_pos(o: &Value) -> String {
    format!(
        "<hp:pos treatAsChar=\"{}\" affectLSpacing=\"{}\" flowWithText=\"{}\" \
 allowOverlap=\"{}\" holdAnchorAndSO=\"{}\" vertRelTo=\"{}\" horzRelTo=\"{}\" \
 vertAlign=\"{}\" horzAlign=\"{}\" vertOffset=\"{}\" horzOffset=\"{}\"/>",
        b01(getb(o, "pta")),
        b01(getb(o, "pal")),
        b01(getb(o, "pfw")),
        b01(getb(o, "pao")),
        b01(getb(o, "pha")),
        enum_raw(&E_VRELTO, geti(o, "pvr", 2)),
        enum_raw(&E_HRELTO, geti(o, "phr", 3)),
        enum_raw(&E_VALIGN, geti(o, "pva", 0)),
        enum_raw(&E_HALIGN, geti(o, "ph1", 0)),
        geti(o, "pvo", 0),
        geti(o, "ph2", 0)
    )
}

fn emit_outmargin(o: &Value) -> String {
    format!(
        "<hp:outMargin left=\"{}\" right=\"{}\" top=\"{}\" bottom=\"{}\"/>",
        geti(o, "ole", 0),
        geti(o, "ori", 0),
        geti(o, "oto", 0),
        geti(o, "obo", 0)
    )
}

fn emit_shapecomment(o: &Value) -> String {
    let sc = gets(o, "sc");
    if sc.is_empty() {
        return String::new();
    }
    // JSON 은 CRLF, HWPX 는 LF (사양서 확정)
    let sc = sc.replace("\r\n", "\n").replace('\r', "\n");
    format!("<hp:shapeComment>{}</hp:shapeComment>", esc_text(&sc))
}

/// `ps = {na, pa:[{na, ty, va}]}` → `hp:parameterset`/`hp:listParam`/`hp:stringParam`.
fn emit_paramset(o: &Value) -> String {
    let Some(ps) = o.get("ps").filter(|v| is_truthy_obj(v)) else {
        return String::new();
    };
    let pa = getarr(ps, "pa");
    let mut out = format!(
        "<hp:parameterset cnt=\"{}\" name=\"{}\">",
        pa.len(),
        geti(ps, "na", 0)
    );
    for it in pa {
        out.push_str(&emit_param(it));
    }
    out.push_str("</hp:parameterset>");
    out
}

fn emit_param(it: &Value) -> String {
    let ty = geti(it, "ty", -1);
    let va = it.get("va");
    if ty == 32768 {
        if let Some(inner_obj) = va.filter(|v| v.is_object()) {
            // 중첩 세트
            let inner = getarr(inner_obj, "pa");
            let name = if inner_obj.get("na").is_some() {
                geti(inner_obj, "na", 0)
            } else {
                geti(it, "na", 0)
            };
            let mut out = format!("<hp:listParam cnt=\"{}\" name=\"{}\">", inner.len(), name);
            for s in inner {
                out.push_str(&emit_param(s));
            }
            out.push_str("</hp:listParam>");
            return out;
        }
    }
    if ty == 1 {
        return format!(
            "<hp:stringParam name=\"{}\">{}</hp:stringParam>",
            geti(it, "na", 0),
            esc_text(va.and_then(Value::as_str).unwrap_or(""))
        );
    }
    format!(
        "<hp:integerParam name=\"{}\" value=\"{}\"/>",
        geti(it, "na", 0),
        pyfmt(va)
    )
}

/// `hp:tbl` / `hp:pic` / `hp:rect` 공통 앞머리 속성.
fn obj_common_attrs(o: &Value, extra: &[(&str, Option<String>)]) -> String {
    let mut v: Vec<(&str, Option<String>)> = vec![
        ("id", av(u32v(geti(o, "id", 0)))),
        ("zOrder", av(geti(o, "zo", 0))),
        (
            "numberingType",
            av(enum_raw(&E_NUMBERING, geti(o, "nt", 0))),
        ),
        ("textWrap", av(enum_raw(&E_TEXTWRAP, geti(o, "tw", 1)))),
        ("textFlow", av(enum_raw(&E_TEXTFLOW, geti(o, "tf", 0)))),
        ("lock", av(b01(getb(o, "lo")))),
        ("dropcapstyle", av("None")),
    ];
    v.extend_from_slice(extra);
    attrs(&v)
}

// ---------------------------------------------------------------- 표

fn emit_tbl(m: &Model, ids: &mut Ids, o: &Value) -> Result<String, String> {
    let a = obj_common_attrs(
        o,
        &[
            ("pageBreak", av(enum_raw(&E_TBLBREAK, geti(o, "pb", 2)))),
            ("repeatHeader", av(b01(getb(o, "rh")))),
            ("rowCnt", av(geti(o, "rc", 0))),
            ("colCnt", av(geti(o, "cco", 0))),
            ("cellSpacing", av(geti(o, "cs", 0))),
            (
                "borderFillIDRef",
                borderfill_ref(ids, gets(o, "bf")).map(|v| v.to_string()),
            ),
            ("noAdjust", av(b01(getb(o, "na")))),
        ],
    );
    let mut out = format!("<hp:tbl{a}>");
    out.push_str(&emit_sz(o));
    out.push_str(&emit_pos(o));
    out.push_str(&emit_outmargin(o));
    out.push_str(&format!(
        "<hp:inMargin left=\"{}\" right=\"{}\" top=\"{}\" bottom=\"{}\"/>",
        geti(o, "ile", 0),
        geti(o, "iri", 0),
        geti(o, "ito", 0),
        geti(o, "ibo", 0)
    ));
    if getb(o, "cl") {
        out.push_str("<hp:cellzoneList/>"); // 표본 없음 — 빈 목록만 방어적으로
    }
    for row in getarr(o, "tr") {
        out.push_str("<hp:tr>");
        for cell in row.as_array().map_or(&[][..], |v| &v[..]) {
            out.push_str(&emit_tc(m, ids, cell)?);
        }
        out.push_str("</hp:tr>");
    }
    out.push_str(&emit_shapecomment(o));
    out.push_str("</hp:tbl>");
    Ok(out)
}

/// `tr[][].ps = {na:539, pa:[{na:16384, ty:1, va:"셀이름"}]}` → `hp:tc/@name`.
fn cell_name(cell: &Value) -> String {
    let Some(ps) = cell.get("ps").filter(|v| is_truthy_obj(v)) else {
        return String::new();
    };
    for it in getarr(ps, "pa") {
        if geti(it, "na", 0) == 16384 && geti(it, "ty", 0) == 1 {
            return it
                .get("va")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
        }
    }
    String::new()
}

fn emit_tc(m: &Model, ids: &mut Ids, cell: &Value) -> Result<String, String> {
    let head = m.table("sl").get(gets(cell, "so")).unwrap_or(nullv());
    let tc = sub(head, "tc");
    let a = attrs(&[
        ("name", av(cell_name(cell))),
        ("header", av(b01(getb(tc, "he")))),
        ("hasMargin", av(b01(getb(tc, "hm")))),
        ("protect", av(b01(getb(tc, "pr")))),
        ("editable", av(b01(getb(tc, "ed")))),
        ("dirty", av(b01(getb(tc, "di")))),
        (
            "borderFillIDRef",
            borderfill_ref(ids, gets(tc, "bf")).map(|v| v.to_string()),
        ),
    ]);
    let mut out = format!("<hp:tc{a}>");
    out.push_str(&emit_sublist(m, ids, head)?);
    out.push_str(&format!(
        "<hp:cellAddr colAddr=\"{}\" rowAddr=\"{}\"/>",
        geti(tc, "ac", 0),
        geti(tc, "ar", 0)
    ));
    out.push_str(&format!(
        "<hp:cellSpan colSpan=\"{}\" rowSpan=\"{}\"/>",
        geti(tc, "sc", 1),
        geti(tc, "sr", 1)
    ));
    out.push_str(&format!(
        "<hp:cellSz width=\"{}\" height=\"{}\"/>",
        geti(tc, "sw", 0),
        geti(tc, "sh", 0)
    ));
    out.push_str(&format!(
        "<hp:cellMargin left=\"{}\" right=\"{}\" top=\"{}\" bottom=\"{}\"/>",
        geti(tc, "ml", 0),
        geti(tc, "mr", 0),
        geti(tc, "mt", 0),
        geti(tc, "mb", 0)
    ));
    out.push_str("</hp:tc>");
    Ok(out)
}

/// 표 칸·도형 글상자의 `hp:subList` (문단 포함).
fn emit_sublist(m: &Model, ids: &mut Ids, head: &Value) -> Result<String, String> {
    emit_sublist_inner(m, ids, head, false)
}

/// `emit_sublist` 본체. `use_head_size` 면 `textWidth`/`textHeight` 를 머리 `tw`/`th` 에서 읽는다
/// (머리말은 한컴이 42520/4252 를 적는다. 표 칸·각주는 0 이라 끈다).
fn emit_sublist_inner(
    m: &Model,
    ids: &mut Ids,
    head: &Value,
    use_head_size: bool,
) -> Result<String, String> {
    // JSON 은 객체, HWPX 는 그 JSON 문자열을 속성에 이스케이프해 넣는다
    let metatag = getobj(head, "mt")
        .filter(|mt| !mt.is_empty())
        .and_then(|mt| serde_json::to_string(&Value::Object(mt.clone())).ok());
    let a = attrs(&[
        ("id", av("")),
        (
            "textDirection",
            av(enum_raw(&E_TEXTDIR, geti(head, "td", 0))),
        ),
        ("lineWrap", av(enum_raw(&E_LINEWRAP, geti(head, "lw", 0)))),
        ("vertAlign", av(enum_raw(&E_VALIGN, geti(head, "va", 0)))),
        (
            "linkListIDRef",
            av(non_empty(gets(head, "ll")).unwrap_or("0")),
        ),
        (
            "linkListNextIDRef",
            av(non_empty(gets(head, "ln")).unwrap_or("0")),
        ),
        (
            "textWidth",
            av(if use_head_size {
                geti(head, "tw", 0)
            } else {
                0
            }),
        ),
        (
            "textHeight",
            av(if use_head_size {
                geti(head, "th", 0)
            } else {
                0
            }),
        ),
        ("hasTextRef", av(0)),
        ("hasNumRef", av(0)),
        ("metatag", metatag),
    ]);
    let mut out = format!("<hp:subList{a}>");
    let sl = m.table("sl");
    for pid in m.sublist_paragraph_ids(gets(head, "hp")) {
        if let Some(p) = sl.get(&pid) {
            out.push_str(&emit_paragraph(m, ids, p)?);
        }
    }
    out.push_str("</hp:subList>");
    Ok(out)
}

fn non_empty(s: &str) -> Option<&str> {
    if s.is_empty() {
        None
    } else {
        Some(s)
    }
}

// ---------------------------------------------------------------- 그리기 개체

fn emit_gso(m: &Model, ids: &mut Ids, o: &Value) -> Result<String, String> {
    let rc = sub(o, "rc");
    if geti(rc, "ci", 0) == RC_REC {
        emit_rect(m, ids, o, rc)
    } else {
        Ok(emit_pic(m, ids, o, rc))
    }
}

fn emit_shape_head(
    o: &Value,
    rc: &Value,
    tag: &str,
    last_attr: &[(&str, Option<String>)],
) -> String {
    let mut extra: Vec<(&str, Option<String>)> = vec![
        ("href", av(gets(rc, "hr"))),
        ("groupLevel", av(geti(rc, "gl", 0))),
        ("instid", av(u32v(geti(rc, "ii", 0)))),
    ];
    extra.extend_from_slice(last_attr);
    let a = obj_common_attrs(o, &extra);
    let mut out = format!("<hp:{tag}{a}>");
    // JSON 은 부호 있는 int32, HWPX 는 부호 없는 uint32
    out.push_str(&format!(
        "<hp:offset x=\"{}\" y=\"{}\"/>",
        u32v(geti(rc, "ox", 0)),
        u32v(geti(rc, "oy", 0))
    ));
    out.push_str(&format!(
        "<hp:orgSz width=\"{}\" height=\"{}\"/>",
        geti(rc, "ow", 0),
        geti(rc, "oh", 0)
    ));
    out.push_str(&format!(
        "<hp:curSz width=\"{}\" height=\"{}\"/>",
        geti(rc, "cw", 0),
        geti(rc, "ch", 0)
    ));
    out.push_str(&format!(
        "<hp:flip horizontal=\"{}\" vertical=\"{}\"/>",
        b01(getb(rc, "fh")),
        b01(getb(rc, "fv"))
    ));
    out.push_str(&format!(
        "<hp:rotationInfo angle=\"{}\" centerX=\"{}\" centerY=\"{}\" rotateimage=\"{}\"/>",
        geti(rc, "ra", 0),
        geti(rc, "rcx", 0),
        geti(rc, "rcy", 0),
        b01(getb(rc, "ri"))
    ));
    out.push_str(&emit_rendering(sub(rc, "in")));
    out
}

fn mat(tag: &str, m: &Value) -> String {
    format!(
        "<hc:{} e1=\"{}\" e2=\"{}\" e3=\"{}\" e4=\"{}\" e5=\"{}\" e6=\"{}\"/>",
        tag,
        num(m.get("e1")),
        num(m.get("e2")),
        num(m.get("e3")),
        num(m.get("e4")),
        num(m.get("e5")),
        num(m.get("e6"))
    )
}

fn emit_rendering(inf: &Value) -> String {
    let mut out = String::from("<hp:renderingInfo>");
    out.push_str(&mat("transMatrix", sub(inf, "tm")));
    for step in getarr(inf, "re") {
        out.push_str(&mat("scaMatrix", sub(step, "sm")));
        out.push_str(&mat("rotMatrix", sub(step, "ro")));
    }
    out.push_str("</hp:renderingInfo>");
    out
}

fn emit_pic(m: &Model, ids: &mut Ids, o: &Value, rc: &Value) -> String {
    let mut out = emit_shape_head(o, rc, "pic", &[("reverse", av(b01(getb(rc, "rc"))))]);
    let img = sub(rc, "img");
    out.push_str(&format!(
        "<hc:img binaryItemIDRef=\"{}\" bright=\"{}\" contrast=\"{}\" \
 effect=\"{}\" alpha=\"{}\"/>",
        bin_ref(m, ids, gets(img, "bi")),
        geti(img, "br", 0),
        geti(img, "co", 0),
        enum_raw(&E_IMGEFFECT, geti(img, "ef", 0)),
        geti(img, "al", 0)
    ));
    out.push_str("<hp:imgRect>");
    for i in 0..4 {
        out.push_str(&format!(
            "<hc:pt{} x=\"{}\" y=\"{}\"/>",
            i,
            geti(rc, &format!("ix{i}"), 0),
            geti(rc, &format!("iy{i}"), 0)
        ));
    }
    out.push_str("</hp:imgRect>");
    out.push_str(&format!(
        "<hp:imgClip left=\"{}\" right=\"{}\" top=\"{}\" bottom=\"{}\"/>",
        geti(rc, "il", 0),
        geti(rc, "ir", 0),
        geti(rc, "it", 0),
        geti(rc, "ib", 0)
    ));
    out.push_str(&format!(
        "<hp:inMargin left=\"{}\" right=\"{}\" top=\"{}\" bottom=\"{}\"/>",
        geti(rc, "ml", 0),
        geti(rc, "mr", 0),
        geti(rc, "mt", 0),
        geti(rc, "mb", 0)
    ));
    out.push_str(&format!(
        "<hp:imgDim dimwidth=\"{}\" dimheight=\"{}\"/>",
        geti(rc, "iw", 0),
        geti(rc, "ih", 0)
    ));
    // 효과(ef)는 표본이 전부 빈 객체라 채워진 형태가 미확정 — 항상 빈 요소로 낸다.
    out.push_str("<hp:effects/>");
    out.push_str(&emit_sz(o));
    out.push_str(&emit_pos(o));
    out.push_str(&emit_outmargin(o));
    out.push_str(&emit_shapecomment(o));
    out.push_str(&emit_paramset(o));
    out.push_str("</hp:pic>");
    out
}

fn emit_rect(m: &Model, ids: &mut Ids, o: &Value, rc: &Value) -> Result<String, String> {
    let mut out = emit_shape_head(o, rc, "rect", &[("ratio", av(geti(rc, "rra", 0)))]);
    let ls = sub(rc, "ls");
    out.push_str(&format!(
        "<hp:lineShape color=\"{}\" width=\"{}\" style=\"{}\" endCap=\"{}\" \
 headStyle=\"{}\" tailStyle=\"{}\" headfill=\"{}\" tailfill=\"{}\" \
 headSz=\"{}\" tailSz=\"{}\" outlineStyle=\"{}\" alpha=\"{}\"/>",
        color(geti(ls, "co", 0)),
        geti(ls, "wi", 0),
        enum_raw(&E_LINETYPE, geti(ls, "st", 0)),
        enum_raw(&E_ENDCAP, geti(ls, "ec", 0)),
        enum_raw(&E_ARROW, geti(ls, "hs", 0)),
        enum_raw(&E_ARROW, geti(ls, "ts", 0)),
        b01(getb(ls, "he")),
        b01(getb(ls, "ta")),
        enum_raw(&E_ARROWSZ, geti(ls, "h1", 0)),
        enum_raw(&E_ARROWSZ, geti(ls, "t1", 0)),
        enum_raw(&E_OUTLINE, geti(ls, "os", 0)),
        geti(ls, "al", 0)
    ));
    let wb = sub(rc, "fb").get("wb").filter(|v| is_truthy_obj(v));
    if let Some(wb) = wb {
        out.push_str(&format!(
            "<hc:fillBrush><hc:winBrush faceColor=\"{}\" hatchColor=\"{}\" \
 alpha=\"{}\"/></hc:fillBrush>",
            color(geti(wb, "fc", 0)),
            color(geti(wb, "hc", 0)),
            geti(wb, "al", 0)
        ));
    }
    let sh = sub(rc, "sh");
    if getb(rc, "sh") {
        out.push_str(&format!(
            "<hp:shadow type=\"{}\" color=\"{}\" offsetX=\"{}\" offsetY=\"{}\" alpha=\"{}\"/>",
            enum_raw(&E_SHADOW, geti(sh, "ty", 0)),
            color(geti(sh, "co", 0)),
            geti(sh, "ox", 0),
            geti(sh, "oy", 0),
            geti(sh, "al", 0)
        ));
    }
    let so = gets(rc, "so");
    if let Some(head) = m.table("sl").get(so).filter(|_| !so.is_empty()) {
        let dt = sub(head, "dt");
        // dt.lw 는 클립보드가 -1(미설정)로 버린다 → 소유 컨트롤의 swi 로 복원(사양서 확정)
        let mut lw = geti(dt, "lw", -1);
        if lw < 0 {
            lw = geti(o, "swi", 0);
        }
        out.push_str(&format!(
            "<hp:drawText lastWidth=\"{}\" name=\"\" editable=\"{}\">",
            lw,
            b01(getb(dt, "ed"))
        ));
        out.push_str(&emit_sublist(m, ids, head)?);
        out.push_str(&format!(
            "<hp:textMargin left=\"{}\" right=\"{}\" top=\"{}\" bottom=\"{}\"/>",
            geti(dt, "ml", 0),
            geti(dt, "mr", 0),
            geti(dt, "mt", 0),
            geti(dt, "mb", 0)
        ));
        out.push_str("</hp:drawText>");
    }
    for i in 0..4 {
        out.push_str(&format!(
            "<hc:pt{} x=\"{}\" y=\"{}\"/>",
            i,
            geti(rc, &format!("x{i}"), 0),
            geti(rc, &format!("y{i}"), 0)
        ));
    }
    out.push_str(&emit_sz(o));
    out.push_str(&emit_pos(o));
    out.push_str(&emit_outmargin(o));
    out.push_str(&emit_shapecomment(o));
    out.push_str(&emit_paramset(o));
    out.push_str("</hp:rect>");
    Ok(out)
}

// ---------------------------------------------------------------- 문단·run

/// `{cc, ci, co}` 제어문자 → 그 자리에 인라인 중첩되는 HWPX 요소.
fn emit_control(m: &Model, ids: &mut Ids, ch: &Value) -> Result<String, String> {
    let control_id = gets(ch, "co");
    let Some(o) = m.table("cs").get(control_id) else {
        return Err(format!("지원하지 않는 hwpjson control 참조: {control_id}"));
    };
    // 필드 끝: 한/글 2020 은 ci=`	clk` 로, 다른 판(11.0.0.8808 등)은 시작과 같은 ci=`%clk` 로 적는다.
    // 어느 쪽이든 `cc=4` 이고 `fo` 로 시작을 가리키므로 ci 보다 먼저 이것으로 가른다.
    if is_field_end(ch, o) {
        return emit_field_end(m, o);
    }
    match geti(ch, "ci", 0) {
        CI_SECD => Ok(emit_secpr(m, ids, o)), // ctrl 래핑 없음(사양서 반증 확정)
        CI_COLD => Ok(emit_colpr(o)),         // ctrl 래핑 있음
        CI_PGNP => Ok(emit_pagenum(o)),       // ctrl 래핑 있음
        CI_TBL => emit_tbl(m, ids, o),
        CI_GSO => emit_gso(m, ids, o),
        CI_CLK => Ok(emit_clickhere_begin(o)),
        CI_MEMO => emit_memo_begin(m, ids, o),
        CI_FIELD_END => emit_field_end(m, o),
        CI_FN => emit_note(m, ids, o, "footNote", "fn"),
        CI_EN => emit_note(m, ids, o, "endNote", "en"),
        CI_ATNO => Ok(emit_autonum(o)),
        CI_HEAD => emit_header_footer(m, ids, o, "header", "he"),
        CI_FOOT => emit_header_footer(m, ids, o, "footer", "fo"),
        CI_EQED => Ok(emit_equation(o)), // ctrl 래핑 없음
        CI_BOKM => Ok(emit_bookmark(o)),
        CI_TCPS => Ok(emit_compose(ids, o)), // ctrl 래핑 없음
        CI_PGHD => Ok(emit_pagehiding(o)),
        ci => Err(format!(
            "지원하지 않는 hwpjson control 종류: ci={ci}, co={control_id}"
        )),
    }
}

/// 각주·미주 → `<hp:ctrl><hp:footNote|endNote number suffixChar instId><hp:subList>…`.
/// 번호·꾸밈 문자는 안 문단의 자동 번호(`atno`)에서 읽는다(없으면 한컴 기본 번호 1, 닫는 문자 `)`=41).
fn emit_note(m: &Model, ids: &mut Ids, o: &Value, tag: &str, key: &str) -> Result<String, String> {
    let sl = m.table("sl");
    let head = sl.get(gets(sub(o, key), "so")).unwrap_or(nullv());
    let an = m
        .sublist_paragraph_ids(gets(head, "hp"))
        .first()
        .and_then(|pid| sl.get(pid))
        .and_then(|p| {
            getarr(p, "ru")
                .iter()
                .flat_map(|r| getarr(r, "ch"))
                .filter(|c| geti(c, "cc", 0) == 18)
                .find_map(|c| m.table("cs").get(gets(c, "co")).and_then(|a| a.get("an")))
        });
    let first_code = |s: &str| s.chars().next().map(|c| c as u32);
    let (num, suffix, prefix) = match an {
        Some(a) => (
            geti(a, "nu", 1),
            first_code(gets(a, "ac")).unwrap_or(0),
            first_code(gets(a, "ap")),
        ),
        None => (1, 41, None),
    };
    let a = attrs(&[
        ("number", av(num)),
        ("suffixChar", av(suffix)),
        ("prefixChar", prefix.map(|p| p.to_string())),
        ("instId", av(ids.next_inst_id())),
    ]);
    let body = emit_sublist(m, ids, head)?;
    Ok(format!("<hp:ctrl><hp:{tag}{a}>{body}</hp:{tag}></hp:ctrl>"))
}

/// 자동 번호 → `<hp:ctrl><hp:autoNum num numType><hp:autoNumFormat …/></hp:autoNum></hp:ctrl>`.
fn emit_autonum(o: &Value) -> String {
    let an = sub(o, "an");
    let fmt = match geti(an, "at", 0) {
        18 => "USER_CHAR".to_string(),
        v => enum_raw(&E_AUTONUM_FMT, v),
    };
    format!(
        "<hp:ctrl><hp:autoNum num=\"{}\" numType=\"{}\">\
         <hp:autoNumFormat type=\"{}\" userChar=\"{}\" prefixChar=\"{}\" suffixChar=\"{}\" \
         supscript=\"{}\"/></hp:autoNum></hp:ctrl>",
        geti(an, "nu", 1),
        enum_raw(&E_AUTONUM_TYPE, geti(an, "nt", 0)),
        fmt,
        esc_attr(gets(an, "au")),
        esc_attr(gets(an, "ap")),
        esc_attr(gets(an, "ac")),
        b01(getb(an, "as"))
    )
}

/// 머리말·꼬리말은 같은 서브 리스트 구조를 갖는다. 한/글 2020 실측
/// 꼬리말 양쪽·짝수·홀수 표본의 `fo` 객체가 `ap`, `id`, `so`를 제공한다(#9172).
fn emit_header_footer(
    m: &Model,
    ids: &mut Ids,
    o: &Value,
    tag: &str,
    key: &str,
) -> Result<String, String> {
    let data = sub(o, key);
    let head = m.table("sl").get(gets(data, "so")).unwrap_or(nullv());
    let body = emit_sublist_inner(m, ids, head, true)?;
    Ok(format!(
        "<hp:ctrl><hp:{tag} id=\"{}\" applyPageType=\"{}\">{body}</hp:{tag}></hp:ctrl>",
        geti(data, "id", 0),
        enum_raw(&E_APPLYPAGE, geti(data, "ap", 0))
    ))
}

/// 수식 → `<hp:equation …>`(표처럼 `hp:ctrl` 로 감싸지 않는다). 미리보기 그림(`eq.pi`)은 안 쓴다.
fn emit_equation(o: &Value) -> String {
    let eq = sub(o, "eq");
    let a = obj_common_attrs(
        o,
        &[
            ("version", av(gets(eq, "ve"))),
            ("baseLine", av(geti(eq, "bl", 85))),
            ("textColor", av(color(geti(eq, "tc", 0)))),
            ("baseUnit", av(geti(eq, "bu", 1000))),
            ("lineMode", av(if getb(eq, "lm") { "LINE" } else { "CHAR" })),
            ("font", av(gets(eq, "fn"))),
        ],
    );
    let script = gets(eq, "sc");
    let script = if script.is_empty() {
        "<hp:script/>".to_string()
    } else {
        format!("<hp:script>{}</hp:script>", esc_text(script))
    };
    format!(
        "<hp:equation{a}>{}{}{}{}{script}</hp:equation>",
        emit_sz(o),
        emit_pos(o),
        emit_outmargin(o),
        emit_shapecomment(o)
    )
}

/// 책갈피 → `<hp:ctrl><hp:bookmark name/></hp:ctrl>` (이름 = `ps.pa` 첫 항목의 문자열 값).
fn emit_bookmark(o: &Value) -> String {
    let name = getarr(sub(o, "ps"), "pa")
        .first()
        .map(|p| gets(p, "va"))
        .unwrap_or("");
    format!(
        "<hp:ctrl><hp:bookmark name=\"{}\"/></hp:ctrl>",
        esc_attr(name)
    )
}

/// 글자 겹치기 → `<hp:compose …><hp:charPr prIDRef/>…</hp:compose>`(`hp:ctrl` 로 감싸지 않는다).
fn emit_compose(ids: &mut Ids, o: &Value) -> String {
    let co = sub(o, "co");
    let mut out = format!(
        "<hp:compose circleType=\"{}\" charSz=\"{}\" composeType=\"{}\" charPrCnt=\"{}\" \
         composeText=\"{}\">",
        enum_raw(&E_CIRCLETYPE, geti(co, "c1", 0)),
        geti(co, "cs", 0),
        enum_raw(&E_COMPOSETYPE, geti(co, "c2", 0)),
        geti(co, "pc", 0),
        esc_attr(gets(co, "c3"))
    );
    for item in getarr(co, "cp") {
        // 빈 값 = 지정 안 함 → 한컴은 4294967295
        let r = charpr_ref(ids, gets(item, "pi")).unwrap_or(4_294_967_295);
        out.push_str(&format!("<hp:charPr prIDRef=\"{r}\"/>"));
    }
    out.push_str("</hp:compose>");
    out
}

/// 감추기 → `<hp:ctrl><hp:pageHiding hideHeader … hidePageNum/></hp:ctrl>`.
fn emit_pagehiding(o: &Value) -> String {
    let ph = sub(o, "ph");
    format!(
        "<hp:ctrl><hp:pageHiding hideHeader=\"{}\" hideFooter=\"{}\" hideMasterPage=\"{}\" \
         hideBorder=\"{}\" hideFill=\"{}\" hidePageNum=\"{}\"/></hp:ctrl>",
        b01(getb(ph, "hh")),
        b01(getb(ph, "hf")),
        b01(getb(ph, "hm")),
        b01(getb(ph, "hb")),
        b01(getb(ph, "hi")),
        b01(getb(ph, "hp"))
    )
}

/// 누름틀 시작(`%clk`) → `<hp:fieldBegin type="CLICK_HERE">`.
///
/// 개체 `{cc:3, ci, ps:{pa:[{na:16384, va:이름}]}, fb:{id, fi, ed, di, pa:{pr, co}}}` 에서
/// 이름·편집 가능·수정됨·속성(Prop)·명령(Command)을 옮긴다. 명령 문자열
/// (`Clickhere:set:N:Direction:wstring:L:안내문 HelpState:wstring:L:도움말`)의 항목은
/// 한컴 HWPX 처럼 `stringParam` 으로도 풀어 둔다.
fn emit_clickhere_begin(o: &Value) -> String {
    let fb = sub(o, "fb");
    let fpa = sub(fb, "pa");
    let name = getarr(sub(o, "ps"), "pa")
        .iter()
        .find(|p| geti(p, "na", 0) == PS_FIELD_NAME)
        .map(|p| gets(p, "va"))
        .unwrap_or("");
    let command = gets(fpa, "co");
    let items = parse_field_command(command);
    let mut params = format!(
        "<hp:integerParam name=\"Prop\">{}</hp:integerParam>\
         <hp:stringParam name=\"Command\">{}</hp:stringParam>",
        geti(fpa, "pr", 0),
        esc_text(command)
    );
    for (k, v) in &items {
        params.push_str(&format!(
            "<hp:stringParam name=\"{}\">{}</hp:stringParam>",
            esc_attr(k),
            esc_text(v)
        ));
    }
    format!(
        "<hp:ctrl><hp:fieldBegin id=\"{}\" type=\"CLICK_HERE\" name=\"{}\" editable=\"{}\" \
         dirty=\"{}\" zorder=\"-1\" fieldid=\"{}\"><hp:parameters cnt=\"{}\" name=\"\">{}\
         </hp:parameters></hp:fieldBegin></hp:ctrl>",
        u32v(geti(fb, "id", 0)),
        esc_attr(name),
        b01(getb(fb, "ed")),
        b01(getb(fb, "di")),
        u32v(geti(fb, "fi", CI_CLK)),
        2 + items.len(),
        params
    )
}

/// 메모의 실제 본문과 원본 FILETIME 명령을 필드 시작에 함께 싣는다.
fn emit_memo_begin(m: &Model, ids: &mut Ids, o: &Value) -> Result<String, String> {
    use crate::model::control::{Field, FieldType};

    let fb = sub(o, "fb");
    let field = Field {
        field_type: FieldType::Memo,
        command: gets(sub(fb, "pa"), "co").to_owned(),
        ..Field::default()
    };
    let parameters = crate::serializer::hwpx::field::generated_memo_parameters(&field)
        .ok_or_else(|| "지원하지 않는 hwpjson 메모 명령".to_string())?;
    let head = m
        .table("sl")
        .get(gets(fb, "so"))
        .ok_or_else(|| "hwpjson 메모 본문 참조가 없습니다".to_string())?;
    let body = emit_sublist(m, ids, head)?;
    Ok(format!(
        "<hp:ctrl><hp:fieldBegin id=\"{}\" type=\"MEMO\" name=\"\" editable=\"{}\" dirty=\"{}\" zorder=\"{}\" fieldid=\"{}\">{parameters}{body}</hp:fieldBegin></hp:ctrl>",
        u32v(geti(fb, "id", 0)),
        b01(getb(fb, "ed")),
        b01(getb(fb, "di")),
        geti(fb, "zo", 0),
        u32v(geti(fb, "fi", CI_MEMO)),
    ))
}

/// 필드 명령 `종류:set:길이:이름:wstring:글자수:값 이름:…` 의 `(이름, 값)` 들.
/// 값 길이는 글자 수(UTF-16 아님, 한/글 2020 클립보드 실측: `wstring:7:TGT_DPT`). 틀리면 거기서 멈춘다.
fn parse_field_command(command: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let chars: Vec<char> = command.chars().collect();
    // 머리 `종류:set:길이:` 건너뛰기
    let mut i = 0usize;
    let mut colons = 0;
    while i < chars.len() && colons < 3 {
        if chars[i] == ':' {
            colons += 1;
        }
        i += 1;
    }
    if colons < 3 {
        return out;
    }
    loop {
        while i < chars.len() && chars[i] == ' ' {
            i += 1;
        }
        let read_to_colon = |i: &mut usize| -> Option<String> {
            let start = *i;
            while *i < chars.len() && chars[*i] != ':' {
                *i += 1;
            }
            if *i >= chars.len() {
                return None;
            }
            let s: String = chars[start..*i].iter().collect();
            *i += 1;
            Some(s)
        };
        let Some(key) = read_to_colon(&mut i) else {
            break;
        };
        let Some(_ty) = read_to_colon(&mut i) else {
            break;
        };
        let Some(len) = read_to_colon(&mut i).and_then(|s| s.parse::<usize>().ok()) else {
            break;
        };
        if key.is_empty() || i + len > chars.len() {
            break;
        }
        out.push((key, chars[i..i + len].iter().collect()));
        i += len;
    }
    out
}

/// 필드 끝 → `<hp:fieldEnd>`. `fo` 가 가리키는 시작 개체의 `fb.id`·`fb.fi` 를 잇는다.
/// 본문 제어문자 `ch`(와 그 `cs` 항목 `o`)가 필드 끝인지.
fn is_field_end(ch: &Value, o: &Value) -> bool {
    let ci = geti(ch, "ci", 0);
    ci == CI_FIELD_END || (geti(ch, "cc", 0) == 4 && !gets(o, "fo").is_empty())
}

fn emit_field_end(m: &Model, o: &Value) -> Result<String, String> {
    let begin = m
        .table("cs")
        .get(gets(o, "fo"))
        .ok_or_else(|| format!("필드 끝이 가리키는 시작이 없습니다: {}", gets(o, "fo")))?;
    if !matches!(geti(begin, "ci", 0), CI_CLK | CI_MEMO) {
        return Err(format!(
            "지원하지 않는 hwpjson 필드 끝(시작 ci={})",
            geti(begin, "ci", 0)
        ));
    }
    let fb = sub(begin, "fb");
    Ok(format!(
        "<hp:ctrl><hp:fieldEnd beginIDRef=\"{}\" fieldid=\"{}\"/></hp:ctrl>",
        u32v(geti(fb, "id", 0)),
        u32v(geti(fb, "fi", CI_CLK))
    ))
}

/// 원본은 구역정의 run 과 그 뒤 내용을 분리해 적는다.
///
/// `cc=2`(secd/cold) 뒤에 다른 내용이 이어지면 run 을 둘로 나눈다
/// (원본 첫 문단: run1=[secPr, ctrl/colPr], run2=[ctrl/pageNum, t]).
fn split_run(ch: &[Value]) -> Vec<&[Value]> {
    let mut last2: i64 = -1;
    for (i, c) in ch.iter().enumerate() {
        if geti(c, "cc", 0) == 2 {
            last2 = i as i64;
        }
    }
    if last2 >= 0 && (last2 as usize) < ch.len().saturating_sub(1) {
        let cut = last2 as usize + 1;
        return vec![&ch[..cut], &ch[cut..]];
    }
    vec![ch]
}

/// 글자 안 탭(`{cc:9, wi, le, ty}` — 제어 표 참조 없이 바로 적힌다)을 HWPX `<hp:tab>` 으로.
fn emit_inline_tab(c: &Value) -> Option<String> {
    if geti(c, "cc", 0) != CC_TAB || c.get("co").is_some() {
        return None;
    }
    Some(format!(
        "<hp:t><hp:tab width=\"{}\" leader=\"{}\" type=\"{}\"/></hp:t>",
        geti(c, "wi", 0),
        geti(c, "le", 0),
        geti(c, "ty", 1)
    ))
}

fn emit_run(m: &Model, ids: &mut Ids, cp_objid: &str, ch: &[Value]) -> Result<String, String> {
    let cid = charpr_ref(ids, cp_objid);
    let has_obj = ch.iter().any(|c| c.get("t").is_none());
    let mut body = String::new();
    for c in ch {
        if let Some(t) = c.get("t").and_then(Value::as_str) {
            // 개체 없는 run 의 빈 텍스트는 원본이 <hp:run …/> 로만 적는다
            if t.is_empty() && !has_obj {
                continue;
            }
            if t.is_empty() {
                body.push_str("<hp:t/>");
            } else {
                body.push_str(&format!("<hp:t>{}</hp:t>", esc_text(t)));
            }
        } else if let Some(tab) = emit_inline_tab(c) {
            body.push_str(&tab);
        } else {
            body.push_str(&emit_control(m, ids, c)?);
        }
    }
    // 🔴 정본은 참조가 없어도 속성을 생략하지 않는다(빈 run 도 charPrIDRef 를 달고 나간다).
    let cid = opt_str(cid);
    if body.is_empty() {
        Ok(format!("<hp:run charPrIDRef=\"{cid}\"/>"))
    } else {
        Ok(format!("<hp:run charPrIDRef=\"{cid}\">{body}</hp:run>"))
    }
}

fn emit_paragraph(m: &Model, ids: &mut Ids, p: &Value) -> Result<String, String> {
    let bf = geti(p, "bf", 0);
    let sec_break = bf & 1; // 구역 나누기 — HWPX 는 구조로 표현, 속성은 전부 0
    let a = attrs(&[
        ("id", av(u32v(geti(p, "id", 0)))),
        (
            "paraPrIDRef",
            parapr_ref(ids, gets(p, "pp")).map(|v| v.to_string()),
        ),
        (
            "styleIDRef",
            style_ref(ids, gets(p, "si")).map(|v| v.to_string()),
        ),
        (
            "pageBreak",
            av(if sec_break != 0 { 0 } else { (bf >> 2) & 1 }),
        ),
        (
            "columnBreak",
            av(if sec_break != 0 { 0 } else { (bf >> 1) & 1 }),
        ),
        ("merged", av(if sec_break != 0 { 0 } else { (bf >> 3) & 1 })),
    ]);
    let mut out = format!("<hp:p{a}>");
    for run in getarr(p, "ru") {
        let ch = getarr(run, "ch");
        let cp = gets(run, "cp").to_string();
        for part in split_run(ch) {
            out.push_str(&emit_run(m, ids, &cp, part)?);
        }
    }
    // hp:linesegarray 는 레이아웃 캐시이며 클립보드 모델에 값이 없다 → 생략
    // (한글이 열 때 다시 계산한다)
    out.push_str("</hp:p>");
    Ok(out)
}

// ---------------------------------------------------------------- 공개 API

/// `<hs:sec …> … </hs:sec>` 전체를 문자열로 만든다.
pub fn emit_section(m: &Model, ids: &mut Ids) -> Result<String, String> {
    let mut out = String::from(SEC_OPEN);
    let ro = m.table("ro");
    for pid in m.body_paragraph_ids() {
        if let Some(p) = ro.get(&pid) {
            out.push_str(&emit_paragraph(m, ids, p)?);
        }
    }
    out.push_str("</hs:sec>");
    Ok(out)
}

/// XML 선언 + 본문.
pub fn emit_section_file(m: &Model, ids: &mut Ids) -> Result<String, String> {
    let mut s = String::from(SEC_XML_DECL);
    s.push_str(&emit_section(m, ids)?);
    Ok(s)
}
