# 통합 PR #10250 검토 기록

## 최종 판정

**메인테이너 보정 후 수용, 일반 병합 완료.** 2026-12-13 02:28 KST에 edwardkim이 작성한 [PR #10250](https://github.com/edwardkim/rhwp/pull/10250)을 [`1a62728a8d`](https://github.com/edwardkim/rhwp/commit/1a62728a8da0848612b1c38f796487bebea1524f)으로 `devel`에 반영했다. 네 원 PR 모두 GitHub에서 병합 상태를 확인했다. 각 원 커밋이 병합 커밋의 조상이며, 병합 후 트리 `16c0470ca2c2070893f4fcf1cdbb3f331292e3df`는 검증한 제출본과 같다.

[보완 계획과 조판 경로](planet6897_20261212_review_impl.md) · [로컬 검증과 후속 확인 요청](../assets/planet6897-20261212/maintainer/final/README.md) · [입력과 전쪽 결과](../assets/planet6897-20261212/submit/README.md)

| 원 PR | 이슈 | 기여 커밋 | 개별 검토 |
|---|---|---|---|
| [PR #10223](https://github.com/edwardkim/rhwp/pull/10223) | [이슈 #10217](https://github.com/edwardkim/rhwp/issues/10217) | [`13b0bb2ac0`](https://github.com/edwardkim/rhwp/commit/13b0bb2ac0b857f47534148ac9d9e9a2b4e0242c) | [판정과 종료 근거](pr_10223_review.md) |
| [PR #10227](https://github.com/edwardkim/rhwp/pull/10227) | [이슈 #8382](https://github.com/edwardkim/rhwp/issues/8382) | [`69a7688eb1`](https://github.com/edwardkim/rhwp/commit/69a7688eb14a84c0cc85d9ef57cdfa8d273a1f4f) | [판정과 종료 근거](pr_10227_review.md) |
| [PR #10229](https://github.com/edwardkim/rhwp/pull/10229) | [이슈 #10183](https://github.com/edwardkim/rhwp/issues/10183) | [`5274c115a5`](https://github.com/edwardkim/rhwp/commit/5274c115a546bd4e1d450cb66de0afc147dbe590) | [판정과 종료 근거](pr_10229_review.md) |
| [PR #10232](https://github.com/edwardkim/rhwp/pull/10232) | [이슈 #10224](https://github.com/edwardkim/rhwp/issues/10224) | [`849d222a67`](https://github.com/edwardkim/rhwp/commit/849d222a67f2bdb473c1dcdf6e07c3b0567a4cdd) | [판정과 종료 근거](pr_10232_review.md) |

## 검증과 남은 차이

- 통합 기준 `73ccd52b823934158cb9988a35605fc593a56360`과 제출 커밋 [`7d30d08862`](https://github.com/edwardkim/rhwp/commit/7d30d088626351717c351d6d893f9d467ce2613d)을 병합 직전에 재확인했다. [필수 CI](https://github.com/edwardkim/rhwp/actions/runs/48998476907)와 CodeQL, Render Diff, Adapter, Proptest, Print 검사가 성공했다. 확인한 검사 39건 중 33건이 성공했고 6건은 조건에 따라 생략됐다. [최초 정책 실행](https://github.com/edwardkim/rhwp/actions/runs/48998476817)은 `pull_request_target` 제한으로 시작되지 않았고, [최종 정책 감사](https://github.com/edwardkim/rhwp/actions/runs/49002289218)가 동일 기준과 제출 커밋에서 성공했다. [셀프 리뷰](https://github.com/edwardkim/rhwp/pull/10250#pullrequestreview-6314354229)를 공개했다.
- 목표 34종 603쪽과 별도 대조군 52쪽을 Native Skia와 새 브라우저 WASM에서 대조했다. 같은 환경에서 다시 측정한 원 커밋 대비 652행의 하락은 0건이다. 전체 회귀 15,034건과 Native Skia 4,257건이 통과했다.
- [보호 5,264행](../assets/planet6897-20261212/maintainer/final/protected-review.md) 중 684행의 기존 미달과 대체 글꼴로 확인한 농업직업교육 보고서 272·541쪽의 4행을 이번 통합에 한해 수용했다. 541쪽 Native는 99.74%에서 99.73%로 낮아졌지만 표 아래 선은 한컴 위치에 맞았다. 정본과 허용 글꼴 목록은 유지했다.
- [실행 시간 갱신](https://github.com/edwardkim/rhwp/actions/runs/49004007118)이 측정값을 게시했다. [자동 종료 실행](https://github.com/edwardkim/rhwp/actions/runs/49004007129)은 종료 참조를 찾지 못해 이슈 4건이 열려 있었다. 운영 기록을 반영한 뒤 각 이슈에 해결 근거를 남겨 종료하고 원 PR에는 감사와 검토 결론을 댓글 리뷰로 게시한다. 이전 후속 확인 요청은 병합 조건과 구분한다.

## Merge 후 contributor PR comment 계획

원 PR별 위 검토 기록과 [그림 목록](../assets/planet6897-20261212/closure/panels.tsv)을 따른다. 그림 경로는 `mydocs/pr/assets/planet6897-20261212/` 기준이다. `submit/`은 제품 병합 커밋, `closure/`는 운영 기록 커밋에 고정한다. 각 쪽의 검증 출력과 인쇄 PNG 해시를 [쪽별 원장](../assets/planet6897-20261212/maintainer/final/pages.tsv)과 대조했다.
