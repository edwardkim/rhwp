# PR #10761 검토 — 자리차지 표·그림 배치와 HWPX 저장 보존

## 최종 판정

**승인.** 원 PR 5건의 개별 검토와 통합 후보 코드의 로컬·원격 검증을 완료했다.
코드 CI는 제출 head `f02ee3bb064a3e023a68c46558e3f451e494e930`에서 통과했다.
병합은 문서 후행 커밋의 required check와 원 PR head 재확인이 끝난 뒤 진행한다.

[코드 CI 결과](../assets/issues-oldest-batch32-20261224/code-ci.json) ·
[로컬 검증](../assets/issues-oldest-batch32-20261224/local-validation.json) ·
[통합 순서와 확인 항목](pr_10761_review_impl.md).

## 코드 CI

코드 head `f02ee3bb064a3e023a68c46558e3f451e494e930`에서 검사 성공 31개, 생략 7개, 중립 0개를 확인했다. [CI](https://github.com/edwardkim/rhwp/actions/runs/51531376607) · [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/51531376272) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/51531376566) · [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/51531376336) · [Proptest roundtrip](https://github.com/edwardkim/rhwp/actions/runs/51531376306) · [Print receipt index](https://github.com/edwardkim/rhwp/actions/runs/51531378107).

## 원 PR과 검토 범위

- [#10752](pr_10752_review.md) 금칙 문자와 MS_WORD 개별 호환 설정 저장 보존.
- [#10753](pr_10753_review.md) 글맵시·알 수 없는 개체 저장 보존 및 공개 Rust 필드명 보정.
- [#10755](pr_10755_review.md) 앞 표의 띠를 가로지르는 표의 배치.
- [#10756](pr_10756_review.md) 이월된 자리차지 그림의 순서와 남은 높이.
- [#10757](pr_10757_review.md) 어울림 그림 뒤 새 쪽의 표 배치.

Native·fresh WASM 조판 66쪽은 모두 98% 이상이며 devel·원 PR보다 낮아진 쪽은 없다.
정본 보호 5,264쪽의 표시값도 모두 유지됐다. 독립 인쇄와 재현 자료는 개별 검토와
[종합 비교표](../assets/issues-oldest-batch32-20261224/geometry-source-pr-comparison.json)에 기록했다.

## 병합 뒤 확인

완료 대상 이슈는 #10691, #10692, #10693이다. 병합 SHA에 고정한 증거 댓글을 게시하고 상태를 확인한다.
원 PR 5건에는 개별 Comment review와 해당 증적을 게시한 뒤 정확한 원 head를 재확인해 종료한다.
최종 devel 동기화, 검토 전용 브랜치 정리와 실행 시간 자료 게시를 확인한다.
