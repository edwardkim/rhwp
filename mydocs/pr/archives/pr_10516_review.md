# PR #10516 리뷰 — TAC 도형 줄 접힘, 글상자 흐름 높이와 선문자 전진 (#10506)

## 최종 판정

**메인터너 보정 후 수용 가능 — #10506 해결 범위의 로컬 검증 완료.**

## 접수 정보

- 원 PR [#10516](https://github.com/edwardkim/rhwp/pull/10516), @planet6897, devel, reviewer jangster77.
- 원 head `8968947c8109a1d3096c2fb9f965a1ca926421c4`. 통합 기준 `0aff2078838df9bcac115b68f3d9997b5fe1884f`. 최신 head에서 전체 원본 40쪽과 기준 PDF를 요청하여 확보했다.
- 원본 `samples/issue10506/teacher-eval-survey-full40.hwp`, SHA-256 `c88b64c4f8966c0aab4e6fa5993d1cc75e6edb418603dba60a5921a24ab85573`. 기존 기준 `pdf/issue10506/teacher-eval-survey-full40-hancom2020.pdf`, 이전 SHA-256 `cc70879b1c385726c63a47d98b884ca280f5aa1da25362d12be4306176d2e7cd`, 최신 기준 SHA-256 `9ce9460ac84912a7067da33bd8c50ce57dadfd2c96ce4b51a9f027f445ac5009`. 한컴 2020(11.0.0.9172) Hancom PDF Print(1.3.0.550), A4 40쪽.

## 원 주장과 검토 범위

- 문단 중간 TAC 도형 전용 줄의 높이 접힘을 마지막 줄에 한정해 뒤 그림과 글상자 겹침을 해결한다.
- TAC 글상자 저장 줄의 끝과 위·아래 여백을 흐름 높이에 반영하며 회전·기울임·세로쓰기, 크기 보호와 편집된 줄의 기존 동작을 보존한다.
- 한양신명조 괘선 glyph의 1em 전진을 원본 규칙에 맞추고 기존 #8480 보호 다섯 글리프의 동작을 분리한다.
- 선문자 PUA의 0.5em 원본 전진을 표시 대체와 분리해 굴림체 글 표 폭을 복구하고 실제 U+2500의 1em 동작을 보존한다.

## 시각 대조

새로 설치한 가는각진제목체를 MCP 인쇄 환경에도 공급했다. 새 2020 Print PDF에서 실제 원본 글꼴이 포함되고 픽셀이 바뀐 전체 40쪽과 그림 발췌본은 새 인쇄본을 반영했다. 픽셀이 같은 목차·표 발췌본은 기존 신원을 유지했다. [PDF 대조](../assets/integration-20261218-10501-10510-10512/reference-reprint-validation.json) · [MCP 영수증](../assets/integration-20261218-10501-10510-10512/font-reprint-mcp-receipts.json).

원 head의 Native 및 fresh WASM을 같은 Mac·원본 글꼴·동일한 새 Print PDF로 독립 빌드했다. 총 100쪽에서 원 head 대비 점수 하락 0쪽이며, PNG 동일 100쪽이다. 전체 원본 40쪽 최저 Native 93.70%, WASM 93.72%. 목차 1쪽 93.68%는 원 head에서도 동일하다. 그림 발췌 Native 98.57%, WASM 98.56%; 표 발췌 Native 98.57%, WASM 98.58%. 원 PR이 분리한 글꼴/WMF의 기존 차이와 주장 방향의 보존을 확인했다. [원 head 전쪽 비교](../assets/integration-20261218-10501-10510-10512/original-10516-controls.json).

- [원본 Native TSV](../assets/integration-20261218-10501-10510-10512/claims/teacher-eval-survey-full40/native/silhouette.tsv) · [WASM TSV](../assets/integration-20261218-10501-10510-10512/claims/teacher-eval-survey-full40/wasm/silhouette.tsv)
- 그림 발췌 1쪽 Native [review](../assets/integration-20261218-10501-10510-10512/claims/teacher-eval-survey-p12-13/native/review-001.png) · [overlay](../assets/integration-20261218-10501-10510-10512/claims/teacher-eval-survey-p12-13/native/overlay-001.png), WASM [review](../assets/integration-20261218-10501-10510-10512/claims/teacher-eval-survey-p12-13/wasm/review-001.png) · [overlay](../assets/integration-20261218-10501-10510-10512/claims/teacher-eval-survey-p12-13/wasm/overlay-001.png).
- 표 발췌 1쪽 Native [review](../assets/integration-20261218-10501-10510-10512/claims/teacher-eval-survey-table-p19/native/review-001.png) · [overlay](../assets/integration-20261218-10501-10510-10512/claims/teacher-eval-survey-table-p19/native/overlay-001.png).
- 목차 2쪽 Native [review](../assets/integration-20261218-10501-10510-10512/claims/teacher-eval-survey-full40/native/review-002.png) · [overlay](../assets/integration-20261218-10501-10510-10512/claims/teacher-eval-survey-full40/native/overlay-002.png).

기존 대조에 동일한 글꼴 프로그램 환경을 재현했다. 새 글꼴 설치 후 실제 Studio의 목차·그림 발췌 4쪽이 요청된 CanvasKit을 선택해 렌더를 마쳤다. 목차 2쪽 glyphMapping 및 그림 발췌 1·2쪽 image:decodeFailed 경고는 원 head와 #10516 반영 전 후보 모두 동일하며, 최종 후보의 4쪽 PNG는 원 head와 바이트 단위로 일치한다. 해당 3쪽의 CanvasKit runtime readiness는 미통과로 명시하며 이번 통합에서 새로 생긴 회귀는 없다. [Studio 증적](../assets/integration-20261218-10501-10510-10512/font-installation-studio-validation.json). 전체 40쪽 원본의 신규 IR 검사에서 기존 devel·후보의 직렬화 정규화 값이 같음을 확인해 새 fixture의 독립 증거와 기준 행을 추가했다. [IR 원인](../assets/integration-20261218-10501-10510-10512/teacher-eval-full40-ir-normalization.md).

원 PR은 38쪽 휴먼명조의 `/` 간격·원문자 차이를 #10507, WMF 차트의 문자를 #10515로 분리했다. 2쪽의 목차에는 PDF의 한양신명조 TrueType 동반 글꼴과 Mac 공급 프로그램의 차이가 있다. 글꼴 대조 결과와 재현 범위를 기록한다.

## 공통 검사

최종 코드 검증 SHA `c5747177cc4cead3b305d25d86a717aa27966d77`. 최소 글꼴 격리 Mac의 전체 nextest 15,524 PASS, 0 FAIL, 43 skip. Native Skia 4,257 PASS, 0 FAIL. fmt·일반/WASM Clippy·workspace build/Clippy 및 생성 suite·unit tier 검사 통과. 최종 Native/fresh WASM 빌드와 이전 공식 릴리스 재열기, 실제 Studio 백엔드·편집 API 검사 완료. 새 인쇄본 반영 후 쪽수 검증 17건 통과. 보호문서 24종 × 2,632쪽의 Native·fresh WASM 총 5,264쪽 공식 두 자리 표시값 하락 0쪽·상승 0쪽으로 기록했다. 마지막 칸 나누기 변경은 편집 호출에만 적용하며 최종 바이너리의 대표 46쪽 PNG·TSV가 전쪽 동일했다. [공통 검증](../assets/integration-20261218-10501-10510-10512/validation.json) · [보호 전쪽](../assets/integration-20261218-10501-10510-10512/protected-validation.json) · [최종 바이너리 보호 재대조](../assets/integration-20261218-10501-10510-10512/protected-final-reuse.json). [통합 #10521 코드 head CI](https://github.com/edwardkim/rhwp/actions/runs/50338798955)와 [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/50344404321)를 포함한 34개 상태 성공, 6개 생략, 실패 0개. 정확한 원격 검증 SHA는 [코드 CI 증적](../assets/integration-20261218-10501-10510-10512/ci-code-head.json)에 고정했다. 문서 trailing head의 검사와 병합 확인을 이어간다.

## 병합 후 처리

통합 PR의 최종 병합 SHA에 고정된 개별 검토 및 실제 증적 링크를 원 PR 정식 리뷰로 게시한다. 연결된 해결 이슈와 원 PR의 리뷰 요청·종료 상태를 확인한다.
