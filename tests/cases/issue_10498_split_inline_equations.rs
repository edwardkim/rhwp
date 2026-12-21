//! 관계형·고정형: 분할 문단의 인라인 수식은 실제 줄의 쪽에 각각 한 번 등록된다.

use std::path::Path;

#[test]
fn equations_follow_their_inline_lines_across_page_boundary() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("samples/issue10498/repro_split_eq.hwp");
    let document = rhwp::DocumentCore::from_bytes(&std::fs::read(path).unwrap()).unwrap();
    let pages = document.dump_page_items_json(None);
    let mut equation_pages = Vec::new();
    for page in pages.as_array().unwrap() {
        for column in page["columns"].as_array().unwrap() {
            for item in column["items"].as_array().unwrap() {
                if item["kind"] == "shape" && item["control"]["type"] == "equation" {
                    equation_pages.push((
                        page["pageIndex"].as_u64().unwrap(),
                        item["controlIndex"].as_u64().unwrap(),
                    ));
                }
            }
        }
    }
    equation_pages.sort_unstable();
    assert_eq!(document.page_count(), 3);
    assert_eq!(
        equation_pages,
        (0..9).map(|control| (1, control)).collect::<Vec<_>>()
    );
}
