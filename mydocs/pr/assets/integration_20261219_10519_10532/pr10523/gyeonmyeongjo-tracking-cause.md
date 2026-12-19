# 한양견명조 굵기 전진 누락 보정 근거

대상은 PR #10523의 `samples/issue10520/1312000-201400067_restriction_overseas_study.hwp` 3쪽이다.
동일 입력과 기존 독립 한컴 2020 Print PDF를 사용한 현재 Mac의 devel 및 통합 후보 Native raw 값은
모두 86.12%이며, 두 페이지 PNG의 SHA-256은 동일하다. 원 PR은 99.41%, 통합 후보 fresh WASM은
99.94%였다.

원본 DocInfo 문자 모양 102에서 한글 슬롯은 `HY Gyeonmyeongjo` 유형 2, 영문 슬롯은
`Times New Roman` 유형 1이다. 연구진 명단은 13pt·굵게·장평 100%·자간 0%로 기록되어 있다.
PDF의 Type3 T6에서 인접한 한글 음절의 원점 전진은 1.0463~1.0556em이다.
첫 본문 TextRun 폭은 Native 272.9px, WASM 284.0px이다.

Native에서 실제 한양견명조 프로그램을 자동 인증하면 CFF 글꼴의 기본 전진을 사용하면서
원본 HFT의 굵기 추가 전진을 생략한다. `ENGMJ.otf`, `HGGMJ.otf` 공급을 각각 확인한
경우에도 86.12%다. 동일 글꼴 공급 상태에서 원본 프로그램 선택 인증 한 항목만 뺀
인과 확인은 100.00%였다. 이 설정은 진단에만 사용했다.

기존 `legacy_font_advances/tracking.rs`의 2020·2024 독립 Print 근거 기반 선언·실제 공급자
검증에 한글 및 영문 family를 추가한다. 실제 원본 HFT glyph의 굵기 전진 약 0.05em을
보존한다. 기존 CFF 반례와 TrueType 선언의 비적용 범위를 기존 회귀 테스트에 추가한다.
최종 판정은 원래 공급 환경에서 다시 빌드한 Native 및 fresh WASM과 보호문서 비교로 한다.

보정 커밋 `68a8ead3ea`와 family 판정 회귀 보강 `3391853362` 이후 새 Native
실행 파일을 빌드했다. 최초 조건 그대로 원본 3쪽을 재출력한 raw 판정값은 **100.00%**이다.
[이전 review](restriction-p3-before/native/review-003.png) · [이전 overlay](restriction-p3-before/native/overlay-003.png) ·
[보정 review](restriction-p3-after/native/review-003.png) · [보정 overlay](restriction-p3-after/native/overlay-003.png).
