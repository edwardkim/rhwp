//! 관계형. 그림 파일(WMF·EMF)의 돌린 글자 자르기, 부채꼴, 꺾은선 묶음을 합성 레코드로 검사한다.
//! 주석 갱신: 2026-12-30 23:08 KST (새 파일)
//! 측정: 합성 레코드에는 인쇄본이 없다. 같은 WMF 레코드가 든 공공 문서(전체 255쪽)를 2026-12-30에
//! 한/글 Print PDF와 96 DPI `silhouette_raw_match_percent`(색상 경계 보정 전 2px 실루엣)로
//! 비교했다. `Native / fresh WASM` 순서다.
//! - 부채꼴: 170쪽 100.00 / 100.00 (수정 전 Native 93.59), 18쪽 99.27 / 99.33 (99.24)
//! - 돌린 글자: 173쪽 99.97 / 99.96 (97.18), 168쪽 100.00 / 100.00 (97.96)
//!
//! 그 문서의 전쪽 최저는 이 레코드와 무관한 47쪽 43.47이고 수정 전과 같다. 증거는 #11190의 PR에 적었다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::wmf::converter::{SVGPlayer, WMFConverter};

fn record(out: &mut Vec<u8>, function: u16, words: &[i16]) {
    out.extend_from_slice(&(3 + words.len() as u32).to_le_bytes());
    out.extend_from_slice(&function.to_le_bytes());
    for word in words {
        out.extend_from_slice(&word.to_le_bytes());
    }
}

/// 창 1000×1000 안에 `body` 레코드를 그리는 WMF를 SVG로 바꾼다.
fn wmf_svg(objects: u16, body: impl FnOnce(&mut Vec<u8>)) -> String {
    let mut out = Vec::new();
    for word in [1u16, 9, 0x0300, 0, 0, objects, 0, 0, 0] {
        out.extend_from_slice(&word.to_le_bytes());
    }
    record(&mut out, 0x020B, &[0, 0]); // META_SETWINDOWORG
    record(&mut out, 0x020C, &[1000, 1000]); // META_SETWINDOWEXT
    body(&mut out);
    record(&mut out, 0, &[]);
    let svg = WMFConverter::new(&*out, SVGPlayer::new())
        .run()
        .expect("WMF 변환");
    String::from_utf8(svg).expect("SVG 글자")
}

#[test]
fn issue_11190_rotated_text_keeps_the_clip_in_device_space() {
    let svg = wmf_svg(1, |out| {
        // META_CREATEFONTINDIRECT: 높이 -40, 기울기 90도
        let mut font = vec![-40i16, 0, 900, 900, 400];
        font.extend([0i16; 20]);
        record(out, 0x02FB, &font);
        record(out, 0x012D, &[0]); // META_SELECTOBJECT
        record(out, 0x0416, &[900, 200, 100, 100]); // META_INTERSECTCLIPRECT 아래·오른쪽·위·왼쪽
                                                    // META_EXTTEXTOUT y=800 x=150 "ABCD"
        let text = [i16::from_le_bytes(*b"AB"), i16::from_le_bytes(*b"CD")];
        record(out, 0x0A32, &[800, 150, 4, 0, text[0], text[1]]);
    });
    let document = roxmltree::Document::parse(&svg).expect("SVG 구조");
    let text = document
        .descendants()
        .find(|node| node.has_tag_name("text"))
        .expect("돌린 글자");
    let turned = text
        .ancestors()
        .find(|node| {
            node.attribute("transform")
                .is_some_and(|value| value.contains("rotate"))
        })
        .expect("회전을 건 요소");
    // 회전한 요소에 클립을 함께 걸면 클립 영역도 돌아가 글자가 잘린다.
    assert!(turned.attribute("clip-path").is_none(), "{svg}");
    assert!(
        turned
            .ancestors()
            .skip(1)
            .any(|node| node.attribute("clip-path").is_some()
                && node.attribute("transform").is_none()),
        "클립은 돌지 않는 바깥 묶음에 있어야 한다: {svg}"
    );
}

/// 부채꼴 한 개를 그린 SVG의 경로 값들. 중심 (500, 500), 반지름 400.
fn pie(first: (i16, i16), second: (i16, i16)) -> (Vec<f64>, String) {
    let svg = wmf_svg(1, |out| {
        record(out, 0x02FC, &[0, 0x3322, 0x0011, 0]); // META_CREATEBRUSHINDIRECT 단색
        record(out, 0x012D, &[0]);
        record(
            out,
            0x081A, // META_PIE
            &[second.1, second.0, first.1, first.0, 900, 900, 100, 100],
        );
    });
    let document = roxmltree::Document::parse(&svg).expect("SVG 구조");
    assert!(
        !document
            .descendants()
            .any(|node| node.has_tag_name("ellipse")),
        "부채꼴 자리에 타원 전체를 칠하지 않는다: {svg}"
    );
    let path = document
        .descendants()
        .find(|node| node.has_tag_name("path"))
        .expect("부채꼴 경로");
    assert_ne!(path.attribute("fill"), Some("none"), "부채꼴은 채운다");
    let data = path.attribute("d").expect("경로").to_owned();
    let numbers = data
        .split(|c: char| c.is_ascii_alphabetic() || c.is_whitespace() || c == ',')
        .filter_map(|part| part.parse().ok())
        .collect();
    (numbers, data)
}

#[test]
fn issue_11190_pie_wedge_runs_counterclockwise_between_the_radials() {
    // 방사점은 타원 위의 점이 아니라 중심에서 본 방향이다. 오른쪽에서 위까지 4분의 1.
    let (quarter, data) = pie((990, 500), (500, 10));
    let ratio = (quarter[2] - quarter[0]) / 400.0; // 창 단위를 SVG 단위로 바꾸는 배율
    let close = |a: f64, b: f64| (a - b).abs() < 0.02 * 400.0 * ratio;
    assert!(ratio > 0.0, "{data}");
    // M 중심 L 시작점 A rx ry 0 큰호 방향 끝점 Z
    assert!(
        close(quarter[3], quarter[1]),
        "시작은 중심의 오른쪽: {data}"
    );
    assert_eq!(
        (quarter[7], quarter[8]),
        (0.0, 0.0),
        "작은 호, 반시계: {data}"
    );
    assert!(close(quarter[9], quarter[0]), "끝은 중심의 위: {data}");
    assert!(close(quarter[1] - quarter[10], 400.0 * ratio), "{data}");
    assert!(data.trim_end().ends_with('Z'), "{data}");

    // 두 방사점을 바꾸면 나머지 4분의 3이다.
    let (rest, data) = pie((500, 10), (990, 500));
    assert_eq!((rest[7], rest[8]), (1.0, 0.0), "큰 호, 반시계: {data}");
}

#[test]
fn issue_11190_emf_polyline_groups_stay_open_and_unfilled() {
    fn emf(kind: u32) -> String {
        let mut out = Vec::new();
        let mut push = |kind: u32, payload: &[u8]| {
            out.extend_from_slice(&kind.to_le_bytes());
            out.extend_from_slice(&(8 + payload.len() as u32).to_le_bytes());
            out.extend_from_slice(payload);
        };
        let mut header = vec![0u8; 80];
        for (at, value) in [(8usize, 100i32), (12, 100), (24, 2600), (28, 2600)] {
            header[at..at + 4].copy_from_slice(&value.to_le_bytes());
        }
        header[32..36].copy_from_slice(b" EMF");
        push(1, &header);
        // 꺾은선 두 개: (10,10)-(40,10), (10,50)-(40,50)-(40,80)
        let mut payload = vec![0u8; 16];
        for value in [2u32, 5, 2, 3] {
            payload.extend_from_slice(&value.to_le_bytes());
        }
        for value in [10i16, 10, 40, 10, 10, 50, 40, 50, 40, 80] {
            payload.extend_from_slice(&value.to_le_bytes());
        }
        push(kind, &payload);
        push(14, &[0; 12]);
        rhwp::emf::convert_to_svg(&out, (0.0, 0.0, 100.0, 100.0)).expect("EMF 변환")
    }
    let path = |svg: &str| {
        let start = svg.find("<path").expect("꺾은선 경로");
        svg[start..].split('>').next().unwrap().to_owned()
    };
    let open = path(&emf(0x5A)); // EMR_POLYPOLYLINE16
    assert_eq!(
        open.matches('M').count(),
        2,
        "두 꺾은선을 잇지 않는다: {open}"
    );
    assert_eq!(open.matches('L').count(), 3, "{open}");
    assert!(!open.contains('Z'), "꺾은선은 닫지 않는다: {open}");
    assert!(
        open.contains("fill=\"none\""),
        "꺾은선은 채우지 않는다: {open}"
    );
    // 배치가 같은 다각형 묶음은 닫는다.
    assert_eq!(path(&emf(0x5B)).matches('Z').count(), 2);
}
