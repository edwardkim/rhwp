# PR #11014 검토 — 빈 행의 쪽 배치와 차례의 오른쪽 탭

## 최종 판정

**승인**. 검토한 문서 1종은 Native와 fresh WASM 각각 165쪽이며 각 쪽의 raw 실루엣이 98% 이상이다. 통합 PR의 원격 검사는 별도로 확인한다.

## 접수 정보

- [#11014](https://github.com/edwardkim/rhwp/pull/11014) · @planet6897 · [원본 커밋](https://github.com/edwardkim/rhwp/commit/1cf86cdc636d4cf4b637347e38f2dbc028f70472) `1cf86cdc636d4cf4b637347e38f2dbc028f70472`
- 지정 검토자 @jangster77 · [원 PR CI](https://github.com/edwardkim/rhwp/actions/runs/52190872532) 성공 34건, 건너뜀 7건, 중립 0건.
- 기준판 `9e96b23e110c27bf0a0144466a42d674bc3a4d63`, 렌더러 `962c8ac5e836d0c861c86da88bd7237a07850a41`. [체리픽 이력](../assets/integration_11005_11034_20261228/picked.tsv) 중 5번째 PR이며 적용 중 코드 충돌은 없었다.
- `c60eb1ab41` → `0dda98dda0`, `e7c843d6a4` → `665817d60e`, `d7a8263196` → `2c870b3d27`, `1cf86cdc63` → `b4db1f3f11`
- 외부 문서 이슈 참조. 해당 저장소의 상태는 변경하지 않는다.

## 변경과 검토 범위

문서 이슈 [#861](https://github.com/planet6897/rhwp-issue-docs/issues/861)의 165쪽 보고서로 차례의 탭 끝, 쪽 끝의 빈 행, 구형 수식 배치를 구분해 확인했다. 원 PR의 글꼴 환경 설정 파일을 기준판과 후보에 동일하게 공급했다.

## 메인터너 보정

기여자의 구현을 그대로 수용했다. 검증 환경의 차이는 코드 변경 사유로 삼지 않았다.

## 검증과 직접 판독

Native에서 2쪽은 90.09% → 98.60%, 21~23쪽은 각각 95.92%·97.59%·97.67%에서 100.00%가 됐다. 83쪽은 90.23% → 99.49%다. 113·117쪽의 계속 표도 확인했다. 기여자가 설명한 83쪽 밑줄 끝 공백의 가운데 정렬 차이는 남는다. 그 차이까지 해결했다고 판정하지 않았다.

| 문서 | 기준 → 후보 쪽수 | 인쇄본 쪽수 | Native 최저 | WASM 최저 |
|---|---:|---:|---:|---:|
| resettled-housing-report.hwp | 165 → 165 | 165 | 98.60% | 98.55% |

제출 TSV보다 낮았던 측정은 22건이다. 원 PR의 검토 커밋을 다시 빌드하고 같은 문서, 인쇄본, 글꼴 목록, 호환 세대, 96 DPI와 출력 경로를 적용해 대조했다. 재측정에서 후보가 원 PR보다 낮은 쪽은 없다. [해당 쪽의 픽셀 비교](../assets/integration_11005_11034_20261228/rgb.tsv)와 [원 PR 재측정](../assets/integration_11005_11034_20261228/matched.tsv)에서 확인할 수 있다.

[측정 조건 및 회귀](../assets/integration_11005_11034_20261228/README.md) · [전쪽 비교표](../assets/integration_11005_11034_20261228/matched.tsv) · [쪽별 이미지](../assets/integration_11005_11034_20261228/images.md) · [보호 문서](../assets/integration_11005_11034_20261228/protected.tsv)

대표 견본 `resettled-housing-report` 22쪽의 [native review](../assets/integration_11005_11034_20261228/11014/native/resettled-housing-report/review_022.png) · [native overlay](../assets/integration_11005_11034_20261228/11014/native/resettled-housing-report/overlay_022.png) · [wasm review](../assets/integration_11005_11034_20261228/11014/wasm/resettled-housing-report/review_022.png) · [wasm overlay](../assets/integration_11005_11034_20261228/11014/wasm/resettled-housing-report/overlay_022.png)

## Merge 후 contributor PR comment 계획

165쪽 전체를 대조하고 차례 21~23쪽과 계속 표를 확인했습니다. 83쪽의 수식 개선과 기재해 주신 끝 공백 정렬 차이도 구분해 기록했습니다.

검토 head와 위 판정, 병합된 통합 PR, 회귀·CI 결과를 함께 안내한다. 이 PR의 [쪽별 이미지](../assets/integration_11005_11034_20261228/images.md)에서 각 주장에 대응하는 Native와 WASM 비교판과 오버레이를 병합 SHA로 고정해 표시한다. 보정이 있으면 이유와 커밋 링크를 포함한다.
