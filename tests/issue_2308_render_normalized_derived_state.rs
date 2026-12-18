//! 관계형: #2308 · #7784의 저장 중첩 표 폭과 33·34쪽 이어받기 소속을 검사한다.
//! 주석 갱신: 2026-12-18T10:57:11+09:00.
//! 직전 파일 변경: 2026-11-27T18:42:53+09:00 3e97980785dcee996646ed399f46e65fbaaee261.
//! #7195 재검증: 81·82쪽 실제 글줄 소유 복원 확인. 82쪽은 여러 TextRun이므로
//! 같은 TextLine에서 기존 기대 문자열을 검사한다. 82쪽 별도 하단 주석의 줄바꿈
//! 차이는 아래 조판 계약의 기대값을 변경하지 않는다.
//! 측정: 2026-11-27, 한컴 2024 Print PDFium 96 DPI, 색상 경계 보정 전 2px raw.
//! 7784-76076-hwp 전 82쪽 최저는 Native 98.91%, fresh WASM 98.94%였다.
//! 33쪽은 Native 99.99%, fresh WASM 99.99%였다.
//! 34쪽은 Native 99.93%, fresh WASM 99.93%였다.
//! 원본은 samples/76076_regulatory_analysis.hwp이다.
//! 독립 Print PDF는 pdf/issue1891/76076-original-hwp-exact-2024-20261005.pdf다.
//! 전쪽 TSV는 mydocs/pr/assets/issues7777_7787/native/7784-76076-hwp/silhouette.tsv에 있다.
//! 전쪽 TSV는 mydocs/pr/assets/issues7777_7787/wasm/7784-76076-hwp/silhouette.tsv에 있다.

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use std::fs;
use std::path::Path;

fn find_table_with_owner_para(node: &RenderNode, para_index: usize) -> Option<&RenderNode> {
    if matches!(
        &node.node_type,
        RenderNodeType::Table(table) if table.para_index == Some(para_index)
    ) {
        return Some(node);
    }
    node.children
        .iter()
        .find_map(|child| find_table_with_owner_para(child, para_index))
}

fn find_nested_single_cell_table(node: &RenderNode) -> Option<&RenderNode> {
    if matches!(
        &node.node_type,
        RenderNodeType::Table(table) if table.row_count == 1 && table.col_count == 1
    ) {
        return Some(node);
    }
    node.children.iter().find_map(find_nested_single_cell_table)
}

fn collect_visible_text_line_rights(node: &RenderNode, rights: &mut Vec<f64>) {
    if !node.visible {
        return;
    }
    if matches!(&node.node_type, RenderNodeType::TextLine(_)) {
        rights.push(node.bbox.x + node.bbox.width);
    }
    for child in &node.children {
        collect_visible_text_line_rights(child, rights);
    }
}

fn contains_text(node: &RenderNode, needle: &str) -> bool {
    matches!(&node.node_type, RenderNodeType::TextRun(run) if run.text.contains(needle))
        || node
            .children
            .iter()
            .any(|child| contains_text(child, needle))
}

/// Whether any single painted **line** carries the needle.
///
/// [#5193] `contains_text` asks whether one `TextRun` holds it, and that is not
/// what a PDF line contract says. A frame-owned row is split at CharShapeRef
/// boundaries — on `76076` p81 the row arrives as
/// `['○ ', '구내운반차 안전조치를', ' 통해 근로자와 부딪히는 등의 사고를 ']`,
/// because the traced glyph advance changes 1300 → 1261 at char offset 13 where
/// the char shape does. The retired cell rebuild emitted one run for the whole
/// row (`char_shapes[0]` blindness), so a single-run test happened to work.
/// "One painted line holds this text" is the contract; "one run holds it" was
/// never intended. Scoped to a `TextLine` so it cannot match across a break.
fn line_contains_text(node: &RenderNode, needle: &str) -> bool {
    fn line_text(node: &RenderNode, out: &mut String) {
        if let RenderNodeType::TextRun(run) = &node.node_type {
            out.push_str(&run.text);
        }
        for child in &node.children {
            line_text(child, out);
        }
    }
    if matches!(&node.node_type, RenderNodeType::TextLine(_)) {
        let mut text = String::new();
        line_text(node, &mut text);
        if text.contains(needle) {
            return true;
        }
    }
    node.children
        .iter()
        .any(|child| line_contains_text(child, needle))
}

#[derive(Clone, Copy)]
struct ClipRect {
    x: f64,
    y: f64,
    right: f64,
    bottom: f64,
}

impl ClipRect {
    fn from_node(node: &RenderNode) -> Self {
        Self {
            x: node.bbox.x,
            y: node.bbox.y,
            right: node.bbox.x + node.bbox.width,
            bottom: node.bbox.y + node.bbox.height,
        }
    }

    fn intersect(self, other: Self) -> Option<Self> {
        let clipped = Self {
            x: self.x.max(other.x),
            y: self.y.max(other.y),
            right: self.right.min(other.right),
            bottom: self.bottom.min(other.bottom),
        };
        (clipped.right > clipped.x && clipped.bottom > clipped.y).then_some(clipped)
    }

    /// [#5301] 허용치가 `0.01px` 에서 `0.5px` 로 넓어졌다 — **전진 상자와 잉크를
    /// 가른다.**
    ///
    /// `RenderNode.bbox` 는 글리프 **전진폭** 상자다. 잉크가 아니다. p34 근거설명
    /// 줄은 전진 상자가 클립을 `0.40px`(0.30pt) 넘지만 600dpi 래스터로 재면 괘선
    /// 너머 어두운 픽셀이 **0** 이다 — 한글 2024 정답지도 같은 줄을 괘선에 닿게
    /// 그린다(글자 상자 `156.96..522.60pt`, 칸 폭 `365.72pt`). `#6443`·`#6303` 이
    /// 같은 착시를 두 번 기록했다.
    ///
    /// 종전에는 `aim=false` 중첩 칸에 저장 여백 `510HU` 를 얹어 폭을 `10.2pt` 줄인
    /// 덕에 이 여유가 생겼는데, 그 여백이 바로 66쪽에서 글자를 소실시키던 원인이다.
    fn contains_node(self, node: &RenderNode) -> bool {
        const ADVANCE_BOX_TOLERANCE_PX: f64 = 0.5;
        node.bbox.x >= self.x - ADVANCE_BOX_TOLERANCE_PX
            && node.bbox.y >= self.y - ADVANCE_BOX_TOLERANCE_PX
            && node.bbox.x + node.bbox.width <= self.right + ADVANCE_BOX_TOLERANCE_PX
            && node.bbox.y + node.bbox.height <= self.bottom + ADVANCE_BOX_TOLERANCE_PX
    }

    fn intersects_node(self, node: &RenderNode) -> bool {
        self.intersect(Self::from_node(node)).is_some()
    }
}

fn text_run_is_fully_painted(node: &RenderNode, needle: &str, clip: Option<ClipRect>) -> bool {
    if !node.visible {
        return false;
    }
    let clip = match &node.node_type {
        RenderNodeType::TableCell(cell) if cell.clip => {
            clip.and_then(|active| active.intersect(ClipRect::from_node(node)))
        }
        _ => clip,
    };
    if matches!(&node.node_type, RenderNodeType::TextRun(run) if run.text.contains(needle))
        && clip.is_some_and(|active| active.contains_node(node))
    {
        return true;
    }
    node.children
        .iter()
        .any(|child| text_run_is_fully_painted(child, needle, clip))
}

fn text_run_is_partially_painted(node: &RenderNode, needle: &str, clip: Option<ClipRect>) -> bool {
    if !node.visible {
        return false;
    }
    let clip = match &node.node_type {
        RenderNodeType::TableCell(cell) if cell.clip => {
            clip.and_then(|active| active.intersect(ClipRect::from_node(node)))
        }
        _ => clip,
    };
    if matches!(&node.node_type, RenderNodeType::TextRun(run) if run.text.contains(needle))
        && clip.is_some_and(|active| active.intersects_node(node) && !active.contains_node(node))
    {
        return true;
    }
    node.children
        .iter()
        .any(|child| text_run_is_partially_painted(child, needle, clip))
}

#[test]
fn issue_2308_saved_nested_width_keeps_fragment_geometry() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("samples/76076_regulatory_analysis.hwp");
    let bytes = fs::read(path).expect("76076 HWP 원본 읽기");
    let source = rhwp::parser::parse_hwp(&bytes).expect("저장 표 폭과 안여백 읽기");
    let outer = source.sections[0].paragraphs[325]
        .controls
        .iter()
        .find_map(|control| match control {
            rhwp::model::control::Control::Table(table) => Some(table),
            _ => None,
        })
        .expect("직접비용 표");
    let source_owner = outer
        .cells
        .iter()
        .find(|cell| cell.row == 6 && cell.col == 1)
        .expect("근거설명 셀");
    let source_nested = source_owner.paragraphs[0]
        .controls
        .iter()
        .find_map(|control| match control {
            rhwp::model::control::Control::Table(table) => Some(table),
            _ => None,
        })
        .expect("저장 중첩 표");
    let saved_width = f64::from(source_nested.common.width) / 75.0;
    let left_padding = f64::from(source_owner.effective_padding(&outer.padding).left) / 75.0;

    let mut core = DocumentCore::from_bytes(&bytes).expect("76076 HWP 원본 열기");
    core.set_hangul2024_compat(true);
    for page in [33, 34] {
        let tree = core
            .build_page_render_tree(page - 1)
            .expect("직접비용 표 조각");
        let outer = find_table_with_owner_para(&tree.root, 325).expect("직접비용 표 소속");
        let owner = outer.children.iter().find(|child| matches!(
            &child.node_type, RenderNodeType::TableCell(cell) if cell.row == 6 && cell.col == 1
        )).expect("근거설명 셀 조각");
        let nested = find_nested_single_cell_table(owner).expect("근거설명 중첩 표 조각");
        assert!(
            (nested.bbox.width - saved_width).abs() <= 0.2,
            "{page}쪽 저장 폭"
        );
        assert!(
            (nested.bbox.x - owner.bbox.x - left_padding).abs() <= 0.2,
            "{page}쪽 안여백"
        );

        if page == 33 {
            assert!(
                line_contains_text(nested, "개소 중 근로")
                    && line_contains_text(nested, "자 수 5인 이상 제조업은 전수조사"),
                "한컴 Print 33쪽과 같은 줄에 근로가 남고 다음 줄이 자 수로 시작해야 함"
            );
            assert_eq!(
                source_owner.vertical_align,
                rhwp::model::table::VerticalAlign::Center
            );
            let owner_center = owner.bbox.y + owner.bbox.height / 2.0;
            let nested_center = nested.bbox.y + nested.bbox.height / 2.0;
            assert!(
                (nested_center - owner_center).abs() <= 0.2,
                "33쪽 저장 가운데 정렬"
            );
        } else {
            let direct_benefit = find_table_with_owner_para(&tree.root, 336)
                .expect("직접편익 표는 이어받기 조각 뒤에 있음");
            assert!(
                outer.bbox.y + outer.bbox.height <= direct_benefit.bbox.y,
                "직접편익 표가 직접비용 이어받기 조각과 겹치지 않아야 함"
            );
        }
    }
}

/// 한컴 PDF p33의 마지막 "현황 추이(p.270)" 줄은 p33의 셀 안에 온전히 남고,
/// p34는 다음 문단에서 시작한다. 중첩 표 조각 유닛을 기본 inMargin 폭으로
/// 재조판하면 한 줄을 덜 측정해 이 경계가 각각 하단/상단 clip에 반쯤 걸린다.
#[test]
fn issue_2308_nested_fragment_cut_does_not_half_paint_boundary_line() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("samples/76076_regulatory_analysis.hwp");
    let bytes = fs::read(path).expect("read #2195 authority fixture");
    let core = DocumentCore::from_bytes(&bytes).expect("parse #2195 authority fixture");

    let p33 = core.build_page_render_tree(32).expect("render HWP PDF p33");
    let p33_clip = Some(ClipRect::from_node(&p33.root));
    assert!(
        text_run_is_fully_painted(&p33.root, "현황 추이", p33_clip),
        "p33 must keep the final source line fully inside the nested-cell clip"
    );

    let p34 = core.build_page_render_tree(33).expect("render HWP PDF p34");
    let p34_clip = Some(ClipRect::from_node(&p34.root));
    assert!(
        !text_run_is_partially_painted(&p34.root, "현황 추이", p34_clip),
        "p34 must not retain a half-painted residue of the p33-owned source line"
    );
    assert!(
        !contains_text(&p34.root, "현황 추이"),
        "p34 must not fully repaint the p33-owned final source line"
    );
    assert!(
        text_run_is_fully_painted(&p34.root, "자율안전확인신고한", p34_clip),
        "p34 must begin with the next fully painted source paragraph"
    );
}

/// HWP 2024 PDF p34의 1×1 중첩 표는 `applyInnerMargin=false`이고
/// `inMargin.left/right=0`이므로, 저장 cell margin 510HU를 덧적용하지 않고
/// table content box 전체를 쓴다. PDF의 우측 마지막 글자도 테두리에 거의 맞닿는다.
#[test]
fn issue_2308_nested_non_tac_table_uses_table_content_box() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("samples/76076_regulatory_analysis.hwp");
    let bytes = fs::read(path).expect("read #2195 authority fixture");
    let core = DocumentCore::from_bytes(&bytes).expect("parse #2195 authority fixture");
    let tree = core.build_page_render_tree(33).expect("render HWP PDF p34");

    let outer = find_table_with_owner_para(&tree.root, 325)
        .expect("p34 outer activity-cost table (pi=325)");
    let nested =
        find_nested_single_cell_table(outer).expect("p34 nested single-cell rationale table");
    assert!(
        (nested.bbox.width - 487.6).abs() <= 0.2,
        "p34 nested-table width={:.1}; HWP 2024 PDF retains saved 36,572HU (487.6px)",
        nested.bbox.width
    );
    let mut rights = Vec::new();
    collect_visible_text_line_rights(nested, &mut rights);
    let rightmost = rights.into_iter().fold(f64::NEG_INFINITY, f64::max);
    let border_right = nested.bbox.x + nested.bbox.width;
    assert!(
        (rightmost - border_right).abs() <= 0.2,
        "p34 nested-table text viewport must reach the table content-box edge: \
         text_right={rightmost:.1}, border_right={border_right:.1}"
    );
}

/// HWP 2024 PDF p34의 직접편익 표는 빈 host 문단 안에 1×1 블록 표를 둔다.
/// 일반 표에는 unit cut이 없는데도 빈 composed line을 이유로 host를 건너뛰면,
/// 표 테두리만 남고 `근거설명` 본문 전체가 사라진다.
#[test]
fn issue_2308_empty_host_paragraph_keeps_block_nested_table_content() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("samples/76076_regulatory_analysis.hwp");
    let bytes = fs::read(path).expect("read #2195 authority fixture");
    let core = DocumentCore::from_bytes(&bytes).expect("parse #2195 authority fixture");
    let p34 = core.build_page_render_tree(33).expect("render HWP PDF p34");
    let p34_clip = Some(ClipRect::from_node(&p34.root));

    let outer = find_table_with_owner_para(&p34.root, 336)
        .expect("p34 direct-benefit outer table (pi=336)");
    let nested =
        find_nested_single_cell_table(outer).expect("p34 direct-benefit rationale nested table");
    assert!(
        text_run_is_fully_painted(nested, "분쇄기 등 회전기계", p34_clip),
        "p34 direct-benefit rationale must retain the block nested-table body"
    );
}

/// Native HWP5의 마지막 short RowBreak child는 별도 owner projection을 쓴다.
/// 한컴 2024 PDF는 parent owner content box에서 첫 줄을
/// `… 등의 사고`까지 그리고, p82는 동일 문장을 재paint하지 않고 `를 예방…`으로
/// 이어 간다. p34의 우측 border 보호와 이 p81/p82 owner 계약을 함께 고정한다.
///
/// # [#5193] 셀 재조판 이관 후 실패 — 0.55% 폭 추정 잔차, 옮기지 않는다
///
/// 이 핀은 한컴 2024 PDF 가 직접 판정한다 (`pdftotext -layout -f 81 -l 82
/// samples/issue1891/76076_regulatory_analysis-2024.pdf`):
///
/// ```text
/// p81  … 근거설명 ○ 구내운반차 안전조치를 통해 근로자와 부딪히는 등의 사고
/// p82    를 예방함으로써 산업재해 감소*에 기여할 것으로 예상되나
/// ```
///
/// 프레임 경로는 `를 `를 p81 로 끌어온다. 셀 내폭 38245 HWPUNIT 에서의 판정:
///
/// ```text
/// 를   pen 36735  glyph 1261 (fit 1300)  sum 38035  over  −210  → 수용 (한컴은 거부)
/// 예   pen 38673  glyph 1208 (fit 1299)  sum 39972  over +1727  → 거부 (결정 지점)
/// ```
///
/// 여유 **210 HWPUNIT = 2.8px = 상자의 0.55%**. 폐기 경로가 한컴과 같은 자리에서
/// 끊은 것은 우연이다 — `char_shapes[0]` 하나로 재는 탓에 이 줄의 맑은 고딕 15
/// 글자를 1261 이 아니라 1300 으로 재서 pen 이 585 HWPUNIT 부풀고, 그래서 `를`가
/// 넘쳤다. 0.55% 의 폭 추정 잔차는 폐기 경로가 알고 있던 것이 아니므로 핀을 옮기지
/// 않고 잔차를 기록한다.
///
/// 첫 assertion 은 별개 이유로 깨졌고(줄이 CharShapeRef 경계에서 run 으로 쪼개짐)
/// `line_contains_text` 로 계약을 바로잡았다 — **그 assertion 은 통과한다.** 그래서
/// 아래 두 테스트로 나눈다. 하나에 묶어 `#[ignore]` 하면 고쳐 놓은 계약이 영영
/// 실행되지 않고, `line_contains_text` 는 재귀 호출 말고는 호출자가 없어진다.
fn short_rowbreak_child_core() -> DocumentCore {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("samples/76076_regulatory_analysis.hwp");
    let bytes = fs::read(path).expect("read #2195 authority fixture");
    DocumentCore::from_bytes(&bytes).expect("parse #2195 authority fixture")
}

/// The part `453e426cd` repaired, and it runs.
/// The former `를` residual recorded above is historical: the current physical
/// p81 line ends at `사고`, and p82 begins with `를 ` in a separate TextRun.
///
/// p81 holds the owner content box's first line through `사고`, and p82 does not
/// re-paint a split `사고`. Both are PDF contracts the frame satisfies; only the
/// wrap point below does not.
#[test]
fn issue_2308_short_rowbreak_child_uses_owner_content_box_only() {
    let core = short_rowbreak_child_core();

    let p81 = core.build_page_render_tree(80).expect("render HWP PDF p81");
    assert!(
        line_contains_text(
            &p81.root,
            "구내운반차 안전조치를 통해 근로자와 부딪히는 등의 사고"
        ),
        "p81 must keep the PDF-owned short-child first line through `사고`"
    );

    let p82 = core.build_page_render_tree(81).expect("render HWP PDF p82");
    assert!(
        !line_contains_text(&p82.root, "고를 예방함으로써 산업재해 감소"),
        "p82 must not split the PDF-owned word `사고` across pages"
    );
}

/// 관계형 — #7195에서 재검증한 물리 81·82쪽의 실제 글줄 소유.
/// 주석 갱신: 2026-12-18T10:57:11+09:00.
/// 현재 독립 한컴 2024 Print와 같은 줄바꿈을 확인했다. 82쪽의 `를 `,
/// `예방함으로써 산업재해`, ` 감소`는 서로 다른 TextRun이다. 기존 ignored
/// 검사가 한 TextRun에 모두 있을 것을 요구해 실패했으므로 같은 TextLine을 검사한다.
#[test]
fn issue_2308_short_rowbreak_child_wraps_where_the_authority_pdf_wraps() {
    let core = short_rowbreak_child_core();
    let p81 = core.build_page_render_tree(80).expect("render HWP PDF p81");
    assert!(
        !line_contains_text(&p81.root, "근로자와 부딪히는 등의 사고를"),
        "p81 must end this line before `를`"
    );
    let p82 = core.build_page_render_tree(81).expect("render HWP PDF p82");
    assert!(
        line_contains_text(&p82.root, "를 예방함으로써 산업재해 감소"),
        "p82 must begin the continuation after the p81-owned `사고`"
    );
}
