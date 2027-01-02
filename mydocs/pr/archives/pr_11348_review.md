# PR #11348 셀프 리뷰 — #11307 R1 PDF 가져오기 분리 wasm 모듈

- 검토 head: `25ad722f8b21ee6a597806371f65eecd93afb1d2` (base devel `a28e2f4061`), 작성자 겸 검토 기록: edwardkim 세션.
- 기록 정본: [R1 계획·결과](../../working/task_m100_11307_stage1.md).

## 범위 요약

export 표면 게이트(`pdf-import-wasm-surface/-preview`)로 본편 번들에서 PDF
파서·코덱을 DCE 탈락시키고(22.91 MiB, gzip **8.75, −23%**), 분리 모듈
`wasm-modules/rhwp-pdf-wasm`(19.86 MiB, gzip 7.69)을 Worker 가 PDF 첫 열기
때만 lazy 로드한다. `PdfEditorReopen`·정책 조회는 본편 잔류로 재열기 계약
보존, npm 배포는 full 구성 무변경. Lighthouse 67→70(FCP 1.8→1.3s).

## 코드 리뷰(/code-review high, 전체 diff)

발견 2건(important) — 모두 보정 완료(`25ad722f8b`):
1. 분리 모듈 render 요청의 fatal TypeError → `PDF_RENDER_UNSUPPORTED` 비치명
   응답 + 세션 생존 e2e 단언 2건.
2. production 번들에서 분리 모듈 누락 시 조용한 폴백 → deploy-pages 에 dist
   asset·worker chunk 참조 검증 단계 추가.

## CI 보정 이력

- `bdc680155d`: 루트 wasm-pack 기본 빌드의 분리 cdylib 오염(pkg/rhwp.js 소실)
  → crate 를 default-members 밖 wasm-modules/ 로 이동.
- `ac88b2be80`: crates.io standalone CLI default features 동기화 계약.

## 검증

Rust lint 묶음 전체(fmt·clippy 3종·workspace build·suite manifest base 비교) ·
lib 3,799 · 통합 nextest 492/492(#4129 1건은 스레드 병렬 전역 카운터 오염 —
단건·nextest 격리 통과, 코드 무관) · tsc 0 · npm test 3,153 · 세션 30 ·
edit-pipeline 49 · **분리 e2e 10단언**(1·21쪽 PDF, lazy·쪽수 일치·표면
부재·폴백 없음·render 비치명·세션 생존) · studio build · 조판 로직 비접촉.
최신 devel(`03adf40a18`) merge-tree 0, 병합 트리 컴파일·npm 3,194 통과.

## head CI

[code head `25ad722f8b21ee6a597806371f65eecd93afb1d2`](https://github.com/edwardkim/rhwp/commit/25ad722f8b21ee6a597806371f65eecd93afb1d2):
skipped 8, success 34, 실패 0건(안정화 가드 2연속).

## 판정

충족 — 병합 가능(작업지시자 사전 승인: "CI 통과하면 셀프 리뷰 후 머지까지").
