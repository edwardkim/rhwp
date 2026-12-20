# 제10차 오래된 이슈 통합 검증

기준 `4c2b23ac86c12319856a49f3b2d947d5c48c139b`, 최종 제품 코드 `b3a648b64b8b420895b372195a5fee0f9521d779`. Mac 사용자 글꼴 격리에서 회귀를 실행했고, 실제 설치 글꼴을 공급하는 Visual Sweep은 독립 데스크톱 Hancom PDF Print 기준으로 96 DPI raw 실루엣을 측정했다. WASM은 호스트 `wasm-pack --no-opt` fresh 빌드다.

| 이슈 | 분석·증거 |
| --- | --- |
| #9431 | [음수 머리 표](9431/analysis.md), [Native](9431/native/silhouette.tsv), [WASM](9431/wasm/silhouette.tsv) |
| #9432 | [단 우측 표](9432/analysis.md), [Native](9432/native/silhouette.tsv), [WASM](9432/wasm/silhouette.tsv) |
| #9433 | [PDF 글꼴 DB 재사용](9433/analysis.md) |
| #9439 | [WMF 저장](9439/analysis.md), [MCP 인쇄 54쪽 직접 비교](9439/mcp-print-comparison.json), [Native 원본](9439/native/original/silhouette.tsv), [Native 변환본](9439/native/converted/silhouette.tsv), [WASM 원본](9439/wasm/original/silhouette.tsv), [WASM 변환본](9439/wasm/converted/silhouette.tsv) |
| #9485 | [HWP3 할당 한도](9485/analysis.md) |
| #9566 | [저장·재열기](9566/analysis.md), [실제 WASM](9566/preserved-output/wasm-replay.json) |
| #9570 | [첨자 계약](9570/analysis.md), [Native](9570/native-original.tsv), [WASM](9570/wasm-original.tsv) |
| #9576 | [번호 재조판](9576/analysis.md), [WASM 실제 재생](9576/final-wasm-replay.jsonl) |
| #9615 | [Canvas 요청](9615/analysis.md), [WASM 실제 재생](9615/final-wasm-replay.txt) |
| #9622 | [범위 삭제](9622/analysis.md), [Native deleteRange](9622/native/deleteRange/silhouette.tsv), [WASM deleteRange](9622/wasm/deleteRange/silhouette.tsv), [Native deleteText](9622/native/deleteText/silhouette.tsv), [WASM deleteText](9622/wasm/deleteText/silhouette.tsv) |

## 외부 기여 원 PR

- [#10557 리뷰](../../archives/pr_10557_review.md) · [체리픽 충돌 해결](pr10557/cherry-pick-conflict.md)
- [#10558 리뷰](../../archives/pr_10558_review.md)
- [#10560 리뷰](../../archives/pr_10560_review.md)

## 전체 검증

- [전체 nextest](final-nextest.json) 및 [집중 회귀·보안 발췌](final-nextest-excerpt.txt): 15,667 passed, 0 failed, 43 skipped.
- [Native Skia](final-native-skia.json): 4,257 passed, 0 failed, CI release-test 통합 모듈 21개 모두 완료.
- [Rust lint 및 기능 확인](final-lint.json): 기본·WASM32·workspace·no-default Clippy 통과. ureq 기본 포함, no-default 제외.
- 정본 보호 24문서 × Native/fresh WASM 각 2,632쪽, 전체 5,264쪽 하락 0, 상승 0. [Native](protected/native-results.json), [WASM](protected/wasm-results.json). 문서별 TSV는 `protected/native/` 및 `protected/wasm/`에 연결했다. 편람 검사도 포함하여 중복 실행하지 않았다.

- Workspace build 종료 0, doc test 8건 통과·3건 무시·실패 0. [같은 Mac에서 #10557 원 head 대조](pr10557/same-mac-original-comparison.json)와 [최신 원 head 리베이스 검토](pr10557/latest-source-audit.md).

제출 직전 #10559 릴리즈 준비 PR이 독립적으로 병합되었다. 최신 base `57f2b9bf85a6e115b4cead057776c68af639f8cd`와 후보의 `git merge-tree --write-tree`는 충돌 없이 통과했다. 새 base의 제품 변경은 버전과 암호 HWP 문서 속성 레코드 위치 처리이며 이번 비암호 조판 검증과 제품 변경 영역의 입력이 겹치지 않는다. 검증한 코드 head를 유지하고 최신 base와의 실제 CI를 확인한다. [제출 직전 병합 시뮬레이션](latest-base-preflight.json).

추가 MCP 영수증 검토에서 서버가 HWP 입력의 스크립트를 자동 비활성화한 `scripts_disabled` 표식을 반환했음을 확인했다. 실제 인쇄 경로는 모두 Hancom PDF 2020 driver one-up이고 다운로드 SHA·쪽수·작업 ID가 일치한다. 원본 KAF HWPX Print는 `input_preprocess: none`으로 공개 oracle 감사에서 `verified`이며, 스크립트 비활성 표식이 있는 HWP 인쇄는 공개 oracle 등록 기준상 `candidate`로 기록된다. 기존 독립 KAF Print 유지 및 저장·재열기 직접 비교의 증거와 함께 사용하고, 등록된 정본 oracle로 표시하지 않는다. [실제 서버 인쇄·감사 증거](print-provenance.json).

HWP 다섯 입력의 `Scripts/DefaultJScript` 실물 스트림도 해제해 확인했다. KAF 변환본은 빈 스트림이며 다른 네 입력은 기본 Documents/Document 객체 선언만 존재한다. 내용이나 배치를 변경하는 명령은 없다. 따라서 실제 서버의 스크립트 안전 처리로 편집·조판 비교 범위가 달라지지 않음을 확인했다. 이 실물 검토와 공개 oracle의 `candidate` 상태는 각각 유지한다.
