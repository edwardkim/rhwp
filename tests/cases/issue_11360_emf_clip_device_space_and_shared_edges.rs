//! 검사 유형: 관계형·고정형. 합성 EMF·WMF의 자르기 좌표와 맞닿은 사각형의 경계(관계형), 실물 보고서의 전체 쪽수(고정형)를 본다.
//! 주석 갱신 2027-01-02 18:27 KST. 새 파일.
//!
//! 측정: 2027-01-02, 96 DPI, `silhouette_raw_match_percent`. 검증한 코드 `5c6ef9b5b9`.
//!
//! 원본: `samples/issue11360/244896-2010-customer-satisfaction-report.hwp`, 293쪽.
//! 기준: `pdf/issue11360/244896-2010-customer-satisfaction-report-2020.pdf`(한/글 2020 Print, 293쪽).
//!
//! | 쪽 | 수정 전 Native | Native | fresh WASM |
//! | --- | --- | --- | --- |
//! | 1 | 99.88% | 99.88% | 99.92% |
//! | 14 | 92.82% | 98.20% | 99.89% |
//! | 158 | 77.69% | 99.72% | 99.91% |
//! | 159 | 96.47% | 96.75% | 97.25% |
//!
//! 전쪽 최저는 Native 96.75%(159쪽), fresh WASM 97.25%(159쪽)이다.
//! 전쪽 TSV와 비교 그림은 `mydocs/pr/assets/issue_11360/`에 있다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::wmf::converter::{SVGPlayer, WMFConverter};
use roxmltree::{Document, Node};

const SAMPLE: &str = "samples/issue11360/244896-2010-customer-satisfaction-report.hwp";

fn emf_record(out: &mut Vec<u8>, kind: u32, payload: &[u8]) {
    out.extend_from_slice(&kind.to_le_bytes());
    out.extend_from_slice(&(8 + payload.len() as u32).to_le_bytes());
    out.extend_from_slice(payload);
}

fn ints(values: &[i32]) -> Vec<u8> {
    values.iter().flat_map(|v| v.to_le_bytes()).collect()
}

fn floats(values: &[f32]) -> Vec<u8> {
    values.iter().flat_map(|v| v.to_le_bytes()).collect()
}

/// 테두리 없는 사각형 `[왼쪽, 위, 오른쪽, 아래]`을 EMR_POLYGON16으로 채운다.
fn fill_rect(out: &mut Vec<u8>, [l, t, r, b]: [i16; 4]) {
    let mut payload = ints(&[0, 0, 0, 0, 5]);
    for (x, y) in [(l, t), (l, b), (r, b), (r, t), (l, t)] {
        payload.extend_from_slice(&x.to_le_bytes());
        payload.extend_from_slice(&y.to_le_bytes());
    }
    emf_record(out, 0x56, &payload);
}

fn emf_svg(body: impl FnOnce(&mut Vec<u8>)) -> String {
    let mut out = Vec::new();
    let mut header = vec![0u8; 80];
    header[..32].copy_from_slice(&ints(&[0, 0, 100, 100, 0, 0, 2500, 2500]));
    header[32..36].copy_from_slice(b" EMF");
    emf_record(&mut out, 1, &header);
    emf_record(&mut out, 0x25, &0x8000_0008u32.to_le_bytes()); // SelectObject NULL_PEN
    emf_record(&mut out, 0x27, &ints(&[1, 0, 0x0033_2211, 0])); // CreateBrushIndirect 단색
    emf_record(&mut out, 0x25, &ints(&[1]));
    body(&mut out);
    emf_record(&mut out, 14, &[]);
    rhwp::emf::convert_to_svg(&out, (0.0, 0.0, 100.0, 100.0)).expect("EMF 변환")
}

fn parse(svg: &str) -> String {
    format!("<root xmlns=\"http://www.w3.org/2000/svg\">{svg}</root>")
}

fn number(node: Node, name: &str) -> f64 {
    node.attribute(name)
        .and_then(|v| v.parse().ok())
        .expect("수")
}

/// 자르기 사각형은 그 레코드 시점의 변환으로 굳고, 뒤에 바뀐 변환을 따라가지 않는다.
///
/// 창 1000×1000을 장치 100×100에 놓으므로 논리 (100, 200)-(900, 800)은 장치 (10, 20)-(90, 80)이다.
#[test]
fn issue_11360_clip_rect_is_fixed_in_device_space() {
    let svg = emf_svg(|out| {
        emf_record(out, 0x11, &ints(&[8])); // SetMapMode MM_ANISOTROPIC
        emf_record(out, 0x09, &ints(&[1000, 1000])); // SetWindowExtEx
        emf_record(out, 0x0B, &ints(&[100, 100])); // SetViewportExtEx
        emf_record(out, 0x1E, &ints(&[100, 200, 900, 800])); // IntersectClipRect
                                                             // SetWorldTransform: 크기를 1/8로 줄인다. 클립에는 걸리지 않아야 한다.
        emf_record(out, 0x23, &floats(&[0.125, 0.0, 0.0, 0.125, 0.0, 0.0]));
        fill_rect(out, [800, 1600, 7200, 6400]);
    });
    let xml = parse(&svg);
    let document = Document::parse(&xml).expect("SVG 구조");
    let clip = document
        .descendants()
        .find(|node| node.has_tag_name("clipPath"))
        .expect("클립 정의");
    let rect = clip.first_element_child().expect("클립 사각형");
    let got = ["x", "y", "width", "height"].map(|name| number(rect, name));
    for (value, expected) in got.iter().zip([10.0, 20.0, 80.0, 60.0]) {
        assert!((value - expected).abs() < 1e-3, "장치 좌표 {got:?}: {svg}");
    }
    let shape = document
        .descendants()
        .find(|node| node.has_tag_name("polygon"))
        .expect("채운 사각형");
    let clipped = shape
        .ancestors()
        .find(|node| node.attribute("clip-path").is_some())
        .expect("클립을 건 묶음");
    let scaled = |node: &Node| {
        node.attribute("transform")
            .is_some_and(|value| value.contains("0.1"))
    };
    assert!(
        shape
            .ancestors()
            .take_while(|n| *n != clipped)
            .any(|n| scaled(&n)),
        "도형의 변환은 클립 안쪽에 있다: {svg}"
    );
}

/// 한 변을 온전히 맞댄 채움 사각형은 경계를 흐리지 않는다. 떨어진 사각형은 그대로다.
#[test]
fn issue_11360_fills_sharing_an_edge_leave_no_seam() {
    let crisp = |rects: &[[i16; 4]]| {
        let svg = emf_svg(|out| rects.iter().for_each(|rect| fill_rect(out, *rect)));
        let xml = parse(&svg);
        let document = Document::parse(&xml).expect("SVG 구조");
        document
            .descendants()
            .filter(|node| node.has_tag_name("polygon"))
            .map(|node| node.attribute("shape-rendering") == Some("crispEdges"))
            .collect::<Vec<_>>()
    };
    let bands = [[10, 10, 20, 30], [20, 10, 31, 30], [31, 10, 45, 30]];
    assert_eq!(crisp(&bands), [true, true, true], "가로로 이은 띠");
    assert_eq!(
        crisp(&[[10, 10, 50, 14], [10, 14, 50, 19]]),
        [true, true],
        "세로로 이은 띠"
    );
    // 떨어진 막대와, 모서리 일부만 닿은 막대
    assert_eq!(
        crisp(&[[10, 10, 20, 30], [25, 10, 35, 30], [35, 12, 45, 30]]),
        [false, false, false],
        "그러데이션이 아닌 막대"
    );
}

fn wmf_record(out: &mut Vec<u8>, function: u16, words: &[i16]) {
    out.extend_from_slice(&(3 + words.len() as u32).to_le_bytes());
    out.extend_from_slice(&function.to_le_bytes());
    for word in words {
        out.extend_from_slice(&word.to_le_bytes());
    }
}

/// 제외 사각형으로 나뉜 클립은 조각 사이에 틈을 만들지 않는다.
#[test]
fn issue_11360_split_wmf_clip_has_no_seam() {
    let parts = |excluded: bool| {
        let mut out = Vec::new();
        for word in [1u16, 9, 0x0300, 0, 0, 1, 0, 0, 0] {
            out.extend_from_slice(&word.to_le_bytes());
        }
        wmf_record(&mut out, 0x020B, &[0, 0]); // META_SETWINDOWORG
        wmf_record(&mut out, 0x020C, &[1000, 1000]); // META_SETWINDOWEXT
        wmf_record(&mut out, 0x0416, &[900, 900, 100, 100]); // META_INTERSECTCLIPRECT
        if excluded {
            wmf_record(&mut out, 0x0415, &[600, 600, 400, 400]); // META_EXCLUDECLIPRECT
        }
        wmf_record(&mut out, 0x02FC, &[0, 0x3322, 0x0011, 0]); // META_CREATEBRUSHINDIRECT
        wmf_record(&mut out, 0x012D, &[0]); // META_SELECTOBJECT
        wmf_record(&mut out, 0x041B, &[950, 950, 50, 50]); // META_RECTANGLE
        wmf_record(&mut out, 0, &[]);
        let svg = WMFConverter::new(&*out, SVGPlayer::new())
            .run()
            .expect("WMF 변환");
        let svg = String::from_utf8(svg).expect("SVG 글자");
        let document = Document::parse(&svg).expect("SVG 구조");
        let clip = document
            .descendants()
            .find(|node| node.has_tag_name("clipPath"))
            .expect("클립 정의");
        clip.children()
            .filter(|node| node.has_tag_name("rect"))
            .map(|node| node.attribute("shape-rendering") == Some("crispEdges"))
            .collect::<Vec<_>>()
    };
    let split = parts(true);
    assert!(
        split.len() > 1 && split.iter().all(|crisp| *crisp),
        "{split:?}"
    );
    assert_eq!(parts(false), [false], "나뉘지 않은 클립은 그대로다");
}

/// 브라우저가 그리는 그림 속 글자도 본문처럼 설치 글꼴의 다른 이름을 함께 찾는다.
#[test]
fn issue_11360_picture_text_lists_installed_font_names() {
    let named = |family: &str| {
        let svg = format!("<svg><text x=\"1\" font-family=\"{family}\">가</text></svg>");
        let out = rhwp::renderer::svg_fragment::with_installed_font_aliases(svg.as_bytes());
        let text = std::str::from_utf8(&out).expect("SVG 글자");
        assert!(
            text.starts_with("<svg><text x=\"1\" font-family=\"")
                && text.ends_with(">가</text></svg>")
        );
        text.split('"').nth(3).expect("글꼴 이름").to_string()
    };
    // H2HDRM.TTF는 Windows에서 `HYHeadLine`으로만 찾을 수 있다.
    assert!(named("HY헤드라인M").starts_with("'HY헤드라인M','HYHeadLine',"));
    let listed = named("'HY헤드라인M','Arial'");
    assert!(listed.starts_with("'HY헤드라인M','HYHeadLine',") && listed.ends_with(",'Arial'"));
    assert_eq!(
        named("HY울릉도M"),
        "HY울릉도M",
        "다른 이름이 없는 글꼴은 그대로다"
    );
}

/// 실물 보고서의 표 머리 그러데이션은 이음매 없이 이어지고, 전체 쪽수는 인쇄본과 같다.
#[test]
fn issue_11360_report_gradients_are_joined() {
    let bytes = std::fs::read(SAMPLE).expect("원본 읽기");
    let core = rhwp::document_core::DocumentCore::from_bytes(&bytes).expect("파싱");
    assert_eq!(core.page_count(), 293, "한/글 2020 Print 쪽수");
    let svg = core.render_page_svg_native(158).expect("159쪽");
    // 표 첫 행 머리의 그러데이션: 234 → 244 → 234로 이어지는 띠
    for band in ["175,1777 175,1981 312,1981", "609,1777 609,1981 941,1981"] {
        let at = svg.find(band).expect("색 띠");
        let element = &svg[at..at + svg[at..].find("/>").expect("요소 끝")];
        assert!(element.contains("crispEdges"), "{element}");
    }
}
