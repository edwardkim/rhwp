# PR #11017 검토 — 쪽을 여는 표·그림과 칸 안 저장 줄의 경계

## 최종 판정

**메인터너 보정 후 승인**. 검토한 문서 8종은 Native와 fresh WASM 각각 32쪽이며 각 쪽의 raw 실루엣이 98% 이상이다. 통합 PR의 원격 검사는 별도로 확인한다.

## 접수 정보

- [#11017](https://github.com/edwardkim/rhwp/pull/11017) · @planet6897 · [원본 커밋](https://github.com/edwardkim/rhwp/commit/416e7bb427b86e2dc9d8a99108ed48719cd03638) `416e7bb427b86e2dc9d8a99108ed48719cd03638`
- 지정 검토자 @jangster77 · [원 PR CI](https://github.com/edwardkim/rhwp/actions/runs/52212736771) 성공 66건, 건너뜀 14건, 중립 0건.
- 기준판 `9e96b23e110c27bf0a0144466a42d674bc3a4d63`, 렌더러 `962c8ac5e836d0c861c86da88bd7237a07850a41`. [체리픽 이력](../assets/integration_11005_11034_20261228/picked.tsv) 중 6번째 PR이며 적용 중 코드 충돌은 없었다.
- `d9a57a949b` → `4c15dcc1b6`, `3222638f82` → `7ea18295c2`, `416e7bb427` → `962c8ac5e8`
- Closes [#10984](https://github.com/edwardkim/rhwp/issues/10984) · Closes [#10985](https://github.com/edwardkim/rhwp/issues/10985) · Closes [#10986](https://github.com/edwardkim/rhwp/issues/10986) · Closes [#10999](https://github.com/edwardkim/rhwp/issues/10999) · Closes [#11000](https://github.com/edwardkim/rhwp/issues/11000) · Closes [#11001](https://github.com/edwardkim/rhwp/issues/11001) · Closes [#11002](https://github.com/edwardkim/rhwp/issues/11002) · Closes [#11003](https://github.com/edwardkim/rhwp/issues/11003)

## 변경과 검토 범위

한 줄 속 표의 이중 계산, 강제 줄바꿈 뒤 빈 줄, 쪽 중간의 저장 줄 되감기, 자리 차지 그림 뒤의 그림 줄, 표 첫 조각의 높이, 음수 줄 간격, 앞 쪽 글상자와 다음 쪽 표, 한 칸 표의 남은 자리까지 여덟 견본으로 구분했다.

## 메인터너 보정

[eaf0918ef4](https://github.com/edwardkim/rhwp/commit/eaf0918ef4629d823007453fb07fb4dfde788681)에서 증적 TSV 25개를 LF로 통일했다. 차이 검사에서 CRLF가 매 행의 불필요한 공백으로 검출됐기 때문이다. 행별 데이터와 실행 코드는 유지했다. [보정 근거](../assets/integration_11005_11034_20261228/integration.md)

## 검증과 직접 판독

기존판에서 9·4·9·2·2쪽이던 다섯 견본이 인쇄본의 8·3·8·4·3쪽과 맞았다. 쪽수가 달랐던 문서의 기존판 점수는 빈칸으로 두었다. 강제 줄바꿈 뒤 2쪽은 Native 21.81% → 99.82%, 음수 간격 표는 72.70% → 98.78%로 바뀌었다.

| 문서 | 기준 → 후보 쪽수 | 인쇄본 쪽수 | Native 최저 | WASM 최저 |
|---|---:|---:|---:|---:|
| inline-table-line-ending-with-break.hwpx | 2 → 2 | 2 | 99.82% | 99.82% |
| stored-ladder-restart-inside-page.hwp | 9 → 8 | 8 | 99.56% | 99.02% |
| text-line-with-inline-table.hwpx | 4 → 3 | 3 | 100.00% | 100.00% |
| float-box-after-inline-table-line.hwpx | 3 → 3 | 3 | 99.94% | 99.94% |
| one-cell-table-with-restarted-lines.hwp | 9 → 8 | 8 | 100.00% | 100.00% |
| picture-line-after-floating-picture.hwp | 2 → 4 | 4 | 100.00% | 100.00% |
| table-line-with-negative-spacing.hwp | 1 → 1 | 1 | 98.78% | 98.77% |
| table-with-first-fragment-height.hwpx | 2 → 3 | 3 | 100.00% | 100.00% |

제출 TSV보다 낮았던 측정은 7건이다. 원 PR의 검토 커밋을 다시 빌드하고 같은 문서, 인쇄본, 글꼴 목록, 호환 세대, 96 DPI와 출력 경로를 적용해 대조했다. 재측정에서 후보가 원 PR보다 낮은 쪽은 없다. [해당 쪽의 픽셀 비교](../assets/integration_11005_11034_20261228/rgb.tsv)와 [원 PR 재측정](../assets/integration_11005_11034_20261228/matched.tsv)에서 확인할 수 있다.

[측정 조건 및 회귀](../assets/integration_11005_11034_20261228/README.md) · [전쪽 비교표](../assets/integration_11005_11034_20261228/matched.tsv) · [쪽별 이미지](../assets/integration_11005_11034_20261228/images.md) · [보호 문서](../assets/integration_11005_11034_20261228/protected.tsv)

대표 견본 `inline-table-line-ending-with-break` 2쪽의 [native review](../assets/integration_11005_11034_20261228/11017/native/inline-table-line-ending-with-break/review_002.png) · [native overlay](../assets/integration_11005_11034_20261228/11017/native/inline-table-line-ending-with-break/overlay_002.png) · [wasm review](../assets/integration_11005_11034_20261228/11017/wasm/inline-table-line-ending-with-break/review_002.png) · [wasm overlay](../assets/integration_11005_11034_20261228/11017/wasm/inline-table-line-ending-with-break/overlay_002.png)

## Merge 후 contributor PR comment 계획

여덟 견본 모두 인쇄본과 쪽수가 맞았습니다. 이 중 다섯 견본은 기존판의 쪽수가 달랐습니다. 통합 과정에서 TSV 25개의 줄 끝만 LF로 통일하고 행별 데이터가 그대로인지 확인했습니다.

검토 head와 위 판정, 병합된 통합 PR, 회귀·CI 결과를 함께 안내한다. 이 PR의 [쪽별 이미지](../assets/integration_11005_11034_20261228/images.md)에서 각 주장에 대응하는 Native와 WASM 비교판과 오버레이를 병합 SHA로 고정해 표시한다. 보정이 있으면 이유와 커밋 링크를 포함한다.
