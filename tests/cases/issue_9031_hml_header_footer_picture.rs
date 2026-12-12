//! 관계형·고정형(쪽수) — [Issue #9031] HWPML 2.7 머리말·꼬리말·자동 번호·그림·글자/문단 속성.
//! 주석 갱신: 2026-12-11 12:52 KST(+09:00). 새 파일이다.
//!
//! 고정형은 합성 문서의 전체 쪽수 2 하나다. 한컴 2024 Print PDF도 2쪽이다.
//! 나머지 검사(영역 소속, 내용 순서, 그림 바이트, 꼬리말 세로 정렬의 위아래 관계, 저장 왕복)는 관계형이다.
//! 절대 px 좌표는 고정하지 않는다.
//!
//! 측정일: 2026-12-11. 측정 방법: `scripts/visual_sweep.py --silhouette-only --compat 2024 --dpi 96`,
//! `silhouette_raw_match_percent`(색상 경계 보정 전 2px 내용 실루엣)를 쓴다.
//! 기준 PDF는 로컬 한컴 2024(13.0.0.564) COM `Print`, `Hancom PDF` 인쇄본이다.
//! 측정 코드 head: `16b4db91c3`. fresh WASM `pkg/rhwp_bg.wasm`
//! SHA-256: `9700b7e06dc79f176e1878ed871fb7b30c68adc03d119c26a571a2f26fc87b3e`.
//!
//! - 이 파일의 합성 문서(`hml("Bottom")`, 2쪽): Native 1·2쪽 100.00/100.00,
//!   fresh WASM 100.00/100.00. 전쪽 최저: Native 100.00, WASM 100.00.
//!   수정 전 devel `a2b3f55d36`은 1쪽만 만들어 쪽수가 맞지 않는다(0.00).
//! - 같은 합성 문서 `hml("Top")`(2쪽): Native 100.00/100.00, WASM 100.00/100.00.
//! - 원 이슈 실물 `190471.hwp`(HWPML 2.7, 17쪽): Native 최저 99.20(2쪽), 그 밖은 100.00.
//!   WASM 최저 99.26(2쪽), 그 밖은 100.00. 수정 전 Native는 14.99~60.37이었다.
//! - 원 이슈 실물 `190472.hwp`(21쪽): Native·WASM 전쪽 100.00.
//!   수정 전 Native는 19.42~57.99였다.
//! - 2쪽의 남은 차이는 한 줄의 줄 끝 맞춤(한컴은 「다.」를 다음 줄로 넘김)이며 HML 전용이 아닌
//!   일반 줄 맞춤 차이다. 확대 판독: 머리말 그림·글자, 꼬리말 「n / 전체」 위치는 일치한다.
//!
//! 증거 경로(작업 중 ignored `output/pr-review/9031/`): `cand-native/<key>/silhouette.tsv`,
//! `cand-wasm/<key>/silhouette.tsv`, `base-native/`, `oracle/`, `synthetic/`. 입력·PDF SHA-256은
//! `oracle/hashes.txt`에 있다. 실물 원본은 rhwp-issue-docs `sweep100k/s08_hwpml27-open-fail`에 있다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::model::control::{AutoNumberType, Control};
use rhwp::model::paragraph::Paragraph;
use rhwp::parser::hml::parse_hml;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

/// 40×40 PNG(3000 HWPUNIT = 96 DPI 40px). 머리말 그림의 `BINDATA` 본문으로 쓴다.
const PNG_BASE64: &str =
    "iVBORw0KGgoAAAANSUhEUgAAACgAAAAoCAIAAAADnC86AAAALklEQVR42u3NAQ0AAAQAMCTXnBg2+ws8ezouVBwRi8VisVgsFovFYrFYLBZ/jBfCmgJPbXkewAAAAABJRU5ErkJggg==";

const HEADER_TEXT: &str = "머리말글";
const FOOTER_TEXT: &str = "꼬리말글";
const BODY_FIRST: &str = "첫쪽본문";
const BODY_SECOND: &str = "둘째쪽본문";

fn png_bytes() -> Vec<u8> {
    use base64::Engine;
    base64::engine::general_purpose::STANDARD
        .decode(PNG_BASE64)
        .expect("PNG base64")
}

/// 한컴 HWPML 2.7 실물(190471)의 머리말·꼬리말 구조를 줄인 문서.
///
/// - 머리말: 표 셀(`HasMargin="false"`) 안의 글자처럼 취급하는 그림 + 글자
/// - 꼬리말: `VertAlign` 을 바꿔 끼울 수 있는 `PARALIST` 안의 `쪽 번호 / 전체 쪽수`
/// - 본문: 진하게 글자 모양과 `PageBreakBefore` 로 나뉘는 두 쪽
fn hml(footer_valign: &str) -> Vec<u8> {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="no" ?>
<HWPML Style="embed" SubVersion="7.0.0.0" Version="2.7">
<HEAD SecCnt="1"><MAPPINGTABLE>
<FACENAMELIST><FONTFACE Count="1" Lang="Hangul"><FONT Id="0" Name="함초롬바탕" Type="ttf"/></FONTFACE><FONTFACE Count="1" Lang="Latin"><FONT Id="0" Name="함초롬바탕" Type="ttf"/></FONTFACE><FONTFACE Count="1" Lang="Hanja"><FONT Id="0" Name="함초롬바탕" Type="ttf"/></FONTFACE><FONTFACE Count="1" Lang="Japanese"><FONT Id="0" Name="함초롬바탕" Type="ttf"/></FONTFACE><FONTFACE Count="1" Lang="Other"><FONT Id="0" Name="함초롬바탕" Type="ttf"/></FONTFACE><FONTFACE Count="1" Lang="Symbol"><FONT Id="0" Name="함초롬바탕" Type="ttf"/></FONTFACE><FONTFACE Count="1" Lang="User"><FONT Id="0" Name="함초롬바탕" Type="ttf"/></FONTFACE></FACENAMELIST>
<BINDATALIST Count="1"><BINITEM BinData="1" Format="png" Type="Embedding"/></BINDATALIST>
<BORDERFILLLIST Count="1"><BORDERFILL BackSlash="0" BreakCellSeparateLine="0" CenterLine="0" CounterBackSlash="0" CounterSlash="0" CrookedSlash="0" Id="1" Shadow="false" Slash="0" ThreeD="false"><LEFTBORDER Type="None" Width="0.1mm"/><RIGHTBORDER Type="None" Width="0.1mm"/><TOPBORDER Type="None" Width="0.1mm"/><BOTTOMBORDER Type="None" Width="0.1mm"/><DIAGONAL Type="Solid" Width="0.1mm"/></BORDERFILL></BORDERFILLLIST>
<CHARSHAPELIST Count="3">
<CHARSHAPE BorderFillId="1" Height="1000" Id="0" ShadeColor="4294967295" SymMark="0" TextColor="0" UseFontSpace="false" UseKerning="false"><FONTID Hangul="0" Hanja="0" Japanese="0" Latin="0" Other="0" Symbol="0" User="0"/><RATIO Hangul="100" Hanja="100" Japanese="100" Latin="100" Other="100" Symbol="100" User="100"/><CHARSPACING Hangul="0" Hanja="0" Japanese="0" Latin="0" Other="0" Symbol="0" User="0"/><RELSIZE Hangul="100" Hanja="100" Japanese="100" Latin="100" Other="100" Symbol="100" User="100"/><CHAROFFSET Hangul="0" Hanja="0" Japanese="0" Latin="0" Other="0" Symbol="0" User="0"/></CHARSHAPE>
<CHARSHAPE BorderFillId="1" Height="1000" Id="1" ShadeColor="4294967295" SymMark="0" TextColor="0" UseFontSpace="false" UseKerning="false"><FONTID Hangul="0" Hanja="0" Japanese="0" Latin="0" Other="0" Symbol="0" User="0"/><RATIO Hangul="100" Hanja="100" Japanese="100" Latin="100" Other="100" Symbol="100" User="100"/><CHARSPACING Hangul="0" Hanja="0" Japanese="0" Latin="0" Other="0" Symbol="0" User="0"/><RELSIZE Hangul="100" Hanja="100" Japanese="100" Latin="100" Other="100" Symbol="100" User="100"/><CHAROFFSET Hangul="0" Hanja="0" Japanese="0" Latin="0" Other="0" Symbol="0" User="0"/><BOLD/></CHARSHAPE>
<CHARSHAPE BorderFillId="1" Height="1000" Id="2" ShadeColor="4294967295" SymMark="0" TextColor="0" UseFontSpace="false" UseKerning="false"><FONTID Hangul="0" Hanja="0" Japanese="0" Latin="0" Other="0" Symbol="0" User="0"/><RATIO Hangul="100" Hanja="100" Japanese="100" Latin="100" Other="100" Symbol="100" User="100"/><CHARSPACING Hangul="0" Hanja="0" Japanese="0" Latin="0" Other="0" Symbol="0" User="0"/><RELSIZE Hangul="100" Hanja="100" Japanese="100" Latin="100" Other="100" Symbol="100" User="100"/><CHAROFFSET Hangul="0" Hanja="0" Japanese="0" Latin="0" Other="0" Symbol="0" User="0"/><ENGRAVE/><SUPERSCRIPT/></CHARSHAPE>
</CHARSHAPELIST>
<PARASHAPELIST Count="2">
<PARASHAPE Align="Justify" BreakLatinWord="KeepWord" BreakNonLatinWord="true" Condense="0" FontLineHeight="false" HeadingType="None" Id="0" KeepLines="false" KeepWithNext="false" Level="0" LineWrap="Break" PageBreakBefore="false" SnapToGrid="false" TabDef="0" VerAlign="Baseline" WidowOrphan="false"><PARAMARGIN Indent="0" Left="0" LineSpacing="160" LineSpacingType="Percent" Next="0" Prev="0" Right="0"/></PARASHAPE>
<PARASHAPE Align="Justify" BreakLatinWord="KeepWord" BreakNonLatinWord="false" Condense="0" FontLineHeight="false" HeadingType="None" Id="1" KeepLines="false" KeepWithNext="false" Level="0" LineWrap="Break" PageBreakBefore="true" SnapToGrid="false" TabDef="0" VerAlign="Baseline" WidowOrphan="false"><PARAMARGIN Indent="0" Left="0" LineSpacing="160" LineSpacingType="Percent" Next="0" Prev="0" Right="0"/></PARASHAPE>
</PARASHAPELIST>
<STYLELIST Count="1"><STYLE CharShape="0" EngName="Normal" Id="0" LangId="1042" LockForm="0" Name="바탕글" NextStyle="0" ParaShape="0" Type="Para"/></STYLELIST>
</MAPPINGTABLE></HEAD>
<BODY><SECTION Id="0">
<P ParaShape="0"><TEXT CharShape="0"><SECDEF FirstBorder="false" FirstFill="false" CharGrid="0" LineGrid="0" OutlineShape="1" SpaceColumns="1134" TabStop="8000" TextDirection="0" TextVerticalWidthHead="0"><STARTNUMBER PageStartsOn="Both" Equation="0" Figure="0" Page="0" Table="0"/><PAGEDEF GutterType="LeftOnly" Landscape="0" Width="59528" Height="84188"><PAGEMARGIN Gutter="0" Top="5670" Bottom="4252" Left="4252" Right="4252" Header="4252" Footer="4252"/></PAGEDEF></SECDEF><COLDEF Type="Newspaper" Count="1" Layout="Left" SameGap="0" SameSize="true"/>
<HEADER ApplyPageType="Both"><PARALIST LinkListID="0" LinkListIDNext="0" TextDirection="0" LineWrap="Break" VertAlign="Top" HasNumRef="false" HasTextRef="false" TextHeight="4252" TextWidth="51024">
<P ParaShape="0"><TEXT CharShape="0"><TABLE BorderFill="1" RowCount="1" ColCount="1" CellSpacing="0" PageBreak="Cell" RepeatHeader="true"><SHAPEOBJECT Lock="false" NumberingType="Table" ZOrder="1"><SIZE Width="51015" Height="3400" WidthRelTo="Absolute" HeightRelTo="Absolute" Protect="false"/><POSITION AffectLSpacing="false" AllowOverlap="false" FlowWithText="true" HoldAnchorAndSO="false" HorzAlign="Left" HorzOffset="0" HorzRelTo="Para" TreatAsChar="true" VertAlign="Top" VertOffset="0" VertRelTo="Para"/><OUTSIDEMARGIN Top="283" Bottom="283" Left="0" Right="0"/></SHAPEOBJECT><INSIDEMARGIN Top="141" Bottom="141" Left="510" Right="510"/>
<ROW><CELL BorderFill="1" RowAddr="0" ColAddr="0" RowSpan="1" ColSpan="1" Width="51015" Height="3400" Dirty="false" Editable="false" HasMargin="false" Header="false" Protect="false"><CELLMARGIN Left="0" Right="0" Top="0" Bottom="0"/><PARALIST LineWrap="Break" LinkListID="0" LinkListIDNext="0" TextDirection="0" VertAlign="Center">
<P ParaShape="0"><TEXT CharShape="0"><PICTURE Reverse="false"><SHAPEOBJECT Lock="false" NumberingType="Figure" ZOrder="0"><SIZE Protect="false" WidthRelTo="Absolute" Width="2840" HeightRelTo="Absolute" Height="2840"/><POSITION AffectLSpacing="false" AllowOverlap="false" FlowWithText="true" TreatAsChar="true" HoldAnchorAndSO="false" HorzAlign="Left" HorzOffset="0" HorzRelTo="Column" VertAlign="Top" VertOffset="0" VertRelTo="Para"/><OUTSIDEMARGIN Top="0" Bottom="0" Left="0" Right="0"/></SHAPEOBJECT><SHAPECOMPONENT GroupLevel="0" VertFlip="false" OriWidth="3000" CurWidth="2840" HorzFlip="false" OriHeight="3000" CurHeight="2840" XPos="0" YPos="0"><ROTATIONINFO Angle="0" CenterX="1500" CenterY="1500"/><RENDERINGINFO><TRANSMATRIX E1="1.00000" E2="0.00000" E3="0.00000" E4="0.00000" E5="1.00000" E6="0.00000"/><SCAMATRIX E1="1.00000" E2="0.00000" E3="0.00000" E4="0.00000" E5="1.00000" E6="0.00000"/><ROTMATRIX E1="1.00000" E2="0.00000" E3="0.00000" E4="0.00000" E5="1.00000" E6="0.00000"/></RENDERINGINFO></SHAPECOMPONENT><IMAGERECT X0="0" X1="3000" X2="3000" X3="0" Y0="0" Y1="0" Y2="3000" Y3="3000"/><IMAGECLIP Top="0" Bottom="3000" Left="0" Right="3000"/><INSIDEMARGIN Top="0" Bottom="0" Left="0" Right="0"/><IMAGE BinItem="1" Alpha="0" Bright="0" Contrast="0" Effect="RealPic"/></PICTURE><CHAR>{HEADER_TEXT}</CHAR></TEXT></P>
</PARALIST></CELL></ROW></TABLE></TEXT></P>
</PARALIST></HEADER>
<FOOTER ApplyPageType="Both"><PARALIST LinkListID="0" LinkListIDNext="0" TextDirection="0" LineWrap="Break" VertAlign="{footer_valign}" HasNumRef="false" HasTextRef="false" TextHeight="4252" TextWidth="51024">
<P ParaShape="0"><TEXT CharShape="1"><CHAR>{FOOTER_TEXT} </CHAR><AUTONUM Number="1" NumberType="Page"><AUTONUMFORMAT Superscript="false" Type="Digit"/></AUTONUM><CHAR> / </CHAR><AUTONUM Number="1" NumberType="TotalPage"><AUTONUMFORMAT Superscript="false" Type="Digit"/></AUTONUM></TEXT></P>
</PARALIST></FOOTER><CHAR>{BODY_FIRST}</CHAR></TEXT></P>
<P ParaShape="1"><TEXT CharShape="1"><CHAR>{BODY_SECOND}</CHAR></TEXT></P>
</SECTION></BODY>
<TAIL><BINDATASTORAGE><BINDATA Id="1" Encoding="Base64" Compress="false" Size="103">{PNG_BASE64}</BINDATA></BINDATASTORAGE></TAIL>
</HWPML>
"#
    )
    .into_bytes()
}

fn open(footer_valign: &str) -> DocumentCore {
    DocumentCore::from_bytes(&hml(footer_valign)).expect("HML 열기")
}

/// 문단 트리(표 셀 포함)의 모든 텍스트.
fn texts(paragraphs: &[Paragraph], out: &mut String) {
    for paragraph in paragraphs {
        out.push_str(&paragraph.text);
        for control in &paragraph.controls {
            if let Control::Table(table) = control {
                for cell in &table.cells {
                    texts(&cell.paragraphs, out);
                }
            }
        }
    }
}

#[derive(Default)]
struct Area {
    text: String,
    images: Vec<(f64, Option<Vec<u8>>)>,
    bottom: f64,
}

#[derive(Clone, Copy, PartialEq)]
enum Owner {
    None,
    Header,
    Footer,
    Body,
}

fn walk(node: &RenderNode, owner: Owner, areas: &mut [Area; 3]) {
    let owner = match node.node_type {
        RenderNodeType::Header => Owner::Header,
        RenderNodeType::Footer => Owner::Footer,
        RenderNodeType::Body { .. } => Owner::Body,
        _ => owner,
    };
    let slot = match owner {
        Owner::Header => Some(0),
        Owner::Footer => Some(1),
        Owner::Body => Some(2),
        Owner::None => None,
    };
    if let Some(slot) = slot {
        match &node.node_type {
            RenderNodeType::TextRun(run) => {
                let shown = run.display_text.as_deref().unwrap_or(&run.text);
                areas[slot].text.push_str(shown);
                if !shown.trim().is_empty() {
                    areas[slot].bottom = areas[slot].bottom.max(node.bbox.y + node.bbox.height);
                }
            }
            RenderNodeType::Image(image) => {
                areas[slot].images.push((node.bbox.y, image.data.clone()));
            }
            _ => {}
        }
    }
    for child in &node.children {
        walk(child, owner, areas);
    }
}

/// 쪽별 [머리말, 꼬리말, 본문] 영역의 글자·그림.
fn page_areas(core: &DocumentCore, page: u32) -> [Area; 3] {
    let tree = core.build_page_render_tree(page).expect("렌더 트리");
    let mut areas: [Area; 3] = Default::default();
    walk(&tree.root, Owner::None, &mut areas);
    areas
}

/// 머리말·꼬리말 문단은 해당 컨트롤 안에만 있고 구역 본문으로 새지 않는다.
/// 수정 전에는 `HEADER`/`FOOTER` 의 문단이 구역 본문 문단으로 들어갔다.
#[test]
fn header_and_footer_paragraphs_belong_to_their_controls() {
    let parsed = parse_hml(&hml("Bottom")).expect("HML 파싱");
    let section = &parsed.document.sections[0];

    let mut body = String::new();
    texts(&section.paragraphs, &mut body);
    assert!(
        body.contains(BODY_FIRST) && body.contains(BODY_SECOND),
        "본문: {body:?}"
    );
    assert!(
        !body.contains(HEADER_TEXT) && !body.contains(FOOTER_TEXT),
        "머리말·꼬리말 글자가 본문 문단으로 샜다: {body:?}"
    );

    let controls = &section.paragraphs[0].controls;
    let header = controls
        .iter()
        .find_map(|c| match c {
            Control::Header(h) => Some(h),
            _ => None,
        })
        .expect("첫 문단에 머리말 컨트롤");
    let footer = controls
        .iter()
        .find_map(|c| match c {
            Control::Footer(f) => Some(f),
            _ => None,
        })
        .expect("첫 문단에 꼬리말 컨트롤");

    let mut header_text = String::new();
    texts(&header.paragraphs, &mut header_text);
    assert!(header_text.contains(HEADER_TEXT), "머리말: {header_text:?}");

    let footer_paragraph = &footer.paragraphs[0];
    assert!(footer_paragraph.text.contains(FOOTER_TEXT));
    let numbers: Vec<AutoNumberType> = footer_paragraph
        .controls
        .iter()
        .filter_map(|c| match c {
            Control::AutoNumber(n) => Some(n.number_type),
            _ => None,
        })
        .collect();
    assert_eq!(numbers, [AutoNumberType::Page, AutoNumberType::TotalPage]);
    assert_eq!(
        (footer.list_attr >> 21) & 0b11,
        2,
        "PARALIST VertAlign=Bottom"
    );
}

/// 그림 바이트(`BINDATASTORAGE`)·글자/문단 속성·셀/표 여백이 IR 에 실린다.
#[test]
fn picture_bytes_and_shape_attributes_are_modeled() {
    let parsed = parse_hml(&hml("Bottom")).expect("HML 파싱");
    let document = &parsed.document;

    assert_eq!(document.bin_data_content.len(), 1);
    assert_eq!(document.bin_data_content[0].data.load(), png_bytes());
    assert!(
        !parsed
            .warnings
            .iter()
            .any(|w| format!("{w:?}").contains("PICTURE") || format!("{w:?}").contains("BINDATA")),
        "모델링한 그림·바이너리가 미지원 경고로 남았다: {:?}",
        parsed.warnings
    );

    let char_shapes = &document.doc_info.char_shapes;
    assert!(!char_shapes[0].bold && char_shapes[1].bold, "BOLD 자식");
    assert!(
        char_shapes[2].engrave && char_shapes[2].superscript,
        "ENGRAVE·SUPERSCRIPT 자식"
    );
    assert_eq!(
        char_shapes[2].attr,
        (1 << 14) | (1 << 15),
        "HWP5 글자 모양 속성 비트"
    );

    let para_shapes = &document.doc_info.para_shapes;
    assert_eq!(
        para_shapes[0].attr1 & (1 << 7),
        1 << 7,
        "BreakNonLatinWord=true → 글자 단위"
    );
    assert_eq!(
        para_shapes[1].attr1 & (1 << 7),
        0,
        "BreakNonLatinWord=false → 어절 단위"
    );
    assert_eq!(para_shapes[1].attr1 & (1 << 19), 1 << 19, "PageBreakBefore");

    let Control::Header(header) = document.sections[0].paragraphs[0]
        .controls
        .iter()
        .find(|c| matches!(c, Control::Header(_)))
        .unwrap()
    else {
        unreachable!()
    };
    let Control::Table(table) = &header.paragraphs[0].controls[0] else {
        panic!("머리말 첫 컨트롤은 표");
    };
    assert_eq!(
        (table.outer_margin_top, table.outer_margin_bottom),
        (283, 283)
    );
    assert_eq!(table.common.margin.top, 283);
    assert_eq!(
        table.padding.left, 510,
        "그림의 INSIDEMARGIN 이 표 안쪽 여백을 덮지 않는다"
    );
    let cell = &table.cells[0];
    assert!(!cell.apply_inner_margin, "HasMargin=false");
    assert!(
        cell.paragraphs[0]
            .controls
            .iter()
            .any(|c| matches!(c, Control::Picture(p) if p.image_attr.bin_data_id == 1)),
        "셀 문단의 그림"
    );
}

/// 두 쪽 모두 머리말에 그림·글자가, 꼬리말에 `쪽 / 전체 쪽수` 가 그려지고,
/// 머리말·꼬리말 글자는 본문 영역에 그려지지 않는다.
#[test]
fn every_page_renders_header_picture_and_page_numbers() {
    let core = open("Bottom");
    assert_eq!(core.page_count(), 2, "PageBreakBefore 로 두 쪽");

    for page in 0..2u32 {
        let [header, footer, body] = page_areas(&core, page);
        assert!(
            header.text.contains(HEADER_TEXT),
            "{page}쪽 머리말: {:?}",
            header.text
        );
        assert_eq!(header.images.len(), 1, "{page}쪽 머리말 그림");
        assert_eq!(
            header.images[0].1.as_deref(),
            Some(png_bytes().as_slice()),
            "{page}쪽 머리말 그림 바이트"
        );
        let expected = format!("{} / 2", page + 1);
        assert!(
            footer.text.contains(FOOTER_TEXT) && footer.text.contains(&expected),
            "{page}쪽 꼬리말 {expected:?}: {:?}",
            footer.text
        );
        assert!(
            !body.text.contains(HEADER_TEXT) && !body.text.contains(FOOTER_TEXT),
            "{page}쪽 본문 영역에 머리말·꼬리말 글자: {:?}",
            body.text
        );
        assert!(body.images.is_empty(), "{page}쪽 본문 영역에 그림");
        assert!(
            header.images[0].0 < body.bottom,
            "머리말 그림이 본문보다 위"
        );
    }
    let [_, _, first] = page_areas(&core, 0);
    let [_, _, second] = page_areas(&core, 1);
    assert!(first.text.contains(BODY_FIRST) && !first.text.contains(BODY_SECOND));
    assert!(second.text.contains(BODY_SECOND) && !second.text.contains(BODY_FIRST));
}

/// 꼬리말 `PARALIST@VertAlign` 은 꼬리말 영역 안의 세로 위치를 정한다.
/// 같은 문서에서 `Bottom` 꼬리말 글자는 `Top` 보다 아래에 그려진다.
#[test]
fn footer_vertical_align_moves_footer_text_down() {
    let top = page_areas(&open("Top"), 0)[1].bottom;
    let bottom = page_areas(&open("Bottom"), 0)[1].bottom;
    assert!(
        top > 0.0 && bottom > 0.0,
        "꼬리말 글자 위치: top={top} bottom={bottom}"
    );
    assert!(
        bottom > top,
        "VertAlign=Bottom 꼬리말이 Top 보다 아래가 아니다: top={top} bottom={bottom}"
    );
}

/// 머리말·꼬리말·그림·자동 번호는 HML 저장기가 아직 방출하지 않으므로 손실 저장을
/// 막는 차단 사유로 남는다.
#[test]
fn hml_save_still_blocks_unmapped_header_footer_controls() {
    let core = open("Bottom");
    assert!(
        core.export_hml_native().is_err(),
        "머리말·그림 문서의 HML 저장은 차단돼야 한다"
    );
}

/// 새로 읽는 단순 속성(진하게·음각·위 첨자, 줄 나눔 단위, 쪽 나눔, 셀 HasMargin, 표 바깥 여백)은
/// HML 저장 → 재열기에서 보존된다.
#[test]
fn simple_attributes_round_trip_through_hml_save() {
    // 머리말·꼬리말을 뺀 같은 문서: 본문 표에 같은 셀·표 여백을 둔다.
    let source = String::from_utf8(hml("Bottom")).unwrap();
    let start = source.find("<HEADER").unwrap();
    let end = source.find("</FOOTER>").unwrap() + "</FOOTER>".len();
    let header_block = &source[start..end];
    let table_start = header_block.find("<TABLE").unwrap();
    let table_end = header_block.find("</TABLE>").unwrap() + "</TABLE>".len();
    let table = header_block[table_start..table_end].replace(
        &header_block[header_block.find("<PICTURE").unwrap()
            ..header_block.find("</PICTURE>").unwrap() + "</PICTURE>".len()],
        "",
    );
    let stripped = source.replace(header_block, &table);
    let stripped = stripped.replace(
        "<BINITEM BinData=\"1\" Format=\"png\" Type=\"Embedding\"/>",
        "",
    );
    let stripped = stripped.replace(
        &stripped
            [stripped.find("<TAIL>").unwrap()..stripped.find("</TAIL>").unwrap() + "</TAIL>".len()],
        "<TAIL/>",
    );

    let core = DocumentCore::from_bytes(stripped.as_bytes()).expect("머리말 없는 문서");
    let saved = core
        .export_hml_native()
        .expect("단순 속성만 있는 문서는 HML 저장 가능");
    let reopened = parse_hml(&saved).expect("저장본 재열기").document;

    assert!(reopened.doc_info.char_shapes[1].bold, "BOLD 보존");
    let engraved = &reopened.doc_info.char_shapes[2];
    assert!(
        engraved.engrave && engraved.superscript,
        "ENGRAVE·SUPERSCRIPT 보존"
    );
    assert_eq!(
        reopened.doc_info.para_shapes[0].attr1 & (1 << 7),
        1 << 7,
        "BreakNonLatinWord 보존"
    );
    assert_eq!(
        reopened.doc_info.para_shapes[1].attr1 & (1 << 19),
        1 << 19,
        "PageBreakBefore 보존"
    );
    let table = reopened.sections[0].paragraphs[0]
        .controls
        .iter()
        .find_map(|c| match c {
            Control::Table(t) => Some(t),
            _ => None,
        })
        .expect("본문 표");
    assert_eq!(
        (table.outer_margin_top, table.outer_margin_bottom),
        (283, 283),
        "OUTSIDEMARGIN 보존"
    );
    assert!(!table.cells[0].apply_inner_margin, "HasMargin=false 보존");
}
