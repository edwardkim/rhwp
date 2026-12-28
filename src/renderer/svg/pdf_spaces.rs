//! PDF로 바꿀 SVG에 낱말 사이 공백을 남긴다.
//!
//! SVG 작성기는 잉크가 없는 공백 cluster를 내보내지 않는다. 그 SVG로 만든 호환 PDF에는
//! 공백 문자가 하나도 없어, 복사·검색·낭독 도구가 글자 간격으로 띄어쓰기를 추측해야 한다.
//! usvg는 윤곽이 없는 `<text>`를 버리므로 공백만 담은 요소로는 전달할 수 없다. 같은 줄에서
//! 바로 앞에 그린 글자의 `<text>` 끝에 공백을 붙인다. 잉크와 다음 글자의 좌표는 그대로다.
//! SVG 자체를 산출하는 경로는 이 처리를 켜지 않으며 글자마다 `<text>` 하나인 계약을 유지한다.

use super::SvgRenderer;

const CLOSE: &str = "</text>";

/// 이 기준선에서 글자를 내기 시작한 출력 위치. 다른 줄의 글자에는 공백을 붙이지 않는다.
#[derive(Clone, Copy)]
pub(super) struct Line {
    start: usize,
    baseline: f64,
}

impl SvgRenderer {
    pub(super) fn begin_pdf_text_run(&mut self, baseline: f64) {
        if !self.pdf_text_layer {
            return;
        }
        if self
            .pdf_text_line
            .is_none_or(|line| line.baseline != baseline || line.start > self.output.len())
        {
            self.pdf_text_line = Some(Line {
                start: self.output.len(),
                baseline,
            });
        }
    }

    /// 제어 문자와 줄 구분은 원래대로 버리고 공백만 남긴다.
    pub(super) fn keep_pdf_space(&mut self, cluster: &str) {
        let is_space = |c| matches!(c, ' ' | '\u{00a0}' | '\u{2007}' | '\u{202f}');
        if cluster.is_empty() || !cluster.chars().all(is_space) {
            return;
        }
        let Some(line) = self.pdf_text_line else {
            return;
        };
        let Some(open) = self
            .output
            .get(line.start..)
            .and_then(|text| text.rfind("<text "))
            .map(|at| line.start + at)
        else {
            return;
        };
        let element = &self.output[open..];
        let (Some(tag_end), Some(close)) = (element.find('>'), element.find(CLOSE)) else {
            return;
        };
        let tag = &element[..tag_end];
        // 가운데·오른쪽 기준 글자는 뒤에 붙인 공백만큼 자리가 움직인다.
        if tag.contains("text-anchor=") {
            return;
        }
        let preserve = if tag.contains("xml:space=") {
            ""
        } else {
            " xml:space=\"preserve\""
        };
        // `textLength`는 글자에만 걸어 둔다. 공백까지 넣고 맞추면 글자가 좁아진다.
        let fit = tag.find(" textLength=");
        let spaces = " ".repeat(cluster.chars().count());
        // 옛한글 전용 글꼴에는 공백이 없다. 같은 조판 단위에 붙이면 usvg가
        // 앞 음절 전체를 낱자 글꼴로 바꾼다. y로 공백만 새 단위에서 시작한다.
        let spaces = if crate::renderer::contains_old_hangul_jamo(&element[tag_end..close]) {
            let y = if tag.contains("transform=") {
                0.0
            } else {
                line.baseline
            };
            format!(r#"<tspan y="{y}" font-family="sans-serif">{spaces}</tspan>"#)
        } else {
            spaces
        };
        let (tail, head_at, head) = match fit {
            Some(at) => (
                format!("</tspan>{spaces}"),
                open + at,
                format!("{preserve}><tspan"),
            ),
            None => (spaces, open + tag_end, preserve.to_string()),
        };
        self.output.insert_str(open + close, &tail);
        self.output.insert_str(head_at, &head);
    }
}
