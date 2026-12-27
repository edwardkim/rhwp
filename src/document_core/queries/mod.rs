mod body_page_fields;
mod bookmark_query;
pub use bookmark_query::{parse_bookmark_place, BookmarkHeaderFooter, BookmarkPlace};
mod cursor_nav;
mod cursor_rect;
pub(crate) mod doc_tree_nav;
/// 한컴 문서 정보 창의 문서 요약·그림 정보·저작권·개체 수.
pub mod document_info;
/// [#3828] `explain` 명령 전용 집계(각주/미주 개수) — 다른 조회가 채우지 못하는 구멍.
pub mod explain;
/// [#gym] `explore` 명령의 어포던스 라우터 — 기존 조회 개수에서 문서별 행동 메뉴를 유도.
pub mod explore;
mod flow_equation_hit;
mod story_geometry;
/// [#9748] ←/→ 가 글자처럼 취급한 표를 지나는 자리의 캐럿 이동 조회.
mod table_arrow_step;
pub mod text_anchor;
mod transformed_text;
// [#3281] `fields` CLI 가 필드 위치(NestedEntry)를 읽어야 하므로 공개한다.
// 읽기 전용 질의 모듈이며 `structure`·`rendering` 과 같은 가시성이다.
pub mod field_query;
mod font_decision;
mod font_metric_coverage;
pub mod form_action;
pub mod form_control;
mod form_query;
pub mod hwpctrl_sets;
pub mod hyperlink_geometry;
pub(crate) mod memo_query;
mod memo_shape_query;
pub mod object_description;
#[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
pub mod png_export;
pub mod rendering;
// [#3283] `grep` 이 같은 매칭 규칙(find_matches)을 쓰도록 크레이트 내부 공개.
/// [프롬프트 주입 방패] 문서 본문을 nonce 격벽으로 감싸 LLM 에 안전하게 넘긴다 — 읽기 전용.
pub mod armor;
/// 주소(구역·문단·페이지)를 가진 검색 — 조판 엔진이 있어야만 가능한 질의.
pub mod changed_pages;
/// 날짜·금액·수량을 주소와 함께 뽑는 추출 코어 — `grep` 과 같은 페이지 인덱스를 쓴다.
pub mod extract_data;
pub mod grep;
/// [#3787 S3] 은닉 텍스트 판정 — 흰 글씨/0pt/쪽 밖 텍스트를 읽기 전용으로 보고한다.
pub mod hidden_text;
/// [#3787 S2] 프롬프트 주입 신호 탐지 — 읽기 전용, 문서 무변경.
pub mod injection_scan;
/// 개요 번호 전용 탐색 메타데이터. 문단 모양의 Outline만 대상으로 한다.
pub mod navigation;
/// 각주·미주·머리말·꼬리말 글의 찾기와 모두 바꾸기.
mod note_search;
/// [#10643] 접근성 어댑터가 읽는 쪽별 본문 텍스트 범위.
pub mod page_text;
/// [#3719 §6-11] 공개 전 개인정보 탐지 — 읽기 전용 판정(마스킹은 CLI 의 치환 경로).
pub mod pii_scan;
pub(crate) mod search_query;
/// 숨은 마크(제로폭·호모글리프·공백 스테가노) 탐지 + 방어적 정화 코어 — 읽기 전용 판정.
pub mod stego_scan;
pub mod structure;
/// 무기화 문서 구조 위협 탐지 — 읽기 전용 안전 에어락(컨테이너·레코드 구조 층).
pub mod threat_scan;
// [#3719 §6-7] 표 ↔ CSV 변환 — `table_extract` 격자를 재사용하는 순수 변환 코어.
/// [#4100] 차트 데이터 ↔ CSV 행렬 (행=카테고리, 열=계열).
pub mod chart_csv;
/// [#4100] 문서 안 차트 열거와 ①② 슬롯 해석.
pub mod chart_extract;
pub mod table_csv;
pub mod table_extract;

pub(crate) mod content_fonts;
