//! 표와 그림이 든 HTML을 본문, 표 칸, 머리말·꼬리말과 주석에 붙인다.
//!
//! 코어의 HTML 가져오기가 문단을 만들고, 문서 조각 붙이기가 그 문단을 선택한 자리에
//! 잇는다. 그림은 호스트가 `data:` 주소로 넣어 준 것만 읽는다. 여기서는 파일과 네트워크를
//! 열지 않는다.

use std::borrow::Cow;

use crate::document_core::native_interaction::{legacy_cell_path, NativeTextPosition};
use crate::DocumentCore;

use super::fragment::check_destination;
use super::MAX_CLIPBOARD_PARAGRAPHS;
use crate::native_host::editor::{NativeEditOutcome, NativeEditor};
use crate::native_host::NativeHostError;

/// 그림 바이트를 넣은 HTML 전체의 한도.
pub const MAX_HTML_OBJECT_BYTES: usize = 16 * 1024 * 1024;
/// 그림 바이트를 뺀 HTML의 한도.
const MAX_HTML_MARKUP_BYTES: usize = 2_000_000;
/// 글로 새어 나오면 안 되는 요소.
const HIDDEN_ELEMENTS: [&str; 6] = ["style", "script", "title", "xml", "noscript", "template"];

impl NativeEditor {
    pub fn paste_html_objects(
        &mut self,
        revision: u64,
        html: &str,
    ) -> Result<NativeEditOutcome, NativeHostError> {
        self.check_edit_ready(revision)?;
        if html.len() > MAX_HTML_OBJECT_BYTES {
            return Err(limit("clipboard HTML exceeds 16 MiB"));
        }
        let html = visible_markup(html);
        if DocumentCore::html_markup_len(&html) > MAX_HTML_MARKUP_BYTES {
            return Err(limit("clipboard HTML markup exceeds 2 MB"));
        }
        let selection = self.selection().clone();
        if html.trim().is_empty() {
            return self.set_selection(revision, selection);
        }
        check_destination(self.session().document(), &selection)?;
        let mut empty = false;
        let result = self.edit_explicit_ranges_transaction(revision, |core| {
            let width = paste_width(core, selection.ordered().0);
            let pasted = core.import_pasted_html(&html, width);
            if pasted
                .iter()
                .all(|paragraph| paragraph.text.is_empty() && paragraph.controls.is_empty())
            {
                // 되돌리면 가져오기가 더한 글자 모양도 함께 사라진다.
                empty = true;
                return Err(NativeHostError::InvalidArgument(
                    "HTML contained no supported content".into(),
                ));
            }
            if pasted.len() > MAX_CLIPBOARD_PARAGRAPHS {
                return Err(limit("clipboard paragraph limit exceeded"));
            }
            Ok(core.splice_clipboard_fragment(&selection, pasted)?)
        });
        match result {
            Err(NativeHostError::InvalidArgument(_)) if empty => {
                self.set_selection(revision, selection)
            }
            result => result,
        }
    }
}

fn limit(message: &str) -> NativeHostError {
    NativeHostError::LimitExceeded(message.into())
}

/// 폭을 적지 않은 표가 맞출 너비. 표 칸과 머리말에서는 그 안쪽 너비다.
fn paste_width(core: &DocumentCore, position: &NativeTextPosition) -> u32 {
    let section = position.section as usize;
    let cell = (!position.cell_path.is_empty())
        .then(|| {
            core.resolve_innermost_cell_metrics(
                section,
                position.paragraph as usize,
                &legacy_cell_path(&position.cell_path),
            )
        })
        .flatten()
        .map(|metrics| metrics.width.saturating_sub(metrics.horizontal_padding));
    let width = cell
        .unwrap_or_else(|| crate::renderer::px_to_hwpunit(core.body_wrap_width(section), core.dpi));
    width.max(0) as u32
}

/// 화면에 보이지 않는 부분을 뺀다. 코어 가져오기는 주석과 스타일 시트를 구별하지 않는다.
fn visible_markup(html: &str) -> Cow<'_, str> {
    const START: &str = "<!--StartFragment-->";
    let mut rest = match html.find(START) {
        Some(at) => {
            let fragment = &html[at + START.len()..];
            &fragment[..fragment
                .find("<!--EndFragment-->")
                .unwrap_or(fragment.len())]
        }
        None => html,
    };
    let mut output: Option<String> = None;
    let whole = rest;
    let mut from = 0;
    while let Some(found) = rest[from..].find('<') {
        let at = from + found;
        let tail = &rest[at..];
        let Some(length) = hidden_length(tail) else {
            from = at + 1;
            continue;
        };
        output
            .get_or_insert_with(|| String::with_capacity(whole.len()))
            .push_str(&rest[..at]);
        rest = &tail[length..];
        from = 0;
    }
    match output {
        Some(mut output) => {
            output.push_str(rest);
            Cow::Owned(output)
        }
        None => Cow::Borrowed(rest),
    }
}

/// `<`로 시작하는 글이 보이지 않는 구간이면 그 길이.
fn hidden_length(tail: &str) -> Option<usize> {
    if let Some(comment) = tail.strip_prefix("<!--") {
        return Some(comment.find("-->").map_or(tail.len(), |end| 4 + end + 3));
    }
    // Word가 쓰는 `<![if !vml]>`와 문서 형식 선언, 처리 명령.
    if tail.starts_with("<!") || tail.starts_with("<?") {
        return Some(tail.find('>').map_or(tail.len(), |end| end + 1));
    }
    let name = HIDDEN_ELEMENTS.into_iter().find(|name| {
        let bytes = tail.as_bytes();
        bytes.len() > name.len() + 1
            && bytes[1..=name.len()].eq_ignore_ascii_case(name.as_bytes())
            && matches!(
                bytes[name.len() + 1],
                b'>' | b' ' | b'\t' | b'\r' | b'\n' | b'/'
            )
    })?;
    let open = tail.find('>')? + 1;
    if tail[..open].ends_with("/>") {
        return Some(open);
    }
    let mut from = open;
    while let Some(found) = tail[from..].find("</") {
        let at = from + found;
        let close = &tail.as_bytes()[at + 2..];
        if close.len() >= name.len() && close[..name.len()].eq_ignore_ascii_case(name.as_bytes()) {
            return Some(tail[at..].find('>').map_or(tail.len(), |end| at + end + 1));
        }
        from = at + 2;
    }
    Some(tail.len())
}
