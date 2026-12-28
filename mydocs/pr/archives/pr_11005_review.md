# PR #11005 검토 — 수식과 글자처럼 취급하는 표의 기준선

## 최종 판정

**승인**. 검토한 문서 2종은 Native와 fresh WASM 각각 82쪽이며 각 쪽의 raw 실루엣이 98% 이상이다. 통합 PR의 원격 검사는 별도로 확인한다.

## 접수 정보

- [#11005](https://github.com/edwardkim/rhwp/pull/11005) · @turbobit · [원본 커밋](https://github.com/edwardkim/rhwp/commit/40200ee56b291da1816cb6acfe69095601f02e5f) `40200ee56b291da1816cb6acfe69095601f02e5f`
- 지정 검토자 @jangster77 · [원 PR CI](https://github.com/edwardkim/rhwp/actions/runs/52155145815) 성공 31건, 건너뜀 8건, 중립 1건.
- 기준판 `9e96b23e110c27bf0a0144466a42d674bc3a4d63`, 렌더러 `962c8ac5e836d0c861c86da88bd7237a07850a41`. [체리픽 이력](../assets/integration_11005_11034_20261228/picked.tsv) 중 1번째 PR이며 적용 중 코드 충돌은 없었다.
- `285a8ac5c5` → `40e1fe8266`, `40200ee56b` → `e21e8b4bbb`
- Closes [#10988](https://github.com/edwardkim/rhwp/issues/10988)

## 변경과 검토 범위

한 줄 안의 분수와 표·그림 높이만 비교하면 기준선 위쪽을 더 많이 차지하는 개체가 밀린다. 표와 수식의 기준선 위 길이를 따로 구한 뒤 그 최댓값으로 줄 기준선을 정하는지 살폈다. 원본 아홉 줄에서 분수와 표의 상대 위치를 확인했다.

## 메인터너 보정

기여자의 구현을 그대로 수용했다. 검증 환경의 차이는 코드 변경 사유로 삼지 않았다.

## 검증과 직접 판독

한 쪽 견본은 Native 95.66% → 99.97%, WASM 95.67% → 99.97%다. 추가로 도시생태계 지침 81쪽 전체를 확인했다. 45쪽의 수식과 표가 같은 줄에 남고 도표의 연결선도 유지된다. 표 높이를 1,000·1,500·3,000 HU로 달리한 편집본은 HWP와 HWPX를 두 번씩 저장·재열기해도 각 기준선이 유지됐다.

| 문서 | 기준 → 후보 쪽수 | 인쇄본 쪽수 | Native 최저 | WASM 최저 |
|---|---:|---:|---:|---:|
| inline-object-baseline.hwp | 1 → 1 | 1 | 99.97% | 99.97% |
| urban-ecosystem-guidelines.hwpx | 81 → 81 | 81 | 99.74% | 99.75% |

제출한 원 PR과 같은 쪽을 비교해 낮아진 판정은 없다.

[측정 조건 및 회귀](../assets/integration_11005_11034_20261228/README.md) · [전쪽 비교표](../assets/integration_11005_11034_20261228/matched.tsv) · [쪽별 이미지](../assets/integration_11005_11034_20261228/images.md) · [보호 문서](../assets/integration_11005_11034_20261228/protected.tsv)

대표 견본 `inline-object-baseline` 1쪽의 [native review](../assets/integration_11005_11034_20261228/11005/native/inline-object-baseline/review_001.png) · [native overlay](../assets/integration_11005_11034_20261228/11005/native/inline-object-baseline/overlay_001.png) · [wasm review](../assets/integration_11005_11034_20261228/11005/wasm/inline-object-baseline/review_001.png) · [wasm overlay](../assets/integration_11005_11034_20261228/11005/wasm/inline-object-baseline/overlay_001.png)

## Merge 후 contributor PR comment 계획

분수와 표가 나란히 있는 줄에서 개체 높이와 기준선 위 길이를 구분한 처리를 확인했습니다. 높이가 다른 표 세 가지로 편집하고 두 형식으로 두 번씩 다시 열어도 기준선이 유지됐습니다.

검토 head와 위 판정, 병합된 통합 PR, 회귀·CI 결과를 함께 안내한다. 이 PR의 [쪽별 이미지](../assets/integration_11005_11034_20261228/images.md)에서 각 주장에 대응하는 Native와 WASM 비교판과 오버레이를 병합 SHA로 고정해 표시한다. 보정이 있으면 이유와 커밋 링크를 포함한다.
