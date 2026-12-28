# PR #11008 검토 — 칸 첫 문단의 앞 글줄과 안쪽 표의 시작 위치

## 최종 판정

**승인**. 검토한 문서 4종은 Native와 fresh WASM 각각 11쪽이며 각 쪽의 raw 실루엣이 98% 이상이다. 통합 PR의 원격 검사는 별도로 확인한다.

## 접수 정보

- [#11008](https://github.com/edwardkim/rhwp/pull/11008) · @planet6897 · [원본 커밋](https://github.com/edwardkim/rhwp/commit/7813d703fb718f5762618dd860228ebd20feb7ae) `7813d703fb718f5762618dd860228ebd20feb7ae`
- 지정 검토자 @jangster77 · [원 PR CI](https://github.com/edwardkim/rhwp/actions/runs/52179718122) 성공 31건, 건너뜀 8건, 중립 1건.
- 기준판 `9e96b23e110c27bf0a0144466a42d674bc3a4d63`, 렌더러 `962c8ac5e836d0c861c86da88bd7237a07850a41`. [체리픽 이력](../assets/integration_11005_11034_20261228/picked.tsv) 중 2번째 PR이며 적용 중 코드 충돌은 없었다.
- `7813d703fb` → `e53d1a387c`
- Closes [#10997](https://github.com/edwardkim/rhwp/issues/10997)

## 변경과 검토 범위

칸의 첫 문단에 글줄이 먼저 있고 뒤에 표가 자기 줄을 갖는 경우를 살폈다. 문단을 배치할 때 앞 간격을 뺀 커서를 그대로 쓰면 안쪽 표가 2,000 HU, 96 DPI에서 약 26.7px 위로 올라간다. 배치된 자기 줄의 위끝을 사용하고, 그 줄이 없는 이어받기 조각은 기존 계산을 유지한다. 칸 세로 정렬과 실제 표의 저장 줄을 나눠 확인했다.

## 메인터너 보정

기여자의 구현을 그대로 수용했다. 검증 환경의 차이는 코드 변경 사유로 삼지 않았다.

## 검증과 직접 판독

청원 의결서와 위 정렬 변형의 Native 판정은 각각 52.80% → 100.00%다. 두 파일 모두 WASM에서도 100.00%다. 비교용 문서의 차례 3쪽 끝 번호에는 기존 수평 차이가 보인다. 기여의 대상인 칸 안 표와 구분해 원 PR과 동일 조건으로 다시 확인했다.

| 문서 | 기준 → 후보 쪽수 | 인쇄본 쪽수 | Native 최저 | WASM 최저 |
|---|---:|---:|---:|---:|
| nontac_declared_height_shrink.hwpx | 5 → 5 | 5 | 98.84% | 98.81% |
| petition_review_resolution.hwp | 1 → 1 | 1 | 100.00% | 100.00% |
| petition_review_resolution_top_aligned.hwpx | 1 → 1 | 1 | 100.00% | 100.00% |
| 156739836-float-prefix-row-reduced.hwpx | 4 → 4 | 4 | 99.84% | 99.84% |

제출 TSV보다 낮았던 측정은 8건이다. 원 PR의 검토 커밋을 다시 빌드하고 같은 문서, 인쇄본, 글꼴 목록, 호환 세대, 96 DPI와 출력 경로를 적용해 대조했다. 재측정에서 후보가 원 PR보다 낮은 쪽은 없다. [해당 쪽의 픽셀 비교](../assets/integration_11005_11034_20261228/rgb.tsv)와 [원 PR 재측정](../assets/integration_11005_11034_20261228/matched.tsv)에서 확인할 수 있다.

[측정 조건 및 회귀](../assets/integration_11005_11034_20261228/README.md) · [전쪽 비교표](../assets/integration_11005_11034_20261228/matched.tsv) · [쪽별 이미지](../assets/integration_11005_11034_20261228/images.md) · [보호 문서](../assets/integration_11005_11034_20261228/protected.tsv)

대표 견본 `petition_review_resolution` 1쪽의 [native review](../assets/integration_11005_11034_20261228/11008/native/petition_review_resolution/review_001.png) · [native overlay](../assets/integration_11005_11034_20261228/11008/native/petition_review_resolution/overlay_001.png) · [wasm review](../assets/integration_11005_11034_20261228/11008/wasm/petition_review_resolution/review_001.png) · [wasm overlay](../assets/integration_11005_11034_20261228/11008/wasm/petition_review_resolution/overlay_001.png)

## Merge 후 contributor PR comment 계획

청원 의결서 원본과 위 정렬 변형에서 안쪽 표가 문단 앞 간격만큼 위로 올라가는 현상이 사라졌습니다. Native와 WASM 모두 두 문서에서 100.00%였습니다.

검토 head와 위 판정, 병합된 통합 PR, 회귀·CI 결과를 함께 안내한다. 이 PR의 [쪽별 이미지](../assets/integration_11005_11034_20261228/images.md)에서 각 주장에 대응하는 Native와 WASM 비교판과 오버레이를 병합 SHA로 고정해 표시한다. 보정이 있으면 이유와 커밋 링크를 포함한다.
