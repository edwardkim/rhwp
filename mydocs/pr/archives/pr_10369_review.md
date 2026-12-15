# PR #10369 리뷰 — 문단 블록을 가져올 때 각주와 미주 보존

## 최종 판정

**메인터너 보정 후 수용 가능 — 문단 가져오기에서 각주·미주 보존 범위의 로컬 검증 완료.**

## 접수와 체리픽

- [원 PR #10369](https://github.com/edwardkim/rhwp/pull/10369) · 작성자 `semanticist21` · 원 head `d9d8fc4e0194c88fa9bf794ec425cbcaec76e41e`.
- 통합 순서 2번. 1개 커밋을 충돌 없이 적용했다. 적용 SHA는 `0609d74edb`이다. 기준판은 `39de0c7a465e065ccd130d130c8f7fa106e7e8f0`이다.
- 원 PR head의 일반 CI 통과를 확인했다. 비교 대상 및 통합 후보의 결과는 아래 검증에 기록한다.

## 메인터너 보정 사유

문단 블록의 각주와 미주를 함께 가져오는 기능을 확인했다. 원 PR의 각주 재번호는 구역마다 1부터 매기는 helper를 사용했다. 대상 문서가 5부터 시작하는 각주를 가지고 있으면, 가져온 뒤 원래 각주 번호까지 1·2로 바뀌는 문제가 있다.

보정 커밋은 `2220004e28ccb983ef35d78676e65f5716bb62ae`이다. 기존 각주 모양 기능에서 쓰는 번호 갱신 경로를 연결해 대상 구역의 시작 번호와 번호 이어 세기를 보존한다. 미주 갱신은 실제 미주가 들어온 경우 수행하고, 기존의 대상 문서 미주 모양을 따른다.

## 검증 결과

- `tests/cases/paragraph_block_import_notes.rs`의 공개 문단 가져오기 API를 사용한다. 각주·미주가 들어간 HWP/HWPX 원본을 열어 기존 각주 앞에 넣고, 대상 구역의 시작 번호 1과 5를 각각 확인했다. 원 PR에서 5 시작 반례가 1·2로 잘못 매겨져 실패했고, 보정본은 집중 검사 2건을 통과했다.
- 저장 → 다시 열기 → 재저장 → 다시 열기에서 HWP와 HWPX 양쪽의 번호와 각주 본문을 확인했다. [최종 로컬 검증](../assets/integration_10366_10369_20261215/validation.json)
- 페이지 레이아웃이나 인쇄 방식은 기존 경로를 사용한다. 변경 영역은 가져오기·반복의 편집 트랜잭션이다.

## 리베이스로 반영한 기능 검증

[#10372](https://github.com/edwardkim/rhwp/pull/10372)에서 #10238을 먼저 반영했다. 기존 통합 후보 #10373의 나머지 12개 커밋을 `39de0c7a465e065ccd130d130c8f7fa106e7e8f0` 위로 충돌 없이 옮겼다. 새 코드 후보는 `2220004e28ccb983ef35d78676e65f5716bb62ae`이다. 최신 devel의 뒤이은 문서 이동과 오늘할일 변경도 병합 시뮬레이션에서 확인했다.

## Merge 후 contributor PR comment 계획

각주·미주를 지원한 원 변경과 대상 구역 번호 규칙을 연결한 메인터너 보정 사유를 설명한다. HWP와 HWPX 재저장, fresh WASM 여덟 조합을 실행한 결과를 연결한다.

최종 fresh WASM에서 `HwpDocument.importParagraphBlock`로 HWP/HWPX 원본을 가져오고 같은 형식과 교차 형식으로 각각 재저장했다. 여덟 조합 모두 각주 5·6과 미주 1 및 본문을 보존했다. [WASM 실행 증적](../assets/integration_10366_10369_20261215/wasm-import-notes.json)

새 devel의 그림 밑줄 재현본 4종 10쪽과 #10366의 공개 문서 4종 15쪽을 두 백엔드로 각각 출력했다. 기준판과 후보의 PNG 및 점수가 총 50개 쪽·출력 경로에서 같았다. Studio가 최종 WASM을 로드하고 CanvasKit으로 공고문 1쪽을 그린 것도 확인했다. [리베이스 후 쪽별 대조](../assets/integration_10366_10369_20261215/claim-pages.tsv) · [CanvasKit 입찰 공고문 1쪽](../assets/integration_10366_10369_20261215/10372/gne/studio-canvaskit-page-001.png)

최소 글꼴 환경의 전체 회귀 15,238건과 Native Skia 4,280건이 통과했다. 보호문서 24종의 5,264개 쪽·출력 경로 조합에서 공식 하한 미달, 기준판 대비 하락 및 누락은 모두 없었다. [검증과 출처](../assets/integration_10366_10369_20261215/validation.json) · [보호문서 판정](../assets/integration_10366_10369_20261215/protected-verdict.json)

[통합 PR #10376](https://github.com/edwardkim/rhwp/pull/10376)의 [검토 기록](pr_10376_review.md)에서 정확한 코드 후보의 CI와 후속 범위를 확인할 수 있다.
