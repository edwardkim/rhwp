# #6757 호환 PDF 글꼴 선택 관측

Issue: #6757

[요청과 착수 기록](https://github.com/edwardkim/rhwp/issues/6757)에서 요구하는 값은 조판 글자별 폭 출처와 호환 PDF의 실제 글꼴 파일·face·glyph다. `64b8a95918`에서 `export-pdf saved/blank_hwpx.hwpx --backend svg --font-observation prepare --json`은 옵션 오류(exit 2)다. 기존 공개 API도 이 두 단계를 연결한 결과를 반환하지 않는다.

#4961과 #4967의 글꼴 추적은 원본 문자와 폭 결정의 관계를 기록한다. #2269의 고정된 PDF 변환 경로와 #3773의 페이지 단위 폴백을 확인했다. `src/document_core/queries/font_decision.rs`의 추적에는 실제 PDF 글리프가 없고 `src/renderer/pdf.rs`에서 폰트 선택과 합성 굵기·기울임을 처리한 뒤 `usvg::Tree`를 변환한다. PDF 파일의 서브셋 이름이나 요청 글꼴 이름으로 실제 사용 프로그램을 역추정할 수 없다.

## 검증 계획

인쇄 트리의 추적과 변환에 쓰는 트리의 glyph를 쪽별로 대조한다. 명시적 관측에서만 글꼴 바이트의 SHA-256, face index, 원래 glyph ID를 연결한다. 원본 위치가 없는 글자, 불완전한 추적, 다대일 결합, 미지원 상태, 재시도·누락은 결과를 발행하기 전에 거부한다. 준비 모드는 PDF 파일을 쓰지 않으며 완료 모드는 실제 출력에 결속한다. 정상 출력의 SHA-256·래스터 동일성, 거부 경로와 기존 호출의 호환성을 검증한다.


## 공개 명령 스키마의 일치

후보 `370c7e75a6`에서 `capabilities`의 `export-pdf` 항목에 관측 모드를 추가한 뒤 `export-capabilities-schema`의 `Command` 선언이 이를 누락해 `schema_matches_live_capabilities_output`이 실패했다. 관측 기능이 있는 명령의 선택 속성으로 등록하며 하위 객체에서 SVG 경로, JSON 사용 조건, 두 모드와 응답 필드 목록을 명시한다. 기존 명령에 새 필드를 요구하지 않는다.
