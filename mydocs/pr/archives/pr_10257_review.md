# PR #10257 문단 번호 및 수식 통합 검토

**메인테이너 보정 후 수용.** [PR #10257](https://github.com/edwardkim/rhwp/pull/10257) · [`5020388dea`](https://github.com/edwardkim/rhwp/commit/5020388dea3e30b6808d284d2a4a4ab1a9842c0c) → `devel` [`944643d5e2`](https://github.com/edwardkim/rhwp/commit/944643d5e2aaa6dcfcd890a6396807659bdeb989) · 2026-12-13 10:46 KST

작성자와 셀프 리뷰어는 edwardkim이다. [셀프 리뷰](https://github.com/edwardkim/rhwp/pull/10257#pullrequestreview-6316839866) 뒤 일반 병합했다. 기존 `devel` [`46e99245f7`](https://github.com/edwardkim/rhwp/commit/46e99245f7e81b4b7aa80eef4c7185dd0947d545)과의 병합 트리 `4d66cfdd510a557958af4224204a59d3f3e43eb4`가 제출 트리와 같다. 원 기여자는 RionHwang0 님이다.

| 원 PR과 검토 커밋 | 개별 검토 | 이슈 | 병합 후 확인 |
|---|---|---|---|
| [PR #10241](https://github.com/edwardkim/rhwp/pull/10241) [`cc0a99630b`](https://github.com/edwardkim/rhwp/commit/cc0a99630bf0db26dc1cc8fca4bb0340e499609e) | [검토 기록](pr_10241_review.md) | [이슈 #10073](https://github.com/edwardkim/rhwp/issues/10073) | 자동 종료 확인 |
| [PR #10244](https://github.com/edwardkim/rhwp/pull/10244) [`d1d80e919f`](https://github.com/edwardkim/rhwp/commit/d1d80e919f7ff4813c27ee573d778a00b93f5d22) | [검토 기록](pr_10244_review.md) | [이슈 #10147](https://github.com/edwardkim/rhwp/issues/10147) | 인접 수식 명령 대조를 위해 열어 둠 |
| [PR #10245](https://github.com/edwardkim/rhwp/pull/10245) [`291464082f`](https://github.com/edwardkim/rhwp/commit/291464082f1a1e2f9b64534ff3c5f34dc92f8af6) | [검토 기록](pr_10245_review.md) | [이슈 #10149](https://github.com/edwardkim/rhwp/issues/10149) | 자동 종료 확인 |

[자동 종료 작업](https://github.com/edwardkim/rhwp/actions/runs/49052857407) 뒤 두 이슈의 완료를 확인했다. [실행 시간 갱신](https://github.com/edwardkim/rhwp/actions/runs/49052857391)은 별도로 확인한다.

## 변경과 검증 범위

- 시작 번호의 중복 가산을 제거하고 본문·캡션 등의 계수 순서를 맞췄다. 두 번째 문단부터 9로 시작하면 26·9·10·11이 된다. HWP·HWPX 저장 20건과 Chrome에서의 재시작 9건을 확인했다.
- `Vert`의 이중선과 전진폭을 보완했다. 원 기여와 별도로 혼합 철자 네 가지를 일반 문자로 남기고 글자 테두리의 끝을 복원했다. `bOld/bolD`, `aTop/atoP`, `hAt/haT`와 `Sqrt`는 한컴과 차이가 남아 있다.
- 첨자와 맞닿은 괄호에는 0.10em을 적용하고 명시한 공백은 유지했다. 수식 줄 변경으로 재발한 [이슈 #7640](https://github.com/edwardkim/rhwp/issues/7640) 미주 밀림은 [`76c906ef37`](https://github.com/edwardkim/rhwp/commit/76c906ef373ab98d212e0bd360903e2d71906352)에서 고쳤다.
- [보완 계획과 원인](pr_10241_review_impl.md) · [독립 인쇄, 저장, 편집 및 조판 결과](../assets/rionhwang0-20261213/maintainer-review.md) · [원본별 1쪽 비교 그림과 수치](../assets/rionhwang0-20261213/closure/panels.tsv)

제품과 검사가 포함된 [`e4ed3a383e`](https://github.com/edwardkim/rhwp/commit/e4ed3a383ee352ad33a8e8f16ebff10cc41d7be1)에서 Rust 15,059건과 Native Skia 4,257건이 통과했다. [한컴 2020 인쇄 14쌍](../assets/rionhwang0-20261213/print-receipts.json)을 확인했다. 세 원본은 Native·브라우저 WASM에서 1쪽씩 2px 실루엣 일치율 100.00%였다. 각 PR 검토 문서에 내용 픽셀 지표와 확대 판독 결과를 구분해 기록했다.

## 한정 수용

[보호 24종의 5,264행](../assets/rionhwang0-20261213/renew-protected-diff.tsv)은 기준판과 수치와 PNG가 모두 같다. 공식 하한 미달 701행(Native 458, WASM 243), [이슈 #5854](https://github.com/edwardkim/rhwp/issues/5854) 대조본 1쪽과 인접 명령 1쪽의 기존 차이를 이번 병합에 한해 수용했다. 농업직업교육 보고서에만 Native의 `mg.ttf`와 WASM의 `MunhwaGothicStd-Regular.otf`를 사용해 각각 609쪽을 대조했다. 판정 기준은 유지했다.

## GitHub 검사

[초기 정책 실행](https://github.com/edwardkim/rhwp/actions/runs/49049158277)은 작업 생성 전 `startup_failure`로 종료됐다. 같은 제출 커밋에서 아래 6개 워크플로와 최종 정책 검사가 성공했다.

[Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/49049158489) · [CI](https://github.com/edwardkim/rhwp/actions/runs/49049158518) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/49049158587) · [Print receipt index](https://github.com/edwardkim/rhwp/actions/runs/49049158473) · [Proptest roundtrip](https://github.com/edwardkim/rhwp/actions/runs/49049158570) · [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/49049158470) · [최종 정책 감사](https://github.com/edwardkim/rhwp/actions/runs/49052777093)
