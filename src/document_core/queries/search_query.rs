//! 문서 텍스트 검색/치환 기능
//!
//! 본문, 표 셀, 글상자 등 중첩 컨트롤 내부 텍스트를 포함한 전체 검색.

use crate::document_core::helpers::get_textbox_from_shape;
use crate::document_core::DocumentCore;
use crate::error::HwpError;
use crate::model::control::{Control, CTRL_CHAR_CODE_UNITS};
use crate::model::paragraph::{normalize_text_newlines, Paragraph};

/// 병적으로 깊은 중첩(손상/악의적 문서)에서 순회가 스택을 태우지 않게 하는 상한.
/// `grep` / `table_extract::MAX_NEST_DEPTH` / `explain` / `hidden_text` / `chart_extract` 와
/// 같은 값 — 깊이 0..=7 만 방문한다. 검색과 grep 이 서로 다른 깊이를 보면 "grep 은 찾는데
/// 바꾸지는 못하는" 어긋남이 생기므로 반드시 같이 간다.
const MAX_NEST_DEPTH: usize = 8;

/// 표 셀·글상자 안의 매치 좌표.
///
/// `parent_para` 는 바깥 표/글상자가 놓인 **본문 문단**이고, `path` 는 거기서부터 깊이마다
/// `(control_index, cell_index, cell_para_index)` 를 하나씩 쌓은 경로다. 글상자는
/// `cell_index = 0` sentinel 을 쓴다 — `resolve_cell_paragraph_mut` /
/// `reflow_cell_paragraph_by_path` 등 기존 path 코어와 **같은 표현**이라 그대로 넘길 수 있다.
///
/// [#2792] 종전에는 평면 4-튜플이라 깊이 1(바깥 셀)까지밖에 못 가리켰고, 그래서 셀 안의
/// 표는 검색에서 조용히 누락됐다(`replaceAll` 이 `{"ok":true,"count":0}` 을 성공으로 반환).
#[derive(Debug, Clone)]
struct CellHit {
    parent_para: usize,
    path: Vec<(usize, usize, usize)>,
}

impl CellHit {
    /// 중첩 깊이. 바깥 셀이 1.
    fn depth(&self) -> usize {
        self.path.len()
    }

    /// 깊이 1이면 종전 평면 좌표 `(parent_para, ctrl_idx, cell_idx, cell_para)`.
    ///
    /// 종전 결과 JSON(`cellContext`)을 **바이트까지 그대로** 유지하기 위한 것이다. 깊이 2
    /// 이상은 이 표현으로 담을 수 없으므로 `None` 이고, 결과에는 `cellPath` 로 실린다.
    fn flat(&self) -> Option<(usize, usize, usize, usize)> {
        match self.path.as_slice() {
            [(ctrl_idx, cell_idx, cell_para_idx)] => {
                Some((self.parent_para, *ctrl_idx, *cell_idx, *cell_para_idx))
            }
            _ => None,
        }
    }
}

/// 검색 결과 위치 정보
#[derive(Debug, Clone)]
struct SearchHit {
    sec: usize,
    para: usize,
    char_offset: usize,
    length: usize,
    /// 표 셀·글상자 안의 매치면 그 경로. 본문 매치면 `None`.
    cell_context: Option<CellHit>,
    /// `cell_context`가 표 셀이 아니라 글상자 문단을 가리키는지 여부.
    /// Find/F3의 새 opt-in은 표 셀 좌표만 이동·치환할 수 있으므로 이 둘을 구분한다.
    is_text_box: bool,
    /// 수식 script 안의 매치이면, 해당 문단 controls 안의 Equation 인덱스.
    /// `cell_context`가 있으면 그 셀/글상자 문단 안의 인덱스이고, 없으면 본문 문단 인덱스다.
    equation_control: Option<usize>,
    equation_anchor: Option<usize>,
}

impl SearchHit {
    fn equation_json(&self) -> String {
        self.equation_control
            .zip(self.equation_anchor)
            .map(|(control, anchor)| {
                format!(",\"equationControl\":{control},\"equationAnchor\":{anchor}")
            })
            .unwrap_or_default()
    }
}

fn replace_char_range(text: &mut String, offset: usize, length: usize, replacement: &str) {
    let mut chars: Vec<char> = text.chars().collect();
    let start = offset.min(chars.len());
    let end = start.saturating_add(length).min(chars.len());
    chars.splice(start..end, replacement.chars());
    *text = chars.into_iter().collect();
}

/// 한 번의 문서 순회에서 본문·셀·글상자·수식이 같은 검색어와 원문 범위 규칙을 쓴다.
pub(crate) struct SearchPattern {
    chars: Vec<char>,
    case_sensitive: bool,
    has_jamo: bool,
}

/// 바로 앞 글자와의 사이에 컨트롤 문자가 놓인 글자의 번호. 컨트롤 문자는 `text`에 없고
/// `char_offsets`의 간격으로만 남으므로, 개체뿐 아니라 필드 끝도 여기서 함께 드러난다.
/// HWP3 개체 표식(`U+FFFC`)은 끊긴 자리가 글에 이미 드러난 것이라 그 옆은 세지 않는다.
fn control_boundaries(para: &Paragraph) -> Vec<usize> {
    let is_marker = |ch: char| ch == '\u{FFFC}';
    para.text
        .chars()
        .zip(para.text.chars().skip(1))
        .zip(para.char_offsets.windows(2))
        .enumerate()
        .filter(|(_, ((ch, next), offsets))| {
            !is_marker(*ch)
                && !is_marker(*next)
                && offsets[1].saturating_sub(offsets[0])
                    >= ch.len_utf16() as u32 + CTRL_CHAR_CODE_UNITS
        })
        .map(|(index, _)| index + 1)
        .collect()
}

/// 비교 문자열의 한 문자. 한양 PUA 하나에서 나온 자모는 원문에서 따로 지울 수 없다.
struct SearchChar {
    ch: char,
    offset: usize,
    can_start: bool,
    can_end: bool,
}

fn project_text(
    text: &str,
    case_sensitive: bool,
    expand_pua: bool,
    mut emit: impl FnMut(SearchChar),
) {
    for (offset, ch) in text.chars().enumerate() {
        if expand_pua && ('\u{e000}'..='\u{f8ff}').contains(&ch) {
            if let Some(jamo) = crate::renderer::pua_oldhangul::map_pua_old_hangul(ch) {
                for (index, &ch) in jamo.iter().enumerate() {
                    emit(SearchChar {
                        ch,
                        offset,
                        can_start: index == 0,
                        can_end: index + 1 == jamo.len(),
                    });
                }
                continue;
            }
        }
        // #7984: 소문자로 펼친 İ의 일부만 찾더라도 원문의 문자 한 개를 반환한다.
        let mut literal = |ch| {
            emit(SearchChar {
                ch,
                offset,
                can_start: true,
                can_end: true,
            })
        };
        if case_sensitive {
            literal(ch);
        } else {
            ch.to_lowercase().for_each(literal);
        }
    }
}

impl SearchPattern {
    pub(crate) fn new(query: &str, case_sensitive: bool) -> Self {
        let mut folded = String::with_capacity(query.len());
        project_text(query, case_sensitive, true, |unit| folded.push(unit.ch));
        // 변환표의 출력은 모두 첫가끝 자모다. 일반 검색에서는 본문의 PUA를 조회할 필요가 없다.
        Self {
            chars: folded.chars().collect(),
            case_sensitive,
            has_jamo: crate::renderer::contains_old_hangul_jamo(&folded),
        }
    }

    pub(crate) fn find_matches(&self, text: &str) -> Vec<(usize, usize)> {
        self.find_matches_limited(text, usize::MAX)
    }

    /// 원문 문자 단위의 (시작, 길이). 역순 치환 시 같은 원문을 두 번 지우지 않는다.
    pub(crate) fn find_matches_limited(&self, text: &str, limit: usize) -> Vec<(usize, usize)> {
        self.find_matches_between(text, &[], limit)
    }

    pub(crate) fn find_matches_in(&self, para: &Paragraph) -> Vec<(usize, usize)> {
        self.find_matches_in_limited(para, usize::MAX)
    }

    /// 문단의 글에서 찾는다. 개체·각주·필드 경계처럼 컨트롤 문자가 사이에 놓인 글자는 이어진
    /// 낱말이 아니다. 한/글도 `나[그림]나`에서 `나나`를 찾지 않으며, 떠 있는 그림도 같다.
    pub(crate) fn find_matches_in_limited(
        &self,
        para: &Paragraph,
        limit: usize,
    ) -> Vec<(usize, usize)> {
        let matches = self.find_matches_limited(&para.text, limit);
        if matches.is_empty() {
            return matches;
        }
        let breaks = control_boundaries(para);
        if breaks.is_empty() {
            return matches;
        }
        self.find_matches_between(&para.text, &breaks, limit)
    }

    /// `breaks`는 글이 끊기는 원문 문자 위치다. 그 위치를 가로지르는 매치는 세지 않는다.
    fn find_matches_between(
        &self,
        text: &str,
        breaks: &[usize],
        limit: usize,
    ) -> Vec<(usize, usize)> {
        let is_broken = |start: usize, end: usize| breaks.iter().any(|&at| start < at && at < end);
        let len = self.chars.len();
        if len == 0 || text.is_empty() || limit == 0 {
            return vec![];
        }
        let mut results = vec![];
        let mut match_end = 0;
        if self.case_sensitive && !self.has_jamo {
            let chars: Vec<char> = text.chars().collect();
            for (offset, window) in chars.windows(len).enumerate() {
                if offset >= match_end && window == self.chars && !is_broken(offset, offset + len) {
                    results.push((offset, len));
                    if results.len() == limit {
                        break;
                    }
                    match_end = offset + len;
                }
            }
            return results;
        }

        let mut chars = Vec::with_capacity(text.chars().count());
        project_text(text, self.case_sensitive, self.has_jamo, |unit| {
            chars.push(unit)
        });
        for window in chars.windows(len) {
            let start = &window[0];
            let last = &window[len - 1];
            if start.offset < match_end
                || !start.can_start
                || !last.can_end
                || is_broken(start.offset, last.offset + 1)
            {
                continue;
            }
            if window
                .iter()
                .map(|unit| unit.ch)
                .eq(self.chars.iter().copied())
            {
                match_end = last.offset + 1;
                results.push((start.offset, match_end - start.offset));
                if results.len() == limit {
                    break;
                }
            }
        }
        results
    }
}

/// 문서 본문에서 query의 첫 번째 매치만 반환 (표/글상자 내부 제외, early-exit)
fn search_first_body(doc: &DocumentCore, query: &str, case_sensitive: bool) -> Option<SearchHit> {
    let pattern = SearchPattern::new(query, case_sensitive);
    for (sec_idx, section) in doc.document.sections.iter().enumerate() {
        for (para_idx, para) in section.paragraphs.iter().enumerate() {
            if let Some(&(offset, length)) = pattern.find_matches_in_limited(para, 1).first() {
                return Some(SearchHit {
                    sec: sec_idx,
                    para: para_idx,
                    char_offset: offset,
                    length,
                    cell_context: None,
                    is_text_box: false,
                    equation_control: None,
                    equation_anchor: None,
                });
            }
        }
    }
    None
}

/// 한 컨테이너 문단(본문/셀/글상자)에서 그 문단 자신의 매치를 모은다.
///
/// 문단 텍스트와 그 문단 안 수식 script 를 같은 규칙으로 훑는다. 컨트롤을 타고 더
/// 내려가는 일은 하지 않는다 — 하강은 `search_nested_controls` 가 맡는다.
fn push_container_hits(
    container: &crate::model::paragraph::Paragraph,
    sec_idx: usize,
    para_idx: usize,
    cell: Option<&CellHit>,
    is_text_box: bool,
    pattern: &SearchPattern,
    results: &mut Vec<SearchHit>,
) {
    for (offset, length) in pattern.find_matches_in(container) {
        results.push(SearchHit {
            sec: sec_idx,
            para: para_idx,
            char_offset: offset,
            length,
            cell_context: cell.cloned(),
            is_text_box,
            equation_control: None,
            equation_anchor: None,
        });
    }
    // 수식 스크립트 — 렌더 트리(EquationNode)가 아니라 IR을 직접 순회하므로
    // #3419(export-text/markdown 쪽 수식 텍스트화)와는 별개 경로. 셀/글상자와
    // 별도 equation_control 로 표시해 커서 이동 대상에서는 제외한다.
    let mut anchors = None;
    for (equation_index, control) in container.controls.iter().enumerate() {
        if let Control::Equation(equation) = control {
            let matches = pattern.find_matches(&equation.script);
            if matches.is_empty() {
                continue;
            }
            let anchors = anchors.get_or_insert_with(|| {
                let mut positions = container.control_text_positions();
                let text_length = container.text.chars().count();
                let mut order: Vec<_> = (0..positions.len()).collect();
                order.sort_unstable_by_key(|&i| (positions[i].min(text_length), i));
                let mut inline_count = 0;
                for i in order {
                    positions[i] = positions[i].min(text_length) + inline_count;
                    inline_count += usize::from(container.controls[i].is_logical_inline());
                }
                positions
            });
            let anchor = anchors[equation_index];
            for (offset, length) in matches {
                results.push(SearchHit {
                    sec: sec_idx,
                    para: para_idx,
                    char_offset: offset,
                    length,
                    cell_context: cell.cloned(),
                    is_text_box,
                    equation_control: Some(equation_index),
                    equation_anchor: Some(anchor),
                });
            }
        }
    }
}

/// `container` 의 컨트롤을 타고 표 셀·글상자 안으로 내려가며 매치를 모은다.
///
/// [#2792] 셀 문단의 컨트롤에 또 표가 있으면 그 안까지 재귀한다. 종전에는 이 하강이
/// 없어서 — 셀 문단 컨트롤 순회가 수식만 봤다 — 중첩 표 텍스트가 검색·치환 양쪽에서
/// 조용히 버려졌다. `prefix` 는 지금까지 내려온 경로이며, 재귀 전후로 push/pop 한다.
///
/// 매치는 **문서 순서**로 쌓인다: 셀 문단 자신의 매치를 먼저 넣고 그 문단이 품은 더
/// 깊은 표로 내려간다. `replace_matches_native` 는 이 순서를 뒤집어 뒤에서부터 치환하므로,
/// 같은 문단 안 여러 매치의 오프셋이 서로를 밀지 않는다.
fn search_nested_controls(
    container: &crate::model::paragraph::Paragraph,
    sec_idx: usize,
    parent_para: usize,
    prefix: &mut Vec<(usize, usize, usize)>,
    pattern: &SearchPattern,
    results: &mut Vec<SearchHit>,
) {
    if prefix.len() >= MAX_NEST_DEPTH {
        return;
    }

    for (ctrl_idx, ctrl) in container.controls.iter().enumerate() {
        match ctrl {
            Control::Table(table) => {
                for (cell_idx, cell) in table.cells.iter().enumerate() {
                    for (cell_para_idx, cell_para) in cell.paragraphs.iter().enumerate() {
                        prefix.push((ctrl_idx, cell_idx, cell_para_idx));
                        let hit = CellHit {
                            parent_para,
                            path: prefix.clone(),
                        };
                        push_container_hits(
                            cell_para,
                            sec_idx,
                            parent_para,
                            Some(&hit),
                            false,
                            pattern,
                            results,
                        );
                        search_nested_controls(
                            cell_para,
                            sec_idx,
                            parent_para,
                            prefix,
                            pattern,
                            results,
                        );
                        prefix.pop();
                    }
                }
            }
            Control::Shape(shape) => {
                if let Some(tb) = get_textbox_from_shape(shape) {
                    for (tb_para_idx, tb_para) in tb.paragraphs.iter().enumerate() {
                        // 글상자는 cell_index = 0 sentinel — path 코어와 같은 규약.
                        prefix.push((ctrl_idx, 0, tb_para_idx));
                        let hit = CellHit {
                            parent_para,
                            path: prefix.clone(),
                        };
                        push_container_hits(
                            tb_para,
                            sec_idx,
                            parent_para,
                            Some(&hit),
                            true,
                            pattern,
                            results,
                        );
                        search_nested_controls(
                            tb_para,
                            sec_idx,
                            parent_para,
                            prefix,
                            pattern,
                            results,
                        );
                        prefix.pop();
                    }
                }
            }
            _ => {}
        }
    }
}

/// 문서 전체를 순회하며 query와 일치하는 모든 위치를 반환
fn search_all(doc: &DocumentCore, query: &str, case_sensitive: bool) -> Vec<SearchHit> {
    let pattern = SearchPattern::new(query, case_sensitive);
    let mut results = vec![];

    for (sec_idx, section) in doc.document.sections.iter().enumerate() {
        for (para_idx, para) in section.paragraphs.iter().enumerate() {
            // 본문 문단 (자신의 텍스트 + 수식)
            push_container_hits(para, sec_idx, para_idx, None, false, &pattern, &mut results);

            // 표 셀·글상자 — 중첩 표까지 내려간다
            let mut prefix = Vec::new();
            search_nested_controls(para, sec_idx, para_idx, &mut prefix, &pattern, &mut results);
        }
    }
    results
}

impl DocumentCore {
    /// 문서 텍스트 검색
    ///
    /// from_sec/from_para/from_char: 검색 시작 위치
    /// forward: true=정방향, false=역방향
    /// case_sensitive: 대소문자 구분
    /// cell_context_json: 표 셀 내부에서 시작할 경우 JSON
    ///
    /// 반환: JSON `{"found":true,"sec":0,"para":1,"charOffset":5,"length":3,"totalMatchCount":7,"cellContext":...}`
    pub fn search_text_native(
        &self,
        query: &str,
        from_sec: usize,
        from_para: usize,
        from_char: usize,
        forward: bool,
        case_sensitive: bool,
        include_cells: bool,
    ) -> Result<String, HwpError> {
        if query.is_empty() {
            return Ok(r#"{"found":false}"#.to_string());
        }

        let all_hits = search_all(self, query, case_sensitive);
        if all_hits.is_empty() {
            return Ok(r#"{"found":false}"#.to_string());
        }

        // [#3865] 표 셀 안에만 있는 단어가 "결과 없음"으로 나오던 원인이 이 필터였다.
        // 종전 주석의 사유는 "커서 이동 불가"였지만, 그 뒤 편집기가 셀 좌표를 다루게 되어
        // (getCursorRectInCell·DocumentPosition 의 cellIndex 계열) 더는 성립하지 않는다.
        // 다만 셀 히트를 받으면 호출자가 셀 좌표로 이동할 수 있어야 하므로, 옵트인으로 연다 —
        // 기본값은 종전 동작 그대로라 기존 호출자는 무회귀다.
        //
        // 셀 히트의 sec·para 는 표가 놓인 **바깥 문단** 좌표이고, 셀 안 위치는 cellContext
        // (parentPara·ctrlIdx·cellIdx·cellPara)로 따로 실린다. 그래서 아래 전/후 판정은
        // 셀 히트에서도 그대로 성립한다(표가 놓인 문단 기준으로 정렬된다).
        let body_hits: Vec<&SearchHit> = if include_cells {
            // Find/F3가 이동·치환할 수 있는 것은 표 셀의 일반 텍스트뿐이다. 글상자와
            // 수식은 `cellContext`만으로는 표와 구분하거나 안전하게 편집할 수 없으므로
            // 기존 제외 범위를 유지한다.
            //
            // [#2792] 중첩 셀(깊이 ≥2)도 여기서는 제외한다. 그 히트는 결과 JSON 에
            // `cellContext` 대신 `cellPath` 로 실리는데, 호출자(studio find-dialog)는
            // `cellContext` 가 없으면 **본문 좌표 분기**로 떨어져 표가 놓인 바깥 문단을
            // 고친다 — #3865 가 경고한 바로 그 손상이다. 이동·단건 치환이 path 를 받게
            // 되면(이슈의 경로 기반 선택 축) 이 조건만 풀면 된다. 전체 치환
            // (`replace_all_native`)은 이 필터를 타지 않으므로 이미 중첩까지 고친다.
            all_hits
                .iter()
                .filter(|h| {
                    !h.is_text_box
                        && h.equation_control.is_none()
                        && h.cell_context.as_ref().is_none_or(|cell| cell.depth() == 1)
                })
                .collect()
        } else {
            all_hits
                .iter()
                .filter(|h| h.cell_context.is_none() && h.equation_control.is_none())
                .collect()
        };
        if body_hits.is_empty() {
            return Ok(r#"{"found":false}"#.to_string());
        }
        let total_match_count = body_hits.len();

        if forward {
            let after = body_hits.iter().find(|h| {
                h.sec > from_sec
                    || (h.sec == from_sec && h.para > from_para)
                    || (h.sec == from_sec && h.para == from_para && h.char_offset > from_char)
            });
            match after {
                Some(h) => Ok(format_search_hit(h, false, total_match_count)),
                None => Ok(format_search_hit(body_hits[0], true, total_match_count)),
            }
        } else {
            let before = body_hits.iter().rev().find(|h| {
                h.sec < from_sec
                    || (h.sec == from_sec && h.para < from_para)
                    || (h.sec == from_sec && h.para == from_para && h.char_offset < from_char)
            });
            match before {
                Some(h) => Ok(format_search_hit(h, false, total_match_count)),
                None => Ok(format_search_hit(
                    body_hits[body_hits.len() - 1],
                    true,
                    total_match_count,
                )),
            }
        }
    }

    /// 문서 전체 검색 (모든 매치 반환)
    ///
    /// 본문 문단의 모든 매치를 배열로 반환한다. 표/글상자 내부 포함 여부는
    /// include_cells 파라미터로 결정.
    ///
    /// 반환: JSON `[{"sec":0,"para":1,"charOffset":5,"length":3,"cellContext":...}, ...]`
    pub fn search_all_text_native(
        &self,
        query: &str,
        case_sensitive: bool,
        include_cells: bool,
    ) -> Result<String, HwpError> {
        if query.is_empty() {
            return Ok("[]".to_string());
        }

        let all_hits = search_all(self, query, case_sensitive);
        if all_hits.is_empty() {
            return Ok("[]".to_string());
        }

        let hits: Vec<&SearchHit> = if include_cells {
            all_hits.iter().collect()
        } else {
            all_hits
                .iter()
                .filter(|h| h.cell_context.is_none() && h.equation_control.is_none())
                .collect()
        };

        let mut json_parts: Vec<String> = Vec::with_capacity(hits.len());
        for h in &hits {
            let cell_ctx = match &h.cell_context {
                Some(cell) => format_cell_context(cell),
                None => String::new(),
            };
            let equation_ctx = h.equation_json();
            json_parts.push(format!(
                "{{\"sec\":{},\"para\":{},\"charOffset\":{},\"length\":{}{}{}}}",
                h.sec, h.para, h.char_offset, h.length, cell_ctx, equation_ctx
            ));
        }

        Ok(format!("[{}]", json_parts.join(",")))
    }

    /// 텍스트 치환 (단일)
    ///
    /// 검색 결과 위치의 텍스트를 new_text로 교체한다.
    pub fn replace_text_native(
        &mut self,
        sec: usize,
        para: usize,
        char_offset: usize,
        length: usize,
        new_text: &str,
    ) -> Result<String, HwpError> {
        let normalized = normalize_text_newlines(new_text);
        let new_text = normalized.as_ref();
        // [#7866] 지우고 넣는 두 단계가 아니라 모양을 잇는 한 단계 바꾸기.
        self.replace_text_inheriting_char_shapes_native(sec, para, char_offset, length, new_text)?;
        let new_len = new_text.chars().count();
        Ok(format!(
            "{{\"ok\":true,\"charOffset\":{},\"newLength\":{}}}",
            char_offset, new_len
        ))
    }

    /// 단일 치환 (검색어 기반)
    ///
    /// 문서 본문에서 query의 첫 번째 매치를 new_text로 교체한다.
    /// 표/글상자 내부는 대상에서 제외 (search_text_native와 동일 범위).
    /// 반환: JSON `{"ok":true,"sec":N,"para":N,"charOffset":N,"newLength":N}` 또는 `{"ok":false}`
    pub fn replace_one_native(
        &mut self,
        query: &str,
        new_text: &str,
        case_sensitive: bool,
    ) -> Result<String, HwpError> {
        let normalized = normalize_text_newlines(new_text);
        let new_text = normalized.as_ref();
        if query.is_empty() {
            return Ok(r#"{"ok":false}"#.to_string());
        }

        let hit = match search_first_body(self, query, case_sensitive) {
            Some(h) => h,
            None => return Ok(r#"{"ok":false}"#.to_string()),
        };

        let new_len = new_text.chars().count();
        // [#7866] 새 글자는 지운 글자의 모양을 자리대로 잇는다.
        self.replace_text_inheriting_char_shapes_native(
            hit.sec,
            hit.para,
            hit.char_offset,
            hit.length,
            new_text,
        )?;

        Ok(format!(
            "{{\"ok\":true,\"sec\":{},\"para\":{},\"charOffset\":{},\"newLength\":{}}}",
            hit.sec, hit.para, hit.char_offset, new_len
        ))
    }

    /// 전체 치환
    ///
    /// 문서 전체에서 query를 new_text로 모두 교체한다.
    /// 반환: JSON `{"ok":true,"count":N}`
    pub fn replace_all_native(
        &mut self,
        query: &str,
        new_text: &str,
        case_sensitive: bool,
    ) -> Result<String, HwpError> {
        self.replace_matches_native(query, new_text, case_sensitive, None)
    }

    /// [#3395] 문서 순서 k번째(0 기준) 매치 **하나만** 치환한다. 실물 서식의 체크박스
    /// (□ 19개 중 k번째만 ☑)처럼 같은 문자가 여럿일 때 전량 치환은 문서를 망가뜨린다.
    /// 몸통은 replace_all_native 와 동일 경로를 재사용한다 — 새 편집 로직 없음.
    pub fn replace_nth_native(
        &mut self,
        query: &str,
        new_text: &str,
        case_sensitive: bool,
        occurrence: usize,
    ) -> Result<String, HwpError> {
        self.replace_matches_native(query, new_text, case_sensitive, Some(occurrence))
    }

    fn replace_matches_native(
        &mut self,
        query: &str,
        new_text: &str,
        case_sensitive: bool,
        occurrence: Option<usize>,
    ) -> Result<String, HwpError> {
        let normalized = normalize_text_newlines(new_text);
        let new_text = normalized.as_ref();
        if query.is_empty() {
            return Ok(r#"{"ok":true,"count":0}"#.to_string());
        }

        // 모든 매치를 찾되, 역순으로 치환 (오프셋 변동 방지)
        let mut all_hits = search_all(self, query, case_sensitive);
        if let Some(n) = occurrence {
            // 문서 순서 k번째 하나만 남긴다. 범위를 벗어나면 count 0 (판정은 데이터).
            all_hits = match all_hits.into_iter().nth(n) {
                Some(hit) => vec![hit],
                None => Vec::new(),
            };
        }
        // 역순 정렬: 뒤에서부터 치환하여 앞쪽 오프셋에 영향 없도록
        all_hits.reverse();

        let mut count = 0usize;
        let mut affected_sections: Vec<usize> = Vec::new();
        let mut affected_body_paragraphs: Vec<(usize, usize)> = Vec::new();
        // (구역, 부모 문단, 경로) — 경로의 마지막 엔트리가 곧 대상 셀 문단이다.
        let mut affected_cell_paragraphs: Vec<(usize, usize, Vec<(usize, usize, usize)>)> =
            Vec::new();
        let mut body_flow_boundaries = std::collections::BTreeMap::new();

        for hit in &all_hits {
            if let Some(cell) = hit.cell_context.as_ref() {
                // 표 셀 내부 치환
                let section = self
                    .document
                    .sections
                    .get_mut(hit.sec)
                    .ok_or_else(|| HwpError::RenderError("구역 범위 초과".into()))?;

                // [#2792] 평면 좌표를 손으로 풀던 자리다. 경로 해석은 이미 있는 path 코어에
                // 맡긴다 — 표·글상자(cell_index = 0 sentinel)를 깊이 제한 없이 같은 규칙으로
                // 내려가므로, 셀 안의 표도 바깥 셀과 똑같이 닿는다.
                let nested_para =
                    Self::resolve_cell_paragraph_mut(section, cell.parent_para, &cell.path)?;
                if let Some(equation_index) = hit.equation_control {
                    let equation = match nested_para.controls.get_mut(equation_index) {
                        Some(Control::Equation(equation)) => equation,
                        _ => {
                            return Err(HwpError::RenderError(
                                "수식 검색 결과의 컨트롤 경로가 유효하지 않음".into(),
                            ));
                        }
                    };
                    replace_char_range(&mut equation.script, hit.char_offset, hit.length, new_text);
                } else if new_text.is_empty() {
                    crate::document_core::queries::memo_query::delete_text_at_keeping_memos(
                        nested_para,
                        hit.char_offset,
                        hit.length,
                    );
                    affected_cell_paragraphs.push((hit.sec, cell.parent_para, cell.path.clone()));
                } else {
                    // [#7866] 새 글자는 지운 글자의 모양을 자리대로 잇는다(한/글 찾아 바꾸기).
                    nested_para.replace_text_inheriting_char_shapes(
                        hit.char_offset,
                        hit.length,
                        new_text,
                    );
                    affected_cell_paragraphs.push((hit.sec, cell.parent_para, cell.path.clone()));
                }
                count += 1;
                affected_sections.push(hit.sec);
            } else if let Some(equation_index) = hit.equation_control {
                let section = self
                    .document
                    .sections
                    .get_mut(hit.sec)
                    .ok_or_else(|| HwpError::RenderError("구역 범위 초과".into()))?;
                let para = section
                    .paragraphs
                    .get_mut(hit.para)
                    .ok_or_else(|| HwpError::RenderError("문단 범위 초과".into()))?;
                let equation = match para.controls.get_mut(equation_index) {
                    Some(Control::Equation(equation)) => equation,
                    _ => {
                        return Err(HwpError::RenderError(
                            "수식 검색 결과의 컨트롤 경로가 유효하지 않음".into(),
                        ));
                    }
                };
                replace_char_range(&mut equation.script, hit.char_offset, hit.length, new_text);
                count += 1;
                affected_sections.push(hit.sec);
            } else {
                // 본문 문단 치환 — delete_text_native + insert_text_native는 recompose를 호출하므로
                // 성능을 위해 직접 문단 수준 조작 후 마지막에 일괄 recompose
                body_flow_boundaries
                    .entry((hit.sec, hit.para))
                    .or_insert_with(|| {
                        crate::renderer::composer::paragraph_flow_end(
                            &self.document.sections[hit.sec].paragraphs[hit.para],
                        )
                    });
                let section = self
                    .document
                    .sections
                    .get_mut(hit.sec)
                    .ok_or_else(|| HwpError::RenderError("구역 범위 초과".into()))?;
                let para = section
                    .paragraphs
                    .get_mut(hit.para)
                    .ok_or_else(|| HwpError::RenderError("문단 범위 초과".into()))?;
                if new_text.is_empty() {
                    crate::document_core::queries::memo_query::delete_text_at_keeping_memos(
                        para,
                        hit.char_offset,
                        hit.length,
                    );
                } else {
                    // [#7866] 새 글자는 지운 글자의 모양을 자리대로 잇는다(한/글 찾아 바꾸기).
                    para.replace_text_inheriting_char_shapes(hit.char_offset, hit.length, new_text);
                }
                affected_body_paragraphs.push((hit.sec, hit.para));
                count += 1;
                affected_sections.push(hit.sec);
            }
        }

        // 변경된 섹션들 recompose
        if count > 0 {
            affected_body_paragraphs.sort_unstable();
            affected_body_paragraphs.dedup();
            for (section_idx, para_idx) in affected_body_paragraphs {
                self.reflow_paragraph(section_idx, para_idx);
            }
            let mut body_flow_starts = std::collections::BTreeMap::new();
            for ((section_idx, para_idx), stored_end) in body_flow_boundaries {
                body_flow_starts
                    .entry(section_idx)
                    .and_modify(|current: &mut (usize, Option<i32>)| {
                        if para_idx < current.0 {
                            *current = (para_idx, stored_end);
                        }
                    })
                    .or_insert((para_idx, stored_end));
            }
            for (section_idx, (start_para, stored_end)) in body_flow_starts {
                let hwp3_layout = self.document.layout_profile().hwp3_layout();
                crate::renderer::composer::recalculate_section_vpos(
                    &mut self.document.sections[section_idx].paragraphs,
                    start_para,
                    None,
                    stored_end,
                    &self.styles,
                    self.dpi,
                    hwp3_layout,
                );
            }
            affected_cell_paragraphs.sort_unstable();
            affected_cell_paragraphs.dedup();
            // [#2792] 평면 좌표 reflow(`reflow_cell_paragraph`)는 깊이 1까지만 닿는다.
            // #2755 가 깊이 ≥2 용으로 만들어 둔 path 판을 그대로 쓴다.
            //
            // 두 by_path 함수는 **마지막 엔트리의 문단 인덱스를 보지 않고** 그 셀의 문단
            // 목록만 잡는다(대상 문단은 뒤 인자로 따로 받는다). 그래서 흐름 재계산을 묶는
            // 키에서는 마지막 문단 인덱스를 0 으로 정규화해 "같은 셀"을 한 덩어리로 만든다.
            let mut cell_flow_starts = std::collections::BTreeMap::new();
            for (section_idx, parent_para, path) in &affected_cell_paragraphs {
                let Some(inner_para) = path.last().map(|entry| entry.2) else {
                    continue;
                };
                self.reflow_cell_paragraph_by_path(*section_idx, *parent_para, path, inner_para);

                let mut container_key = path.clone();
                if let Some(last) = container_key.last_mut() {
                    last.2 = 0;
                }
                cell_flow_starts
                    .entry((*section_idx, *parent_para, container_key))
                    .and_modify(|start: &mut usize| *start = (*start).min(inner_para))
                    .or_insert(inner_para);
            }
            for ((section_idx, parent_para, path), start_para) in cell_flow_starts {
                self.recalculate_cell_paragraph_vpos_by_path(
                    section_idx,
                    parent_para,
                    &path,
                    start_para,
                    None,
                );
            }
            affected_sections.sort();
            affected_sections.dedup();
            for sec_idx in affected_sections {
                // 편집 시 raw 스트림 무효화 (재직렬화 유도) — 캐시가 남으면 export_hwp가
                // 원본 바이트를 그대로 반환해 치환 결과가 저장에서 유실된다 (#1385)
                self.document.sections[sec_idx].raw_stream = None;
                self.recompose_section(sec_idx);
            }
        }

        Ok(format!("{{\"ok\":true,\"count\":{}}}", count))
    }

    /// 글로벌 쪽 번호에 해당하는 첫 번째 문단 위치를 반환
    pub fn get_position_of_page_native(&self, global_page: usize) -> Result<String, HwpError> {
        let mut page_offset = 0usize;
        for (sec_idx, pr) in self.pagination.iter().enumerate() {
            for page in &pr.pages {
                if page_offset == global_page {
                    // 이 페이지의 첫 번째 PageItem에서 para_index 추출
                    for col in &page.column_contents {
                        for item in &col.items {
                            let pi = match item {
                                crate::renderer::pagination::PageItem::FullParagraph {
                                    para_index,
                                } => Some(*para_index),
                                crate::renderer::pagination::PageItem::PartialParagraph {
                                    para_index,
                                    ..
                                } => Some(*para_index),
                                crate::renderer::pagination::PageItem::Table {
                                    para_index, ..
                                } => Some(*para_index),
                                crate::renderer::pagination::PageItem::PartialTable {
                                    para_index,
                                    ..
                                } => Some(*para_index),
                                crate::renderer::pagination::PageItem::Shape {
                                    para_index, ..
                                } => Some(*para_index),
                                crate::renderer::pagination::PageItem::EndnoteSeparator {
                                    ..
                                } => None,
                            };
                            if let Some(para_idx) = pi {
                                return Ok(format!(
                                    "{{\"ok\":true,\"sec\":{},\"para\":{},\"charOffset\":0}}",
                                    sec_idx, para_idx
                                ));
                            }
                        }
                    }
                    // 빈 페이지 fallback
                    return Ok(format!(
                        "{{\"ok\":true,\"sec\":{},\"para\":0,\"charOffset\":0}}",
                        sec_idx
                    ));
                }
                page_offset += 1;
            }
        }
        Err(HwpError::RenderError(format!(
            "쪽 번호 {} 범위 초과",
            global_page
        )))
    }

    /// 위치에 해당하는 글로벌 쪽 번호를 반환
    pub fn get_page_of_position_native(
        &self,
        section_idx: usize,
        para_idx: usize,
    ) -> Result<String, HwpError> {
        let pages = self.find_pages_for_paragraph(section_idx, para_idx)?;
        let page = pages.first().copied().unwrap_or(0);
        Ok(format!("{{\"ok\":true,\"page\":{}}}", page))
    }
}

/// 셀 히트의 JSON 조각.
///
/// 깊이 1은 종전 `cellContext` 를 **바이트까지 그대로** 낸다 — 기존 소비자(studio
/// find-dialog 의 이동·단건 치환)는 무회귀이고, 중첩이 없는 문서의 결과 JSON 은 종전과 같다.
/// 깊이 2 이상은 그 표현에 담을 수 없으므로 `cellPath` 배열로 싣는다. 배열 모양은
/// `DocumentCore::parse_cell_path` 의 입력과 같아서, 소비자가 받은 값을 그대로 by_path
/// API 에 되먹일 수 있다(부모 문단은 결과의 `para` 가 곧 `parentPara` 다).
fn format_cell_context(cell: &CellHit) -> String {
    if let Some((parent_para, ctrl_idx, cell_idx, cell_para_idx)) = cell.flat() {
        return format!(
            ",\"cellContext\":{{\"parentPara\":{},\"ctrlIdx\":{},\"cellIdx\":{},\"cellPara\":{}}}",
            parent_para, ctrl_idx, cell_idx, cell_para_idx
        );
    }
    let entries: Vec<String> = cell
        .path
        .iter()
        .map(|(ctrl_idx, cell_idx, cell_para_idx)| {
            format!(
                "{{\"controlIndex\":{},\"cellIndex\":{},\"cellParaIndex\":{}}}",
                ctrl_idx, cell_idx, cell_para_idx
            )
        })
        .collect();
    format!(",\"cellPath\":[{}]", entries.join(","))
}

fn format_search_hit(hit: &SearchHit, wrapped: bool, total_match_count: usize) -> String {
    let cell_ctx = match &hit.cell_context {
        Some(cell) => format_cell_context(cell),
        None => String::new(),
    };
    let equation_ctx = hit.equation_json();
    format!(
        "{{\"found\":true,\"wrapped\":{},\"sec\":{},\"para\":{},\"charOffset\":{},\"length\":{},\"totalMatchCount\":{}{}{}}}",
        wrapped,
        hit.sec,
        hit.para,
        hit.char_offset,
        hit.length,
        total_match_count,
        cell_ctx,
        equation_ctx
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn find_in_text(text: &str, query: &str, case_sensitive: bool) -> Vec<(usize, usize)> {
        SearchPattern::new(query, case_sensitive).find_matches(text)
    }

    #[test]
    fn find_in_text_case_sensitive() {
        assert_eq!(find_in_text("hello world", "world", true), vec![(6, 5)]);
        assert_eq!(
            find_in_text("hello world", "World", true),
            Vec::<(usize, usize)>::new()
        );
    }

    #[test]
    fn find_in_text_case_insensitive() {
        assert_eq!(find_in_text("Hello World", "hello", false), vec![(0, 5)]);
        assert_eq!(find_in_text("Hello World", "WORLD", false), vec![(6, 5)]);
    }

    #[test]
    fn ignore_case_returns_original_char_offset_after_unicode_lowercase_expansion() {
        // `İ`가 두 lower-case 문자로 확장돼도 `stan`의 시작은 원문 2번째 문자다.
        assert_eq!(find_in_text("Aİstanbul", "stan", false), vec![(2, 4)]);
    }

    #[test]
    fn find_in_text_multiple_matches() {
        assert_eq!(find_in_text("abcabc", "abc", true), vec![(0, 3), (3, 3)]);
    }

    #[test]
    fn find_in_text_empty_inputs() {
        assert_eq!(find_in_text("", "abc", true), Vec::<(usize, usize)>::new());
        assert_eq!(find_in_text("abc", "", true), Vec::<(usize, usize)>::new());
    }

    #[test]
    fn find_in_text_korean() {
        assert_eq!(find_in_text("안녕하세요 세계", "세계", true), vec![(6, 2)]);
        assert_eq!(find_in_text("가나가나", "가나", true), vec![(0, 2), (2, 2)]);
    }
}
