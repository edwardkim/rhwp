# planet6897 조판 PR 검증 근거

2026년 12월 11일에 배치·렌더링 PR 네 건을 원 커밋 이력 그대로 병합했다. 병합 순서는 아래 표와 같다.

| 원 PR | 원 커밋 | 병합 커밋 | 검토 기록 |
| --- | --- | --- | --- |
| [#10123](https://github.com/edwardkim/rhwp/pull/10123) | `b62591fa7208044fb0cfb895844f549fe061fbcf` | [`d8e8b69d7d`](https://github.com/edwardkim/rhwp/commit/d8e8b69d7de8f5fc1f383eab0f85c38995a6f38d) | [검토 기록](../../archives/pr_10123_review.md) |
| [#10128](https://github.com/edwardkim/rhwp/pull/10128) | `3864292f8eca7c1039a0e1d640e8657b567dad28` | [`04435dd3f3`](https://github.com/edwardkim/rhwp/commit/04435dd3f3d73f7273408cc6bc2a558c2b2eac80) | [검토 기록](../../archives/pr_10128_review.md) |
| [#10182](https://github.com/edwardkim/rhwp/pull/10182) | `5d506abff770012db427bfb8fbbf15aba3a5a4b6` | [`b207471f95`](https://github.com/edwardkim/rhwp/commit/b207471f95a2802a50cddcdf7ab63e0d8fd7a178) | [검토 기록](../../archives/pr_10182_review.md) |
| [#10198](https://github.com/edwardkim/rhwp/pull/10198) | `7aabb2cf0f0ea5eaf4538cd0d0de5405ad8ab08c` | [`15f3462958`](https://github.com/edwardkim/rhwp/commit/15f3462958d30743efcb152d979cc1b4b86e06ed) | [검토 기록](../../archives/pr_10198_review.md) |

최종 코드 병합의 트리 `bde3334d141047088ff47752e4cc671af131d1b8`는 독립 비교를 실행한 `2ca0f83cd3189fddc3721911607088e084e0f22e`의 트리와 같다. 비교 기준 `devel`은 `eff4f9b5ee5b58f423649dd866a2682d7ddcf11f`였다.

## 문서 비교

- [목표 문서 전쪽 TSV](target-silhouette.tsv)는 Native Skia와 최적화 브라우저 WASM에서 각 564쪽을 비교했다. [입력·기준 PDF·해시·측정 조건](target-inputs.tsv)을 함께 기록했다.
- [보호 문서 전쪽 대조](protected-page-comparison.tsv)는 24종, 두 경로 합계 5,264행을 담았다. 기준과 후보의 페이지별 점수는 모두 같다. 하한에 못 미친 676행 중 610행은 PNG도 같고, 66행은 농업직업교육 보고서의 작은따옴표 보정 영역에서만 픽셀이 달랐다.
- [Native 그림 차이](protected-native-png-audit.tsv)와 [WASM 그림 차이](protected-wasm-png-audit.tsv)에 변경 쪽의 렌더 트리·픽셀 수·범위를 남겼다. [Native 따옴표 영역](protected-native-quote-region-audit.tsv)과 [WASM 따옴표 영역](protected-wasm-quote-region-audit.tsv)도 확인했다.
- 농업직업교육 보고서는 지정 `MG.TTF`를 확보하지 못해 두 버전에 `MunhwaGothicStd-Regular.otf`를 공급했다. 이 공급 조건을 포함한 기존 하한 차이는 작업지시자의 이번 네 PR 한정 승인을 적용했다.

## 대표 직접 비교

- [구미시 조례 서식과 경찰대학 보고서 43쪽 WASM](wasm-target-comparison.png)
- [작은따옴표 415쪽 Native](quote-415-native-comparison.png) · [WASM](quote-415-wasm-comparison.png)
- [경찰대학 보고서 43쪽 Native](police-043-native-comparison.png)
