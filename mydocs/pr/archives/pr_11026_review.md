# PR #11026 검토 — 떠 있는 개체와 함께 있는 글자처럼 취급한 표의 줄 나눔

## 최종 판정

**승인**. Native와 fresh WASM의 모든 비교 쪽이 98% 이상이며 같은 조건의 원 PR 및 기준판 대비 하락이 없다.

대상은 누적 통합판이다. 원본 PR은 직접 병합하지 않는다. 통합 PR 최신 head의 필수 검사 성공, 병합 가능 상태와 작업지시자의 승인 범위를 확인한 뒤 병합한다.

## 접수 정보와 누적 적용

| 원 PR | 작성자 | 대상 | 변경 파일 | 추가 / 삭제 | 검토 당시 병합 상태 |
|---|---|---|---:|---:|---|
| #11026 | @turbobit | devel | 19 | +215 / −5 | MERGEABLE |

- [원 PR #11026](https://github.com/edwardkim/rhwp/pull/11026) · @turbobit · 검토자 @jangster77 · [원 head](https://github.com/edwardkim/rhwp/commit/55f7ba3818e5c2239b3c9e9fca155930ded5197a) `55f7ba3818e5c2239b3c9e9fca155930ded5197a`
- 원 PR CI NEUTRAL 1건, SKIPPED 8건, SUCCESS 31건 · [검사 내역](https://github.com/edwardkim/rhwp/pull/11026/checks)
- 기준판 `a124c511325be4b14ee621b1fce71589fdca66c7` 위 1번째 적용, Rust 검증 코드 `62dc5e8ae9e60a65570dfd2f36940ce331437c10`, Studio 포함 `193339e6938b32a3fe7981a16fc2a0e06abc1d03`, 최종 코드 `692856b53ed5e8edece128c8a7058f7b8ccf2c62`. [체리픽 이력](../assets/integration_11026_11054_20261228/picked.tsv)
- Closes [#10968](https://github.com/edwardkim/rhwp/issues/10968)
- `bf58a6dd264e22880c898cc4a5a1f497578b9054` → `887f26778972073697f1ba06ff09f0d797874873`
- `55f7ba3818e5c2239b3c9e9fca155930ded5197a` → `484179e501fb8eb604518bea0e41aaeffa3e2c2c`

## 변경과 검토 범위

같은 문단에 떠 있는 개체가 있을 때도 글자처럼 취급한 표의 폭을 줄의 사용량에 더한다. 단독 표와 글 앞·글 뒤·자리 차지 조합의 줄 끝을 비교했다.

## 메인터너 보정

기여자의 구현을 그대로 반영했다.


## 검증 입력과 결과

충족. 원 head와 통합판의 HWP·HWPX 및 한컴 인쇄본을 파일별로 대조했다. 아래는 두 버전에서 공통인 SHA-256이다.

- [inline-table-beside-float-width.hwp](https://github.com/edwardkim/rhwp/blob/55f7ba3818e5c2239b3c9e9fca155930ded5197a/samples/inline-table-beside-float-width/inline-table-beside-float-width.hwp) · `3ee978619356fcdb311cc6121c93d1cdbf3b91a639b84ef68b98ffda5d2568dd`
- [inline-table-beside-float-width-2024.pdf](https://github.com/edwardkim/rhwp/blob/55f7ba3818e5c2239b3c9e9fca155930ded5197a/pdf/inline-table-beside-float-width/inline-table-beside-float-width-2024.pdf) · `d31be9be7c4e25ee6233392a33db501b14121331d89b5ac4da08a206b95c3fea`

조판에 영향을 주므로 전쪽을 검증했다. Native와 Mac에서 새로 빌드한 WASM의 판정값은 [입력·글꼴·제출표 출처](../assets/integration_11026_11054_20261228/sources.json)와 [Studio 실행 결과](../assets/integration_11026_11054_20261228/studio.tsv)에 기록했다. 누락 쪽과 90% 미만 쪽은 모두 0개다. 공통 조판 원칙과 적용 경계는 [통합 검토](../assets/integration_11026_11054_20261228/README.md)를 따른다.

| 파일 | 경로 | 기준 → 후보 쪽수 | 전쪽 최저 | 확인한 쪽의 기준 → 후보 (%) |
|---|---|---:|---:|---|
| inline-table-beside-float-width.hwp | native | 1 → 1 | 100.00% → 100.00% | 1쪽 100.00 → 100.00 |
| inline-table-beside-float-width.hwp | wasm | 1 → 1 | 100.00% → 100.00% | 1쪽 100.00 → 100.00 |

원 PR 제출표보다 낮은 쪽은 없었다. [전쪽 비교](../assets/integration_11026_11054_20261228/matched.tsv) · [측정과 회귀](../assets/integration_11026_11054_20261228/README.md) · [보호 문서](../assets/integration_11026_11054_20261228/protected.tsv)

## 시각 증적과 남은 차이

- inline-table-beside-float-width 1쪽 native [비교판](../assets/integration_11026_11054_20261228/11026/native/inline-table-beside-float-width/review_001.png) · [오버레이](../assets/integration_11026_11054_20261228/11026/native/inline-table-beside-float-width/overlay_001.png)
- inline-table-beside-float-width 1쪽 wasm [비교판](../assets/integration_11026_11054_20261228/11026/wasm/inline-table-beside-float-width/review_001.png) · [오버레이](../assets/integration_11026_11054_20261228/11026/wasm/inline-table-beside-float-width/overlay_001.png)

## Merge 후 contributor PR comment 계획

표가 처리하는 너비를 확인하려고 표를 넣어 직접 편집했습니다. 떠 있는 개체가 있을 때도 단독 표와 같은 글자에서 줄이 끝났습니다.

병합 SHA로 고정한 원 PR 검토 기록과 위 비교판·오버레이를 첨부하고, 원 head와 판정, 보정 여부와 사유, 통합 PR과 CI 결과를 안내한다. [Visual Sweep 정본](../../manual/verification/visual_sweep_guide.md)에 따라 위 각 쪽의 두 경로를 대응하고 `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/integration_11026_11054_20261228/11026/` 아래의 비교판과 오버레이를 `--body-file`로 게시한다. API 재조회와 그림 응답 검사를 거친 뒤 종료한다.
