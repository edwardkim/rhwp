//! 저장 줄 없는 칸 문단의 글자처럼 취급 그림 줄 구성 대조군 생성기(#10114).
//!
//! 입력 `samples/issue10114/cell_tac_pictures.hwp` 의 4행 왼쪽 칸(세로 가운데 정렬)은
//! 「그림 4. 색상」 줄 아래 저장 줄(LINE_SEG) 없는 문단 넷이 각각 글자처럼 취급한 색 막대
//! 그림 하나를 담는다. 그 첫 막대 문단만 바꿔 다음 대조군을 만든다(나머지 막대·문단은 그대로).
//!
//! - `one`: 첫 막대 폭을 6,330HU 로 줄인다(높이 2,551HU, 글자처럼 취급 유지).
//! - `same_line`: `one` 의 막대 컨트롤을 복제해 **같은 문단에 줄바꿈 없이** 하나 더 넣는다.
//!   두 막대 합계 폭 12,660HU 가 칸 안 폭에 들어가 한 줄을 이룬다.
//! - `two_lines`: 원래 폭 막대를 같은 문단에 둘 둔다. 두 폭의 합이 칸 안 폭을 넘어
//!   둘째 막대가 다음 줄로 넘어간다.
//!
//! 각 대조군을 세로 가운데(`center`, 원본)와 아래(`bottom`) 정렬로 만든다. 복제 그림은
//! 원본과 다른 개체 ID 를 받는다. 바꾼 구역은 HWP 로 직렬화해 되읽어 확인하며, 같은 문서를
//! HWPX 로도 낸다(HWPX 는 열 때 저장 줄 없는 문단을 다시 조판하는 대조 경로).
//!
//! Usage:
//!   cargo run --release --example build_cell_tac_picture_rows_fixture

use rhwp::model::control::Control;
use rhwp::model::document::Document;
use rhwp::model::table::VerticalAlign;
use std::fs;

const INPUT: &str = "samples/issue10114/cell_tac_pictures.hwp";
const OUT_DIR: &str = "samples/issue10114";
/// 줄인 막대 폭(HU). 두 장 합계 12,660HU 가 칸 안 폭에 들어간다.
const NARROW_W: u32 = 6330;
const BAR_H: u32 = 2551;

/// 막대 그림 넷을 담은 칸의 (문단 인덱스, 컨트롤 인덱스, 칸 인덱스)와 첫 막대 문단 인덱스.
fn locate(doc: &Document) -> Option<(usize, usize, usize, usize)> {
    for (pi, para) in doc.sections[0].paragraphs.iter().enumerate() {
        for (ci, control) in para.controls.iter().enumerate() {
            let Control::Table(table) = control else {
                continue;
            };
            for (k, cell) in table.cells.iter().enumerate() {
                let bars: Vec<usize> = cell
                    .paragraphs
                    .iter()
                    .enumerate()
                    .filter(|(_, p)| {
                        p.line_segs.is_empty()
                            && matches!(p.controls.as_slice(),
                                [Control::Picture(pic)] if pic.common.treat_as_char)
                    })
                    .map(|(qi, _)| qi)
                    .collect();
                if bars.len() == 4 {
                    return Some((pi, ci, k, bars[0]));
                }
            }
        }
    }
    None
}

#[derive(Clone, Copy)]
enum Mode {
    One,
    SameLine,
    TwoLines,
}

fn build(
    source: &Document,
    mode: Mode,
    valign: VerticalAlign,
) -> Result<Document, Box<dyn std::error::Error>> {
    let (pi, ci, k, bar) = locate(source).ok_or("막대 그림 넷을 담은 칸이 없다")?;
    let mut doc = source.clone();
    let max_instance = max_instance_id(&doc);
    let section = &mut doc.sections[0];
    let Control::Table(table) = &mut section.paragraphs[pi].controls[ci] else {
        unreachable!()
    };
    let cell = &mut table.cells[k];
    cell.vertical_align = valign;
    let para = &mut cell.paragraphs[bar];
    let Control::Picture(pic) = &mut para.controls[0] else {
        unreachable!()
    };
    assert_eq!(pic.common.height, BAR_H, "막대 높이");
    if !matches!(mode, Mode::TwoLines) {
        pic.common.width = NARROW_W;
        pic.shape_attr.current_width = NARROW_W;
    }
    if !matches!(mode, Mode::One) {
        let mut second = para.controls[0].clone();
        let Control::Picture(pic2) = &mut second else {
            unreachable!()
        };
        pic2.common.instance_id = max_instance + 1;
        para.controls.push(second);
        // 개체 문자 하나는 8 유닛이다.
        para.char_count += 8;
    }
    section.raw_stream = None;
    section.raw_provenance = None;
    Ok(doc)
}

fn max_instance_id(doc: &Document) -> u32 {
    fn walk(paras: &[rhwp::model::paragraph::Paragraph], max: &mut u32) {
        for p in paras {
            for c in &p.controls {
                match c {
                    Control::Picture(pic) => *max = (*max).max(pic.common.instance_id),
                    Control::Table(t) => {
                        *max = (*max).max(t.common.instance_id);
                        for cell in &t.cells {
                            walk(&cell.paragraphs, max);
                        }
                    }
                    _ => {}
                }
            }
        }
    }
    let mut max = 0;
    for s in &doc.sections {
        walk(&s.paragraphs, &mut max);
    }
    max
}

fn check(
    bytes: &[u8],
    mode: Mode,
    valign: VerticalAlign,
) -> Result<(), Box<dyn std::error::Error>> {
    let reread = rhwp::parser::parse_document(bytes)?;
    let (pi, ci, k, bar) = locate_any(&reread).ok_or("되읽은 문서에 막대 칸이 없다")?;
    let Control::Table(table) = &reread.sections[0].paragraphs[pi].controls[ci] else {
        unreachable!()
    };
    let cell = &table.cells[k];
    assert_eq!(cell.vertical_align, valign, "칸 세로 정렬");
    let para = &cell.paragraphs[bar];
    let widths: Vec<u32> = para
        .controls
        .iter()
        .map(|c| match c {
            Control::Picture(p) if p.common.treat_as_char && p.common.height == BAR_H => {
                p.common.width
            }
            _ => panic!("막대 문단에 글자처럼 취급 막대 그림만 있어야 한다"),
        })
        .collect();
    let expected = match mode {
        Mode::One => 1,
        _ => 2,
    };
    assert_eq!(widths.len(), expected, "막대 수");
    assert!(
        para.line_segs.is_empty(),
        "막대 문단의 LINE_SEG 는 비어 있다"
    );
    if let [Control::Picture(a), Control::Picture(b)] = para.controls.as_slice() {
        assert_ne!(a.common.instance_id, b.common.instance_id, "개체 ID");
    }
    println!("    reread ok: widths={widths:?} segs=0");
    Ok(())
}

/// 되읽은 문서는 첫 막대 문단에 그림이 둘일 수 있으므로 막대 문단 수 대신 칸 위치로 찾는다.
fn locate_any(doc: &Document) -> Option<(usize, usize, usize, usize)> {
    for (pi, para) in doc.sections[0].paragraphs.iter().enumerate() {
        for (ci, control) in para.controls.iter().enumerate() {
            let Control::Table(table) = control else {
                continue;
            };
            for (k, cell) in table.cells.iter().enumerate() {
                let bars: Vec<usize> = cell
                    .paragraphs
                    .iter()
                    .enumerate()
                    .filter(|(_, p)| {
                        p.line_segs.is_empty()
                            && !p.controls.is_empty()
                            && p.controls.iter().all(|c| {
                                matches!(c, Control::Picture(pic)
                                    if pic.common.treat_as_char && pic.common.height == BAR_H)
                            })
                    })
                    .map(|(qi, _)| qi)
                    .collect();
                if bars.len() == 4 {
                    return Some((pi, ci, k, bars[0]));
                }
            }
        }
    }
    None
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let bytes = fs::read(INPUT)?;
    let source = rhwp::parser::parse_hwp(&bytes)?;
    let modes = [
        ("one", Mode::One),
        ("same_line", Mode::SameLine),
        ("two_lines", Mode::TwoLines),
    ];
    let aligns = [
        ("center", VerticalAlign::Center),
        ("bottom", VerticalAlign::Bottom),
    ];
    for (align_name, valign) in aligns {
        for (mode_name, mode) in modes {
            let doc = build(&source, mode, valign)?;
            let stem = format!("{OUT_DIR}/cell_tac_pictures_{align_name}_{mode_name}");
            let hwp = rhwp::serializer::serialize_hwp(&doc)?;
            fs::write(format!("{stem}.hwp"), &hwp)?;
            println!("wrote {stem}.hwp ({} bytes)", hwp.len());
            check(&hwp, mode, valign)?;
            let hwpx = rhwp::serializer::serialize_hwpx(&doc)?;
            fs::write(format!("{stem}.hwpx"), &hwpx)?;
            println!("wrote {stem}.hwpx ({} bytes)", hwpx.len());
            check(&hwpx, mode, valign)?;
        }
    }
    Ok(())
}
