use super::super::Target;
use super::{EditReceipt, EditorInfo, Page, Selection, Worker};
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::io::Write;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

const MAX_SEARCH_QUERY_BYTES: usize = 256;
const MAX_SEARCH_MATCHES: usize = 128;
const MAX_CELL_PATH_DEPTH: usize = 32;
const MAX_PDF_BYTES: usize = 32 * 1024 * 1024;
const MAX_DOCUMENT_PDF_BYTES: usize = 128 * 1024 * 1024;

#[derive(Clone, Deserialize)]
pub struct SearchMatch {
    selection: Selection,
    pub editable: bool,
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SearchMatches {
    matches: Vec<SearchMatch>,
    truncated: bool,
    omitted_content: bool,
}

#[derive(Clone)]
pub struct SearchResult {
    target: Target,
    request: Value,
    pub matches: Vec<SearchMatch>,
    pub truncated: bool,
    pub omitted_content: bool,
}

impl SearchResult {
    fn editable_match(&self, index: usize) -> Result<&Selection> {
        let matched = self
            .matches
            .get(index)
            .context("검색 결과를 선택해 주세요.")?;
        ensure!(matched.editable, "이 검색 결과는 편집할 수 없습니다.");
        Ok(&matched.selection)
    }
}

pub struct ReplaceAllReceipt {
    pub edit: EditReceipt,
    pub replaced_count: usize,
    pub skipped_read_only: usize,
    pub omitted_content: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ReplaceAllDetails {
    replaced_count: usize,
    skipped_read_only: usize,
    omitted_content: bool,
}

#[derive(Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", content = "value", rename_all = "camelCase")]
pub enum FormattingValue<T> {
    Uniform(T),
    Mixed,
}

#[derive(Clone, Copy, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ParagraphAlignment {
    Justify,
    Left,
    Right,
    Center,
    Distribute,
    Split,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SelectionFormatting {
    pub bold: FormattingValue<bool>,
    pub font_size: FormattingValue<i32>,
    pub alignment: ParagraphAlignment,
    pub(super) italic: Option<FormattingValue<bool>>,
    pub(super) underline: Option<FormattingValue<bool>>,
    pub(super) strikethrough: Option<FormattingValue<bool>>,
}

impl Worker {
    pub(super) fn feature_document(&mut self, page: Page, stop: &AtomicBool) -> Result<EditorInfo> {
        let info = self.read_editor(stop)?;
        ensure!(
            info.document.target == page.document.target
                && info.document.font_generation == page.document.font_generation,
            "문서가 변경되었습니다. 다시 시도해 주세요."
        );
        ensure!(
            info.composition_id.is_none(),
            "한글 조합을 확정한 뒤 다시 시도해 주세요."
        );
        Ok(info)
    }

    fn feature_search_result(
        &mut self,
        page: Page,
        result: &SearchResult,
        stop: &AtomicBool,
    ) -> Result<EditorInfo> {
        let info = self.feature_document(page, stop)?;
        ensure!(
            info.document.target == result.target,
            "문서가 변경되었습니다. 다시 검색해 주세요."
        );
        Ok(info)
    }

    pub fn search(
        &mut self,
        page: Page,
        query: &str,
        case_sensitive: bool,
        stop: &AtomicBool,
    ) -> Result<SearchResult> {
        ensure!(
            (1..=MAX_SEARCH_QUERY_BYTES).contains(&query.len()),
            "검색어는 UTF-8 기준 1~256바이트여야 합니다."
        );
        let target = self.feature_document(page, stop)?.document.target;
        let request = json!({"query": query, "caseSensitive": case_sensitive, "maxMatches": MAX_SEARCH_MATCHES});
        let mut response = self.current(json!({"op": "searchText", "request": request}), stop)?;
        check_target(&response, "searchText", target)?;
        let result: SearchMatches = serde_json::from_value(response["result"].take())?;
        ensure!(
            result.matches.len() <= MAX_SEARCH_MATCHES
                && result.matches.iter().all(|matched| {
                    let Selection { anchor, focus } = &matched.selection;
                    anchor.section == focus.section
                        && anchor.paragraph == focus.paragraph
                        && anchor.cell_path.len() <= MAX_CELL_PATH_DEPTH
                        && anchor.cell_path == focus.cell_path
                        && anchor.scalar_offset < focus.scalar_offset
                }),
            "Native 검색 결과의 범위가 올바르지 않습니다."
        );
        Ok(SearchResult {
            target,
            request,
            matches: result.matches,
            truncated: result.truncated,
            omitted_content: result.omitted_content,
        })
    }

    pub fn select_match(
        &mut self,
        page: Page,
        result: &SearchResult,
        index: usize,
        stop: &AtomicBool,
    ) -> Result<EditReceipt> {
        let info = self.feature_search_result(page, result, stop)?;
        let selection = result.editable_match(index)?;
        let op = if info.selection.is_some() {
            "setSelection"
        } else {
            "beginEdit"
        };
        self.edit_command(json!({"op": op, "selection": selection}), stop)?;
        self.preferred_x = None;
        self.editor_receipt(page.index, true, stop)
    }

    pub fn replace_match(
        &mut self,
        page: Page,
        result: &SearchResult,
        index: usize,
        text: &str,
        stop: &AtomicBool,
    ) -> Result<EditReceipt> {
        let info = self.feature_search_result(page, result, stop)?;
        let selection = result.editable_match(index)?;
        if info.selection.is_none() {
            self.edit_command(json!({"op": "beginEdit", "selection": selection}), stop)?;
        }
        self.edit_command(
            json!({"op": "replaceRange", "selection": selection, "text": text}),
            stop,
        )?;
        self.preferred_x = None;
        self.editor_receipt(page.index, true, stop)
    }

    pub fn replace_all(
        &mut self,
        page: Page,
        result: &SearchResult,
        text: &str,
        stop: &AtomicBool,
    ) -> Result<ReplaceAllReceipt> {
        let info = self.feature_search_result(page, result, stop)?;
        ensure!(
            !result.truncated,
            "모든 검색 결과를 확인할 수 없어 바꿀 수 없습니다."
        );
        if info.selection.is_none() {
            let Some(first) = result.matches.iter().find(|matched| matched.editable) else {
                return Ok(ReplaceAllReceipt {
                    edit: self.editor_receipt(page.index, false, stop)?,
                    replaced_count: 0,
                    skipped_read_only: result.matches.len(),
                    omitted_content: result.omitted_content,
                });
            };
            self.edit_command(
                json!({"op": "beginEdit", "selection": first.selection}),
                stop,
            )?;
        }
        let mut response = self.current(
            json!({"op": "replaceAllMatches", "request": result.request, "text": text}),
            stop,
        )?;
        check_target(&response, "replaceAllMatches", result.target)?;
        self.apply_outcome(&response["result"])?;
        let details: ReplaceAllDetails = serde_json::from_value(response["result"].take())?;
        self.preferred_x = None;
        Ok(ReplaceAllReceipt {
            edit: self.editor_receipt(page.index, details.replaced_count != 0, stop)?,
            replaced_count: details.replaced_count,
            skipped_read_only: details.skipped_read_only,
            omitted_content: details.omitted_content,
        })
    }

    pub fn formatting(&mut self, page: Page, stop: &AtomicBool) -> Result<SelectionFormatting> {
        let info = self.feature_document(page, stop)?;
        let selection = info
            .selection
            .context("서식을 확인할 본문이나 표의 셀을 클릭해 주세요.")?;
        let font_generation = info.document.font_generation;
        let mut response = self.current(
            json!({"op": "selectionFormatting", "selection": selection, "fontGeneration": font_generation}),
            stop,
        )?;
        check_target(&response, "selectionFormatting", info.document.target)?;
        ensure!(
            response["fontGeneration"].as_u64() == Some(font_generation)
                && serde_json::from_value::<Selection>(response["selection"].take())? == selection,
            "Native 서식 응답의 문서 위치가 일치하지 않습니다."
        );
        Ok(serde_json::from_value(response["formatting"].take())?)
    }

    pub fn format_characters(
        &mut self,
        page: Page,
        bold: Option<bool>,
        font_size: Option<i32>,
        stop: &AtomicBool,
    ) -> Result<EditReceipt> {
        self.apply_format(
            page,
            json!({"command": "formatCharacters", "bold": bold, "fontSize": font_size}),
            stop,
        )
    }

    pub fn set_alignment(
        &mut self,
        page: Page,
        alignment: ParagraphAlignment,
        stop: &AtomicBool,
    ) -> Result<EditReceipt> {
        self.apply_format(
            page,
            json!({"command": "setParagraphAlignment", "alignment": alignment}),
            stop,
        )
    }

    fn apply_format(
        &mut self,
        page: Page,
        command: Value,
        stop: &AtomicBool,
    ) -> Result<EditReceipt> {
        let info = self.feature_document(page, stop)?;
        ensure!(
            info.selection.is_some(),
            "서식을 적용할 본문이나 표의 셀을 클릭해 주세요."
        );
        self.edit_command(json!({"op": "executeCommand", "command": command}), stop)?;
        self.preferred_x = None;
        self.editor_receipt(page.index, true, stop)
    }

    pub fn export_pdf(
        &mut self,
        page: Page,
        whole_document: bool,
        destination: &Path,
        stop: &AtomicBool,
    ) -> Result<()> {
        let document = self.feature_document(page, stop)?.document;
        let caps = self.api.response(unsafe { (self.api.capabilities)() })?;
        let (first_page, page_count) = if whole_document {
            (0, document.page_count)
        } else {
            (page.index, 1)
        };
        let font_generation = document.font_generation;
        let (request, max_bytes) = if whole_document && caps["documentPdfExport"] == true {
            let max_bytes = pdf_byte_limit(&caps["maxDocumentPdfBytes"], MAX_DOCUMENT_PDF_BYTES)?;
            (
                json!({"op": "exportDocumentPdf", "fontGeneration": font_generation,
                "maxOutputBytes": max_bytes}),
                max_bytes,
            )
        } else {
            ensure!(
                caps["livePdfExport"] == true,
                "이 Native 라이브러리는 PDF 내보내기를 지원하지 않습니다."
            );
            let max_pages = caps["maxLivePdfPages"]
                .as_u64()
                .context("PDF 쪽수 한도를 읽을 수 없습니다.")?;
            ensure!(
                page_count > 0 && u64::from(page_count) <= max_pages,
                "PDF는 한 번에 최대 {max_pages}쪽까지 내보낼 수 있습니다."
            );
            let max_bytes = pdf_byte_limit(&caps["maxLivePdfBytes"], MAX_PDF_BYTES)?;
            (
                json!({"op": "exportPdf", "fontGeneration": font_generation, "firstPage": first_page,
                "pageCount": page_count, "maxOutputBytes": max_bytes}),
                max_bytes,
            )
        };
        let response = self.current(request, stop)?;
        let buffer = response["buffer"]
            .as_u64()
            .context("PDF 버퍼가 없습니다.")?;
        let copied = (|| {
            check_target(&response, "exportedPdf", document.target)?;
            ensure!(
                response["fontGeneration"].as_u64() == Some(font_generation)
                    && response["firstPage"].as_u64() == Some(u64::from(first_page))
                    && response["pageCount"].as_u64() == Some(u64::from(page_count)),
                "Native PDF 응답의 문서 위치가 일치하지 않습니다."
            );
            let length = response["byteLength"]
                .as_u64()
                .and_then(|value| usize::try_from(value).ok())
                .filter(|value| (1..=max_bytes).contains(value))
                .context("PDF 버퍼 크기가 올바르지 않습니다.")?;
            let mut bytes = vec![0; length];
            // The ABI retains this buffer on the current worker-owner thread.
            let copy = self
                .api
                .response(unsafe { (self.api.copy)(buffer, bytes.as_mut_ptr(), bytes.len()) })?;
            ensure!(
                copy["byteLength"].as_u64() == Some(length as u64),
                "PDF 바이트를 읽을 수 없습니다."
            );
            let end = bytes
                .iter()
                .rposition(|byte| !byte.is_ascii_whitespace())
                .map_or(0, |index| index + 1);
            ensure!(
                bytes.starts_with(b"%PDF-") && bytes[..end].ends_with(b"%%EOF"),
                "완전한 PDF를 받지 못했습니다."
            );
            Ok::<_, anyhow::Error>(bytes)
        })();
        let released = self.api.release_buffer(buffer);
        let bytes = copied?;
        released?;
        let directory = destination
            .parent()
            .filter(|path| !path.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        let mut staged = tempfile::NamedTempFile::new_in(directory)?;
        staged.write_all(&bytes)?;
        staged.as_file().sync_all()?;
        ensure!(
            !stop.load(Ordering::Relaxed),
            "PDF 내보내기를 취소했습니다."
        );
        staged
            .persist_noclobber(destination)
            .context("PDF를 저장할 수 없습니다. 새 파일 이름을 선택해 주세요.")?;
        Ok(())
    }
}

fn pdf_byte_limit(cap: &Value, limit: usize) -> Result<usize> {
    Ok(cap
        .as_u64()
        .and_then(|bytes| usize::try_from(bytes).ok())
        .filter(|bytes| *bytes > 0)
        .context("PDF 용량 한도를 읽을 수 없습니다.")?
        .min(limit))
}

pub(super) fn check_target(response: &Value, kind: &str, target: Target) -> Result<()> {
    ensure!(
        response["kind"].as_str() == Some(kind)
            && serde_json::from_value::<Target>(response["target"].clone())? == target,
        "Native 응답의 문서가 일치하지 않습니다."
    );
    Ok(())
}
