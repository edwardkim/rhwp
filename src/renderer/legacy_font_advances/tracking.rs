//! 독립 한컴 인쇄에 근거한 원본 굵기 전진의 family 판정.

/// 선언과 실제 글리프 공급 프로그램 양쪽에서 확인해야 하는 원본 꾸밈 계약.
/// #8946의 변경하지 않은 한컴 Print /Widths·TJ 대조에서 세나루(12/20pt),
/// 강낭콩(20pt), 딸기(18pt)의 별도 굵기 전진을 확인했다. 연구용역보고서의
/// 신명 세고딕 11pt 도표 제목도 장평 95%·자간 -5%에서 굵기 전진을 유지한다.
/// #8481 한컴 2024 Print 347쪽의 태 가는 헤드라인T 굵은 제목은
/// 14pt·장평 93%에서 인접 한글 53곳의 전진 중앙값이 1.05069em이다.
/// #10325 한컴 2024 Print 위촉장의 신명 태명조 굵은 제목과 서명은
/// 각 음절에 약 0.05em의 추가 전진을 사용하고 공백 폭은 유지한다.
/// #10523 한컴 2020 Print 3쪽의 한양견명조 13pt 굵은 연구진 명단은
/// 장평 100%·자간 0%에서 인접 한글 전진이 약 1.05em이다.
/// #10515 교원능력평가 보고서 2쪽의 한양그래픽 15pt 굵은 목차에서도
/// 한컴 2020 Print의 인접 한글 원점 간격은 20.95~21.11px(약 1.05em)이다.
/// 문서 #879 한컴 2020 Print 1·3쪽의 양재 본목각M 24pt 굵은 제목은 장평 95%·
/// 자간 2%에서 인접 한글 원점 간격이 32.4~32.6px(1.05em 전진)이다.
/// 문서 #478 한컴 2020 Print 41·42쪽의 신명 궁서 20pt 굵은 제목은 자간 20%에서
/// 11·12음절의 전진이 음절마다 33.58px(1.05em × 1.2)이다.
/// 문서 #789 한컴 2020 Print 45쪽의 고딕 16pt 굵은 장 제목은 장평 95%·자간 -2%에서
/// 인접 한글 원점 간격이 20.8px((1.05-0.02)em×0.95)이다.
/// 문서 #641 한컴 2020 Print 76쪽의 양재 다운명조M 12pt 굵은 제목은
/// 인접 한글 원점 간격이 16.8px(1.05em)이다.
/// 문서 #676 한컴 2020 Print 1쪽의 신명 태그래픽 17pt 굵은 제목은
/// 인접 한글 원점 간격이 22.9px(약 1.01em, 자간 -4%)로 굵기 전진을 쓴다.
/// 문서 #557 한컴 2020 Print 326쪽의 신명 태고딕 10pt 굵은 `기 간`은 자간 -10%에서
/// 원점 간격이 18.56px((1.05+0.5)em×0.9)이고 보통 글자는 추가 전진이 없다.
/// HFT 유형이나 CFF 형식만으로 다른 프로그램에 이 계약을 확장하지 않는다.
pub fn is_verified_family(family: &str) -> bool {
    matches!(
        family.trim(),
        "신명 중고딕"
            | "Sinmyeong Junggothic"
            | "신명 세고딕"
            | "Sinmyeong Segothic"
            | "신명 태명조"
            | "Sinmyeong Taemyeongjo"
            | "신명 태그래픽"
            | "Sinmyeong Taegraphic"
            | "신명 태고딕"
            | "Sinmyeong Taegothic"
            | "신명 궁서"
            | "Sinmyeong Gungseo"
            | "#세나루"
            | "세나루"
            | "Senaru"
            | "고딕"
            | "강낭콩"
            | "Kidney bean"
            | "양재 다운명조M"
            | "YJ Daunmyeongjo M"
            | "딸기"
            | "Strawberry"
            | "태 가는 헤드라인T"
            | "Tae Headline T Narrow"
            | "한양견명조"
            | "HY Gyeonmyeongjo"
            | "한양그래픽"
            | "HY Graphic"
            | "양재 본목각M"
            | "YJ Bonmokgak M"
    )
}

pub fn has_verified_program_family(names: ttf_parser::name::Names<'_>) -> bool {
    names.into_iter().any(|name| {
        matches!(
            name.name_id,
            ttf_parser::name_id::FAMILY | ttf_parser::name_id::TYPOGRAPHIC_FAMILY
        ) && name
            .to_string()
            .is_some_and(|family| is_verified_family(&family))
    })
}
