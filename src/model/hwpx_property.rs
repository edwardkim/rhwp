//! HWPX의 표시·출력 설정 가운데 편집 엔진이 직접 계산하지 않는 선택 속성.

/// 소유 개체와 함께 복사하는 속성 트리. 요소 이름은 지원하는 스키마에서만 선택한다.
/// 수치의 표기, 빈 속성과 자식 순서를 보존하고 XML 이스케이프는 출력할 때 한 번 적용한다.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct HwpxProperty {
    pub(crate) tag: &'static str,
    pub(crate) attributes: Vec<(String, String)>,
    pub(crate) value: String,
    pub(crate) children: Vec<HwpxProperty>,
}
