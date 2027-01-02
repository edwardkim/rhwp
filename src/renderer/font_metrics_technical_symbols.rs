// scripts/extract_verified_symbol_metrics.py의 SFNT cmap/hmtx 직접 추출.
// U+2300..U+23FF. 메트릭 결측과 실제 cmap 결측을 구분하며 기존 폭은 덮어쓰지 않는다.
// face: Haansoft Batang; key: Haansoft Batang; SHA-256: 35f84328500fc2c3ee0b148aa75de0ed384bf9eee8dee9148c01b0a11a27fe05; program em: 1024; DB em: 1024.
static VERIFIED_TECHNICAL_0_WIDTHS: [u16; 256] = [
    1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024,
    1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024,
    1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024,
    1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024,
    1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024,
    1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024,
    1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024,
    1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024,
    1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024,
    1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024,
    1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024,
    1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024,
    1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 1024, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
];
static VERIFIED_TECHNICAL_0_PRESENT: [bool; 256] = [
    true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true,
    true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true,
    true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true,
    true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true,
    true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true,
    true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true,
    true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true,
    true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true,
    true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true,
    true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true,
    true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true,
    true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true,
    true, true, true, true, true, true, true, true, true, true, true, true, true, true, true,
    false, false, false, false, false, false, false, false, false, false, false, false, false,
    false, false, false, false, false, false, false, false, false, false, false, false, false,
    false, false, false, false, false, false, false, false, false, false, false, false, false,
    false, false, false, false, false, false, false, false, false, false,
];
// face: 휴먼명조; key: HumanMyeongJo; SHA-256: d033df71fa41de48905407f7d39aca74ebd9ae87298c5420513acaa187fbefc6; program em: 512; DB em: 1024.
static VERIFIED_TECHNICAL_1_WIDTHS: [u16; 256] = [
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1024, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0,
];
static VERIFIED_TECHNICAL_1_PRESENT: [bool; 256] = [
    false, false, false, false, false, false, false, false, false, false, false, false, false,
    false, false, false, false, false, true, false, false, false, false, false, false, false,
    false, false, false, false, false, false, false, false, false, false, false, false, false,
    false, false, false, false, false, false, false, false, false, false, false, false, false,
    false, false, false, false, false, false, false, false, false, false, false, false, false,
    false, false, false, false, false, false, false, false, false, false, false, false, false,
    false, false, false, false, false, false, false, false, false, false, false, false, false,
    false, false, false, false, false, false, false, false, false, false, false, false, false,
    false, false, false, false, false, false, false, false, false, false, false, false, false,
    false, false, false, false, false, false, false, false, false, false, false, false, false,
    false, false, false, false, false, false, false, false, false, false, false, false, false,
    false, false, false, false, false, false, false, false, false, false, false, false, false,
    false, false, false, false, false, false, false, false, false, false, false, false, false,
    false, false, false, false, false, false, false, false, false, false, false, false, false,
    false, false, false, false, false, false, false, false, false, false, false, false, false,
    false, false, false, false, false, false, false, false, false, false, false, false, false,
    false, false, false, false, false, false, false, false, false, false, false, false, false,
    false, false, false, false, false, false, false, false, false, false, false, false, false,
    false, false, false, false, false, false, false, false, false, false, false, false, false,
    false, false, false, false, false, false, false, false, false,
];

fn verified_technical_symbol_entry(metric: &FontMetric, ch: char) -> Option<(bool, u16)> {
    // 자영업 생태계 보고서 69쪽의 한컴 2020 Print는 맑은 고딕의
    // 결측 U+30FB를 함초롬돋움(970/1000em)으로 공급한다.
    match (metric.name, metric.em_size, metric.bold, metric.italic, ch) {
        ("Malgun Gothic", 2048, false, false, '\u{30FB}' | '\u{22C5}') => {
            return Some((false, 0));
        }
        ("HCR Dotum", 1000, false, false, '\u{30FB}' | '\u{22C5}') => {
            return Some((true, 970));
        }
        _ => {}
    }
    // gulim.ttc(05a38ff2…)의 GulimChe cmap/hmtx. 한글 2024 Print에서도
    // 10pt의 ┌─┬ 원점 간격은 약 10pt다. 이중선은 같은 글꼴에서 반각이며
    // cmap에 없는 나머지 선 문자는 기존 대체 글꼴 판정을 유지한다.
    if (metric.name, metric.em_size, metric.bold, metric.italic) == ("GulimChe", 1024, false, false)
    {
        match ch {
            '\u{2500}'..='\u{2503}' | '\u{250C}'..='\u{254B}' => return Some((true, 1024)),
            '\u{2550}'..='\u{256C}' => return Some((true, 512)),
            _ => {}
        }
    }
    // 교육혁신선도지역 보도자료 8쪽 한컴 2020 Print의 HCRDotum-Bold에서
    // U+2981의 전진은 보통 굵기와 같은 970/1000em이다.
    if (metric.name, metric.em_size, metric.bold, metric.italic, ch)
        == ("HCR Dotum", 1000, true, false, '⦁')
    {
        return Some((true, 970));
    }
    // HANDotum.ttf(1d043790…)의 hmtx와 76076 독립 Print의 화살표 전진이다.
    if (metric.name, metric.em_size, metric.bold, metric.italic, ch)
        == ("HCR Dotum", 1000, false, false, '\u{21B3}')
    {
        return Some((true, 970));
    }
    // 같은 HBATANG 35f84328…의 Arrows 전체 cmap/hmtx: 112개 모두
    // 1024/1024em이다. 독립 편람 Print의 결측 화살표도 이 프로그램을 쓴다.
    // 기존 DB의 미수집 구간만 보충하며 다른 face·굵기·기울임은 추정하지 않는다.
    if (0x2190..=0x21FF).contains(&(ch as u32))
        && (metric.name, metric.em_size, metric.bold, metric.italic)
            == ("Haansoft Batang", 1024, false, false)
    {
        return Some((true, 1024));
    }
    // 독립 한컴 2020 Print의 Batang 프로그램: U+25A1 전진은 911/1024em이다.
    // 기존 DB가 수집하지 않은 기하 기호를 전각 추정으로 바꾸지 않는다.
    // 근거: 2599643_port_call_form-2020.pdf의 xref 12, glyph 15, hmtx.
    if (metric.name, metric.em_size, metric.bold, metric.italic, ch)
        == ("Batang", 1024, false, false, '\u{25A1}')
    {
        return Some((true, 911));
    }
    // HACCP 시설 컨설팅 보고서 14쪽 독립 한컴 2020 Print 의 Haansoft Batang CID 글꼴은
    // U+220E 를 1024/1024em 으로 전진한다(11pt 에서 11.03pt).
    if (metric.name, metric.em_size, metric.bold, metric.italic, ch)
        == ("Haansoft Batang", 1024, false, false, '\u{220E}')
    {
        return Some((true, 1024));
    }
    // 위 HBATANG.TTF 의 U+02B9 전진은 293/1024em 이다. 성북구 재활용 계획 156쪽의 한컴 2020 Print
    // 에서 11pt 글자가 자간 6·8·12·17%마다 4.48·4.64·4.64·4.96px 전진한다.
    if (metric.name, metric.em_size, metric.bold, metric.italic, ch)
        == ("Haansoft Batang", 1024, false, false, '\u{02B9}')
    {
        return Some((true, 293));
    }
    // HBATANG.TTF 35f84328…의 U+2981 hmtx는 1024/1024em이다. 36300012 4쪽의 독립 한컴
    // 2020 Print에서도 14pt 글머리 뒤의 글자가 18.56px 뒤에서 시작한다.
    if (metric.name, metric.em_size, metric.bold, metric.italic, ch)
        == ("Haansoft Batang", 1024, false, false, '\u{2981}')
    {
        return Some((true, 1024));
    }
    // 위 HBATANG.TTF 1.21의 cmap과 hmtx에서 U+2500..U+257F 128자 모두 1024/1024em.
    // 한컴 Print의 U+2502도 9pt에서 9pt 전진한다. HNC 반각 괘선은 이 범위 밖이다.
    // 기존 U+257A는 화학 원본 Print의 Haansoft Batang(xref 28, glyph 6)으로도 확인했다.
    if (metric.name, metric.em_size, metric.bold, metric.italic)
        == ("Haansoft Batang", 1024, false, false)
        && ('\u{2500}'..='\u{257F}').contains(&ch)
    {
        return Some((true, 1024));
    }
    if !(0x2300..=0x23FF).contains(&(ch as u32)) {
        return None;
    }
    // HANBatang.ttf / HCR Batang (SHA-256 0dbeb7b129fcec63f8d6b7f1d3b5bb991c1d599e725286518ccc598de643f014).
    // extract_verified_symbol_metrics.py로 대조한 cmap에서 U+2300..U+23E7은
    // hmtx 전진이 모두 970/1000 em이고 U+23E8..U+23FF는 없다.
    if (metric.name, metric.em_size, metric.bold, metric.italic)
        == ("HCR Batang", 1000, false, false)
    {
        return Some(if ch <= '\u{23E7}' {
            (true, 970)
        } else {
            (false, 0)
        });
    }
    let (present, widths) = match (metric.name, metric.em_size, metric.bold, metric.italic) {
        ("Haansoft Batang", 1024, false, false) => {
            (&VERIFIED_TECHNICAL_0_PRESENT, &VERIFIED_TECHNICAL_0_WIDTHS)
        }
        ("HumanMyeongJo", 1024, false, false) => {
            (&VERIFIED_TECHNICAL_1_PRESENT, &VERIFIED_TECHNICAL_1_WIDTHS)
        }
        _ => return None,
    };
    let index = (ch as u32 - 0x2300) as usize;
    Some((present[index], widths[index]))
}

/// MT.TTF(d1050921…ff44)의 Unicode cmap에는 공백을 제외한 ASCII가 없다.
/// HBATANG.TTF(bef63718…4068)는 그 전 범위를 제공하며 독립 Print는 같은 공급자를 쓴다.
/// 12쪽의 U+2024도 HBATANG에서 178/1024em이며, 두 위치에서 인쇄 전진을 확인했다.
fn mbatang_print_missing_glyph(ch: char) -> bool {
    ch.is_ascii_graphic() || matches!(ch, '·' | '․' | '◦' | '「' | '」')
}

pub(crate) fn verified_program_has_glyph(metric: &FontMetric, ch: char) -> Option<bool> {
    // 독립 한컴 Print의 Arial 한글 대체는 원문이 선언한 함초롬돋움이다.
    // Arial 네 가지 TTF face에는 현대 한글 음절이 없고 HANDotum.ttf와
    // HANDotumB.ttf는 U+AC00..U+D7A3 모두를 970/1000em으로 직접 공급한다.
    // 실제 프로그램에서 확인한 범위만 선언 체인의 glyph별 공급 판단에 쓴다.
    if ('가'..='힣').contains(&ch) {
        match (metric.name, metric.em_size, metric.italic) {
            ("Arial", 2048, _) => return Some(false),
            ("HCR Dotum", 1000, false) => return Some(true),
            _ => {}
        }
    }
    // gulim.ttc 4b9ac63e…226 제2 face의 cmap에 quotesinglbase가 있다.
    if (metric.name, metric.em_size, metric.bold, metric.italic, ch)
        == ("Dotum", 1024, false, false, '\u{201A}')
    {
        return Some(true);
    }
    if mbatang_print_missing_glyph(ch) && !metric.bold && !metric.italic {
        match (metric.name, metric.em_size) {
            ("MBatang", 1000) => return Some(false),
            ("Haansoft Batang", 1024) => return Some(true),
            _ => {}
        }
    }
    // batang.TTC 0ea38ac5… 및 84b0ba79…의 BatangChe regular cmap 결측이다.
    // 독립 Print는 같은 선언 체인의 Haansoft Batang으로 U+257A를 그린다.
    // 실제 제공 프로그램의 hit와 명시적 HFT 계약은 호출자의 우선순위를 유지한다.
    if (metric.name, metric.em_size, metric.bold, metric.italic, ch)
        == ("BatangChe", 1024, false, false, '\u{257A}')
    {
        return Some(false);
    }
    // malgun.ttf 7a183cf1…192f / malgunbd.ttf e8cbc0b2…9082의 실제 cmap에는
    // U+2981이 없다. 설치한 다른 맑은 고딕 TTF 3종도 같은 결측이다.
    // 독립 시행령 Print는 HCRDotum의 동일 윤곽·970/1000em을 사용한다.
    // 공급자는 기존 선언 체인이 고르며 다른 글자·기울임의 결측은 추정하지 않는다.
    if ch == '\u{2981}'
        && metric.name == "Malgun Gothic"
        && metric.em_size == 2048
        && !metric.italic
    {
        return Some(false);
    }
    // H2MJSM.TTF f78f5388…925b 제0 face의 cmap에도 U+2981이 없다. 독립 한컴 2020
    // Print(36300012 4쪽)는 HBATANG 글리프로 찍고 1em 뒤에서 다음 글자를 시작한다.
    if ch == '\u{2981}'
        && (metric.name, metric.em_size, metric.bold, metric.italic)
            == ("HYSinMyeongJo-Medium", 1024, false, false)
    {
        return Some(false);
    }
    // batang.ttc 51d9a8d4…c9d8 제0 face(Batang)의 cmap에도 U+2981이 없다. 공급자는 문서
    // #635 3쪽의 독립 한컴 2020 Print(Haansoft Batang, 1em)로 확인했다.
    if ch == '\u{2981}'
        && (metric.name, metric.em_size, metric.bold, metric.italic)
            == ("Batang", 1024, false, false)
    {
        return Some(false);
    }
    // H2HDRM.TTF e50c7200…f831, HYWULM.TTF b6e5c595…, HYWULB.TTF c48939f1… 의 cmap 에도
    // U+2981 이 없다. 독립 한컴 2020 Print(문서 #783 23·33쪽)는 HBATANG 글리프로 찍고
    // 1em 뒤에서 다음 글자를 시작한다.
    if ch == '\u{2981}'
        && metric.em_size == 1024
        && !metric.bold
        && !metric.italic
        && matches!(metric.name, "HYHeadLine-Medium" | "HYwulM" | "HYwulB")
    {
        return Some(false);
    }
    // 같은 등록 프로그램의 cmap 결측이다. 폭 표에 없다는 사실만으로
    // 결측을 추정하지 않으며, 다른 weight/style 프로그램에는 적용하지 않는다.
    // U+2027도 같은 원 프로그램에서 결측이고 Haansoft Batang이 공급한다.
    // 설치 프로그램 HMKMM d033df71/HBATANG bef63718의 cmap으로 확인했으며,
    // 자연 전진은 기존 메트릭의 178/1024em이며, 독립 Print의 다음 글자 원점으로 대조했다.
    if matches!(ch, '\u{2024}' | '\u{2027}') {
        match (metric.name, metric.em_size, metric.bold, metric.italic) {
            // arial.ttf SHA-256 b23742143bae95dfaf50d8d530e798c7863336b254b899024b0b12b09c93abfd.
            // 실제 regular 프로그램의 cmap 결측이며 다른 Arial face에는 적용하지 않는다.
            ("Arial", 2048, false, false) => return Some(false),
            // NanumMyeongjo.ttf a21faae8…9f25의 Regular cmap 결측. 광주 서식의
            // 독립 2020 Print에서는 이 글자만 한컴바탕이 공급한다.
            ("NanumMyeongjo", 1024, false, false) if ch == '\u{2024}' => return Some(false),
            // 나눔고딕 Regular·Bold cmap 의 결측이다. U+2024 의 공급자는 문서 #812 36쪽 Print 로 확인했다.
            ("NanumGothic", 1000, _, false) if ch == '\u{2024}' => return Some(false),
            // malgun.ttf 7a183cf1…192f regular의 실제 cmap 결측.
            ("Malgun Gothic", 2048, _, false) if ch == '\u{2024}' => return Some(false),
            ("HumanMyeongJo", 1024, false, false) => return Some(false),
            // H2HDRM.TTF e50c7200521c3ea59840e5dd42e79708905a74a607f2300ed862fe2491caf831:
            // 원 프로그램 cmap의 확인된 결측이다. 폭 표의 미수집을 뜻하지 않는다.
            ("HYHeadLine-Medium", 1024, false, false) if ch == '\u{2024}' => return Some(false),
            // H2GTRM.TTF 0b18f81f9d46… regular cmap 의 확인된 결측이다. U+2024 만 해소한다.
            ("HYGothic-Medium", 1024, false, false) if ch == '\u{2024}' => return Some(false),
            // H2MJRE.TTF 2fda1cc69297… regular cmap 의 확인된 결측이다. U+2024 만 해소한다.
            ("HYMyeongJo-Extra", 1024, false, false) if ch == '\u{2024}' => return Some(false),
            // H2GPRM.TTF 5d44c3bf2ab8… regular cmap 의 확인된 결측이다. U+2024 만 해소한다.
            ("HYGraphic-Medium", 1024, false, false) if ch == '\u{2024}' => return Some(false),
            // [#8419] batang.ttc 51d9a8d4205239c865e24b6eb7e6e6dbacfd59c3e2c46f623db0af45e169c9d8:
            // Batang regular cmap에 U+2024·U+2027이 모두 없다. 후자의 공급자도
            // 화학 원본 27쪽의 독립 Print xref28·glyph7(178/1024em)로 확인했다.
            ("Batang", 1024, false, false) => return Some(false),
            // 같은 batang.ttc 의 Gungsuh regular cmap 결측. 공급자는 독립 Print 로
            // 확인한 U+2024 만 해소한다.
            ("Gungsuh", 1024, false, false) if ch == '\u{2024}' => return Some(false),
            // batang.TTC의 BatangChe에는 U+2024와 U+2027이 모두 없으며
            // 독립 한컴 Print의 실제 공급자는 Haansoft Batang이다.
            ("BatangChe", 1024, false, false) => return Some(false),
            // H2GTRE.TTF ca822120…5c234의 실제 cmap 결측이다.
            // 독립 Print에서 HBATANG 공급을 확인한 U+2027만 해소한다.
            ("HYGothic-Extra", 1024, false, false) if ch == '\u{2027}' => return Some(false),
            // gulim.TTC ed750275…776c의 GulimChe regular cmap 결측.
            // 독립2020 Print에서 공급자를 확인한 U+2024만 해소한다.
            ("GulimChe", 1024, false, false) if ch == '\u{2024}' => return Some(false),
            // H2MJSM.TTF/gulim.TTC의 실제 cmap 결측. 서로 다른 기호
            // 슬롯을 교차한 Print에서 각각 HBATANG/HDOTUM 공급도 확인했다.
            ("HYSinMyeongJo-Medium" | "Gulim", 1024, false, false) => return Some(false),
            // [#8619] gulim.ttc 05a38ff214ee932c6147a4e697b494040fd68ce654795f10f723c01d7bb8ee12:
            // Dotum regular cmap에 U+2024·U+2027이 모두 없지만 공급자는 U+2024만
            // 독립 Print로 확인했다. U+2027의 기존 처리는 바꾸지 않는다.
            ("Dotum", 1024, false, false) if ch == '\u{2024}' => return Some(false),
            // 새굴림 871b6190… regular cmap 의 결측이다. 문서 #268 7쪽 Print 로 U+2024 의
            // 공급자만 확인했다.
            ("New Gulim", 1024, false, false) if ch == '\u{2024}' => return Some(false),
            ("Haansoft Batang", 1024, false, false) => return Some(true),
            ("Haansoft Dotum", 1024, false, false) => return Some(true),
            _ => {}
        }
    }
    verified_technical_symbol_entry(metric, ch).map(|(present, _)| present)
}

fn verified_technical_symbol_width(metric: &FontMetric, ch: char) -> Option<u16> {
    let (present, width) = verified_technical_symbol_entry(metric, ch)?;
    (present && width > 0).then_some(width)
}

// HFT 보정이 섞인 기존 표와 별개인 원 프로그램의 실제 hmtx.
// 문서의 유형이 미상이어도 독립 Print와 원 프로그램에서 확인한 부분 glyph다.
// 호출자가 명시적 HFT 슬롯은 제외하며 전체 메트릭 표의 신뢰도를 승격하지 않는다.
pub(crate) fn verified_non_hft_glyph_width(metric: &FontMetric, ch: char) -> Option<u16> {
    match (metric.name, metric.em_size, metric.bold, metric.italic, ch) {
        // 두 gulim TTC의 Dotum face에서 H18543의 hmtx는 384/1024다.
        ("Dotum", 1024, false, false, '\u{25AA}') => Some(384),
        // gulim.ttc(05a38ff2) 제0 face Gulim 의 같은 H18543 도 384/1024다. #10066 통계청
        // 고용동향 44·45쪽 한컴 2020 Print 에서 "  ▪ " 묶음이 공백 3개(각 0.5em)와 합쳐
        // 약 1.875em 전진해 원 프로그램 전진 0.375em 와 일치한다(전각 1.0em 이면 2.5em).
        ("Gulim", 1024, false, false, '\u{25AA}') => Some(384),
        // GulimChe의 같은 글리프는 반각이다. #9239 한컴 Print에서
        // 네모 뒤 공백의 원점도 한글 전각 전진의 절반만큼 이동한다.
        ("GulimChe", 1024, false, false, '\u{25AA}') => Some(512),
        // 바탕의 같은 네모 글머리도 384/1024다. HACCP 시설 컨설팅 보고서 13쪽 한컴 2020
        // Print(Batang 임베드, 11pt): "▪ 영업장" 의 네모 폭 4.14pt(0.376em), 뒤 공백 0.5em.
        ("Batang", 1024, false, false, '\u{25AA}') => Some(384),
        // 바탕의 흰 원 글머리는 좁은 문자다. 한컴 2020 Print에서 장평 94%·
        // 자간 -7%인 12pt 원과 뒤 음절의 원점 차이가 바탕 원본 전진과 일치한다.
        ("Batang", 1024, false, false, '\u{25E6}') => Some(384),
        // Gulim.ttf(6ff0f495)와 gulim.ttc(4b9ac63e 제0 face)의 같은 전진폭.
        // 예산 교육자료 18쪽 한컴 Print도 원부터 다음 공백까지 약 0.38em 전진한다.
        ("Gulim", 1024, false, false, '\u{25E6}') => Some(384),
        // [#8480] gulim.ttc(05a38ff2) 제3 face DotumChe의 openbullet은 반각이다.
        // 한컴 Print 107쪽 10pt의 원·공백·첫 한글 원점은 250.6, 257.3, 264.0px(96dpi).
        ("DotumChe", 1024, false, false, '\u{25E6}') => Some(512),
        _ => None,
    }
}

pub(crate) fn verified_program_glyph_width(metric: &FontMetric, ch: char) -> Option<u16> {
    if let Some(width) = verified_non_hft_glyph_width(metric, ch) {
        return Some(width);
    }
    match (
        metric.name,
        metric.em_size,
        metric.bold,
        metric.italic,
        ch as u32,
    ) {
        // HMKMG.TTF SHA-256 9e43aaf13552cd66b6f73e5811be3c7858bdb03d8d35dc7662c89bf2ea54b280.
        // cmap의 periodcentered gid12190과 hmtx512/unitsPerEm512를 직접 확인했다.
        // 80250 독립 Print p10의 같은 face·이웃 원점도 전각을 입증한다.
        ("휴먼고딕", 512, false, false, 183) => Some(512),
        // H2GTRM.TTF SHA-256 0b18f81f9d463f6c498853af3bdad577e9c881a5b59dc7ef4c43287588d696d5.
        // periodcentered/quoteleft/quoteright의 hmtx는 각각 1024/unitsPerEm1024다.
        // 실제 SVG 프로그램의 glyf/hmtx/cmap이 원 파일과 같고, 독립 개인정보 Print
        // 전 66쪽의 가운데점 29개·작은따옴표 8개도 1em이다. HFT 표에는 적용하지 않는다.
        ("HYGothic-Medium", 1024, false, false, 183 | 8216 | 8217) => Some(1024),
        ("Haansoft Batang", 1024, false, false, 183) => Some(341),
        ("Haansoft Batang", 1024, false, false, 8216) => Some(276),
        ("Haansoft Batang", 1024, false, false, 8217) => Some(276),
        ("Haansoft Batang", 1024, false, false, 8220) => Some(379),
        ("Haansoft Batang", 1024, false, false, 8221) => Some(379),
        ("Haansoft Batang", 1024, false, false, 8228) => Some(178),
        ("HumanMyeongJo", 1024, false, false, 183) => Some(1024),
        ("HumanMyeongJo", 1024, false, false, 8216) => Some(1024),
        ("HumanMyeongJo", 1024, false, false, 8217) => Some(1024),
        ("HumanMyeongJo", 1024, false, false, 8220) => Some(1024),
        ("HumanMyeongJo", 1024, false, false, 8221) => Some(1024),
        // 공식 H2GTRM.TTF: SHA 0b18f81f9d463f6c498853af3bdad577e9c881a5b59dc7ef4c43287588d696d5.
        // 원본 한컴 Print와 같은 periodcentered·곡선 따옴표의 실제 hmtx다.
        ("HYGothic-Medium", 1024, false, false, 8220 | 8221) => Some(1024),
        // H2hdrM의 한컴 2020·2024 PDF에 공통으로 실린 1024-em 프로그램의 hmtx.
        // 기존 폭 표와 다른, 두 프로그램에서 모두 확인된 글자만 보정한다.
        // KTX 목차의 마침표는 기존 폭에서 독립 인쇄의 첫 점 위치와 맞는다.
        ("HYHeadLine-Medium", 1024, false, false, 0x29) => Some(301),
        ("HYHeadLine-Medium", 1024, false, false, 0x2C) => Some(244),
        ("HYHeadLine-Medium", 1024, false, false, 0x2D) => Some(515),
        ("HYHeadLine-Medium", 1024, false, false, 0x3A) => Some(271),
        ("HYHeadLine-Medium", 1024, false, false, 0x46) => Some(498),
        ("HYHeadLine-Medium", 1024, false, false, 0x49) => Some(297),
        ("HYHeadLine-Medium", 1024, false, false, 0x4E) => Some(629),
        ("HYHeadLine-Medium", 1024, false, false, 0x4F) => Some(636),
        ("HYHeadLine-Medium", 1024, false, false, 0x53) => Some(606),
        ("HYHeadLine-Medium", 1024, false, false, 0x54) => Some(532),
        ("HYHeadLine-Medium", 1024, false, false, 0x5B) => Some(331),
        ("HYHeadLine-Medium", 1024, false, false, 0x5D) => Some(330),
        _ => None,
    }
}
