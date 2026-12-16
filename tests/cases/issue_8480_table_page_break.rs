//! 검사 유형: 관계형·고정형(전체 쪽수와 182쪽의 두 표 위쪽 선).
//! 주석 갱신: 2026-12-16 10:06:12 KST (Asia/Seoul).
//! 2026-12-16, 86c923d5ef. 독립 한컴 Print와 Native Skia / fresh WASM을
//! visual_sweep.py --silhouette-only --dpi 96으로 대조한 경계 보정 전 2px raw(%).
//! 증거: mydocs/pr/assets/issue_8480/{native,browser}/<번호>.tsv,
//! <번호>/{review,overlay}_<세 자리 쪽>.png. 수치는 Native/WASM 순서이다.
//! 같은 입력의 ODA 148~152쪽 검사는 issue_9060_oda_para_offset_table_next_page.rs에 있다.
//!
//! 748: samples/issue8480/prism-1351000-202000035.hwp
//! pdf/issue8480/prism-1351000-202000035-2024.pdf
//! 전체 123쪽, 최저 98.77/98.77%.
//! 49쪽 100.00/100.00%, 50쪽 100.00/100.00%, 51쪽 100.00/100.00%.
//!
//! 138: samples/issue8480/prism-1140100-201300006.hwp
//! pdf/issue8480/prism-1140100-201300006-2024.pdf
//! 전체 274쪽, 최저 98.11/98.15%.
//! 196쪽 100.00/100.00%, 197쪽 100.00/100.00%, 198쪽 100.00/100.00%.
//!
//! 581: samples/issue8480/prism-1130000-201100021.hwp
//! pdf/issue8480/prism-1130000-201100021-2024.pdf
//! 전체 214쪽, 최저 98.82/98.75%.
//! 147쪽 100.00/99.99%, 148쪽 100.00/99.99%, 149쪽 99.99/99.98%.
//! 181쪽 99.94/99.94%, 182쪽 99.95/99.95%, 183쪽 100.00/100.00%.
//!
//! 834: samples/issue8480/prism-1420000-201200012.hwp
//! pdf/issue8480/prism-1420000-201200012-2024.pdf
//! 전체 219쪽, 최저 98.75/98.71%.
//! 139쪽 100.00/99.78%, 140쪽 99.95/99.93%, 141쪽 100.00/99.79%.
//! 190쪽 100.00/99.99%, 191쪽 99.87/99.87%, 192쪽 99.91/99.91%.

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};
use std::path::Path;

#[derive(Default)]
struct Page {
    text: String,
    cells: Vec<(String, BoundingBox)>,
}

impl Page {
    fn collect(&mut self, node: &RenderNode, owner: Option<usize>) {
        let mut owner = owner;
        match &node.node_type {
            RenderNodeType::TableCell(_) => {
                owner = Some(self.cells.len());
                self.cells.push((String::new(), node.bbox));
            }
            RenderNodeType::TextRun(run) => {
                for c in run.text.chars().filter(|c| !c.is_whitespace()) {
                    self.text.push(c);
                    if let Some(i) = owner {
                        self.cells[i].0.push(c);
                    }
                }
            }
            _ => {}
        }
        for child in &node.children {
            self.collect(child, owner);
        }
    }

    fn cell(&self, label: &str) -> BoundingBox {
        let mut matches = self.cells.iter().filter(|(s, _)| s.contains(label));
        let (_, bounds) = matches.next().unwrap_or_else(|| panic!("셀 누락: {label}"));
        assert!(matches.next().is_none(), "셀 중복: {label}");
        assert!(bounds.height > 0.0 && bounds.width > 0.0);
        *bounds
    }
}

// 독립 Print에서 앞쪽 끝, 대상 쪽의 첫 내용과 마지막 내용, 뒤쪽 시작을 대조한다.
// 쪽마다 같은 머리행이 반복되므로 해당 구간에 한 번만 나오는 본문으로 구별한다.
fn boundary(file: &str, count: u32, page: u32, labels: [&str; 4]) -> Page {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/issue8480")
        .join(file);
    let core = DocumentCore::from_bytes(&std::fs::read(path).unwrap()).unwrap();
    assert_eq!(core.page_count(), count);
    let [before, current, after] = [page - 1, page, page + 1].map(|number| {
        let tree = core.build_page_render_tree(number - 1).unwrap();
        let mut p = Page::default();
        p.collect(&tree.root, None);
        p
    });
    let pages = [&before, &current, &after];
    for (label, index) in labels.into_iter().zip([0, 1, 1, 2]) {
        let hits = pages.map(|p| p.text.matches(label).count());
        assert_eq!(
            hits.iter().sum::<usize>(),
            1,
            "누락 또는 중복: {label} {hits:?}"
        );
        assert_eq!(hits[index], 1, "쪽 소속: {label} {hits:?}");
    }
    assert!(current.text.find(labels[1]).unwrap() < current.text.find(labels[2]).unwrap());
    current
}

#[test]
fn bus_measures_continue_before_housing() {
    let p = boundary(
        "prism-1351000-202000035.hwp",
        123,
        50,
        [
            "스마트홈지원-교통수단",
            "비도심지방자치단체",
            "이를해소할수있도록",
            "노인주거접근성,고령자지원",
        ],
    );
    p.cell("비도심지방자치단체");
}

#[test]
fn interview_questions_continue_in_order() {
    let p = boundary(
        "prism-1140100-201300006.hwp",
        274,
        197,
        [
            "인력이부족하지는않나요",
            "10)전반",
            "조정안을원치않는경우",
            "32)고충민원",
        ],
    );
    let first = p.cell("10)전반");
    let last = p.cell("조정안을원치않는경우");
    assert!(first.y + first.height <= last.y);
}

#[test]
fn luggage_and_furniture_precede_animal_sales() {
    let p = boundary(
        "prism-1130000-201100021.hwp",
        214,
        182,
        [
            "소비자분쟁해결기준",
            "가방류분쟁해결기준",
            "가구분쟁해결기준",
            "애완동물판매업의피해유형",
        ],
    );
    // 한글 2024 Print PDF의 수평 괘선 두 개. 용지 왼쪽 위 원점, pt × 96/72.
    // 캡션 앞 간격이 두 번 들어가면 내용 순서는 유지되지만 두 표가 모두 내려간다.
    let headers: Vec<_> = p.cells.iter().filter(|(text, _)| text == "현행").collect();
    assert_eq!(headers.len(), 2);
    for ((_, bounds), y) in headers.into_iter().zip([191.79, 363.60]) {
        assert!(
            (bounds.y - y).abs() <= 2.0,
            "표 위쪽 선: {} (Print {y})",
            bounds.y
        );
    }
    let bag = p.cell("제품구입후7일이내로서");
    let furniture = p.cell("계약금에서물품대금의10%를가산");
    assert!(bag.y + bag.height <= furniture.y);
}

#[test]
fn amendment_table_keeps_first_articles_together() {
    let p = boundary(
        "prism-1420000-201200012.hwp",
        219,
        191,
        [
            "국세체납처분의예",
            "신구조문대비표소기업",
            "소기업부분삭제",
            "이라함은소기업중상시근로자",
        ],
    );
    let purpose = p.cell("자유로운기업활동");
    let definition = p.cell("소기업부분삭제");
    assert!(purpose.y + purpose.height <= definition.y);
}

#[test]
fn numbered_note_keeps_its_last_line_with_the_consumer_case() {
    boundary(
        "prism-1130000-201100021.hwp",
        214,
        148,
        [
            "안내하는의미를가질뿐",
            "다른기준이나재판등에의한",
            "품질보증의의사가명시된것은",
            "어떠한해석에의하든분명한것은",
        ],
    );
}

#[test]
fn support_center_opinion_keeps_both_note_references() {
    boundary(
        "prism-1420000-201200012.hwp",
        219,
        140,
        [
            "특히센터는｢전자정부법｣",
            "자치단체의산하기관으로서",
            "09-0245참조",
            "앞서살펴보았던센터의법적",
        ],
    );
}
