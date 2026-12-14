# 2026-12-14 통합 검토

시각 증적의 코드 `0919eea10a4b8a259889ae7f88af006e17e0ea44`.
검토 대상 17개 문서의 Native와 fresh WASM 각 210쪽에 98.00% 미만이 없습니다.
Native 최저 98.34%, fresh WASM 최저 98.31%입니다.
최소 글꼴 환경의 전체 회귀는 15,156건 통과, 46건 제외입니다.
Mac에서는 Docker 없이 저장소 스크립트로 fresh WASM을 빌드했습니다.
[보호 검증](protection/README.md)에서 두 출력 경로의 5,264쪽과 환경별 하한을 확인한 1쪽을 기록했습니다.

고정한 devel 대비 검토 문서 420쪽에 하락이 없었습니다. 원 제출 표와 차이가 있던 4개 PR은 원 head·후보를 같은 원본·Print·글꼴 조건으로 재출력하여 페이지별 하락 0쪽을 확인했습니다. [devel 대비 대조](devel-comparison.json) · [원 PR head 재출력 대조](author-paired-audit.json)

Native Skia 라이브러리와 전용 검사 21개 모듈, 신규·변경 표본 보안 검사, Native·WASM·워크스페이스 Clippy, release 빌드·라이브러리·문서 검사, Studio TypeScript·테스트·실제 편집과 재저장 검사를 완료했습니다. [댓글에서 사용할 증적 선정](contributor-comment-plan.json)

| 원 PR | 검토 기록 |
| --- | --- |
| [#10273](https://github.com/edwardkim/rhwp/pull/10273) | [개별 검토](../../archives/pr_10273_review.md) |
| [#10274](https://github.com/edwardkim/rhwp/pull/10274) | [개별 검토](../../archives/pr_10274_review.md) |
| [#10275](https://github.com/edwardkim/rhwp/pull/10275) | [개별 검토](../../archives/pr_10275_review.md) |
| [#10276](https://github.com/edwardkim/rhwp/pull/10276) | [개별 검토](../../archives/pr_10276_review.md) |
| [#10280](https://github.com/edwardkim/rhwp/pull/10280) | [개별 검토](../../archives/pr_10280_review.md) |
| [#10281](https://github.com/edwardkim/rhwp/pull/10281) | [개별 검토](../../archives/pr_10281_review.md) |
| [#10282](https://github.com/edwardkim/rhwp/pull/10282) | [개별 검토](../../archives/pr_10282_review.md) |
| [#10283](https://github.com/edwardkim/rhwp/pull/10283) | [개별 검토](../../archives/pr_10283_review.md) |
| [#10290](https://github.com/edwardkim/rhwp/pull/10290) | [개별 검토](../../archives/pr_10290_review.md) |
| [#10291](https://github.com/edwardkim/rhwp/pull/10291) | [개별 검토](../../archives/pr_10291_review.md) |
| [#10294](https://github.com/edwardkim/rhwp/pull/10294) | [개별 검토](../../archives/pr_10294_review.md) |
| [#10295](https://github.com/edwardkim/rhwp/pull/10295) | [개별 검토](../../archives/pr_10295_review.md) |
| [#10296](https://github.com/edwardkim/rhwp/pull/10296) | [개별 검토](../../archives/pr_10296_review.md) |
| [#10321](https://github.com/edwardkim/rhwp/pull/10321) | [개별 검토](../../archives/pr_10321_review.md) |
| [#10322](https://github.com/edwardkim/rhwp/pull/10322) | [개별 검토](../../archives/pr_10322_review.md) |
| [#10324](https://github.com/edwardkim/rhwp/pull/10324) | [개별 검토](../../archives/pr_10324_review.md) |
