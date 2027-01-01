# PR #11230 리뷰 — 옛 수식의 첨자·분수·합 기호를 저장된 폭과 높이에 맞춤

## 최종 판정

**메인터너 보정 후 수용 가능 — 옛 수식의 첨자·분수·합 기호의 로컬 검증 완료.** 저장 폭을 사용하는 변경은 유지했습니다. 두 수식 PR을 함께 반영한 뒤 얇은 대체 괄호와 등호의 두 획을 구분했습니다.

통합 PR의 원격 CI와 병합 결과는 별도로 기록합니다.

## 접수 정보

| 항목 | 기록 |
| --- | --- |
| 원 PR·작성자·대상 | [#11230](https://github.com/edwardkim/rhwp/pull/11230) · @planet6897 · devel · 일반 PR |
| 검토 head의 원 PR 규모 | 2커밋 · 변경 파일 34개 · +2,155 / −49줄 |
| 원격 기록 | 2027-01-01 00:02:09 KST · OPEN · 병합 상태 `clean` · 리뷰어 @jangster77 |
| 원 PR의 당시 검사 | 성공 31 · 건너뜀 8 · 실패 0 |
| 원 base → 검토 head | [`548f943d06`](https://github.com/edwardkim/rhwp/commit/548f943d0633969fb9ed91f6a63ae62d26f2eb77) → [`ba0081b6ae`](https://github.com/edwardkim/rhwp/commit/ba0081b6ae2bc9fde6ff2346e5a17d35fa3f5cd7) |
| 누적 체리픽 직후 | 11건 중 5번째 · [`5ef7bceeb0`](https://github.com/edwardkim/rhwp/commit/5ef7bceeb080a07250ff0d91027fdbc11e79581c) |
| 비교 기준 devel | [`43babb2e50`](https://github.com/edwardkim/rhwp/commit/43babb2e501b1eccf084cdfd49b014925fb36baa) |
| 제품 보정 → 회귀·입력 추가 | [`a41f53562a`](https://github.com/edwardkim/rhwp/commit/a41f53562a7feb8d7c42f528d42a88f3d1be908f) → [`d726da6ad8`](https://github.com/edwardkim/rhwp/commit/d726da6ad8c780cd4dc954d932379546e9041f8c) |
| 통합 검증 대상 | [`433d1be0f7`](https://github.com/edwardkim/rhwp/commit/433d1be0f729e59726faaa54cb5aa686b4f6418a) · 회귀 [`93681000e5`](https://github.com/edwardkim/rhwp/commit/93681000e53e1a7d37466c907396353ed6e7bb0f) · Native 수식 [`cafec37dfc`](https://github.com/edwardkim/rhwp/commit/cafec37dfcc13e31e1951c28c0c5687dfd09f0fc) |
| 관련 이슈 | 외부 문서 참조 · [planet6897/rhwp-issue-docs#695](https://github.com/planet6897/rhwp-issue-docs/issues/695) |

## 변경과 검토 범위

옛 수식은 글자 크기가 맞아도 첨자나 분수가 옆으로 벌어지면 이웃 글자와 겹칩니다. 원 PR은 글자 크기를 유지하면서 기호의 시작점과 분자·분모 사이 거리를 저장된 수식 상자에 맞춥니다.

[옛 수식 회귀 검사](../../../tests/cases/docs_695_legacy_equation_frame.rs)에서 수식 전체 폭과 개별 글자의 출발점을 나누어 확인했습니다. 가는 공백 뒤의 첨자가 모자 기호 바깥에 붙는지, 두 번째 아래첨자 뒤의 `max`가 남는지, 첫머리 글꼴 전환의 여백이 유지되는지가 주요 경계입니다. 저장 상자가 없는 편집 수식과 글꼴을 직접 지정한 수식에는 같은 비율을 강제하지 않습니다. #10962에서 보완한 공통 글리프 선택과 이 PR의 수식 배치는 별개로 구분했습니다.

## 통합 보정과 이유

관련 조정 커밋 · [`a41f53562a`](https://github.com/edwardkim/rhwp/commit/a41f53562a7feb8d7c42f528d42a88f3d1be908f)

저장 상자에 맞추는 원 PR의 조건은 유지했습니다. [#10962](https://github.com/edwardkim/rhwp/pull/10962)와 함께 반영하면서 생긴 차이는 공통 수식 출력부에서 보정했습니다. [구형 등호의 두 획](../../../src/renderer/equation/legacy_symbol_ink.rs)은 사용할 수 있는 원 글리프를 우선합니다. 없을 때만 해당 기호의 가로획 두 개를 그립니다. [Skia](../../../src/renderer/skia/equation_conv/glyphs.rs)는 원 글리프가 없는 구형 괄호와 명시 글꼴 없는 빈 삼각형에 본문 표본화를 적용하고 일반 변수의 전진 폭을 유지합니다. [원 PR과의 하락 원인 및 보정 전후 진단](../assets/open_20261231/print-boundary-recheck.md)

### 대체 괄호의 획 두께

원래 글리프가 없는 구형 수식에서 대체 괄호의 획을 일괄 보정하면 일부 획이 번지거나 치우쳤습니다. [`d5022af1b1`](https://github.com/edwardkim/rhwp/commit/d5022af1b109341cb163ed26d5e90c5e5b72dfb8)에서는 한 픽셀보다 가는 획에만 힌팅을 적용합니다. 수입수요 보고서 8·9쪽과 다른 괄호의 모양을 함께 확인합니다.

## 검증 입력과 결과

[통합 검증과 재사용 범위](../assets/open_20261231/README.md) · [쪽별 결과](../assets/open_20261231/pages.tsv) · [원 PR 동일 조건 대조](../assets/open_20261231/originals.tsv) · [확대 판독 자료](../assets/open_20261231/details.tsv)

관련 보정 커밋은 [`a41f53562a`](https://github.com/edwardkim/rhwp/commit/a41f53562a7feb8d7c42f528d42a88f3d1be908f) · [`d5022af1b1`](https://github.com/edwardkim/rhwp/commit/d5022af1b109341cb163ed26d5e90c5e5b72dfb8) · [`4a3f90ef3c`](https://github.com/edwardkim/rhwp/commit/4a3f90ef3cedf590eb8bafdefe7fd933bc3ebda9)입니다.

아래 표의 원 PR 열은 제출 당시의 기록입니다. 동일 조건으로 원 PR을 재실행한 510행은 제출표보다 낮았던 후보 22행을 포함합니다. 같은 조건에서 원 PR보다 낮은 결과는 없었습니다.

수입수요 11쪽과 구명정 45·216·222쪽의 등호와 대체 괄호를 재검토했습니다. 원 제출 자료의 차이와 동일 조건 재측정을 분리했습니다. 두 문서 255쪽의 양쪽 출력에서 같은 조건의 원 PR보다 낮아진 쪽이 없습니다.

### 전쪽 실루엣 비교

2px 이웃 raw 실루엣 일치율을 소수 둘째 자리까지 비교했다. 변화는 후보에서 같은 문서·출력 경로·쪽의 비교값을 뺀 값이다. 개선·동일·하락은 대조 가능한 쪽만 센다. 누락이 있는 전쪽 최저와 미달 수는 ‘미확인’으로 적고 확인 쪽수와 전체 쪽수를 병기했다.

| 구분 | 경로 | 문서 | 쪽 | 기준 최저 | 원 PR 최저 | 후보 최저 | 기준 대비 개선 / 동일 / 하락 | 원 PR 대비 개선 / 동일 / 하락 | 후보 98% 미만 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 원 PR | Native | 2 | 255 | 95.54% | 99.13% | 99.14% | 22 / 233 / 0 | 13 / 234 / 8 | 0 |
| 원 PR | WASM | 2 | 255 | 95.22% | 99.15% | 99.11% | 23 / 232 / 0 | 11 / 230 / 14 | 0 |

<details>
<summary>문서별 최저와 비교 가능한 쪽의 변화</summary>

| 구분 | 경로 | 입력 | 쪽 | 기준 최저 | 원 PR 최저 | 후보 최저 | 기준 대비 개선 / 동일 / 하락 | 원 PR 대비 개선 / 동일 / 하락 | 후보 98% 미만 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 원 PR | Native | import-price-demand-interim-report | 13 | 95.54% | 99.18% | 99.20% | 6 / 7 / 0 | 2 / 9 / 2 | 0 |
| 원 PR | WASM | import-price-demand-interim-report | 13 | 95.32% | 99.16% | 99.11% | 6 / 7 / 0 | 2 / 2 / 9 | 0 |
| 원 PR | Native | text_footnote_tail_overpagination-hwp | 242 | 95.64% | 99.13% | 99.14% | 16 / 226 / 0 | 11 / 225 / 6 | 0 |
| 원 PR | WASM | text_footnote_tail_overpagination-hwp | 242 | 95.22% | 99.15% | 99.15% | 17 / 225 / 0 | 9 / 228 / 5 | 0 |

</details>

<details>
<summary>하락 또는 후보 98% 미만인 쪽 (22건)</summary>

| 입력 | 경로 | 쪽 | 기준 | 원 PR | 후보 | 기준 대비 | 원 PR 대비 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| import-price-demand-interim-report | Native | 9 | 97.57% | 99.54% | 99.53% | +1.96%p | -0.01%p |
| import-price-demand-interim-report | Native | 10 | 97.35% | 99.22% | 99.20% | +1.85%p | -0.02%p |
| import-price-demand-interim-report | WASM | 1 | 99.71% | 100.00% | 99.71% | +0.00%p | -0.29%p |
| import-price-demand-interim-report | WASM | 2 | 99.88% | 99.98% | 99.88% | +0.00%p | -0.10%p |
| import-price-demand-interim-report | WASM | 3 | 99.75% | 99.98% | 99.94% | +0.19%p | -0.04%p |
| import-price-demand-interim-report | WASM | 4 | 99.92% | 100.00% | 99.92% | +0.00%p | -0.08%p |
| import-price-demand-interim-report | WASM | 7 | 98.24% | 99.98% | 99.92% | +1.68%p | -0.06%p |
| import-price-demand-interim-report | WASM | 8 | 95.32% | 99.28% | 99.25% | +3.93%p | -0.03%p |
| import-price-demand-interim-report | WASM | 10 | 97.19% | 99.16% | 99.11% | +1.92%p | -0.05%p |
| import-price-demand-interim-report | WASM | 12 | 99.97% | 100.00% | 99.97% | +0.00%p | -0.03%p |
| import-price-demand-interim-report | WASM | 13 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| text_footnote_tail_overpagination-hwp | Native | 46 | 99.89% | 99.97% | 99.94% | +0.05%p | -0.03%p |
| text_footnote_tail_overpagination-hwp | Native | 157 | 99.98% | 99.99% | 99.98% | +0.00%p | -0.01%p |
| text_footnote_tail_overpagination-hwp | Native | 209 | 99.23% | 99.24% | 99.23% | +0.00%p | -0.01%p |
| text_footnote_tail_overpagination-hwp | Native | 221 | 99.86% | 99.92% | 99.90% | +0.04%p | -0.02%p |
| text_footnote_tail_overpagination-hwp | Native | 222 | 99.62% | 99.98% | 99.97% | +0.35%p | -0.01%p |
| text_footnote_tail_overpagination-hwp | Native | 226 | 99.91% | 99.92% | 99.91% | +0.00%p | -0.01%p |
| text_footnote_tail_overpagination-hwp | WASM | 23 | 99.90% | 99.99% | 99.98% | +0.08%p | -0.01%p |
| text_footnote_tail_overpagination-hwp | WASM | 30 | 99.96% | 100.00% | 99.99% | +0.03%p | -0.01%p |
| text_footnote_tail_overpagination-hwp | WASM | 216 | 99.27% | 99.76% | 99.71% | +0.44%p | -0.05%p |
| text_footnote_tail_overpagination-hwp | WASM | 221 | 99.84% | 99.92% | 99.90% | +0.06%p | -0.02%p |
| text_footnote_tail_overpagination-hwp | WASM | 222 | 99.56% | 99.97% | 99.96% | +0.40%p | -0.01%p |

</details>


### 출력 대조 조건

쪽수가 다른 자료는 기준 대비 증감에서 제외하고 후보와 인쇄본을 직접 대조합니다. 기여자의 원 제출값과 같은 조건으로 다시 실행한 원 PR의 값은 나눠 기록합니다.

Native Skia와 새로 빌드한 WASM Canvas2D는 입력·인쇄본·글꼴·도구 및 실제 렌더러를 고정해 전쪽을 대조합니다. 사용한 한컴 2020·2024 데스크톱 Hancom PDF Print의 제품·빌드·인쇄 기록을 대응시켰습니다. 2022 호환 조판 옵션은 PDF 출력 버전과 무관합니다. 초기 WASM에는 이전 차트 라이브러리가 섞여 최종 증거에서 제외합니다.

<details>
<summary>원 제출표 2종 · 경로당 255쪽</summary>

원 제출 TSV에 있는 최저 표시값과 해당 쪽입니다. 같은 최저값이 여러 번 나오면 처음 나온 쪽을 적었습니다. 새 통합 후보의 점수는 별도입니다.

| 문서 | 쪽수 | 제출 Native 최저 | 제출 WASM 최저 |
| --- | --- | --- | --- |
| import-price-demand-interim-report | 13 | [99.18% · 8쪽](https://github.com/planet6897/rhwp/blob/ba0081b6ae2bc9fde6ff2346e5a17d35fa3f5cd7/mydocs/pr/assets/issue_695_legacy_equation_frame/native/import-price-demand-interim-report_silhouette.tsv) | [99.16% · 10쪽](https://github.com/planet6897/rhwp/blob/ba0081b6ae2bc9fde6ff2346e5a17d35fa3f5cd7/mydocs/pr/assets/issue_695_legacy_equation_frame/wasm/import-price-demand-interim-report_silhouette.tsv) |
| text_footnote_tail_overpagination-hwp | 242 | [99.13% · 155쪽](https://github.com/planet6897/rhwp/blob/ba0081b6ae2bc9fde6ff2346e5a17d35fa3f5cd7/mydocs/pr/assets/issue_695_legacy_equation_frame/native/text_footnote_tail_overpagination_silhouette.tsv) | [99.15% · 155쪽](https://github.com/planet6897/rhwp/blob/ba0081b6ae2bc9fde6ff2346e5a17d35fa3f5cd7/mydocs/pr/assets/issue_695_legacy_equation_frame/wasm/text_footnote_tail_overpagination_silhouette.tsv) |

</details>

<details>
<summary>대조 입력과 인쇄본 4개 파일 · SHA-256 및 검토 커밋 대조</summary>

측정 목록의 SHA-256 및 Git 객체를 대조했습니다. ‘포함’은 해당 파일과 검토 커밋의 Git 객체가 같다는 뜻입니다. 출력 결과는 별도입니다.

| 대상 | 저장소 경로 | SHA-256 | 검토 커밋 |
| --- | --- | --- | --- |
| import-price-demand-interim-report | [`samples/docs695/import-price-demand-interim-report.hwp`](../../../samples/docs695/import-price-demand-interim-report.hwp) | `aa9f4f6afcfc4b700c7632edd62ee510ece308a419b52f7476da2eae8ce40a9f` | 포함 |
| import-price-demand-interim-report | [`pdf/docs695/import-price-demand-interim-report-2020.pdf`](../../../pdf/docs695/import-price-demand-interim-report-2020.pdf) | `d4f5a39813ddc6b8944814ee70273ae8e97c758744ed5d3f720ee106f3d40460` | 포함 |
| text_footnote_tail_overpagination-hwp | [`samples/task1725/text_footnote_tail_overpagination.hwp`](../../../samples/task1725/text_footnote_tail_overpagination.hwp) | `d335c26cbcd57b157c929ed36596d95a6676bea5624348baae3bff3b55a705d9` | 포함 |
| text_footnote_tail_overpagination-hwp | [`pdf/task1725/text_footnote_tail_overpagination-hwp-2024.pdf`](../../../pdf/task1725/text_footnote_tail_overpagination-hwp-2024.pdf) | `03ddf66494ebd1b25cfe49344039f0c6e324a0a837d3d4dce9f26bc14141e8af` | 포함 |

</details>


## 조판 원칙 준수 검토

| 검토 항목 | 검토 후보에서 검토 근거 | 판정 |
|---|---|---|
| 제출 전 로컬 검증과 PR 상태 | 원 PR 상태·고정 SHA, 로컬 명령·환경·종료 코드 | 충족 |
| 기존 이슈·해결 PR의 선행 분석 | 외부 #695와 #759의 저장 분수 | 충족 |
| 구현 근거와 일반성 | 옛 수식의 저장 상자 적용 조건과 비적용 편집식 | 충족 |
| 측정·배치 일관성 | 첨자·분수·합 기호의 원점과 자연 폭 | 충족 |
| 리베이스 반영 PR의 기능 보존 | 새 기준판과 후보의 기능·출력 및 반영 PR별 영향 | 충족 |
| 최종 출력 소비 계약 | 두 문서의 양 경로 수식 출력 | 충족 |
| 분할·이어받기 계약 | 저장 수식 상자와 쪽 분할 영향 여부 | 충족 |
| 줄 소속과 점유 높이 | 첨자·한계값과 본문 기준선 | 충족 |
| 사례와 증거의 독립성 | 글꼴 유무와 저장 폭 유무를 나눈 대조 | 충족 |
| 기준값 변경 | baseline·golden·허용치 diff 또는 변경 없음 | 충족 |
| 회귀 추가·변경의 선행 조건 | 검사 추가 전 양 경로 측정과 판독, 수정 전 실패·수정 후 통과 | 충족 |
| 90% 통과 후 확대 판독 | 수입수요 8·10·11쪽, 구명정 45·216·222쪽 | 충족 |
| 주장과 검증 범위 | 원 주장별 직접 근거, 남은 차이와 제외 범위 | 충족 |

## 시각 증적과 남은 차이

| 문서 | 경로 | 쪽 | 후보 | 대조 |
|---|---|---:|---:|---|
| import-price-demand-interim-report | native | 7 | 99.98% | [나란히](../assets/open_20261231/11230/import-price-demand-interim-report-native-007-review.png) · [겹침](../assets/open_20261231/11230/import-price-demand-interim-report-native-007-overlay.png) |
| import-price-demand-interim-report | native | 9 | 99.53% | [나란히](../assets/open_20261231/11230/import-price-demand-interim-report-native-009-review.png) · [겹침](../assets/open_20261231/11230/import-price-demand-interim-report-native-009-overlay.png) |
| import-price-demand-interim-report | native | 10 | 99.20% | [나란히](../assets/open_20261231/11230/import-price-demand-interim-report-native-010-review.png) · [겹침](../assets/open_20261231/11230/import-price-demand-interim-report-native-010-overlay.png) |
| text_footnote_tail_overpagination-hwp | native | 45 | 99.34% | [나란히](../assets/open_20261231/11230/text_footnote_tail_overpagination-hwp-native-045-review.png) · [겹침](../assets/open_20261231/11230/text_footnote_tail_overpagination-hwp-native-045-overlay.png) |
| import-price-demand-interim-report | wasm | 7 | 99.92% | [나란히](../assets/open_20261231/11230/import-price-demand-interim-report-wasm-007-review.png) · [겹침](../assets/open_20261231/11230/import-price-demand-interim-report-wasm-007-overlay.png) |
| import-price-demand-interim-report | wasm | 8 | 99.25% | [나란히](../assets/open_20261231/11230/import-price-demand-interim-report-wasm-008-review.png) · [겹침](../assets/open_20261231/11230/import-price-demand-interim-report-wasm-008-overlay.png) |
| import-price-demand-interim-report | wasm | 10 | 99.11% | [나란히](../assets/open_20261231/11230/import-price-demand-interim-report-wasm-010-review.png) · [겹침](../assets/open_20261231/11230/import-price-demand-interim-report-wasm-010-overlay.png) |
| text_footnote_tail_overpagination-hwp | wasm | 45 | 99.34% | [나란히](../assets/open_20261231/11230/text_footnote_tail_overpagination-hwp-wasm-045-review.png) · [겹침](../assets/open_20261231/11230/text_footnote_tail_overpagination-hwp-wasm-045-overlay.png) |

### 검토한 항목과 판정 기준

- 수입수요 7~11쪽은 한컴 2020 인쇄본, 구명정 45·155·216·219·222·236쪽은 한컴 2024 인쇄본과 확대 대조합니다. 원 PR 대비 하락한 쪽은 등호 획과 괄호 위치를 다시 비교합니다.
- 폭을 저장하지 않은 편집식과 명시한 글꼴, 자연 폭이 상자를 넘는 식도 확인합니다. 문서 #759의 분수 정렬, sample16 6쪽과 원 글꼴 공급 유무는 별도 대조군입니다.

- PDFium 96dpi, 2px 이웃 raw 실루엣의 두 자리 표시값을 기준으로 쪽별·경로별 98.00% 이상을 확인합니다. 원 PR보다 낮은 쪽은 차이의 크기와 관계없이 전후 값·원인·보정 내역과 다시 측정한 근거를 남깁니다. devel보다 2%p 넘게 하락한 쪽도 별도 표시합니다.

- 통합 담당자가 [정본 보호 기준](../../manual/verification/visual_verification_governance.md)과 후보를 쪽·경로별로 비교하고 미확인 입력과 하락 여부를 기록합니다. 점수와 별개로 실제 누락이나 잘못된 배치가 남았는지 확인합니다.

## Merge 후 contributor PR comment 계획

병합하면 검토한 원 head에 한국어 존댓말로 정식 COMMENT 리뷰를 남깁니다. 통합 PR, 병합 SHA와 CI URL, 보정 사유와 검사 결과, Visual Sweep 표와 병합 SHA로 고정한 이미지 및 남은 차이를 연결합니다. 게시 후 API로 본문과 표시 상태를 확인하고 개인·팀 리뷰 요청과 원 PR 상태를 정리합니다. 참조한 이슈는 일괄 종료하지 않습니다.

> 옛 수식의 폭과 높이를 각각 어떻게 맞췄는지, 어느 식에 차이가 남았는지 자세히 남겨 주셔서 감사합니다. 특히 가는 공백 뒤의 첨자와 두 번째 아래첨자 뒤의 글자가 보존되는 조건을 확인하는 데 도움이 됐습니다. 수식 상자에 맞추는 변경은 제안해 주신 범위를 유지했습니다. 함께 적용한 수식 출력 변경으로 괄호와 등호에서 차이가 생겨, 원래 글리프가 있을 때와 없을 때를 나누고 등호의 두 획을 보완했습니다.

위 표의 문서, 경로, 쪽 및 수치와 일치하는 이미지 쌍을 병합 커밋에 고정해 연결합니다. 대표 비교는 import-price-demand-interim-report 7쪽, import-price-demand-interim-report 9쪽, import-price-demand-interim-report 10쪽, text_footnote_tail_overpagination-hwp 45쪽, import-price-demand-interim-report 8쪽입니다.
