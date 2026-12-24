//! #6757. 호환 PDF에서 조판 기록과 실제 변환에 사용한 usvg 글리프를 연결한다.
use super::{compatibility_options, compatibility_tree, PdfExportContext};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::fmt::Write;

fn sha256(bytes: &[u8]) -> String {
    let mut digest = String::with_capacity(64);
    for byte in Sha256::digest(bytes) {
        write!(digest, "{byte:02x}").expect("String formatting cannot fail");
    }
    digest
}

pub(crate) struct Observer {
    traces: Vec<Value>,
    pages: Vec<Value>,
    programs: HashMap<usvg::fontdb::ID, (String, u32)>,
}

impl Observer {
    pub(crate) fn new(traces: Vec<Value>) -> Self {
        Self {
            traces,
            pages: Vec::new(),
            programs: HashMap::new(),
        }
    }

    pub(crate) fn prepare(
        &mut self,
        pages: &[String],
        context: &PdfExportContext,
    ) -> Result<(), String> {
        let options = context.options();
        let svg_options = compatibility_options(options, Some(context.fontdb()));
        for (index, svg) in pages.iter().enumerate() {
            let tree = compatibility_tree(svg, options, &svg_options, index, true)?;
            self.record(index, &tree)?;
        }
        Ok(())
    }

    pub(super) fn record(&mut self, index: usize, tree: &usvg::Tree) -> Result<(), String> {
        let trace = self.traces.get(index).ok_or("쪽 추적 누락")?;
        if index != self.pages.len()
            || trace["status"] != "complete"
            || trace["counts"]["recordsOmitted"] != 0
        {
            return Err("쪽 추적이 완전하지 않습니다.".into());
        }
        let records = trace["records"].as_array().ok_or("글자 추적 누락")?;
        let mut glyphs = Vec::new();
        collect_glyphs(tree.root(), &mut glyphs)?;
        if glyphs.len() != records.len() {
            return Err(format!(
                "{}쪽의 조판 글자 {}개와 PDF 글리프 {}개가 일치하지 않습니다.",
                index + 1,
                records.len(),
                glyphs.len()
            ));
        }
        let mut joined = Vec::with_capacity(records.len());
        for (record, glyph) in records.iter().zip(glyphs) {
            let source = &record["source"];
            let metric = &record["layoutMetric"];
            if source["status"] != "complete"
                || source["character"] != glyph.text
                || glyph.text.chars().count() != 1
                || glyph.id.0 == 0
                || !metric["widthSource"].is_string()
                || !metric["finalAdvanceHwpunit"].is_number()
            {
                return Err(format!(
                    "{}쪽의 글자와 글리프를 정확히 연결할 수 없습니다.",
                    index + 1
                ));
            }
            let (hash, face) = match self.programs.entry(glyph.font) {
                std::collections::hash_map::Entry::Occupied(entry) => entry.into_mut(),
                std::collections::hash_map::Entry::Vacant(entry) => {
                    let program = tree
                        .fontdb()
                        .with_face_data(glyph.font, |bytes, face| {
                            (!bytes.is_empty()).then(|| (sha256(bytes), face))
                        })
                        .flatten()
                        .ok_or("실제 선택한 글꼴의 원본 바이트를 읽지 못했습니다.")?;
                    entry.insert(program)
                }
            };
            joined.push(json!({
                "recordId": record["recordId"], "source": source, "layoutMetric": metric,
                "paint": {"programSha256": hash, "faceIndex": face, "glyphId": glyph.id.0}
            }));
        }
        self.pages
            .push(json!({"pageIndex": trace["scope"]["pageIndex"], "records": joined}));
        Ok(())
    }

    pub(crate) fn finish(self, pdf: Option<&[u8]>) -> Result<Value, String> {
        if self.pages.len() != self.traces.len() || self.pages.is_empty() {
            return Err("전체 쪽의 관측이 완료되지 않았습니다.".into());
        }
        Ok(json!({
            "schemaVersion": 1, "backend": "svg",
            "stage": if pdf.is_some() { "final" } else { "prepare" },
            "pdfSha256": pdf.map(|bytes| sha256(bytes)),
            "pages": self.pages
        }))
    }
}

fn collect_glyphs<'a>(
    group: &'a usvg::Group,
    output: &mut Vec<&'a usvg::layout::PositionedGlyph>,
) -> Result<(), String> {
    for node in group.children() {
        match node {
            usvg::Node::Text(text) => {
                for span in text.layouted() {
                    if !span.visible {
                        return Err("숨김 글자와 PDF 글리프를 연결할 수 없습니다.".into());
                    }
                    output.extend(&span.positioned_glyphs);
                }
            }
            usvg::Node::Group(group) => collect_glyphs(group, output)?,
            usvg::Node::Image(image) if matches!(image.kind(), usvg::ImageKind::SVG(_)) => {
                return Err("하위 SVG 그림의 글리프는 본문 추적과 연결할 수 없습니다.".into());
            }
            _ => {}
        }
    }
    Ok(())
}
