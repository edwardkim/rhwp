# #10612 각주·미주 조회 JSON의 제어 문자

`upstream/devel` 2edbfad2c835dbf6c030ebbe1e11f17b02ae1e60에서 새 WASM으로 `samples/3-09월_교육_통합_2023.hwp`를 열고 `getFootnoteInfo(0,11,0)`의 반환값을 JSON.parse에 넘기면 제보와 같은 `Bad control character in string literal in JSON at position 94`가 발생한다. 본문과 중첩 경로가 함께 사용하는 `note_info_json`은 역슬래시와 따옴표만 이스케이프한다.

기존 `document_core::helpers::json_escape`를 재사용한다. 문단 원문 및 반환 필드, 쪽 배치, 파서와 저장 모델의 계약은 그대로 유지하면서 API 문자열만 유효하게 생성한다. 원본과 합성 각주·미주에서 왕복 검사를 수행한다.
