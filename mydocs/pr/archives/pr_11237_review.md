# PR #11237 리뷰 — 표 여백·탭과 문단 간격·하이픈, EMF 마스크·기호 폭

## 최종 판정

**승인 — #11225·#11226·#11227 해결 범위의 로컬 검증 완료.** 먼저 반영한 그림 합성 조건을 유지하고 #11239와 겹치는 이력을 한 번만 적용했습니다.

통합 PR의 원격 CI와 병합 결과는 별도로 기록합니다.

## 접수 정보

| 항목 | 기록 |
| --- | --- |
| 원 PR·작성자·대상 | [#11237](https://github.com/edwardkim/rhwp/pull/11237) · @planet6897 · devel · 일반 PR |
| 검토 head의 원 PR 규모 | 5커밋 · 변경 파일 141개 · +1,884 / −31줄 |
| 원격 기록 | 2027-01-01 00:02:10 KST · OPEN · 병합 상태 `clean` · 리뷰어 @jangster77 |
| 원 PR의 당시 검사 | 성공 34 · 건너뜀 7 · 실패 0 |
| 원 base → 검토 head | [`ba1e572b33`](https://github.com/edwardkim/rhwp/commit/ba1e572b338c4a4f34483c79cc9a4a4b7f35cfb9) → [`0e09ec51c9`](https://github.com/edwardkim/rhwp/commit/0e09ec51c9ed0564571085471f179339429b3a46) |
| 누적 체리픽 직후 | 11건 중 6번째 · [`989c14bb49`](https://github.com/edwardkim/rhwp/commit/989c14bb49778ec199161d7feae1d9daf1e22696) |
| 비교 기준 devel | [`43babb2e50`](https://github.com/edwardkim/rhwp/commit/43babb2e501b1eccf084cdfd49b014925fb36baa) |
| 제품 보정 → 회귀·입력 추가 | [`a41f53562a`](https://github.com/edwardkim/rhwp/commit/a41f53562a7feb8d7c42f528d42a88f3d1be908f) → [`d726da6ad8`](https://github.com/edwardkim/rhwp/commit/d726da6ad8c780cd4dc954d932379546e9041f8c) |
| 통합 검증 대상 | [`433d1be0f7`](https://github.com/edwardkim/rhwp/commit/433d1be0f729e59726faaa54cb5aa686b4f6418a) · 회귀 [`93681000e5`](https://github.com/edwardkim/rhwp/commit/93681000e53e1a7d37466c907396353ed6e7bb0f) · Native 수식 [`cafec37dfc`](https://github.com/edwardkim/rhwp/commit/cafec37dfcc13e31e1951c28c0c5687dfd09f0fc) |
| 관련 이슈 | 통합 PR에서 종료 · [#11225](https://github.com/edwardkim/rhwp/issues/11225) · [#11226](https://github.com/edwardkim/rhwp/issues/11226) · [#11227](https://github.com/edwardkim/rhwp/issues/11227) |

## 변경과 검토 범위

표의 시작 위치와 조각 높이, 문단의 저장 줄, 마스크 그림과 기호 폭을 원인별로 나눈 변경입니다. 통합 검토 중 발견한 KoPub 바탕 두 굵기의 누락은 비교 환경에서 보완했습니다. 이 사유로 제품의 글꼴 선택 순서를 바꾸지는 않았습니다.

- [#11225 표](../../../tests/cases/issue_11225_table_margins_tab_and_opening_fragment.rs)에서는 이어지는 한 칸 표의 위 여백과 끝 괘선, 정렬 기준에 따른 왼쪽 여백, 저장된 탭 뒤 인라인 표의 양 끝과 여러 행에 걸친 칸의 첫 조각 높이를 확인합니다.
- [#11226 문단](../../../tests/cases/issue_11226_stored_lines_hyphen_and_bullet.rs)에서는 문단 앞 간격까지 포함한 자리차지 영역, 가는 도형의 기준 줄, 묶음 글상자 줄바꿈과 쪽 끝 빈 글머리표를 구분합니다. 자동 하이픈이 줄 끝 표시와 폭에만 반영되고 본문에는 들어가지 않는지도 봅니다.
- [#11227 그림·기호](../../../tests/cases/issue_11227_emf_mask_pair_and_symbol_width.rs)에서는 같은 자리에 이어 그린 `SRCPAINT`와 `SRCAND`가 투명 그림 하나가 되는 조건을 확인합니다. 위치가 다르거나 결과가 배경 화소에 따라 달라지면 두 그림을 유지합니다. U+2223과 U+F02F0은 해당 글꼴에 문자가 없을 때 뒤 글자의 위치로 한 글자 폭 전진을 검사합니다.

### #11237과 #11239의 중복 반영 방지

[기여자의 병합 순서 정정](https://github.com/edwardkim/rhwp/pull/11239#issuecomment-8266395834)에 따라 두 원 PR과 통합 브랜치의 다섯 커밋을 `git patch-id --stable`로 비교했습니다. 아래 각 행의 세 패치가 같습니다. #11237에서 이미 적용한 다섯 건은 한 번만 남겼고, #11239에서는 겹치지 않는 변경을 합쳤습니다. 원 PR을 각각 추가 병합하지 않습니다.

| #11237 | #11239 갱신본 | 통합 브랜치 | 공통 patch-id 앞 12자리 |
| --- | --- | --- | --- |
| `b22735d7a0` | `082e44b551` | `47f1cfb24c` | `c7bea94536cb` |
| `a9c79ab023` | `6bf536f06b` | `c8d22ed6dc` | `a48a6c2055ee` |
| `381c813aa4` | `ee3d151ba4` | `d6889fd8fe` | `17d7b72ac045` |
| `fde652ec00` | `538b5040a5` | `aeb4093b52` | `5a4826b3a47a` |
| `0e09ec51c9` | `ce3271dad4` | `989c14bb49` | `0ae9b819f663` |

충돌한 [EMF 재생 코드](../../../src/emf/converter/player.rs)에는 연속된 비트맵의 마스크 합성과 기하 펜의 선 끝 처리 양쪽을 유지했습니다. 통합 후보에서 마스크 쌍을 꺼내 합성하는 경로와 선 끝 계산 함수가 각각 한 곳임을 확인했습니다.

## 통합 보정과 이유

환경에서 빠졌던 KoPub 바탕 두 굵기를 검증용으로 보완했습니다. 이 조치와 제품 코드의 효과를 나누기 위해 동일한 글꼴을 공급한 기준판과 후보를 비교합니다. 뒤의 #11239와 겹치는 EMF 재생은 앞서 반영한 위치·결과 조건이 유지되는지 확인합니다. 현재 이 PR만을 위한 추가 조판 보정은 없습니다.

## 검증 입력과 결과

[통합 검증과 재사용 범위](../assets/open_20261231/README.md) · [쪽별 결과](../assets/open_20261231/pages.tsv) · [원 PR 동일 조건 대조](../assets/open_20261231/originals.tsv) · [확대 판독 자료](../assets/open_20261231/details.tsv)

아래 표의 원 PR 열은 제출 당시의 기록입니다. 동일 조건으로 원 PR을 재실행한 10행은 제출표보다 낮았던 후보 3행을 포함합니다. 같은 조건에서 원 PR보다 낮은 결과는 없었습니다.

표 및 하이픈의 줄 경계와 EMF를 구분했습니다. 후속 #11239와 겹치는 이력은 중복 적용하지 않았습니다. 원 제출보다 낮았던 3개 결과는 [같은 조건의 비교](../assets/open_20261231/submitted-decreases.tsv)에서 하락하지 않았습니다.

### 전쪽 실루엣 비교

2px 이웃 raw 실루엣 일치율을 소수 둘째 자리까지 비교했다. 변화는 후보에서 같은 문서·출력 경로·쪽의 비교값을 뺀 값이다. 개선·동일·하락은 대조 가능한 쪽만 센다. 누락이 있는 전쪽 최저와 미달 수는 ‘미확인’으로 적고 확인 쪽수와 전체 쪽수를 병기했다.

| 구분 | 경로 | 문서 | 쪽 | 기준 최저 | 원 PR 최저 | 후보 최저 | 기준 대비 개선 / 동일 / 하락 | 원 PR 대비 개선 / 동일 / 하락 | 후보 98% 미만 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 원 PR | Native | 11 | 26 | 19.84% | 98.80% | 99.12% | 15 / 11 / 0 | 5 / 18 / 3 | 0 |
| 원 PR | WASM | 11 | 26 | 19.85% | 99.00% | 99.09% | 13 / 13 / 0 | 10 / 16 / 0 | 0 |

<details>
<summary>문서별 최저와 비교 가능한 쪽의 변화</summary>

| 구분 | 경로 | 입력 | 쪽 | 기준 최저 | 원 PR 최저 | 후보 최저 | 기준 대비 개선 / 동일 / 하락 | 원 PR 대비 개선 / 동일 / 하락 | 후보 98% 미만 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 원 PR | Native | auto-hyphen-line-end | 2 | 95.66% | 100.00% | 99.20% | 1 / 1 / 0 | 0 / 1 / 1 | 0 |
| 원 PR | WASM | auto-hyphen-line-end | 2 | 96.45% | 99.36% | 100.00% | 1 / 1 / 0 | 1 / 1 / 0 | 0 |
| 원 PR | Native | empty-bullet-at-page-end | 3 | 99.50% | 99.72% | 99.58% | 3 / 0 / 0 | 0 / 1 / 2 | 0 |
| 원 PR | WASM | empty-bullet-at-page-end | 3 | 99.79% | 99.71% | 99.79% | 1 / 2 / 0 | 2 / 1 / 0 | 0 |
| 원 PR | Native | grouped-textbox-stored-lines | 1 | 93.47% | 98.80% | 100.00% | 1 / 0 / 0 | 1 / 0 / 0 | 0 |
| 원 PR | WASM | grouped-textbox-stored-lines | 1 | 93.29% | 100.00% | 100.00% | 1 / 0 / 0 | 0 / 1 / 0 | 0 |
| 원 PR | Native | inline-table-after-tab | 2 | 59.16% | 99.71% | 99.94% | 1 / 1 / 0 | 1 / 1 / 0 | 0 |
| 원 PR | WASM | inline-table-after-tab | 2 | 59.26% | 99.73% | 99.91% | 1 / 1 / 0 | 1 / 1 / 0 | 0 |
| 원 PR | Native | line-shape-on-stored-line | 1 | 89.15% | 100.00% | 100.00% | 1 / 0 / 0 | 0 / 1 / 0 | 0 |
| 원 PR | WASM | line-shape-on-stored-line | 1 | 88.99% | 99.72% | 99.72% | 1 / 0 / 0 | 0 / 1 / 0 | 0 |
| 원 PR | Native | missing-divides-glyph | 2 | 97.73% | 100.00% | 100.00% | 1 / 1 / 0 | 0 / 2 / 0 | 0 |
| 원 PR | WASM | missing-divides-glyph | 2 | 97.79% | 99.83% | 100.00% | 1 / 1 / 0 | 1 / 1 / 0 | 0 |
| 원 PR | Native | missing-triangle-glyph | 2 | 96.24% | 100.00% | 100.00% | 1 / 1 / 0 | 0 / 2 / 0 | 0 |
| 원 PR | WASM | missing-triangle-glyph | 2 | 96.35% | 100.00% | 100.00% | 1 / 1 / 0 | 0 / 2 / 0 | 0 |
| 원 PR | Native | single-cell-table-over-pages | 4 | 88.36% | 99.89% | 100.00% | 1 / 3 / 0 | 2 / 2 / 0 | 0 |
| 원 PR | WASM | single-cell-table-over-pages | 4 | 88.36% | 99.96% | 100.00% | 1 / 3 / 0 | 2 / 2 / 0 | 0 |
| 원 PR | Native | spacing-above-float-band | 3 | 19.84% | 99.12% | 99.12% | 2 / 1 / 0 | 0 / 3 / 0 | 0 |
| 원 PR | WASM | spacing-above-float-band | 3 | 19.85% | 99.00% | 99.09% | 2 / 1 / 0 | 1 / 2 / 0 | 0 |
| 원 PR | Native | spanning-cell-opening-fragment | 3 | 60.80% | 99.99% | 100.00% | 1 / 2 / 0 | 1 / 2 / 0 | 0 |
| 원 PR | WASM | spanning-cell-opening-fragment | 3 | 60.96% | 100.00% | 100.00% | 1 / 2 / 0 | 0 / 3 / 0 | 0 |
| 원 PR | Native | table-outer-left-margin | 3 | 97.06% | 100.00% | 100.00% | 2 / 1 / 0 | 0 / 3 / 0 | 0 |
| 원 PR | WASM | table-outer-left-margin | 3 | 96.97% | 99.82% | 100.00% | 2 / 1 / 0 | 2 / 1 / 0 | 0 |

</details>

<details>
<summary>하락 또는 후보 98% 미만인 쪽 (3건)</summary>

| 입력 | 경로 | 쪽 | 기준 | 원 PR | 후보 | 기준 대비 | 원 PR 대비 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| auto-hyphen-line-end | Native | 2 | 95.66% | 100.00% | 99.20% | +3.54%p | -0.80%p |
| empty-bullet-at-page-end | Native | 2 | 99.75% | 99.91% | 99.77% | +0.02%p | -0.14%p |
| empty-bullet-at-page-end | Native | 3 | 99.50% | 99.72% | 99.58% | +0.08%p | -0.14%p |

</details>


### 출력 대조 조건

쪽수가 다른 자료는 기준 대비 증감에서 제외하고 후보와 인쇄본을 직접 대조합니다. 기여자의 원 제출값과 같은 조건으로 다시 실행한 원 PR의 값은 나눠 기록합니다.

Native Skia와 새로 빌드한 WASM Canvas2D는 입력·인쇄본·글꼴·도구 및 실제 렌더러를 고정해 전쪽을 대조합니다. 사용한 한컴 2020·2024 데스크톱 Hancom PDF Print의 제품·빌드·인쇄 기록을 대응시켰습니다. 2022 호환 조판 옵션은 PDF 출력 버전과 무관합니다. 초기 WASM에는 이전 차트 라이브러리가 섞여 최종 증거에서 제외합니다.

<details>
<summary>원 제출표 11종 · 경로당 26쪽</summary>

원 제출 TSV에 있는 최저 표시값과 해당 쪽입니다. 같은 최저값이 여러 번 나오면 처음 나온 쪽을 적었습니다. 새 통합 후보의 점수는 별도입니다.

| 문서 | 쪽수 | 제출 Native 최저 | 제출 WASM 최저 |
| --- | --- | --- | --- |
| auto-hyphen-line-end | 2 | [100.00% · 1쪽](https://github.com/planet6897/rhwp/blob/0e09ec51c9ed0564571085471f179339429b3a46/mydocs/pr/assets/issue_11225/native/auto-hyphen-line-end_silhouette.tsv) | [99.36% · 2쪽](https://github.com/planet6897/rhwp/blob/0e09ec51c9ed0564571085471f179339429b3a46/mydocs/pr/assets/issue_11225/wasm/auto-hyphen-line-end_silhouette.tsv) |
| empty-bullet-at-page-end | 3 | [99.72% · 3쪽](https://github.com/planet6897/rhwp/blob/0e09ec51c9ed0564571085471f179339429b3a46/mydocs/pr/assets/issue_11225/native/empty-bullet-at-page-end_silhouette.tsv) | [99.71% · 3쪽](https://github.com/planet6897/rhwp/blob/0e09ec51c9ed0564571085471f179339429b3a46/mydocs/pr/assets/issue_11225/wasm/empty-bullet-at-page-end_silhouette.tsv) |
| grouped-textbox-stored-lines | 1 | [98.80% · 1쪽](https://github.com/planet6897/rhwp/blob/0e09ec51c9ed0564571085471f179339429b3a46/mydocs/pr/assets/issue_11225/native/grouped-textbox-stored-lines_silhouette.tsv) | [100.00% · 1쪽](https://github.com/planet6897/rhwp/blob/0e09ec51c9ed0564571085471f179339429b3a46/mydocs/pr/assets/issue_11225/wasm/grouped-textbox-stored-lines_silhouette.tsv) |
| inline-table-after-tab | 2 | [99.71% · 2쪽](https://github.com/planet6897/rhwp/blob/0e09ec51c9ed0564571085471f179339429b3a46/mydocs/pr/assets/issue_11225/native/inline-table-after-tab_silhouette.tsv) | [99.73% · 2쪽](https://github.com/planet6897/rhwp/blob/0e09ec51c9ed0564571085471f179339429b3a46/mydocs/pr/assets/issue_11225/wasm/inline-table-after-tab_silhouette.tsv) |
| line-shape-on-stored-line | 1 | [100.00% · 1쪽](https://github.com/planet6897/rhwp/blob/0e09ec51c9ed0564571085471f179339429b3a46/mydocs/pr/assets/issue_11225/native/line-shape-on-stored-line_silhouette.tsv) | [99.72% · 1쪽](https://github.com/planet6897/rhwp/blob/0e09ec51c9ed0564571085471f179339429b3a46/mydocs/pr/assets/issue_11225/wasm/line-shape-on-stored-line_silhouette.tsv) |
| missing-divides-glyph | 2 | [100.00% · 1쪽](https://github.com/planet6897/rhwp/blob/0e09ec51c9ed0564571085471f179339429b3a46/mydocs/pr/assets/issue_11225/native/missing-divides-glyph_silhouette.tsv) | [99.83% · 2쪽](https://github.com/planet6897/rhwp/blob/0e09ec51c9ed0564571085471f179339429b3a46/mydocs/pr/assets/issue_11225/wasm/missing-divides-glyph_silhouette.tsv) |
| missing-triangle-glyph | 2 | [100.00% · 1쪽](https://github.com/planet6897/rhwp/blob/0e09ec51c9ed0564571085471f179339429b3a46/mydocs/pr/assets/issue_11225/native/missing-triangle-glyph_silhouette.tsv) | [100.00% · 1쪽](https://github.com/planet6897/rhwp/blob/0e09ec51c9ed0564571085471f179339429b3a46/mydocs/pr/assets/issue_11225/wasm/missing-triangle-glyph_silhouette.tsv) |
| single-cell-table-over-pages | 4 | [99.89% · 2쪽](https://github.com/planet6897/rhwp/blob/0e09ec51c9ed0564571085471f179339429b3a46/mydocs/pr/assets/issue_11225/native/single-cell-table-over-pages_silhouette.tsv) | [99.96% · 4쪽](https://github.com/planet6897/rhwp/blob/0e09ec51c9ed0564571085471f179339429b3a46/mydocs/pr/assets/issue_11225/wasm/single-cell-table-over-pages_silhouette.tsv) |
| spacing-above-float-band | 3 | [99.12% · 3쪽](https://github.com/planet6897/rhwp/blob/0e09ec51c9ed0564571085471f179339429b3a46/mydocs/pr/assets/issue_11225/native/spacing-above-float-band_silhouette.tsv) | [99.00% · 3쪽](https://github.com/planet6897/rhwp/blob/0e09ec51c9ed0564571085471f179339429b3a46/mydocs/pr/assets/issue_11225/wasm/spacing-above-float-band_silhouette.tsv) |
| spanning-cell-opening-fragment | 3 | [99.99% · 3쪽](https://github.com/planet6897/rhwp/blob/0e09ec51c9ed0564571085471f179339429b3a46/mydocs/pr/assets/issue_11225/native/spanning-cell-opening-fragment_silhouette.tsv) | [100.00% · 1쪽](https://github.com/planet6897/rhwp/blob/0e09ec51c9ed0564571085471f179339429b3a46/mydocs/pr/assets/issue_11225/wasm/spanning-cell-opening-fragment_silhouette.tsv) |
| table-outer-left-margin | 3 | [100.00% · 1쪽](https://github.com/planet6897/rhwp/blob/0e09ec51c9ed0564571085471f179339429b3a46/mydocs/pr/assets/issue_11225/native/table-outer-left-margin_silhouette.tsv) | [99.82% · 3쪽](https://github.com/planet6897/rhwp/blob/0e09ec51c9ed0564571085471f179339429b3a46/mydocs/pr/assets/issue_11225/wasm/table-outer-left-margin_silhouette.tsv) |

</details>

<details>
<summary>대조 입력과 인쇄본 22개 파일 · SHA-256 및 검토 커밋 대조</summary>

측정 목록의 SHA-256 및 Git 객체를 대조했습니다. ‘포함’은 해당 파일과 검토 커밋의 Git 객체가 같다는 뜻입니다. 출력 결과는 별도입니다.

| 대상 | 저장소 경로 | SHA-256 | 검토 커밋 |
| --- | --- | --- | --- |
| auto-hyphen-line-end | [`samples/issue11226/auto-hyphen-line-end.hwp`](../../../samples/issue11226/auto-hyphen-line-end.hwp) | `4c023dbb3b6de9aa77318736651fd65a6f1a68f3b5e4b2e4ee8de62c01567baa` | 포함 |
| auto-hyphen-line-end | [`pdf/issue11226/auto-hyphen-line-end-2020.pdf`](../../../pdf/issue11226/auto-hyphen-line-end-2020.pdf) | `965fcc32b15b06131018d3ac5c289997a45be2acba93b92603fb3bb63e90d474` | 포함 |
| empty-bullet-at-page-end | [`samples/issue11226/empty-bullet-at-page-end.hwp`](../../../samples/issue11226/empty-bullet-at-page-end.hwp) | `f7497dbe9d7aa05270602a6e8bd70fada196c6ae93e987332d303e1d1f581fb0` | 포함 |
| empty-bullet-at-page-end | [`pdf/issue11226/empty-bullet-at-page-end-2020.pdf`](../../../pdf/issue11226/empty-bullet-at-page-end-2020.pdf) | `a4baadde486ee80743026711b42b5396eb48c319ea86857e541fb7d39368e7b8` | 포함 |
| grouped-textbox-stored-lines | [`samples/issue11226/grouped-textbox-stored-lines.hwp`](../../../samples/issue11226/grouped-textbox-stored-lines.hwp) | `7eb6db4b8b9350ada7c00fcdd748bc15132cffd58c1131bb551181ee11e5cb57` | 포함 |
| grouped-textbox-stored-lines | [`pdf/issue11226/grouped-textbox-stored-lines-2020.pdf`](../../../pdf/issue11226/grouped-textbox-stored-lines-2020.pdf) | `434f475c85fa7a433133140fee7e591aa020414f60e5e83f2030b6fbf3d0aa66` | 포함 |
| inline-table-after-tab | [`samples/issue11225/inline-table-after-tab.hwp`](../../../samples/issue11225/inline-table-after-tab.hwp) | `e44b8183fdf58e99292ca17575f41c05de612eaaadad48ec2514b649384fa790` | 포함 |
| inline-table-after-tab | [`pdf/issue11225/inline-table-after-tab-2020.pdf`](../../../pdf/issue11225/inline-table-after-tab-2020.pdf) | `f0c4680223ed587a294b29f7e9f0d45f59256d51388d7ea38771cf832bc5e311` | 포함 |
| line-shape-on-stored-line | [`samples/issue11226/line-shape-on-stored-line.hwp`](../../../samples/issue11226/line-shape-on-stored-line.hwp) | `5fd87e3d8e9d9a2afa8b784a1c3818fac7ef69d50e9829f4a2d791db3b9b95e0` | 포함 |
| line-shape-on-stored-line | [`pdf/issue11226/line-shape-on-stored-line-2020.pdf`](../../../pdf/issue11226/line-shape-on-stored-line-2020.pdf) | `121791770b690bf42cc9dc7a197e0a864ba117313d14effce08eae09ffd5618a` | 포함 |
| missing-divides-glyph | [`samples/issue11227/missing-divides-glyph.hwpx`](../../../samples/issue11227/missing-divides-glyph.hwpx) | `fe97f21ee1bd34a10528219113107b43025c685bbbcf8ab38199ebfef327ad43` | 포함 |
| missing-divides-glyph | [`pdf/issue11227/missing-divides-glyph-2020.pdf`](../../../pdf/issue11227/missing-divides-glyph-2020.pdf) | `839266690469e19f01b7c21b32316e49ed874a8ca317305af2f098e7945a016d` | 포함 |
| missing-triangle-glyph | [`samples/issue11227/missing-triangle-glyph.hwp`](../../../samples/issue11227/missing-triangle-glyph.hwp) | `f88f27e7afc65fb1cca74430529b720c81faaee7feab32b00426aab786ad7a80` | 포함 |
| missing-triangle-glyph | [`pdf/issue11227/missing-triangle-glyph-2020.pdf`](../../../pdf/issue11227/missing-triangle-glyph-2020.pdf) | `3f5e268a7578af7f1312f65fb20a21dd484f9d308928a442121869b4dfb5606d` | 포함 |
| single-cell-table-over-pages | [`samples/issue11225/single-cell-table-over-pages.hwpx`](../../../samples/issue11225/single-cell-table-over-pages.hwpx) | `cbbdf3d6621053c79657d55515373b533c9742e22ad56cd718c5f5172a72bcac` | 포함 |
| single-cell-table-over-pages | [`pdf/issue11225/single-cell-table-over-pages-2020.pdf`](../../../pdf/issue11225/single-cell-table-over-pages-2020.pdf) | `41019f12382f7c0a28dcc69db8ac21e872376fcd07df15e1afb1da5ef697df9c` | 포함 |
| spacing-above-float-band | [`samples/issue11226/spacing-above-float-band.hwpx`](../../../samples/issue11226/spacing-above-float-band.hwpx) | `872c319173a3741abdb1af513983668d70a9aa64d15e445f84da5e2639abbb91` | 포함 |
| spacing-above-float-band | [`pdf/issue11226/spacing-above-float-band-2020.pdf`](../../../pdf/issue11226/spacing-above-float-band-2020.pdf) | `e63f33230f8390b8f923d0cad9371bf7ff79e72717250f8a3db80e2a6071794e` | 포함 |
| spanning-cell-opening-fragment | [`samples/issue11225/spanning-cell-opening-fragment.hwp`](../../../samples/issue11225/spanning-cell-opening-fragment.hwp) | `e781212c9d1e32ff383f515a3ca091f054023452a6cf227d0e163984a0e6f234` | 포함 |
| spanning-cell-opening-fragment | [`pdf/issue11225/spanning-cell-opening-fragment-2020.pdf`](../../../pdf/issue11225/spanning-cell-opening-fragment-2020.pdf) | `c3383a5f67378d8cc07b57f43553ff7984de6549abcde2be5b12597e5bff4b98` | 포함 |
| table-outer-left-margin | [`samples/issue11225/table-outer-left-margin.hwp`](../../../samples/issue11225/table-outer-left-margin.hwp) | `24ac0032ab30cda891b05a4ae1aadc5a4464381c36366ea67a52a6912054e0ab` | 포함 |
| table-outer-left-margin | [`pdf/issue11225/table-outer-left-margin-2020.pdf`](../../../pdf/issue11225/table-outer-left-margin-2020.pdf) | `89567aa154a0275f1a8901a852e87f5b591661c379c68ec33f223472d8e189e6` | 포함 |

</details>


## 조판 원칙 준수 검토

| 검토 항목 | 검토 후보에서 검토 근거 | 판정 |
|---|---|---|
| 제출 전 로컬 검증과 PR 상태 | 원 PR 상태·고정 SHA, 로컬 명령·환경·종료 코드 | 충족 |
| 기존 이슈·해결 PR의 선행 분석 | #11225·#11226·#11227 | 충족 |
| 구현 근거와 일반성 | 이어받기·저장 탭·하이픈과 연속 EMF 마스크 조건 | 충족 |
| 측정·배치 일관성 | 표 여백과 기호 폭의 계산·소비 | 충족 |
| 리베이스 반영 PR의 기능 보존 | 새 기준판과 후보의 기능·출력 및 반영 PR별 영향 | 충족 |
| 최종 출력 소비 계약 | 표·글줄·EMF와 대체 글꼴의 실제 출력 | 충족 |
| 분할·이어받기 계약 | 첫 조각 높이와 다음 조각의 위 여백 | 충족 |
| 줄 소속과 점유 높이 | 문단 앞 간격·자리차지·빈 글머리표 | 충족 |
| 사례와 증거의 독립성 | 실문서 12쪽과 합성 EMF 반례 구분 | 충족 |
| 기준값 변경 | baseline·golden·허용치 diff 또는 변경 없음 | 충족 |
| 회귀 추가·변경의 선행 조건 | 검사 추가 전 양 경로 측정과 판독, 수정 전 실패·수정 후 통과 | 충족 |
| 90% 통과 후 확대 판독 | 자동 하이픈·쪽 끝 글머리표·마스크와 기호 두 종류 | 충족 |
| 주장과 검증 범위 | 원 주장별 직접 근거, 남은 차이와 제외 범위 | 충족 |

## 시각 증적과 남은 차이

| 문서 | 경로 | 쪽 | 후보 | 대조 |
|---|---|---:|---:|---|
| auto-hyphen-line-end | native | 2 | 99.20% | [나란히](../assets/open_20261231/11237/auto-hyphen-line-end-native-002-review.png) · [겹침](../assets/open_20261231/11237/auto-hyphen-line-end-native-002-overlay.png) |
| spanning-cell-opening-fragment | native | 1 | 100.00% | [나란히](../assets/open_20261231/11237/spanning-cell-opening-fragment-native-001-review.png) · [겹침](../assets/open_20261231/11237/spanning-cell-opening-fragment-native-001-overlay.png) |
| spanning-cell-opening-fragment | native | 2 | 100.00% | [나란히](../assets/open_20261231/11237/spanning-cell-opening-fragment-native-002-review.png) · [겹침](../assets/open_20261231/11237/spanning-cell-opening-fragment-native-002-overlay.png) |
| inline-table-after-tab | native | 1 | 100.00% | [나란히](../assets/open_20261231/11237/inline-table-after-tab-native-001-review.png) · [겹침](../assets/open_20261231/11237/inline-table-after-tab-native-001-overlay.png) |
| inline-table-after-tab | native | 2 | 99.94% | [나란히](../assets/open_20261231/11237/inline-table-after-tab-native-002-review.png) · [겹침](../assets/open_20261231/11237/inline-table-after-tab-native-002-overlay.png) |
| single-cell-table-over-pages | native | 1 | 100.00% | [나란히](../assets/open_20261231/11237/single-cell-table-over-pages-native-001-review.png) · [겹침](../assets/open_20261231/11237/single-cell-table-over-pages-native-001-overlay.png) |
| single-cell-table-over-pages | native | 2 | 100.00% | [나란히](../assets/open_20261231/11237/single-cell-table-over-pages-native-002-review.png) · [겹침](../assets/open_20261231/11237/single-cell-table-over-pages-native-002-overlay.png) |
| empty-bullet-at-page-end | native | 2 | 99.77% | [나란히](../assets/open_20261231/11237/empty-bullet-at-page-end-native-002-review.png) · [겹침](../assets/open_20261231/11237/empty-bullet-at-page-end-native-002-overlay.png) |
| empty-bullet-at-page-end | native | 3 | 99.58% | [나란히](../assets/open_20261231/11237/empty-bullet-at-page-end-native-003-review.png) · [겹침](../assets/open_20261231/11237/empty-bullet-at-page-end-native-003-overlay.png) |
| missing-divides-glyph | native | 1 | 100.00% | [나란히](../assets/open_20261231/11237/missing-divides-glyph-native-001-review.png) · [겹침](../assets/open_20261231/11237/missing-divides-glyph-native-001-overlay.png) |
| missing-divides-glyph | native | 2 | 100.00% | [나란히](../assets/open_20261231/11237/missing-divides-glyph-native-002-review.png) · [겹침](../assets/open_20261231/11237/missing-divides-glyph-native-002-overlay.png) |
| spanning-cell-opening-fragment | wasm | 1 | 100.00% | [나란히](../assets/open_20261231/11237/spanning-cell-opening-fragment-wasm-001-review.png) · [겹침](../assets/open_20261231/11237/spanning-cell-opening-fragment-wasm-001-overlay.png) |
| spanning-cell-opening-fragment | wasm | 2 | 100.00% | [나란히](../assets/open_20261231/11237/spanning-cell-opening-fragment-wasm-002-review.png) · [겹침](../assets/open_20261231/11237/spanning-cell-opening-fragment-wasm-002-overlay.png) |
| inline-table-after-tab | wasm | 1 | 100.00% | [나란히](../assets/open_20261231/11237/inline-table-after-tab-wasm-001-review.png) · [겹침](../assets/open_20261231/11237/inline-table-after-tab-wasm-001-overlay.png) |
| inline-table-after-tab | wasm | 2 | 99.91% | [나란히](../assets/open_20261231/11237/inline-table-after-tab-wasm-002-review.png) · [겹침](../assets/open_20261231/11237/inline-table-after-tab-wasm-002-overlay.png) |
| single-cell-table-over-pages | wasm | 1 | 100.00% | [나란히](../assets/open_20261231/11237/single-cell-table-over-pages-wasm-001-review.png) · [겹침](../assets/open_20261231/11237/single-cell-table-over-pages-wasm-001-overlay.png) |
| single-cell-table-over-pages | wasm | 2 | 100.00% | [나란히](../assets/open_20261231/11237/single-cell-table-over-pages-wasm-002-review.png) · [겹침](../assets/open_20261231/11237/single-cell-table-over-pages-wasm-002-overlay.png) |
| missing-divides-glyph | wasm | 1 | 100.00% | [나란히](../assets/open_20261231/11237/missing-divides-glyph-wasm-001-review.png) · [겹침](../assets/open_20261231/11237/missing-divides-glyph-wasm-001-overlay.png) |
| missing-divides-glyph | wasm | 2 | 100.00% | [나란히](../assets/open_20261231/11237/missing-divides-glyph-wasm-002-review.png) · [겹침](../assets/open_20261231/11237/missing-divides-glyph-wasm-002-overlay.png) |

### 검토한 항목과 판정 기준

- #11225는 한 칸 표의 다음 쪽 첫 줄과 끝 선, 정렬별 여백, 탭 뒤 양 끝, 병합 첫 조각과 외부 문서 12쪽을 대조합니다.
- #11226은 자동 하이픈과 실제 본문, 도형이 미는 줄과 빈 글머리표의 소속을 분리해 검사합니다.
- #11227은 마스크 합성 뒤 투명도와 위치 불일치·배경 의존 반례, 기호 다음 글자의 전진 폭을 각각 확인합니다. 이슈 세 건의 수용 근거는 각자 남깁니다.

- PDFium 96dpi, 2px 이웃 raw 실루엣의 두 자리 표시값을 기준으로 쪽별·경로별 98.00% 이상을 확인합니다. 원 PR보다 낮은 쪽은 차이의 크기와 관계없이 전후 값·원인·보정 내역과 다시 측정한 근거를 남깁니다. devel보다 2%p 넘게 하락한 쪽도 별도 표시합니다.

- 통합 담당자가 [정본 보호 기준](../../manual/verification/visual_verification_governance.md)과 후보를 쪽·경로별로 비교하고 미확인 입력과 하락 여부를 기록합니다. 점수와 별개로 실제 누락이나 잘못된 배치가 남았는지 확인합니다.

## Merge 후 contributor PR comment 계획

병합하면 검토한 원 head에 한국어 존댓말로 정식 COMMENT 리뷰를 남깁니다. 통합 PR, 병합 SHA와 CI URL, 보정 사유와 검사 결과, Visual Sweep 표와 병합 SHA로 고정한 이미지 및 남은 차이를 연결합니다. 게시 후 API로 본문과 표시 상태를 확인하고 개인·팀 리뷰 요청과 원 PR 상태를 정리합니다. 연결 이슈는 각각의 해결 근거를 확인한 뒤 결과를 남깁니다.

> 표, 문단, 그림과 기호의 재현 조건을 나눠 주시고 적용하면 안 되는 반례까지 준비해 주셔서 감사합니다. 통합 검토에서는 하이픈 줄과 병합 칸의 글꼴을 대조해 누락된 KoPub 바탕 두 굵기를 검증 환경에 보완했습니다. 표와 문단의 위치, 기호 뒤 글자 위치를 각각 기록하고 EMF의 합성 화소 검사는 실문서 측정과 구분했습니다.

위 표의 문서, 경로, 쪽 및 수치와 일치하는 이미지 쌍을 병합 커밋에 고정해 연결합니다. 대표 비교는 auto-hyphen-line-end 2쪽, spanning-cell-opening-fragment 1쪽, spanning-cell-opening-fragment 2쪽, inline-table-after-tab 1쪽, inline-table-after-tab 2쪽, single-cell-table-over-pages 1쪽, single-cell-table-over-pages 2쪽, empty-bullet-at-page-end 2쪽, empty-bullet-at-page-end 3쪽, missing-divides-glyph 1쪽, missing-divides-glyph 2쪽입니다.
