# PR #10735 리뷰 — 27차 외부 PR 통합

## 최종 판정

**승인.** 원 PR 7건을 통합했으며 별도 메인터너 보정 2건과 테스트 보강 1건의 최종 로컬 검증 및 code head CI를 완료했다. 문서-only trailing head의 실제 필수 검사와 최신 devel 병합 가능 상태를 확인한 뒤 병합한다.

## 범위와 원 PR 판정

기준 devel `d480ff322e371b579ef9feec6a57df2887f316d5`, 검증한 제품·테스트 소스 `5cdb896fdd85544c712d00372b253df9647da08c`, 제출 code head `c5efd548cddd37dcd3886ea434363162fa87ef67`. 원 PR별 reviewer jangster77 지정, 최신 원 head, 개별 및 누적 병합 시뮬레이션 충돌 없음 여부를 확인했다.

| 원 PR | 관련 issue | 판정 | 검토 기록 |
| --- | --- | --- | --- |
| #10719 | #10718 | 승인 | [초기화 실패 전달](pr_10719_review.md) |
| #10721 | #10720 | 승인 | [외부 HTML 글자색](pr_10721_review.md) |
| #10727 | #10722 | 승인 | [빈 첫 칸 병합](pr_10727_review.md) |
| #10728 | #10723 | 메인터너 보정 후 수용 가능 | [병합 셀 모서리 선](pr_10728_review.md) |
| #10729 | #10724 | 승인 | [한글 조합 깜박임](pr_10729_review.md) |
| #10730 | #10725 | 승인 | [테두리 굵기](pr_10730_review.md) |
| #10731 | #10726 | 메인터너 보정 후 수용 가능 | [내부·외부 선](pr_10731_review.md) |

원 기여의 수정 뒤 #10728의 유효한 무테두리 ID 0 처리(`d38da6b7ac`), #10731의 방향 변경 mask(`5f815aeb5e`)를 보정하고 #10727의 첫 칸 누름틀 보존 테스트(`5cdb896fdd`)를 추가했다. 보정 원인·전후 검증은 개별 문서에 연결했다.

## 최종 로컬 검사

- Rust nextest 15,941/15,941 통과, 기존 skip 43, 실패 0. fmt, Native/WASM Clippy, workspace build/all-targets Clippy 및 suite/tier 검사 통과. 최소 글꼴 격리 실제 회귀 1/1 통과.
- Studio unit 3,061건, SDK 40건, binding 7건 통과. Typecheck·실제 fresh WASM을 사용하는 Studio build 및 Chrome E2E 11건 통과. 외부 HTML의 본문과 어두운·밝은 셀을 HWP/HWPX 각 2회 저장·재열기해 실제 글자와 색이 동일함을 확인했다.
- 실제 편집으로 만든 HWP/HWPX 8문서의 Native/WASM 저장본 바이트가 일치했다. 독립 한컴 2024 데스크톱 13.0.0.4225 Hancom PDF Print에 대한 Native 8쪽 및 fresh WASM 8쪽의 raw 실루엣 모두 100.00%, 미대응 픽셀 및 98% 미만 0쪽. 기존 읽기·조판·렌더러·글꼴 공급 경로는 변경하지 않았으므로 직전 #10733의 정본 5,264쪽 검증을 활용했다.
- [공통 검증과 원본·인쇄 출처](../assets/issues-oldest-batch27-20261224/README.md) · [로컬 결과 및 source/build 식별자](../assets/issues-oldest-batch27-20261224/local-validation.json) · [전쪽 표](../assets/issues-oldest-batch27-20261224/visual-comparison.tsv).

## code head GitHub CI

`c5efd548cddd37dcd3886ea434363162fa87ef67`의 [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/51433958809), [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/51433958393), [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/51433958524), [adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/51433958531), [Proptest](https://github.com/edwardkim/rhwp/actions/runs/51433958501), [Print receipts](https://github.com/edwardkim/rhwp/actions/runs/51433958546), [최종 CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/51438525846) 모두 성공했다. 검사 41개 중 성공 33, skip 7, neutral 1, 실패/대기 0이었다. code head의 mergeable=`MERGEABLE`, mergeStateStatus=`CLEAN`을 확인했다. trailing head는 현재 작성 단계로, 해당 head의 실제 fast-pass 및 required check를 완료한 뒤 병합한다.

## 병합 후 처리

최신 devel을 동기화한 뒤 병합 SHA에 고정된 이미지와 개별 검토 링크를 사용해 관련 issue 7건에 증거 댓글을 게시하고 닫는다. 원 PR 7건에는 지정 리뷰어의 정식 Comment 리뷰를 제출하고 reviewer 요청 정리 후 원 PR을 종료한다. duration 게시 확인과 local/remote branch 및 검토 전용 output/target 정리를 수행한다.
