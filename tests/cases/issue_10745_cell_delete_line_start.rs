//! 관계형. 주석 작성 2026-12-24T08:50:00+09:00.
//! 칸 문단에서 글을 지운 뒤의 줄을, 같은 글을 처음부터 채운 줄과 견준다.
//! 합성 문서라 한컴 원본과 독립 인쇄본이 없다. 줄의 절대 좌표는 단언하지 않는다.
use rhwp::{
    model::{
        control::Control,
        paragraph::{LineSeg, Paragraph},
    },
    DocumentCore,
};

const TEXT: &str = "지역사회와 환경 분야에서 연구와 현장조사를 하였고 교육과 상담 활동을 꾸준히 이어 왔습니다 \
    참여기관 세 곳을 찾아가 근무 환경을 살피고 개선할 점을 정리하여 보고서를 냈으며 토론회에서 두 차례 발제하였습니다";

fn cell(core: &DocumentCore) -> (usize, &Paragraph) {
    core.document().sections[0].paragraphs[0]
        .controls
        .iter()
        .enumerate()
        .find_map(|(i, control)| match control {
            Control::Table(table) => Some((i, &table.cells[0].paragraphs[0])),
            _ => None,
        })
        .unwrap()
}

fn starts(core: &DocumentCore) -> Vec<u32> {
    cell(core)
        .1
        .line_segs
        .iter()
        .map(|l| l.text_start)
        .collect()
}

fn lines_mut(core: &mut DocumentCore) -> &mut Vec<LineSeg> {
    let control = cell(core).0;
    let Control::Table(table) =
        &mut core.document_mut().sections[0].paragraphs[0].controls[control]
    else {
        panic!("표가 없음");
    };
    &mut table.cells[0].paragraphs[0].line_segs
}

/// 2열 표의 첫 칸에 `text`를 채워 저장한 문서. `unit`은 한글 줄 나눔 단위(0은 낱말, 1은 글자)다.
fn saved(text: &str, unit: u8, hwpx: bool) -> Vec<u8> {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core.create_table_native(0, 0, 0, 1, 2).unwrap();
    let control = cell(&core).0;
    let format = format!(r#"{{"koreanBreakUnit":{unit}}}"#);
    core.apply_para_format_in_cell_native(0, 0, control, 0, 0, &format)
        .unwrap();
    core.insert_text_in_cell_native(0, 0, control, 0, 0, 0, text)
        .unwrap();
    // 한컴이 저장한 줄처럼 앞줄을 지킬 근거가 되게 한다.
    for line in lines_mut(&mut core) {
        line.tag &= !LineSeg::TAG_IMPLEMENTATION_PROPERTY;
    }
    if hwpx {
        core.export_hwpx_native().unwrap()
    } else {
        core.export_hwp_native().unwrap()
    }
}

fn delete(core: &mut DocumentCore, at: usize, count: usize) {
    let control = cell(core).0;
    core.delete_text_in_cell_native(0, 0, control, 0, 0, at, count)
        .unwrap();
}

/// `TEXT`의 모든 자리에서 `count`글자를 지운 줄이, 지운 글을 처음부터 채운 줄과 같은가.
fn check(count: usize, hwpx: bool) {
    let chars: Vec<char> = TEXT.chars().collect();
    let mut wrong = Vec::new();
    for unit in [0, 1] {
        let source = saved(TEXT, unit, hwpx);
        let lines = starts(&DocumentCore::from_bytes(&source).unwrap());
        assert!(lines.len() >= 4, "{lines:?}");
        // 문단 첫 글자는 남긴다. 끝 글자까지 지우는 경우는 문단 끝 지우기의 규칙이 따로 있다.
        for at in 1..chars.len() - count {
            let mut edited = DocumentCore::from_bytes(&source).unwrap();
            delete(&mut edited, at, count);
            let left: String = chars[..at].iter().chain(&chars[at + count..]).collect();
            assert_eq!(cell(&edited).1.text, left);
            let filled = DocumentCore::from_bytes(&saved(&left, unit, hwpx)).unwrap();
            if starts(&edited) != starts(&filled) {
                wrong.push((unit, at, starts(&edited), starts(&filled)));
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "{}자리에서 다름. 앞의 셋: {:?}",
        wrong.len(),
        &wrong[..wrong.len().min(3)]
    );
}

#[test]
fn hwp_cell_refills_the_line_when_a_delete_crosses_a_line_start() {
    check(12, false);
}

#[test]
fn hwpx_cell_refills_the_line_when_a_delete_crosses_a_line_start() {
    check(12, true);
}

#[test]
fn hwp_cell_pulls_up_a_word_that_a_delete_shortens() {
    check(2, false);
}

/// 줄 수가 그대로여도 고친 줄 뒤의 경계는 옮겨 간다.
#[test]
fn hwpx_cell_moves_the_line_starts_after_a_short_delete() {
    check(2, true);
}

/// 저장된 앞줄은 다시 나누지 않는다. 한컴이 rhwp와 다르게 나눈 줄도 그대로 남는다.
#[test]
fn lines_before_the_edited_line_keep_their_saved_starts() {
    for hwpx in [false, true] {
        let mut core = DocumentCore::from_bytes(&saved(TEXT, 0, hwpx)).unwrap();
        let second = starts(&core)[1] as usize;
        // 둘째 줄이 한 낱말 앞에서 시작하는 저장본
        let chars: Vec<char> = TEXT.chars().collect();
        let earlier = (0..second - 1).rev().find(|&i| chars[i] == ' ').unwrap() as u32 + 1;
        lines_mut(&mut core)[1].text_start = earlier;
        let third = starts(&core)[2] as usize;
        delete(&mut core, third + 8, 4);
        assert_eq!(starts(&core)[1], earlier, "HWPX {hwpx}");
        // 셋째 줄의 시작을 지우면 둘째 줄부터 다시 나눈다
        delete(&mut core, third - 3, 8);
        assert_eq!(starts(&core)[1], earlier, "HWPX {hwpx}");
    }
}

#[test]
fn hwpx_cell_delete_shrinks_content_height_but_keeps_declared_cell_minimum() {
    let input = include_bytes!("../../samples/issue10745/source-u1.hwpx");
    let mut automatic = DocumentCore::from_bytes(input).unwrap();
    let mut fixed = DocumentCore::from_bytes(input).unwrap();
    let control = cell(&automatic).0;
    let table = |core: &DocumentCore| {
        let Control::Table(table) = &core.document().sections[0].paragraphs[0].controls[control]
        else {
            panic!("표가 없음");
        };
        (table.common.height, table.cells[0].height)
    };
    let (original_height, cell_minimum) = table(&automatic);
    let Control::Table(fixed_table) =
        &mut fixed.document_mut().sections[0].paragraphs[0].controls[control]
    else {
        panic!("표가 없음");
    };
    fixed_table.cells[0].height = original_height;
    let mut fixed = DocumentCore::from_bytes(&fixed.export_hwpx_native().unwrap()).unwrap();
    assert_eq!(table(&fixed), (original_height, original_height));

    delete(&mut automatic, 11, 12);
    delete(&mut fixed, 11, 12);
    let edited = &cell(&automatic).1.text;
    let filled = DocumentCore::from_bytes(&saved(edited, 1, true)).unwrap();
    let (content_height, _) = table(&filled);
    assert!(content_height < original_height);
    assert_eq!(starts(&automatic), starts(&filled));
    assert_eq!(starts(&fixed), starts(&filled));
    for (doc, height, minimum) in [
        (&automatic, content_height, cell_minimum),
        (&fixed, original_height, original_height),
    ] {
        assert_eq!(table(doc), (height, minimum));
        let reopened = DocumentCore::from_bytes(&doc.export_hwpx_native().unwrap()).unwrap();
        assert_eq!(table(&reopened), (height, minimum));
        assert_eq!(starts(&reopened), starts(&filled));
    }
}
