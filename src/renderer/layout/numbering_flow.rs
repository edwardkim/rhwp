//! 문단 번호를 세는 순서. 배치와 재시작 명령의 조회·편집이 같은 문단을 거친다.

use crate::model::{control::Control, paragraph::Paragraph, shape::ShapeObject};

pub(crate) fn counts(para: &Paragraph) -> bool {
    !super::para_is_empty_topbottom_table_anchor(para)
}

// 한/글 2020 Print (#10045)는 표 캡션 두 개 뒤의 본문 번호를 〈표 2-3〉으로 센다.
// 캡션은 셀보다 먼저, 머리말·꼬리말은 본문 조판부호 자리에서 진행한다.
// 한/글 12.30 Print에서 첫 머리말의 번호·개요가 1·2, 뒤 본문이 3·4다.
// 글상자는 독립된 흐름이다. 읽기와 쓰기에 같은 순회를 사용한다.
macro_rules! numbering_walk {
    ($walk:ident, $borrow:ident, $drawing:ident, $hf:ident $(, $m:tt)?) => {
        pub(crate) fn $walk(para: &$($m)? Paragraph, visit: &mut impl FnMut(&$($m)? Paragraph)) {
            visit(para);
            for control in &$($m)? para.controls {
                let caption = match control {
                    Control::Table(t) => t.caption.$borrow(),
                    Control::Picture(p) => p.caption.$borrow(),
                    Control::Shape(shape) => match shape.$borrow() {
                        ShapeObject::Picture(p) => p.caption.$borrow(),
                        other => other.$drawing().and_then(|d| d.caption.$borrow()),
                    },
                    _ => None,
                };
                if let Some(caption) = caption {
                    for p in &$($m)? caption.paragraphs {
                        $walk(p, visit);
                    }
                }
                if let Control::Table(table) = control {
                    for cell in &$($m)? table.cells {
                        for p in &$($m)? cell.paragraphs {
                            $walk(p, visit);
                        }
                    }
                } else if let Some(paragraphs) = control.$hf() {
                    for p in paragraphs {
                        $walk(p, visit);
                    }
                }
            }
        }
    };
}

numbering_walk!(walk, as_ref, drawing, header_footer_paragraphs);
numbering_walk!(
    walk_mut,
    as_mut,
    drawing_mut,
    header_footer_paragraphs_mut,
    mut
);
