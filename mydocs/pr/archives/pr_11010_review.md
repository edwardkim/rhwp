# PR #11010 검토 — 표 속성 편집 후 줄 다시 나누기

## 최종 판정

**승인**. 검토한 문서 1종은 Native와 fresh WASM 각각 1쪽이며 각 쪽의 raw 실루엣이 98% 이상이다. 통합 PR의 원격 검사는 별도로 확인한다.

## 접수 정보

- [#11010](https://github.com/edwardkim/rhwp/pull/11010) · @turbobit · [원본 커밋](https://github.com/edwardkim/rhwp/commit/93ccc7d4c4faf1f1c38481889f30245219c52dae) `93ccc7d4c4faf1f1c38481889f30245219c52dae`
- 지정 검토자 @jangster77 · [원 PR CI](https://github.com/edwardkim/rhwp/actions/runs/52181014755) 성공 31건, 건너뜀 8건, 중립 1건.
- 기준판 `9e96b23e110c27bf0a0144466a42d674bc3a4d63`, 렌더러 `962c8ac5e836d0c861c86da88bd7237a07850a41`. [체리픽 이력](../assets/integration_11005_11034_20261228/picked.tsv) 중 3번째 PR이며 적용 중 코드 충돌은 없었다.
- `c90f3bbd2e` → `bb734365fa`, `93ccc7d4c4` → `7160c71c90`
- Closes [#10969](https://github.com/edwardkim/rhwp/issues/10969)

## 변경과 검토 범위

본문은 표가 글줄에서 차지하는 폭과 높이가 바뀔 때만 다시 조판한다. 중첩 표는 칸 경로에서 표가 속한 문단의 폭 변화를 확인한다. 떠 있는 표와 글자처럼 취급하는 표를 오가는 편집, 바깥 여백, 중첩 칸을 따로 검사했다.

## 메인터너 보정

기여자의 구현을 그대로 수용했다. 검증 환경의 차이는 코드 변경 사유로 삼지 않았다.

## 검증과 직접 판독

저장된 완성 견본은 두 경로 모두 100.00%다. 이 수치만으로 편집 결함을 판정할 수 없어 WASM에서 표를 글 앞으로·글 뒤로·위아래로 전환하고 다시 글자처럼 취급하도록 바꿨다. 여백 변경까지 포함한 7가지 편집에서 기존판은 4개가 기대 줄과 달랐다. 후보에서는 모두 일치했고 두 형식으로 두 번 저장해 다시 연 뒤에도 유지됐다.

| 문서 | 기준 → 후보 쪽수 | 인쇄본 쪽수 | Native 최저 | WASM 최저 |
|---|---:|---:|---:|---:|
| table-property-rewrap.hwp | 1 → 1 | 1 | 100.00% | 100.00% |

제출한 원 PR과 같은 쪽을 비교해 낮아진 판정은 없다.

[측정 조건 및 회귀](../assets/integration_11005_11034_20261228/README.md) · [전쪽 비교표](../assets/integration_11005_11034_20261228/matched.tsv) · [쪽별 이미지](../assets/integration_11005_11034_20261228/images.md) · [보호 문서](../assets/integration_11005_11034_20261228/protected.tsv)

대표 견본 `table-property-rewrap` 1쪽의 [native review](../assets/integration_11005_11034_20261228/11010/native/table-property-rewrap/review_001.png) · [native overlay](../assets/integration_11005_11034_20261228/11010/native/table-property-rewrap/overlay_001.png) · [wasm review](../assets/integration_11005_11034_20261228/11010/wasm/table-property-rewrap/review_001.png) · [wasm overlay](../assets/integration_11005_11034_20261228/11010/wasm/table-property-rewrap/overlay_001.png)

## Merge 후 contributor PR comment 계획

저장된 문서를 열어 보는 데 그치지 않고, 표의 배치 방식과 바깥 여백을 직접 변경했습니다. 기존판에서 줄이 맞지 않던 네 경우를 포함해 일곱 편집 모두 HWP와 HWPX 재저장 후에도 줄이 맞았습니다.

검토 head와 위 판정, 병합된 통합 PR, 회귀·CI 결과를 함께 안내한다. 이 PR의 [쪽별 이미지](../assets/integration_11005_11034_20261228/images.md)에서 각 주장에 대응하는 Native와 WASM 비교판과 오버레이를 병합 SHA로 고정해 표시한다. 보정이 있으면 이유와 커밋 링크를 포함한다.
