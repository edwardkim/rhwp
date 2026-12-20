//! 관계형·고정형 검사. 표시 글꼴 치환 전후의 한글·공백 전진폭 및 원본 글꼴의 전진폭 표 해시.
//! 주석 갱신 2026-12-13T04:28:35+09:00. 직전 파일 커밋 2026-12-12T18:13:58+09:00 (0f3bc355bda6347e077c1d00eeaa45d69fe0273b).
//! 측정 완료일(KST) Native 2026-12-12, fresh WASM 2026-12-12.
//! PDFium 96 DPI 인쇄 비교. 색상 경계 보정 전 2px 실루엣 raw (`silhouette_raw_match_percent`).
//! `yongin-culture-application-2026.hwpx`, 한컴 2024 Print 기준, 2024 호환.
//! 4쪽 Native 98.39002% / fresh WASM 98.48021%.
//! 전 4쪽 최저 Native 98.39002% / fresh WASM 98.48021%.
//! 근거 `mydocs/pr/assets/institution-089/metrics.json` 및 같은 폴더의 `native.tsv`, `wasm.tsv`, `images/yongin-culture-application-2026/`.
//! 시각 수치는 신청서의 결과다. 전진폭 표의 해시는 경기도 배포 TTF를 기준으로 한다.
//! 용인문화원 신청서 4쪽의 제목과 본문은 서로 다른 경기천년 원본 TTF를 선언한다.
//! 표시 글꼴과 독립적으로 원본의 한글 폭과 한컴의 반각 공백을 유지한다.
use rhwp::{
    renderer::{
        font_metrics_data::find_metric,
        layout::{EmbeddedTextMeasurer, TextMeasurer},
        style_resolver::resolve_styles,
        TextStyle,
    },
    DocumentCore,
};
use sha2::{Digest, Sha256};

#[test]
fn gyeonggi_source_hangul_and_half_space_survive_display_substitution() {
    let core = DocumentCore::from_bytes(include_bytes!(
        "../fixtures/institution-rendering/yongin-culture-application-2026.hwpx"
    ))
    .unwrap();
    let info = &core.document().doc_info;
    let styles = resolve_styles(info, 96.0);
    // 경기도 배포본 GyeonggiTitleB와 GyeonggiBatangR의 hmtx(1000 units/em).
    // 한컴은 '개'와 '인' 사이 일반 공백만 원본 TTF와 별도로 반각 처리한다.
    for (family, display, size, advances) in [
        ("경기천년제목 Bold", "GyeonggiTitleM", 2400, [890, 500, 850]),
        (
            "경기천년바탕 Regular",
            "GyeonggiBatangR",
            1000,
            [910, 500, 870],
        ),
    ] {
        let (_, resolved) = info
            .char_shapes
            .iter()
            .zip(&styles.char_styles)
            .find(|(shape, _)| {
                shape.base_size == size
                    && !shape.bold
                    && shape.spacings[0] == 0
                    && info.font_faces[0][usize::from(shape.font_ids[0])].name == family
            })
            .expect("신청서의 자간 0% 제목과 본문");
        let mut style = TextStyle {
            font_family: display.into(),
            metric_font_family: Some(family.into()),
            source_font_is_ttf: resolved.source_ttf_for_lang(0),
            font_size: resolved.font_size,
            ratio: resolved.ratio,
            ..Default::default()
        };
        let measure =
            |style: &TextStyle| EmbeddedTextMeasurer.compute_char_positions("개 인", style);
        let positions = measure(&style);
        assert_eq!(positions.len(), advances.len() + 1);
        for (pair, units) in positions.windows(2).zip(advances) {
            let expected = f64::from(units) * style.font_size / 1000.0;
            // 한컴 인쇄 장치의 한 눈금 이내에서 비교한다.
            assert!(
                (pair[1] - pair[0] - expected).abs() <= 96.0 / 1800.0,
                "{family}"
            );
        }
        style.font_family = family.into();
        style.metric_font_family = None;
        assert_eq!(positions, measure(&style), "{family}");
    }
}

// https://www.gg.go.kr/uploads/CONTENTS/site/gg/Gyeonggi_font_OTF_TTF_0602.zip
// 공식 TTF의 cmap으로 찾은 hmtx 폭을 아래 문자 순서대로 u16 LE로 직렬화한 SHA-256.
#[test]
fn gyeonggi_advances_match_uncompressed_source_hmtx() {
    // 원본 TTF에서 코드 순으로 직접 읽은 u16 LE 폭의 SHA-256.
    for (family, expected) in [
        (
            "경기천년바탕 Regular",
            [
                206, 97, 40, 90, 39, 33, 92, 235, 7, 12, 136, 89, 251, 129, 87, 242, 122, 197, 128,
                107, 101, 138, 169, 239, 195, 240, 229, 141, 126, 152, 239, 22,
            ],
        ),
        (
            "경기천년제목 Bold",
            [
                61, 1, 203, 142, 227, 39, 111, 233, 218, 35, 219, 3, 41, 39, 230, 1, 219, 35, 69,
                142, 80, 52, 125, 118, 224, 7, 207, 13, 227, 13, 10, 181,
            ],
        ),
    ] {
        let metric = find_metric(family, false, false).unwrap().metric;
        assert_eq!(metric.em_size, 1000);
        let mut hash = Sha256::new();
        for ch in ('가'..='힣').chain(' '..='~').chain(['·', '※']) {
            hash.update(metric.get_width(ch).unwrap().to_le_bytes());
        }
        assert_eq!(<[u8; 32]>::from(hash.finalize()), expected, "{family}");
    }
}
