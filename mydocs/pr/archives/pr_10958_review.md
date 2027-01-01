# PR #10958 리뷰 — 편집한 표의 줄 구성 재사용과 쪽 분할 위치 보존

## 최종 판정

**메인터너 보정 후 수용 가능 — 편집된 표의 줄 구성과 분할의 로컬 검증 완료.** 병합 칸의 수용 높이와 표의 남은 테두리 처리를 함께 보완했습니다. 편집 전후 및 재열기를 구분했습니다.

통합 PR의 원격 CI와 병합 결과는 별도로 기록합니다.

## 접수 정보

| 항목 | 기록 |
| --- | --- |
| 원 PR·작성자·대상 | [#10958](https://github.com/edwardkim/rhwp/pull/10958) · @seo-rii · devel · 일반 PR |
| 검토 head의 원 PR 규모 | 48커밋 · 변경 파일 220개 · +8,922 / −912줄 |
| 원격 기록 | 2027-01-01 00:02:08 KST · OPEN · 병합 상태 `dirty` · 리뷰어 @jangster77 |
| 원 PR의 당시 검사 | 성공 1 · 건너뜀 36 · 실패 0 |
| 원 base → 검토 head | [`4eecc36cee`](https://github.com/edwardkim/rhwp/commit/4eecc36ceed86f334394ce93e0a0e1eeb6eeecc6) → [`326dedefd8`](https://github.com/edwardkim/rhwp/commit/326dedefd8f0ea6cad388b369cb983f2b9b185ff) |
| 누적 체리픽 직후 | 11건 중 2번째 · [`b29d84a01d`](https://github.com/edwardkim/rhwp/commit/b29d84a01db03c9767f9566b0378edecbe7c0b20) |
| 비교 기준 devel | [`43babb2e50`](https://github.com/edwardkim/rhwp/commit/43babb2e501b1eccf084cdfd49b014925fb36baa) |
| 제품 보정 → 회귀·입력 추가 | [`a41f53562a`](https://github.com/edwardkim/rhwp/commit/a41f53562a7feb8d7c42f528d42a88f3d1be908f) → [`d726da6ad8`](https://github.com/edwardkim/rhwp/commit/d726da6ad8c780cd4dc954d932379546e9041f8c) |
| 통합 검증 대상 | [`433d1be0f7`](https://github.com/edwardkim/rhwp/commit/433d1be0f729e59726faaa54cb5aa686b4f6418a) · 회귀 [`93681000e5`](https://github.com/edwardkim/rhwp/commit/93681000e53e1a7d37466c907396353ed6e7bb0f) · Native 수식 [`cafec37dfc`](https://github.com/edwardkim/rhwp/commit/cafec37dfcc13e31e1951c28c0c5687dfd09f0fc) |
| 관련 이슈 | 참조 · [#10385](https://github.com/edwardkim/rhwp/issues/10385) · [#2063](https://github.com/edwardkim/rhwp/issues/2063) · [#9566](https://github.com/edwardkim/rhwp/issues/9566) · [#10020](https://github.com/edwardkim/rhwp/issues/10020) · [#10555](https://github.com/edwardkim/rhwp/issues/10555) · [#1686](https://github.com/edwardkim/rhwp/issues/1686) · [#7063](https://github.com/edwardkim/rhwp/issues/7063) |

<details>
<summary>체리픽 중 충돌을 조정한 7개 파일 · 기록 9건</summary>

| 경로 | 건수 |
| --- | --- |
| `src/renderer/composer/inline_box_rows.rs` | 1 |
| `src/renderer/float_placement.rs` | 2 |
| `src/renderer/float_placement/stored_rowspan_frame.rs` | 1 |
| `src/renderer/layout.rs` | 1 |
| `src/renderer/layout/table_layout.rs` | 1 |
| `tests/cases/issue_7418_host_text_and_split_row_geometry.rs` | 1 |
| `src/renderer/typeset.rs` | 2 |

</details>

## 변경과 검토 범위

원본 줄의 재사용과 이동한 표의 쪽 경계를 별도로 판단하는 방향은 타당합니다. 통합 중 병합 행 높이의 복원 방식이 달랐고, 이전 저장본의 재열기에서 줄이 들어갈 자리를 잘못 계산하는 경우가 남아 보정했습니다.

편집하지 않은 표의 글줄 재사용과 앞 문단 때문에 이동한 표의 분할 위치를 구분합니다. 높이가 0인 병합 행과 머리말이 있는 문단에 이어지는 표도 별개입니다. [기본 9종 137쪽](https://github.com/seo-rii/rhwp/tree/f8b71d7de8457ad0c3c37f703ebef336dec89e94/mydocs/pr/assets/issue_536/review-20261228/hwp)에 추가 6종 245쪽을 합쳐 경로당 382쪽입니다.

## 통합 보정과 이유

관련 조정 커밋 · [`840ccf84d2`](https://github.com/edwardkim/rhwp/commit/840ccf84d233fda5dbc6e5b68b2abc57b290d4da) · [`6f7bcdb3d2`](https://github.com/edwardkim/rhwp/commit/6f7bcdb3d25de84f3f025e6a4f451f4a4d4c738c) · [`59c84171c8`](https://github.com/edwardkim/rhwp/commit/59c84171c83c1bd8daf59b67566db8374de33083) · [`46326edc53`](https://github.com/edwardkim/rhwp/commit/46326edc53c70c8fe290b65219f57adfdac5c265) · [`67ff6bb114`](https://github.com/edwardkim/rhwp/commit/67ff6bb114a29d2416b3668f4c766391bd94ee87) · [`b12004b3cb`](https://github.com/edwardkim/rhwp/commit/b12004b3cbbeb83d65af6c0225e48e3c6b4c4131)

병합 행의 증가분을 복원 대상에 반영하고 저장 줄의 회피 높이와 표 조각의 위 여백을 바로잡았습니다. 원본 맑은 고딕의 인쇄 좌표 반올림을 복원했습니다. 첫 조각이 행 중간에서 끊기고 병합 칸의 일반 글줄이 닫는 선에 걸리면 완결 행으로 압축하지 않고 기존 분할 규칙을 적용합니다.

미리 저장된 ‘주택과’ 줄이 닫는 선에 걸리면 완결 행으로 줄여 넣지 않아야 합니다. [닫는 행의 내용과 남은 높이](../assets/open_20261231/print-and-fragment-analysis.md)를 바탕으로 [행 중간 분할 대조](../../../tests/cases/issue_10555_middle_row_piece_content_frame.rs)와 [병합 끝 행 대조](../../../tests/cases/issue_8478_span_closing_row_page_bottom.rs)를 함께 봅니다. 회귀 검사에서는 편집 직후의 줄별 단언을 이전 저장본과 재열기까지 확대했습니다. 입력으로 이전 재현본·후보에서 다시 만든 편집본과 길이를 달리한 제목 연장본을 분리했습니다. 원 PR이 보고한 해시와 세 저장본을 혼동하지 않아야 합니다.

## 검증 입력과 결과

[통합 검증과 재사용 범위](../assets/open_20261231/README.md) · [쪽별 결과](../assets/open_20261231/pages.tsv) · [원 PR 동일 조건 대조](../assets/open_20261231/originals.tsv) · [확대 판독 자료](../assets/open_20261231/details.tsv)

관련 보정 커밋은 [`840ccf84d2`](https://github.com/edwardkim/rhwp/commit/840ccf84d233fda5dbc6e5b68b2abc57b290d4da) · [`b12004b3cb`](https://github.com/edwardkim/rhwp/commit/b12004b3cbbeb83d65af6c0225e48e3c6b4c4131)입니다.

아래 표의 원 PR 열은 제출 당시의 기록입니다. 동일 조건으로 원 PR을 재실행한 274행은 제출표보다 낮았던 후보 49행을 포함합니다. 같은 조건에서 원 PR보다 낮은 결과는 없었습니다.

제목 연장 재현본과 원 제출 입력의 해시가 다릅니다. 재현본의 devel 24.35%를 원 제출점수로 사용하지 않았습니다. 두 형식의 35쪽 재열기와 색상 전송 조건을 확인했습니다. synam은 15쪽이 최저로 Native 98.13%, WASM 98.15%입니다. [편집 뒤 저장·재열기 비교](../assets/open_20261231/edits.tsv)도 함께 확인했습니다.

### 전쪽 실루엣 비교

2px 이웃 raw 실루엣 일치율을 소수 둘째 자리까지 비교했다. 변화는 후보에서 같은 문서·출력 경로·쪽의 비교값을 뺀 값이다. 개선·동일·하락은 대조 가능한 쪽만 센다. 누락이 있는 전쪽 최저와 미달 수는 ‘미확인’으로 적고 확인 쪽수와 전체 쪽수를 병기했다.

| 구분 | 경로 | 문서 | 쪽 | 기준 최저 | 원 PR 최저 | 후보 최저 | 기준 대비 개선 / 동일 / 하락 | 원 PR 대비 개선 / 동일 / 하락 | 후보 98% 미만 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 원 PR | Native | 15 | 382 | 24.35% | 94.60% | 98.13% | 9 / 373 / 0 | 320 / 35 / 27 | 0 |
| 원 PR | WASM | 15 | 382 | 24.35% | 94.55% | 98.15% | 9 / 373 / 0 | 327 / 33 / 22 | 0 |

<details>
<summary>문서별 최저와 비교 가능한 쪽의 변화</summary>

| 구분 | 경로 | 입력 | 쪽 | 기준 최저 | 원 PR 최저 | 후보 최저 | 기준 대비 개선 / 동일 / 하락 | 원 PR 대비 개선 / 동일 / 하락 | 후보 98% 미만 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 원 PR | Native | apec-poster | 1 | 99.51% | 99.86% | 99.87% | 1 / 0 / 0 | 1 / 0 / 0 | 0 |
| 원 PR | WASM | apec-poster | 1 | 99.51% | 99.86% | 99.87% | 1 / 0 / 0 | 1 / 0 / 0 | 0 |
| 원 PR | Native | apec-title | 1 | 85.15% | 99.97% | 100.00% | 1 / 0 / 0 | 1 / 0 / 0 | 0 |
| 원 PR | WASM | apec-title | 1 | 85.71% | 99.97% | 100.00% | 1 / 0 / 0 | 1 / 0 / 0 | 0 |
| 원 PR | Native | hwpx_sample2-hwp | 29 | 99.84% | 99.40% | 99.84% | 0 / 29 / 0 | 17 / 12 / 0 | 0 |
| 원 PR | WASM | hwpx_sample2-hwp | 29 | 99.83% | 99.38% | 99.83% | 0 / 29 / 0 | 17 / 12 / 0 | 0 |
| 원 PR | Native | hwpx_sample2-hwpx | 29 | 82.68% | 99.06% | 99.19% | 2 / 27 / 0 | 18 / 11 / 0 | 0 |
| 원 PR | WASM | hwpx_sample2-hwpx | 29 | 82.76% | 99.05% | 99.19% | 2 / 27 / 0 | 18 / 11 / 0 | 0 |
| 원 PR | Native | moe-admissions-prediction-2026 | 5 | 58.46% | 97.69% | 99.98% | 2 / 3 / 0 | 5 / 0 / 0 | 0 |
| 원 PR | WASM | moe-admissions-prediction-2026 | 5 | 58.65% | 97.70% | 99.98% | 2 / 3 / 0 | 5 / 0 / 0 | 0 |
| 원 PR | Native | pr-1674-hwp | 35 | 99.32% | 98.42% | 99.32% | 0 / 35 / 0 | 32 / 1 / 2 | 0 |
| 원 PR | WASM | pr-1674-hwp | 35 | 99.35% | 98.41% | 99.35% | 0 / 35 / 0 | 33 / 1 / 1 | 0 |
| 원 PR | Native | pr-1674-hwpx | 35 | 99.32% | 98.42% | 99.32% | 0 / 35 / 0 | 32 / 1 / 2 | 0 |
| 원 PR | WASM | pr-1674-hwpx | 35 | 99.32% | 98.41% | 99.32% | 0 / 35 / 0 | 32 / 1 / 2 | 0 |
| 원 PR | Native | regional-geometry-source-host | 1 | 73.26% | 99.51% | 100.00% | 1 / 0 / 0 | 1 / 0 / 0 | 0 |
| 원 PR | WASM | regional-geometry-source-host | 1 | 73.23% | 99.52% | 100.00% | 1 / 0 / 0 | 1 / 0 / 0 | 0 |
| 원 PR | Native | school-software-table | 1 | 100.00% | 99.73% | 100.00% | 0 / 1 / 0 | 1 / 0 / 0 | 0 |
| 원 PR | WASM | school-software-table | 1 | 100.00% | 99.72% | 100.00% | 0 / 1 / 0 | 1 / 0 / 0 | 0 |
| 원 PR | Native | huge | 162 | 99.94% | 99.85% | 99.94% | 0 / 162 / 0 | 162 / 0 / 0 | 0 |
| 원 PR | WASM | huge | 162 | 99.94% | 99.86% | 99.94% | 0 / 162 / 0 | 162 / 0 / 0 | 0 |
| 원 PR | Native | law | 30 | 99.89% | 99.69% | 99.89% | 0 / 30 / 0 | 25 / 5 / 0 | 0 |
| 원 PR | WASM | law | 30 | 99.90% | 99.66% | 99.90% | 0 / 30 / 0 | 24 / 6 / 0 | 0 |
| 원 PR | Native | reserve | 12 | 99.95% | 99.85% | 99.95% | 0 / 12 / 0 | 12 / 0 / 0 | 0 |
| 원 PR | WASM | reserve | 12 | 99.95% | 99.85% | 99.95% | 0 / 12 / 0 | 12 / 0 / 0 | 0 |
| 원 PR | Native | synam | 35 | 98.13% | 99.14% | 98.13% | 0 / 35 / 0 | 7 / 5 / 23 | 0 |
| 원 PR | WASM | synam | 35 | 98.15% | 98.90% | 98.15% | 0 / 35 / 0 | 14 / 2 / 19 | 0 |
| 원 PR | Native | title1 | 3 | 24.35% | 98.22% | 99.15% | 2 / 1 / 0 | 3 / 0 / 0 | 0 |
| 원 PR | WASM | title1 | 3 | 24.35% | 98.21% | 99.18% | 2 / 1 / 0 | 3 / 0 / 0 | 0 |
| 원 PR | Native | title3 | 3 | 99.17% | 94.60% | 99.17% | 0 / 3 / 0 | 3 / 0 / 0 | 0 |
| 원 PR | WASM | title3 | 3 | 99.19% | 94.55% | 99.19% | 0 / 3 / 0 | 3 / 0 / 0 | 0 |

</details>

<details>
<summary>하락 또는 후보 98% 미만인 쪽 (49건)</summary>

| 입력 | 경로 | 쪽 | 기준 | 원 PR | 후보 | 기준 대비 | 원 PR 대비 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| pr-1674-hwp | Native | 6 | 99.32% | 99.33% | 99.32% | +0.00%p | -0.01%p |
| pr-1674-hwp | Native | 7 | 99.54% | 99.59% | 99.54% | +0.00%p | -0.05%p |
| pr-1674-hwp | WASM | 7 | 99.51% | 99.59% | 99.51% | +0.00%p | -0.08%p |
| pr-1674-hwpx | Native | 6 | 99.32% | 99.33% | 99.32% | +0.00%p | -0.01%p |
| pr-1674-hwpx | Native | 7 | 99.54% | 99.59% | 99.54% | +0.00%p | -0.05%p |
| pr-1674-hwpx | WASM | 6 | 99.32% | 99.33% | 99.32% | +0.00%p | -0.01%p |
| pr-1674-hwpx | WASM | 7 | 99.51% | 99.59% | 99.51% | +0.00%p | -0.08%p |
| synam | Native | 2 | 99.96% | 99.98% | 99.96% | +0.00%p | -0.02%p |
| synam | Native | 3 | 99.74% | 99.97% | 99.74% | +0.00%p | -0.23%p |
| synam | Native | 5 | 99.91% | 100.00% | 99.91% | +0.00%p | -0.09%p |
| synam | Native | 7 | 99.48% | 99.97% | 99.48% | +0.00%p | -0.49%p |
| synam | Native | 8 | 99.93% | 100.00% | 99.93% | +0.00%p | -0.07%p |
| synam | Native | 9 | 99.75% | 100.00% | 99.75% | +0.00%p | -0.25%p |
| synam | Native | 10 | 99.92% | 99.99% | 99.92% | +0.00%p | -0.07%p |
| synam | Native | 11 | 99.65% | 99.99% | 99.65% | +0.00%p | -0.34%p |
| synam | Native | 12 | 99.81% | 100.00% | 99.81% | +0.00%p | -0.19%p |
| synam | Native | 13 | 99.90% | 100.00% | 99.90% | +0.00%p | -0.10%p |
| synam | Native | 14 | 99.50% | 100.00% | 99.50% | +0.00%p | -0.50%p |
| synam | Native | 15 | 98.13% | 99.98% | 98.13% | +0.00%p | -1.85%p |
| synam | Native | 16 | 99.90% | 100.00% | 99.90% | +0.00%p | -0.10%p |
| synam | Native | 18 | 99.92% | 99.98% | 99.92% | +0.00%p | -0.06%p |
| synam | Native | 19 | 99.24% | 99.81% | 99.24% | +0.00%p | -0.57%p |
| synam | Native | 25 | 99.95% | 100.00% | 99.95% | +0.00%p | -0.05%p |
| synam | Native | 28 | 99.88% | 99.96% | 99.88% | +0.00%p | -0.08%p |
| synam | Native | 29 | 99.95% | 99.99% | 99.95% | +0.00%p | -0.04%p |
| synam | Native | 30 | 99.91% | 100.00% | 99.91% | +0.00%p | -0.09%p |
| synam | Native | 31 | 99.81% | 99.91% | 99.81% | +0.00%p | -0.10%p |
| synam | Native | 32 | 99.98% | 99.99% | 99.98% | +0.00%p | -0.01%p |
| synam | Native | 33 | 99.31% | 99.74% | 99.31% | +0.00%p | -0.43%p |
| synam | Native | 35 | 99.77% | 99.78% | 99.77% | +0.00%p | -0.01%p |
| synam | WASM | 3 | 99.74% | 99.99% | 99.74% | +0.00%p | -0.25%p |
| synam | WASM | 4 | 99.96% | 100.00% | 99.96% | +0.00%p | -0.04%p |
| synam | WASM | 7 | 99.48% | 99.82% | 99.48% | +0.00%p | -0.34%p |
| synam | WASM | 8 | 99.94% | 100.00% | 99.94% | +0.00%p | -0.06%p |
| synam | WASM | 9 | 99.74% | 99.95% | 99.74% | +0.00%p | -0.21%p |
| synam | WASM | 11 | 99.67% | 99.88% | 99.67% | +0.00%p | -0.21%p |
| synam | WASM | 12 | 99.81% | 100.00% | 99.81% | +0.00%p | -0.19%p |
| synam | WASM | 13 | 99.91% | 99.94% | 99.91% | +0.00%p | -0.03%p |
| synam | WASM | 14 | 99.48% | 99.95% | 99.48% | +0.00%p | -0.47%p |
| synam | WASM | 15 | 98.15% | 99.88% | 98.15% | +0.00%p | -1.73%p |
| synam | WASM | 16 | 99.90% | 100.00% | 99.90% | +0.00%p | -0.10%p |
| synam | WASM | 18 | 99.92% | 99.94% | 99.92% | +0.00%p | -0.02%p |
| synam | WASM | 19 | 99.21% | 99.75% | 99.21% | +0.00%p | -0.54%p |
| synam | WASM | 25 | 99.95% | 99.99% | 99.95% | +0.00%p | -0.04%p |
| synam | WASM | 28 | 99.88% | 99.95% | 99.88% | +0.00%p | -0.07%p |
| synam | WASM | 31 | 99.77% | 99.88% | 99.77% | +0.00%p | -0.11%p |
| synam | WASM | 32 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| synam | WASM | 33 | 99.18% | 99.56% | 99.18% | +0.00%p | -0.38%p |
| synam | WASM | 35 | 99.77% | 99.90% | 99.77% | +0.00%p | -0.13%p |

</details>


### 추가 대조 입력 · 4쌍 39쪽

`d726da6ad8`에서 저장소에 추가한 검증 자료는 HWP 10개, HWPX 17개, PDF 28개로 총 55개 파일, 2,573,563바이트입니다. 기존 #8960의 HWPX 한 개를 합쳐 28쌍, 인쇄본 86쪽입니다. 26쌍은 MCP 인쇄 영수증과 입력·PDF 해시, 출력 엔진과 모드를 대조했습니다. #10922의 두 쌍은 기여자의 인쇄 기록과 해시를 사용했습니다. `9d746173fd`는 테스트 코드만 변경해 아래 입력과 인쇄본을 유지합니다. 기존 제출표와 겹친 쪽은 다시 더하지 않습니다. 28개 PDF 중 한글 2020 출력 27개와 한글 2024 출력 1개는 모두 Hancom PDF 1.3.0.550입니다. 제목 1회 연장의 두 행은 편집 시점이 서로 다릅니다. 원 PR 입력과의 차이는 아래 별도 진단을 참고합니다.

<details>
<summary>이 PR에 해당하는 입력과 인쇄본의 출처</summary>

`Hwp 2020 11.0.0.9172` · Hancom PDF 1.3.0.550 · PDF 1.4 · MCP `hancom2020_pdf_driver_one_up` · `print_method=0`

| 구분 | 입력 | 대응 PDF | 쪽수 |
| --- | --- | --- | --- |
| 본문 편집 | [`121-law.hwpx`](https://github.com/edwardkim/rhwp/blob/d726da6ad8c780cd4dc954d932379546e9041f8c/tests/fixtures/pr10958/121-law.hwpx) | [`121-law-2020.pdf`](https://github.com/edwardkim/rhwp/blob/d726da6ad8c780cd4dc954d932379546e9041f8c/pdf/pr10958/121-law-2020.pdf) | 30 |
| 제목 1회 연장 후보 저장본 | [`121-title1-candidate.hwpx`](https://github.com/edwardkim/rhwp/blob/d726da6ad8c780cd4dc954d932379546e9041f8c/tests/fixtures/pr10958/121-title1-candidate.hwpx) | [`121-title1-candidate-2020.pdf`](https://github.com/edwardkim/rhwp/blob/d726da6ad8c780cd4dc954d932379546e9041f8c/pdf/pr10958/121-title1-candidate-2020.pdf) | 3 |
| 제목 1회 연장 이전 저장본 | [`121-title1.hwpx`](https://github.com/edwardkim/rhwp/blob/d726da6ad8c780cd4dc954d932379546e9041f8c/tests/fixtures/pr10958/121-title1.hwpx) | [`121-title1-2020.pdf`](https://github.com/edwardkim/rhwp/blob/d726da6ad8c780cd4dc954d932379546e9041f8c/pdf/pr10958/121-title1-2020.pdf) | 3 |
| 제목 3회 연장 | [`121-title3.hwpx`](https://github.com/edwardkim/rhwp/blob/d726da6ad8c780cd4dc954d932379546e9041f8c/tests/fixtures/pr10958/121-title3.hwpx) | [`121-title3-2020.pdf`](https://github.com/edwardkim/rhwp/blob/d726da6ad8c780cd4dc954d932379546e9041f8c/pdf/pr10958/121-title3-2020.pdf) | 3 |

| 편집 전 원본 | SHA-256 |
| --- | --- |
| [`artist_rights_act_comparison.hwp`](https://github.com/edwardkim/rhwp/blob/d726da6ad8c780cd4dc954d932379546e9041f8c/samples/issue10555/artist_rights_act_comparison.hwp) | `37a97143ca55b5ab6230a531adf231fe21b6ff569e48303327a2b3ada0960e4f` |
| [`21298295_byeolpyo5_disaster.hwp`](https://github.com/edwardkim/rhwp/blob/d726da6ad8c780cd4dc954d932379546e9041f8c/samples/task2097/21298295_byeolpyo5_disaster.hwp) | `0cbaa29cf07948e8c9baf161fd8df4d766758a210fa64b2128fc038a57a6a435` |

</details>

### 출력 대조 조건

쪽수가 다른 자료는 기준 대비 증감에서 제외하고 후보와 인쇄본을 직접 대조합니다. 기여자의 원 제출값과 같은 조건으로 다시 실행한 원 PR의 값은 나눠 기록합니다.

Native Skia와 새로 빌드한 WASM Canvas2D는 입력·인쇄본·글꼴·도구 및 실제 렌더러를 고정해 전쪽을 대조합니다. 사용한 한컴 2020·2024 데스크톱 Hancom PDF Print의 제품·빌드·인쇄 기록을 대응시켰습니다. 2022 호환 조판 옵션은 PDF 출력 버전과 무관합니다. 초기 WASM에는 이전 차트 라이브러리가 섞여 최종 증거에서 제외합니다.

<details>
<summary>원 제출표 15종 · 경로당 382쪽</summary>

원 제출 TSV에 있는 최저 표시값과 해당 쪽입니다. 같은 최저값이 여러 번 나오면 처음 나온 쪽을 적었습니다. 새 통합 후보의 점수는 별도입니다.

| 문서 | 쪽수 | 제출 Native 최저 | 제출 WASM 최저 |
| --- | --- | --- | --- |
| apec-poster | 1 | [99.86% · 1쪽](https://github.com/seo-rii/rhwp/blob/57ec285d6a3178b8ef7476a8f7f65c546ba1cc25/mydocs/pr/assets/issue_536/review-20261228-followup/guard/native.tsv) | [99.86% · 1쪽](https://github.com/seo-rii/rhwp/blob/57ec285d6a3178b8ef7476a8f7f65c546ba1cc25/mydocs/pr/assets/issue_536/review-20261228-followup/guard/wasm.tsv) |
| apec-title | 1 | [99.97% · 1쪽](https://github.com/seo-rii/rhwp/blob/57ec285d6a3178b8ef7476a8f7f65c546ba1cc25/mydocs/pr/assets/issue_536/review-20261228-followup/guard/native.tsv) | [99.97% · 1쪽](https://github.com/seo-rii/rhwp/blob/57ec285d6a3178b8ef7476a8f7f65c546ba1cc25/mydocs/pr/assets/issue_536/review-20261228-followup/guard/wasm.tsv) |
| huge | 162 | [99.85% · 1쪽](https://github.com/seo-rii/rhwp/blob/326dedefd8f0ea6cad388b369cb983f2b9b185ff/mydocs/pr/assets/issue_2063_table_scaling/native/huge/silhouette.tsv) | [99.86% · 1쪽](https://github.com/seo-rii/rhwp/blob/326dedefd8f0ea6cad388b369cb983f2b9b185ff/mydocs/pr/assets/issue_2063_table_scaling/wasm/huge/silhouette.tsv) |
| hwpx_sample2-hwp | 29 | [99.40% · 6쪽](https://github.com/seo-rii/rhwp/blob/57ec285d6a3178b8ef7476a8f7f65c546ba1cc25/mydocs/pr/assets/issue_536/review-20261228-followup/guard/native.tsv) | [99.38% · 6쪽](https://github.com/seo-rii/rhwp/blob/57ec285d6a3178b8ef7476a8f7f65c546ba1cc25/mydocs/pr/assets/issue_536/review-20261228-followup/guard/wasm.tsv) |
| hwpx_sample2-hwpx | 29 | [99.06% · 3쪽](https://github.com/seo-rii/rhwp/blob/57ec285d6a3178b8ef7476a8f7f65c546ba1cc25/mydocs/pr/assets/issue_536/review-20261228-followup/guard/native.tsv) | [99.05% · 3쪽](https://github.com/seo-rii/rhwp/blob/57ec285d6a3178b8ef7476a8f7f65c546ba1cc25/mydocs/pr/assets/issue_536/review-20261228-followup/guard/wasm.tsv) |
| law | 30 | [99.69% · 28쪽](https://github.com/seo-rii/rhwp/blob/326dedefd8f0ea6cad388b369cb983f2b9b185ff/mydocs/pr/assets/issue_2063_table_scaling/native/law/silhouette.tsv) | [99.66% · 28쪽](https://github.com/seo-rii/rhwp/blob/326dedefd8f0ea6cad388b369cb983f2b9b185ff/mydocs/pr/assets/issue_2063_table_scaling/wasm/law/silhouette.tsv) |
| moe-admissions-prediction-2026 | 5 | [97.69% · 5쪽](https://github.com/seo-rii/rhwp/blob/57ec285d6a3178b8ef7476a8f7f65c546ba1cc25/mydocs/pr/assets/issue_536/review-20261228-followup/guard/native.tsv) | [97.70% · 5쪽](https://github.com/seo-rii/rhwp/blob/57ec285d6a3178b8ef7476a8f7f65c546ba1cc25/mydocs/pr/assets/issue_536/review-20261228-followup/guard/wasm.tsv) |
| pr-1674-hwp | 35 | [98.42% · 14쪽](https://github.com/seo-rii/rhwp/blob/57ec285d6a3178b8ef7476a8f7f65c546ba1cc25/mydocs/pr/assets/issue_536/review-20261228-followup/guard/native.tsv) | [98.41% · 14쪽](https://github.com/seo-rii/rhwp/blob/57ec285d6a3178b8ef7476a8f7f65c546ba1cc25/mydocs/pr/assets/issue_536/review-20261228-followup/guard/wasm.tsv) |
| pr-1674-hwpx | 35 | [98.42% · 14쪽](https://github.com/seo-rii/rhwp/blob/57ec285d6a3178b8ef7476a8f7f65c546ba1cc25/mydocs/pr/assets/issue_536/review-20261228-followup/guard/native.tsv) | [98.41% · 14쪽](https://github.com/seo-rii/rhwp/blob/57ec285d6a3178b8ef7476a8f7f65c546ba1cc25/mydocs/pr/assets/issue_536/review-20261228-followup/guard/wasm.tsv) |
| regional-geometry-source-host | 1 | [99.51% · 1쪽](https://github.com/seo-rii/rhwp/blob/57ec285d6a3178b8ef7476a8f7f65c546ba1cc25/mydocs/pr/assets/issue_536/review-20261228-followup/guard/native.tsv) | [99.52% · 1쪽](https://github.com/seo-rii/rhwp/blob/57ec285d6a3178b8ef7476a8f7f65c546ba1cc25/mydocs/pr/assets/issue_536/review-20261228-followup/guard/wasm.tsv) |
| reserve | 12 | [99.85% · 1쪽](https://github.com/seo-rii/rhwp/blob/326dedefd8f0ea6cad388b369cb983f2b9b185ff/mydocs/pr/assets/issue_2063_table_scaling/native/reserve/silhouette.tsv) | [99.85% · 1쪽](https://github.com/seo-rii/rhwp/blob/326dedefd8f0ea6cad388b369cb983f2b9b185ff/mydocs/pr/assets/issue_2063_table_scaling/wasm/reserve/silhouette.tsv) |
| school-software-table | 1 | [99.73% · 1쪽](https://github.com/seo-rii/rhwp/blob/57ec285d6a3178b8ef7476a8f7f65c546ba1cc25/mydocs/pr/assets/issue_536/review-20261228-followup/guard/native.tsv) | [99.72% · 1쪽](https://github.com/seo-rii/rhwp/blob/57ec285d6a3178b8ef7476a8f7f65c546ba1cc25/mydocs/pr/assets/issue_536/review-20261228-followup/guard/wasm.tsv) |
| synam | 35 | [99.14% · 34쪽](https://github.com/seo-rii/rhwp/blob/326dedefd8f0ea6cad388b369cb983f2b9b185ff/mydocs/pr/assets/issue10020/20261221-split-rows/native.tsv) | [98.90% · 5쪽](https://github.com/seo-rii/rhwp/blob/326dedefd8f0ea6cad388b369cb983f2b9b185ff/mydocs/pr/assets/issue10020/20261221-split-rows/wasm.tsv) |
| title1 | 3 | [98.22% · 1쪽](https://github.com/seo-rii/rhwp/blob/326dedefd8f0ea6cad388b369cb983f2b9b185ff/mydocs/pr/assets/issue_2063_table_scaling/native/title1/silhouette.tsv) | [98.21% · 1쪽](https://github.com/seo-rii/rhwp/blob/326dedefd8f0ea6cad388b369cb983f2b9b185ff/mydocs/pr/assets/issue_2063_table_scaling/wasm/title1/silhouette.tsv) |
| title3 | 3 | [94.60% · 3쪽](https://github.com/seo-rii/rhwp/blob/326dedefd8f0ea6cad388b369cb983f2b9b185ff/mydocs/pr/assets/issue_2063_table_scaling/native/title3/silhouette.tsv) | [94.55% · 3쪽](https://github.com/seo-rii/rhwp/blob/326dedefd8f0ea6cad388b369cb983f2b9b185ff/mydocs/pr/assets/issue_2063_table_scaling/wasm/title3/silhouette.tsv) |

</details>

<details>
<summary>대조 입력과 인쇄본 33개 파일 · SHA-256 및 검토 커밋 대조</summary>

측정 목록의 SHA-256 및 Git 객체를 대조했습니다. ‘포함’은 해당 파일과 검토 커밋의 Git 객체가 같다는 뜻입니다. 출력 결과는 별도입니다.

| 대상 | 저장소 경로 | SHA-256 | 검토 커밋 |
| --- | --- | --- | --- |
| apec-poster | [`tests/fixtures/institution-rendering/apec-poster.hwpx`](../../../tests/fixtures/institution-rendering/apec-poster.hwpx) | `df874d597a384d9853bf645411c183cef488f893381a35d50c777254faa04443` | 포함 |
| apec-poster | [`pdf/institution-rendering/apec-poster-hwpx-2020.pdf`](../../../pdf/institution-rendering/apec-poster-hwpx-2020.pdf) | `cbe714769ae54582babe9a1896e8d57b587ad5a96e5bee801f4ea1fa2a98966a` | 포함 |
| apec-title | [`tests/fixtures/institution-rendering/apec-title.hwpx`](../../../tests/fixtures/institution-rendering/apec-title.hwpx) | `ceadfa7f2c8440ca6fc54ea686e671395f66cafe220d66e8e3ec01da32b47d00` | 포함 |
| apec-title | [`pdf/institution-rendering/apec-title-hwpx-2020.pdf`](../../../pdf/institution-rendering/apec-title-hwpx-2020.pdf) | `6e77f858e84ff12fd2f4dd3fb6d5d07c45c8cead695c225f6ad164afcf47d9ab` | 포함 |
| huge | [`samples/issue2063_huge_cellbreak_table.hwp`](../../../samples/issue2063_huge_cellbreak_table.hwp) | `47de1ce82472050a4c5f33ccab2a3eac2c7e55d0e2a688febd085f0b4c8320ca` | 포함 |
| huge | [`pdf/issue2063/huge-cellbreak-hancom2020-print.pdf`](../../../pdf/issue2063/huge-cellbreak-hancom2020-print.pdf) | `7eaea5514ca19e1a74bca55597da7f4f24ecb8c3309659ed54ce1f9555818580` | 포함 |
| hwpx_sample2-hwp | [`samples/hwpx_sample2.hwp`](../../../samples/hwpx_sample2.hwp) | `ca66d521d070ac8442e09fd3f283e17611eb9efb45eb4bf6c3a8f65e604f6b5f` | 포함 |
| hwpx_sample2-hwp | [`pdf/issue7063/hwpx_sample2-hwp-2024.pdf`](../../../pdf/issue7063/hwpx_sample2-hwp-2024.pdf) | `a7b3cbfa0304da6175d7d4fc6f4ac63d3dedee132ff4555058fd6cbc461b513d` | 포함 |
| hwpx_sample2-hwpx | [`samples/hwpx_sample2.hwpx`](../../../samples/hwpx_sample2.hwpx) | `188bdfe21f89e117d8897f4102aa6f741962b23a3019ad2aaf7bdc222d90fdb2` | 포함 |
| hwpx_sample2-hwpx | [`pdf/issue7063/hwpx_sample2-hwpx-2024.pdf`](../../../pdf/issue7063/hwpx_sample2-hwpx-2024.pdf) | `f68efb25d2e1a7a52c95721d4fb73d9a7144e401cdb7971421544282a6d29980` | 포함 |
| law | [`tests/fixtures/pr10958/121-law.hwpx`](../../../tests/fixtures/pr10958/121-law.hwpx) | `d7d13c1458d7734282322b10af64cdfe4ae0f36613b2c4f3f467ebe1a105d68a` | 포함 |
| law | [`pdf/pr10958/121-law-2020.pdf`](../../../pdf/pr10958/121-law-2020.pdf) | `c81182db323db31f3182ae4ff7ada0cbf8101cae7cd5205180c993c54d69584d` | 포함 |
| moe-admissions-prediction-2026 | [`tests/fixtures/institution-rendering/moe-admissions-prediction-2026.hwpx`](../../../tests/fixtures/institution-rendering/moe-admissions-prediction-2026.hwpx) | `599eb98479775ad6b82bc81af660b319dc9608b698665aa4c4b5cfa586fef711` | 포함 |
| moe-admissions-prediction-2026 | [`pdf/institution-rendering/moe-admissions-prediction-2026-hwpx-2020.pdf`](../../../pdf/institution-rendering/moe-admissions-prediction-2026-hwpx-2020.pdf) | `a2c636caa61f9c17f0827c8ec020ae9cda2ffecb9f96aa3822c5813c9efa4d99` | 포함 |
| pr-1674-hwp | [`samples/pr-1674.hwp`](../../../samples/pr-1674.hwp) | `e8b4027cbb6cbec47ccaa70de4aa4111dbb39bcdcce6b8399386d5e28974524c` | 포함 |
| pr-1674-hwp | [`pdf/issue1686/pr-1674-hwp-2024.pdf`](../../../pdf/issue1686/pr-1674-hwp-2024.pdf) | `db9fd8e0a7da62cc887b010c1f4a66b2916b633101c26d1ec2e3b75311ca62e8` | 포함 |
| pr-1674-hwpx | [`samples/hwpx/pr-1674.hwpx`](../../../samples/hwpx/pr-1674.hwpx) | `d50cb93dfd1d4cf26391b524897fd11981f6338ef8a243f440435b4f77f32e71` | 포함 |
| pr-1674-hwpx | [`pdf/issue1686/pr-1674-hwpx-2024.pdf`](../../../pdf/issue1686/pr-1674-hwpx-2024.pdf) | `e660f6030c87b01767516088d414c080200c7b589165db3389f065463379decd` | 포함 |
| regional-geometry-source-host | [`tests/fixtures/institution-rendering/regional-geometry-source-host.hwpx`](../../../tests/fixtures/institution-rendering/regional-geometry-source-host.hwpx) | `a45559bf8993c64f50bec56e69d751410b8fcc2a6602e88242acfc086627b984` | 포함 |
| regional-geometry-source-host | [`pdf/institution-rendering/regional-geometry-source-host-hwpx-2020.pdf`](../../../pdf/institution-rendering/regional-geometry-source-host-hwpx-2020.pdf) | `5f7215dd1307aab9b2ddb1c4ba83f950ccd22032f8a0e5af973fd469e2b2c30e` | 포함 |
| reserve | [`samples/issue2063_continuation_bottom_reserve.hwpx`](../../../samples/issue2063_continuation_bottom_reserve.hwpx) | `122ecec418fcac8380f73321066efe9b78ecfc167bacd83d542ab405a8fd826a` | 포함 |
| reserve | [`pdf/issue2063_continuation_bottom_reserve-2020.pdf`](../../../pdf/issue2063_continuation_bottom_reserve-2020.pdf) | `8b76da0f8634b6946c772a6536700e6ecfcf230c4f354cdbbc937d125bdb08d4` | 포함 |
| school-software-table | [`tests/fixtures/institution-rendering/school-software-table.hwpx`](../../../tests/fixtures/institution-rendering/school-software-table.hwpx) | `2a206df504230cafcfa649dba90f0366032b4a8c71c8ddd41dd4bf3f74591f9f` | 포함 |
| school-software-table | [`pdf/institution-rendering/school-software-table-hwpx-2020.pdf`](../../../pdf/institution-rendering/school-software-table-hwpx-2020.pdf) | `41743c7ef017c6d6aef46c327c2f1d5e7d5d31c49fee1a1e8fd7044fddf3be0e` | 포함 |
| synam | [`samples/synam-001.hwp`](../../../samples/synam-001.hwp) | `1dce9356ec316407b6c684d5a11190a44bb26da643a7749626763e781ab0c13b` | 포함 |
| synam | [`pdf/issue8406/synam-001-2024.pdf`](../../../pdf/issue8406/synam-001-2024.pdf) | `6ae2989c524c058f3a3518e53716117fb2bbbb94fcf195941783b08e1d5dde30` | 포함 |
| title1 | [`tests/fixtures/pr10958/121-title1.hwpx`](../../../tests/fixtures/pr10958/121-title1.hwpx) | `908e2610edf7f675fec7a0a98e81e79bf62c1ba338c03cd733db9dadd8e2570c` | 포함 |
| title1 | [`pdf/pr10958/121-title1-2020.pdf`](../../../pdf/pr10958/121-title1-2020.pdf) | `c71182b37ad441a22654e98f5859b8a326da4477a45e9884012ee9590eebe642` | 포함 |
| title3 | [`tests/fixtures/pr10958/121-title3.hwpx`](../../../tests/fixtures/pr10958/121-title3.hwpx) | `48dd696b4079fe178a7b4f9e720101d200b2b59a8076ad3cddcf9185b8a2a66e` | 포함 |
| title3 | [`pdf/pr10958/121-title3-2020.pdf`](../../../pdf/pr10958/121-title3-2020.pdf) | `fd8856a8bc14c9f4ebcd9261c54408bf18acc6c5f3a55794b37a23be47939e65` | 포함 |
| 부록 121-title1-candidate | [`tests/fixtures/pr10958/121-title1-candidate.hwpx`](../../../tests/fixtures/pr10958/121-title1-candidate.hwpx) | `35f6ca235da03a41034c93a12a1e90714ce434591067c1af5183de2fac02c280` | 포함 |
| 부록 121-title1-candidate-2020 | [`pdf/pr10958/121-title1-candidate-2020.pdf`](../../../pdf/pr10958/121-title1-candidate-2020.pdf) | `578eefadd7f548f0b646db3eb2f60d1f6dc6706c10c2e42376149b59a0981cfa` | 포함 |
| 편집 전 원본 | [`samples/task2097/21298295_byeolpyo5_disaster.hwp`](../../../samples/task2097/21298295_byeolpyo5_disaster.hwp) | `0cbaa29cf07948e8c9baf161fd8df4d766758a210fa64b2128fc038a57a6a435` | 포함 |

</details>


## 조판 원칙 준수 검토

| 검토 항목 | 검토 후보에서 검토 근거 | 판정 |
|---|---|---|
| 제출 전 로컬 검증과 PR 상태 | 원 PR 상태·고정 SHA, 로컬 명령·환경·종료 코드 | 충족 |
| 기존 이슈·해결 PR의 선행 분석 | #10555·#8478·#10963·#7063 | 충족 |
| 구현 근거와 일반성 | 편집한 줄만 재조판하는 조건과 저장 정보 재사용 | 충족 |
| 측정·배치 일관성 | 병합 끝 행·저장 높이·내용 높이 | 충족 |
| 리베이스 반영 PR의 기능 보존 | 새 기준판과 후보의 기능·출력 및 반영 PR별 영향 | 충족 |
| 최종 출력 소비 계약 | 양 형식 편집 저장과 재열기, 조직도 별첨 | 충족 |
| 분할·이어받기 계약 | 행 연속과 다음 문단 이월 | 충족 |
| 줄 소속과 점유 높이 | 매달린 마지막 줄·영 높이 빈 문단 | 충족 |
| 사례와 증거의 독립성 | 제목 연장본별 입력·인쇄 해시와 무편집 대조 | 충족 |
| 기준값 변경 | baseline·golden·허용치 diff 또는 변경 없음 | 충족 |
| 회귀 추가·변경의 선행 조건 | 검사 추가 전 양 경로 측정과 판독, 수정 전 실패·수정 후 통과 | 충족 |
| 90% 통과 후 확대 판독 | 교육부 5쪽, PR1674 6·7쪽, HWPX 1·3·14·27쪽 | 충족 |
| 주장과 검증 범위 | 원 주장별 직접 근거, 남은 차이와 제외 범위 | 충족 |

## 시각 증적과 남은 차이

| 문서 | 경로 | 쪽 | 후보 | 대조 |
|---|---|---:|---:|---|
| pr-1674-hwpx | native | 7 | 99.54% | [나란히](../assets/open_20261231/10958/pr-1674-hwpx-native-007-review.png) · [겹침](../assets/open_20261231/10958/pr-1674-hwpx-native-007-overlay.png) |
| title1 | native | 1 | 99.15% | [나란히](../assets/open_20261231/10958/title1-native-001-review.png) · [겹침](../assets/open_20261231/10958/title1-native-001-overlay.png) |
| title1 | native | 2 | 99.61% | [나란히](../assets/open_20261231/10958/title1-native-002-review.png) · [겹침](../assets/open_20261231/10958/title1-native-002-overlay.png) |
| title1 | native | 3 | 100.00% | [나란히](../assets/open_20261231/10958/title1-native-003-review.png) · [겹침](../assets/open_20261231/10958/title1-native-003-overlay.png) |
| pr-1674-hwp | native | 7 | 99.54% | [나란히](../assets/open_20261231/10958/pr-1674-hwp-native-007-review.png) · [겹침](../assets/open_20261231/10958/pr-1674-hwp-native-007-overlay.png) |
| synam | native | 14 | 99.50% | [나란히](../assets/open_20261231/10958/synam-native-014-review.png) · [겹침](../assets/open_20261231/10958/synam-native-014-overlay.png) |
| synam | native | 15 | 98.13% | [나란히](../assets/open_20261231/10958/synam-native-015-review.png) · [겹침](../assets/open_20261231/10958/synam-native-015-overlay.png) |
| synam | native | 19 | 99.24% | [나란히](../assets/open_20261231/10958/synam-native-019-review.png) · [겹침](../assets/open_20261231/10958/synam-native-019-overlay.png) |
| pr-1674-hwpx | wasm | 7 | 99.51% | [나란히](../assets/open_20261231/10958/pr-1674-hwpx-wasm-007-review.png) · [겹침](../assets/open_20261231/10958/pr-1674-hwpx-wasm-007-overlay.png) |
| title1 | wasm | 1 | 99.18% | [나란히](../assets/open_20261231/10958/title1-wasm-001-review.png) · [겹침](../assets/open_20261231/10958/title1-wasm-001-overlay.png) |
| title1 | wasm | 2 | 99.61% | [나란히](../assets/open_20261231/10958/title1-wasm-002-review.png) · [겹침](../assets/open_20261231/10958/title1-wasm-002-overlay.png) |
| title1 | wasm | 3 | 100.00% | [나란히](../assets/open_20261231/10958/title1-wasm-003-review.png) · [겹침](../assets/open_20261231/10958/title1-wasm-003-overlay.png) |
| pr-1674-hwp | wasm | 7 | 99.51% | [나란히](../assets/open_20261231/10958/pr-1674-hwp-wasm-007-review.png) · [겹침](../assets/open_20261231/10958/pr-1674-hwp-wasm-007-overlay.png) |
| synam | wasm | 14 | 99.48% | [나란히](../assets/open_20261231/10958/synam-wasm-014-review.png) · [겹침](../assets/open_20261231/10958/synam-wasm-014-overlay.png) |
| synam | wasm | 15 | 98.15% | [나란히](../assets/open_20261231/10958/synam-wasm-015-review.png) · [겹침](../assets/open_20261231/10958/synam-wasm-015-overlay.png) |
| synam | wasm | 19 | 99.21% | [나란히](../assets/open_20261231/10958/synam-wasm-019-review.png) · [겹침](../assets/open_20261231/10958/synam-wasm-019-overlay.png) |

### 검토한 항목과 판정 기준

- [원 PR의 조직도 재열기 자료](https://github.com/seo-rii/rhwp/tree/f68e29e3a084aa8797b1bf3c95845db75cfdbe54/mydocs/pr/assets/issue_536/review-20261228-followup/reopen) 7종을 제출 15종 382쪽의 집계와 분리합니다. 새 편집, 저장, 재열기와 이전 저장본의 재열기를 나눕니다.
- 두 형식의 PR1674 6·7쪽에서 행의 소속, 병합 칸의 내용 높이·여백 및 뒤따르는 문단을 대조합니다. 교육부 입시 자료 5쪽은 Native 원 제출 97.69%, 초기 후보 97.68%에서 BMP 보정 진단 99.99%였으므로 새 빌드에서 재확인합니다. [#10963의 두 표 삽입](../../../tests/cases/issue_10963_inserted_block_page_start.rs)도 같은 기준으로 확인합니다.
- [#7063 HWPX](../../../tests/cases/issue_7063_hwpx_rowbreak_fragment_outer_top.rs) 1·3·14·27쪽에서 원본 맑은 고딕의 좌표 반올림과 표 위 여백을 구분하고, 제목 연장 1·2쪽은 각각 짝이 맞는 인쇄본과 비교합니다. [#10385 논의](https://github.com/edwardkim/rhwp/issues/10385#issuecomment-8047837169)의 임의 문단부터의 증분 조판은 별도입니다.

- PDFium 96dpi, 2px 이웃 raw 실루엣의 두 자리 표시값을 기준으로 쪽별·경로별 98.00% 이상을 확인합니다. 원 PR보다 낮은 쪽은 차이의 크기와 관계없이 전후 값·원인·보정 내역과 다시 측정한 근거를 남깁니다. devel보다 2%p 넘게 하락한 쪽도 별도 표시합니다.

- 통합 담당자가 [정본 보호 기준](../../manual/verification/visual_verification_governance.md)과 후보를 쪽·경로별로 비교하고 미확인 입력과 하락 여부를 기록합니다. 점수와 별개로 실제 누락이나 잘못된 배치가 남았는지 확인합니다.

## Merge 후 contributor PR comment 계획

병합하면 검토한 원 head에 한국어 존댓말로 정식 COMMENT 리뷰를 남깁니다. 통합 PR, 병합 SHA와 CI URL, 보정 사유와 검사 결과, Visual Sweep 표와 병합 SHA로 고정한 이미지 및 남은 차이를 연결합니다. 게시 후 API로 본문과 표시 상태를 확인하고 개인·팀 리뷰 요청과 원 PR 상태를 정리합니다. 참조한 이슈는 일괄 종료하지 않습니다.

> 편집하지 않은 칸의 줄 정보와 옮겨진 표의 분할 위치를 구분해 주셔서 감사합니다. 통합 과정에서 이전 HWPX를 다시 열 때 ‘주택과’가 1쪽에 남는 경우를 추가로 확인했습니다. 병합 칸의 글줄과 안여백이 닫는 선에 들어가는지 확인해 2쪽으로 넘기도록 보완했습니다. 다음에 저장 경로를 수정하실 때는 새로 만든 파일과 앞서 저장된 파일을 함께 열어 행의 소속까지 확인해 주세요.

위 표의 문서, 경로, 쪽 및 수치와 일치하는 이미지 쌍을 병합 커밋에 고정해 연결합니다. 대표 비교는 pr-1674-hwpx 7쪽, title1 1쪽, title1 2쪽, title1 3쪽, pr-1674-hwp 7쪽, synam 14쪽, synam 15쪽, synam 19쪽입니다.
