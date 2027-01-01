# PR #11229 리뷰 — 표 삽입 뒤에 달라지는 줄 위치와 저장·재열기

## 최종 판정

**메인터너 보정 후 수용 가능 — #11139 해결 범위의 로컬 검증 완료.** 최종 추가 커밋을 포함했습니다. 표를 두 번 삽입한 야간방호일지의 빈 테두리와 다음 쪽의 글줄 소속을 보완했습니다.

통합 PR의 원격 CI와 병합 결과는 별도로 기록합니다.

## 접수 정보

| 항목 | 기록 |
| --- | --- |
| 원 PR·작성자·대상 | [#11229](https://github.com/edwardkim/rhwp/pull/11229) · @turbobit · devel · 일반 PR |
| 검토 head의 원 PR 규모 | 5커밋 · 변경 파일 33개 · +279 / −9줄 |
| 원격 기록 | 2027-01-01 10:59 KST · OPEN · MERGEABLE · 리뷰어 @jangster77 |
| 원 PR의 당시 검사 | 검사 30건 성공 · 9건 건너뜀 · 중립 1건 · CI Impact Policy 성공 |
| 공통 조상 → 검토 head | [`edf99d4958`](https://github.com/edwardkim/rhwp/commit/edf99d495816490330344e90a1c3076bffb9af44) → [`1efe5f5472`](https://github.com/edwardkim/rhwp/commit/1efe5f547275a7edc82e5d074a0aaa42b7e623ff) |
| 누적 체리픽 직후 | 첫 적용 11건 중 4번째 · [`3a888a9ec2`](https://github.com/edwardkim/rhwp/commit/3a888a9ec2bd8ea2e9813a0bfce0b8165b10e956) |
| 비교 기준 devel | [`43babb2e50`](https://github.com/edwardkim/rhwp/commit/43babb2e501b1eccf084cdfd49b014925fb36baa) |
| 제품 보정 → 회귀·입력 추가 | [`a41f53562a`](https://github.com/edwardkim/rhwp/commit/a41f53562a7feb8d7c42f528d42a88f3d1be908f) → [`d726da6ad8`](https://github.com/edwardkim/rhwp/commit/d726da6ad8c780cd4dc954d932379546e9041f8c) |
| 통합 검증 대상 | [`433d1be0f7`](https://github.com/edwardkim/rhwp/commit/433d1be0f729e59726faaa54cb5aa686b4f6418a) · 회귀 [`93681000e5`](https://github.com/edwardkim/rhwp/commit/93681000e53e1a7d37466c907396353ed6e7bb0f) · Native 수식 [`cafec37dfc`](https://github.com/edwardkim/rhwp/commit/cafec37dfcc13e31e1951c28c0c5687dfd09f0fc) |
| 관련 이슈 | 통합 PR에서 종료 · [#11139](https://github.com/edwardkim/rhwp/issues/11139) |

## 변경과 검토 범위

[기여자의 추가 설명](https://github.com/edwardkim/rhwp/pull/11229#issuecomment-8269943961)에 따라 #11224 병합 후 생긴 쪽 경계를 다시 검토했습니다. [`9138adaabc`](https://github.com/edwardkim/rhwp/commit/9138adaabcfc35f283a7738ca0f83371d6c8cb7b)은 [`df34c6b4b1`](https://github.com/edwardkim/rhwp/commit/df34c6b4b1a57072efc62323d2939720e2fe94b7)로, [`1efe5f5472`](https://github.com/edwardkim/rhwp/commit/1efe5f547275a7edc82e5d074a0aaa42b7e623ff)의 한글 2024 비교 자료는 [`3dfa49f3b0`](https://github.com/edwardkim/rhwp/commit/3dfa49f3b0fd3d026aa7dc3a637f7497cc794dac)로 반영했습니다. 기존 제출표와 새 제출표는 같습니다. 후속 자료에는 수정 전 2쪽의 Native와 WASM 비교 그림 4개가 추가됐습니다.

`flow.rs`의 충돌은 현재 단에 앞 문단의 자리차지 표나 분할 조각이 있는지 확인하는 기존 조건을 남기고, 이전 문단을 넘겨 표 하단을 계산하도록 합쳤습니다. 다음 쪽의 줄 위치가 0인 경우에 표를 피한 높이를 다시 더하지 않는지와, 앞 표가 해당 단에 없는 경우에 문단 높이가 늘어나지 않는지를 구분합니다.

앞 표를 피한 둘째 줄의 위치가 저장·재열기 과정에서 달라지는 원인을 원 PR이 바로잡았습니다. 통합 검토에서는 야간방호일지에 표를 두 번 넣을 때 마지막 행의 빈 테두리가 사라지는 경우와 ‘채움 17’의 편집 직후 높이가 달라지는 경우까지 보완했습니다.

[#11159 반영 뒤 확인](https://github.com/edwardkim/rhwp/issues/11139#issuecomment-8211187366)에서 남은 두 문서를 나눠 검토했습니다. 야간방호일지는 첫 문단에 2행 2열 표 하나를 넣는 경우와 셋째 문단에 같은 표를 더 넣는 경우를 구분합니다. 1쪽 ‘문서번호’와 2쪽 ‘붙임’의 중심, 마지막 행 글자의 중복·누락, 다음 쪽에 이어지는 두 칸의 테두리가 각각 확인 대상입니다. 다른 원본에서는 ‘채움 03’만 보면 드러나지 않는 오차를 ‘채움 17’까지 추적합니다.

## 통합 보정과 이유

관련 조정 커밋 · [`59c84171c8`](https://github.com/edwardkim/rhwp/commit/59c84171c83c1bd8daf59b67566db8374de33083) · [`bca07839f0`](https://github.com/edwardkim/rhwp/commit/bca07839f033a21d862f236caf15f752a297a54f) · [`b12004b3cb`](https://github.com/edwardkim/rhwp/commit/b12004b3cbbeb83d65af6c0225e48e3c6b4c4131)

`59c84171c8`에서는 저장된 둘째 줄이 첫 줄보다 위로 되감길 때 앞 표의 높이가 빠지지 않도록 했습니다. 반대로 현재 단에 앞 문단의 자리차지 표나 그 조각이 없으면 저장된 줄 사이의 거리를 표 때문에 비운 높이로 더하지 않습니다. [삽입과 쪽 경계 분석](../assets/open_20261231/10963-analysis.md)

`bca07839f0`에서는 HWPX의 한 단 본문에 문단을 나누지 않고 표를 넣은 뒤, 예전 글자 높이가 남은 연속 단일 줄만 다시 잽니다. 단·쪽 나눔이나 유효한 저장 줄 등 다른 조건을 만나면 멈춥니다. [‘채움 17’의 누적 오차](../assets/open_20261231/11139-analysis.md)

`b12004b3cb`에서는 앞 표를 비킨 줄의 시작이 표 바깥 아래끝과 일치하고 마지막 행의 글이 1쪽에 모두 들어갈 때 남은 높이와 테두리만 2쪽으로 넘깁니다. 저장 시 행 안의 분할 위치를 보존하고 아래 여백은 한 번만 반영합니다. [표의 마지막 행과 저장 높이](../assets/open_20261231/print-and-fragment-analysis.md)

[회귀 검사](../../../tests/cases/issue_11139_reopened_line_positions.rs)는 편집 직후와 저장·재열기에서 문단 위치와 표 조각을 확인합니다. 검토 입력에 야간방호일지의 두 형식 1회·2회 삽입본 및 2회 삽입 뒤 새로 저장한 두 파일과 ‘채움 17’ 편집본을 넣었습니다. 제출 2쪽의 한컴 2024 대조와 추가 편집본의 한컴 2020 대조를 분리합니다.

## 검증 입력과 결과

[통합 검증과 재사용 범위](../assets/open_20261231/README.md) · [쪽별 결과](../assets/open_20261231/pages.tsv) · [원 PR 동일 조건 대조](../assets/open_20261231/originals.tsv) · [확대 판독 자료](../assets/open_20261231/details.tsv)

관련 보정 커밋은 [`bca07839f0`](https://github.com/edwardkim/rhwp/commit/bca07839f033a21d862f236caf15f752a297a54f) · [`b12004b3cb`](https://github.com/edwardkim/rhwp/commit/b12004b3cbbeb83d65af6c0225e48e3c6b4c4131) · [`df34c6b4b1`](https://github.com/edwardkim/rhwp/commit/df34c6b4b1a57072efc62323d2939720e2fe94b7) · [`3dfa49f3b0`](https://github.com/edwardkim/rhwp/commit/3dfa49f3b0fd3d026aa7dc3a637f7497cc794dac)입니다.

표 1회와 2회 삽입을 구분했습니다. [저장·재열기](../assets/open_20261231/edits.tsv)에서 HWP와 HWPX 모두 2쪽을 유지합니다. 두 번 삽입한 뒤 붙임의 중심은 148.25px입니다. #11211·#11222의 별도 사례는 종료하지 않습니다.

### 전쪽 실루엣 비교

2px 이웃 raw 실루엣 일치율을 소수 둘째 자리까지 비교했다. 변화는 후보에서 같은 문서·출력 경로·쪽의 비교값을 뺀 값이다. 개선·동일·하락은 대조 가능한 쪽만 센다. 누락이 있는 전쪽 최저와 미달 수는 ‘미확인’으로 적고 확인 쪽수와 전체 쪽수를 병기했다.

| 구분 | 경로 | 문서 | 쪽 | 기준 최저 | 원 PR 최저 | 후보 최저 | 기준 대비 개선 / 동일 / 하락 | 원 PR 대비 개선 / 동일 / 하락 | 후보 98% 미만 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 원 PR | Native | 1 | 2 | 94.63% | 99.95% | 100.00% | 1 / 1 / 0 | 1 / 1 / 0 | 0 |
| 원 PR | WASM | 1 | 2 | 94.55% | 99.69% | 100.00% | 1 / 1 / 0 | 1 / 1 / 0 | 0 |

<details>
<summary>문서별 최저와 비교 가능한 쪽의 변화</summary>

| 구분 | 경로 | 입력 | 쪽 | 기준 최저 | 원 PR 최저 | 후보 최저 | 기준 대비 개선 / 동일 / 하락 | 원 PR 대비 개선 / 동일 / 하락 | 후보 98% 미만 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 원 PR | Native | reopened-line-positions | 2 | 94.63% | 99.95% | 100.00% | 1 / 1 / 0 | 1 / 1 / 0 | 0 |
| 원 PR | WASM | reopened-line-positions | 2 | 94.55% | 99.69% | 100.00% | 1 / 1 / 0 | 1 / 1 / 0 | 0 |

</details>


### 추가 대조 입력 · 7쌍 14쪽

`d726da6ad8`에서 저장소에 추가한 검증 자료는 HWP 10개, HWPX 17개, PDF 28개로 총 55개 파일, 2,573,563바이트입니다. 기존 #8960의 HWPX 한 개를 합쳐 28쌍, 인쇄본 86쪽입니다. 26쌍은 MCP 인쇄 영수증과 입력·PDF 해시, 출력 엔진과 모드를 대조했습니다. #10922의 두 쌍은 기여자의 인쇄 기록과 해시를 사용했습니다. `9d746173fd`는 테스트 코드만 변경해 아래 입력과 인쇄본을 유지합니다. 기존 제출표와 겹친 쪽은 다시 더하지 않습니다. 28개 PDF 중 한글 2020 출력 27개와 한글 2024 출력 1개는 모두 Hancom PDF 1.3.0.550입니다.

<details>
<summary>이 PR에 해당하는 입력과 인쇄본의 출처</summary>

`Hwp 2020 11.0.0.9172` · Hancom PDF 1.3.0.550 · PDF 1.4 · MCP `hancom2020_pdf_driver_one_up` · `print_method=0`

| 구분 | 입력 | 대응 PDF | 쪽수 |
| --- | --- | --- | --- |
| 표 1회 삽입 이전 저장본 | [`11139-1-Hwp.hwp`](https://github.com/edwardkim/rhwp/blob/d726da6ad8c780cd4dc954d932379546e9041f8c/tests/fixtures/issue11139/11139-1-Hwp.hwp) | [`11139-1-Hwp-2020.pdf`](https://github.com/edwardkim/rhwp/blob/d726da6ad8c780cd4dc954d932379546e9041f8c/pdf/issue11139/11139-1-Hwp-2020.pdf) | 2 |
| 표 1회 삽입 이전 저장본 | [`11139-1-Hwpx.hwpx`](https://github.com/edwardkim/rhwp/blob/d726da6ad8c780cd4dc954d932379546e9041f8c/tests/fixtures/issue11139/11139-1-Hwpx.hwpx) | [`11139-1-Hwpx-2020.pdf`](https://github.com/edwardkim/rhwp/blob/d726da6ad8c780cd4dc954d932379546e9041f8c/pdf/issue11139/11139-1-Hwpx-2020.pdf) | 2 |
| 표 2회 삽입 새 저장본 | [`11139-2-Hwp-reedited.hwp`](https://github.com/edwardkim/rhwp/blob/d726da6ad8c780cd4dc954d932379546e9041f8c/tests/fixtures/issue11139/11139-2-Hwp-reedited.hwp) | [`11139-2-Hwp-reedited-2020.pdf`](https://github.com/edwardkim/rhwp/blob/d726da6ad8c780cd4dc954d932379546e9041f8c/pdf/issue11139/11139-2-Hwp-reedited-2020.pdf) | 2 |
| 표 2회 삽입 이전 저장본 | [`11139-2-Hwp.hwp`](https://github.com/edwardkim/rhwp/blob/d726da6ad8c780cd4dc954d932379546e9041f8c/tests/fixtures/issue11139/11139-2-Hwp.hwp) | [`11139-2-Hwp-2020.pdf`](https://github.com/edwardkim/rhwp/blob/d726da6ad8c780cd4dc954d932379546e9041f8c/pdf/issue11139/11139-2-Hwp-2020.pdf) | 2 |
| 표 2회 삽입 새 저장본 | [`11139-2-Hwpx-reedited.hwpx`](https://github.com/edwardkim/rhwp/blob/d726da6ad8c780cd4dc954d932379546e9041f8c/tests/fixtures/issue11139/11139-2-Hwpx-reedited.hwpx) | [`11139-2-Hwpx-reedited-2020.pdf`](https://github.com/edwardkim/rhwp/blob/d726da6ad8c780cd4dc954d932379546e9041f8c/pdf/issue11139/11139-2-Hwpx-reedited-2020.pdf) | 2 |
| 표 2회 삽입 이전 저장본 | [`11139-2-Hwpx.hwpx`](https://github.com/edwardkim/rhwp/blob/d726da6ad8c780cd4dc954d932379546e9041f8c/tests/fixtures/issue11139/11139-2-Hwpx.hwpx) | [`11139-2-Hwpx-2020.pdf`](https://github.com/edwardkim/rhwp/blob/d726da6ad8c780cd4dc954d932379546e9041f8c/pdf/issue11139/11139-2-Hwpx-2020.pdf) | 2 |
| 문단 0과 2에 2행 2열 표 삽입 | [`issue3751-double-block.hwpx`](https://github.com/edwardkim/rhwp/blob/d726da6ad8c780cd4dc954d932379546e9041f8c/tests/fixtures/issue3751/issue3751-double-block.hwpx) | [`issue3751-double-block-2020.pdf`](https://github.com/edwardkim/rhwp/blob/d726da6ad8c780cd4dc954d932379546e9041f8c/pdf/issue3751/issue3751-double-block-2020.pdf) | 2 |

| 편집 전 원본 | SHA-256 |
| --- | --- |
| [`36374873_night_guard_log.hwpx`](https://github.com/edwardkim/rhwp/blob/d726da6ad8c780cd4dc954d932379546e9041f8c/samples/issue4599/36374873_night_guard_log.hwpx) | `932152d5f97ef07dcf5f5a4890b123cf31b7073ac80dafadacfa4edb1e01dc86` |
| [`vpos_reset_midparagraph_fit.hwpx`](https://github.com/edwardkim/rhwp/blob/d726da6ad8c780cd4dc954d932379546e9041f8c/samples/issue3751/vpos_reset_midparagraph_fit.hwpx) | `7005846cca1e651e028c9882d4aa330c7173f3ed09ffdfe078ac3ffbf4de5809` |

</details>

### 출력 대조 조건

쪽수가 다른 자료는 기준 대비 증감에서 제외하고 후보와 인쇄본을 직접 대조합니다. 기여자의 원 제출값과 같은 조건으로 다시 실행한 원 PR의 값은 나눠 기록합니다.

Native Skia와 새로 빌드한 WASM Canvas2D는 입력·인쇄본·글꼴·도구 및 실제 렌더러를 고정해 전쪽을 대조합니다. 사용한 한컴 2020·2024 데스크톱 Hancom PDF Print의 제품·빌드·인쇄 기록을 대응시켰습니다. 2022 호환 조판 옵션은 PDF 출력 버전과 무관합니다. 초기 WASM에는 이전 차트 라이브러리가 섞여 최종 증거에서 제외합니다.

<details>
<summary>원 제출표 1종 · 경로당 2쪽</summary>

원 제출 TSV에 있는 최저 표시값과 해당 쪽입니다. 같은 최저값이 여러 번 나오면 처음 나온 쪽을 적었습니다. 새 통합 후보의 점수는 별도입니다.

| 문서 | 쪽수 | 제출 Native 최저 | 제출 WASM 최저 |
| --- | --- | --- | --- |
| reopened-line-positions | 2 | [99.95% · 1쪽](https://github.com/turbobit/rhwp/blob/1efe5f547275a7edc82e5d074a0aaa42b7e623ff/mydocs/pr/assets/reopened-line-positions/reopened-line-positions-native-silhouette.tsv) | [99.69% · 1쪽](https://github.com/turbobit/rhwp/blob/1efe5f547275a7edc82e5d074a0aaa42b7e623ff/mydocs/pr/assets/reopened-line-positions/reopened-line-positions-wasm-silhouette.tsv) |

</details>

<details>
<summary>대조 입력과 인쇄본 18개 파일 · SHA-256 및 검토 커밋 대조</summary>

측정 목록의 SHA-256 및 Git 객체를 대조했습니다. ‘포함’은 해당 파일과 검토 커밋의 Git 객체가 같다는 뜻입니다. 출력 결과는 별도입니다.

| 대상 | 저장소 경로 | SHA-256 | 검토 커밋 |
| --- | --- | --- | --- |
| reopened-line-positions | [`samples/reopened-line-positions/reopened-line-positions.hwp`](../../../samples/reopened-line-positions/reopened-line-positions.hwp) | `f0f05e55b106708cd1421c1057f49f822c50643befb4af32ab484a7f35b9625d` | 포함 |
| reopened-line-positions | [`pdf/reopened-line-positions/reopened-line-positions-2024.pdf`](../../../pdf/reopened-line-positions/reopened-line-positions-2024.pdf) | `a42b4ca75c5c0cafe32b4cb074128e0643ef2f710a7b0e865e90b1df5083dc41` | 포함 |
| 부록 11139-1-Hwp | [`tests/fixtures/issue11139/11139-1-Hwp.hwp`](../../../tests/fixtures/issue11139/11139-1-Hwp.hwp) | `7638d9733f050156f7d8ee950ab25ade85ca83acd46d220c49794236ab62c53c` | 포함 |
| 부록 11139-1-Hwp-2020 | [`pdf/issue11139/11139-1-Hwp-2020.pdf`](../../../pdf/issue11139/11139-1-Hwp-2020.pdf) | `ebf95f57fe8f6640c2479771127cd78ee92374daff795787b4d620e21a84e201` | 포함 |
| 부록 11139-1-Hwpx | [`tests/fixtures/issue11139/11139-1-Hwpx.hwpx`](../../../tests/fixtures/issue11139/11139-1-Hwpx.hwpx) | `a00be143cdfc895e21a8f82ae8f745c21b40fde544a80b6a42084655ad53cb50` | 포함 |
| 부록 11139-1-Hwpx-2020 | [`pdf/issue11139/11139-1-Hwpx-2020.pdf`](../../../pdf/issue11139/11139-1-Hwpx-2020.pdf) | `29c06e46691401f4ef8e24600e6ce825da9009e42030f57ad511767bde32b9cc` | 포함 |
| 부록 11139-2-Hwp | [`tests/fixtures/issue11139/11139-2-Hwp.hwp`](../../../tests/fixtures/issue11139/11139-2-Hwp.hwp) | `887c6d205d3d9993825e081b73b0280c31a0162682c9d7299a5c3a82e3e9d74e` | 포함 |
| 부록 11139-2-Hwp-2020 | [`pdf/issue11139/11139-2-Hwp-2020.pdf`](../../../pdf/issue11139/11139-2-Hwp-2020.pdf) | `4c490e1c7c5da73f0c5de5e7868099304d705afad531c1c41acc627ae8352b3e` | 포함 |
| 부록 11139-2-Hwp-reedited | [`tests/fixtures/issue11139/11139-2-Hwp-reedited.hwp`](../../../tests/fixtures/issue11139/11139-2-Hwp-reedited.hwp) | `d2f08b7ae844f8a53115e4cab3bad549cecdc80d778e05cbd3d683a93aed6e70` | 포함 |
| 부록 11139-2-Hwp-reedited-2020 | [`pdf/issue11139/11139-2-Hwp-reedited-2020.pdf`](../../../pdf/issue11139/11139-2-Hwp-reedited-2020.pdf) | `503764b1cb4f9e673c1ba605d01b7a6810fe0207a0e79f60bea624ddcf012777` | 포함 |
| 부록 11139-2-Hwpx | [`tests/fixtures/issue11139/11139-2-Hwpx.hwpx`](../../../tests/fixtures/issue11139/11139-2-Hwpx.hwpx) | `19a93143351d46c9d547ad61b4f539f22c918e0e0960670f4bd32c4befe69e10` | 포함 |
| 부록 11139-2-Hwpx-2020 | [`pdf/issue11139/11139-2-Hwpx-2020.pdf`](../../../pdf/issue11139/11139-2-Hwpx-2020.pdf) | `3202213378233a4cd8880f72feff24ef6c8c4e85e5af771c0d631a9c4869712a` | 포함 |
| 부록 11139-2-Hwpx-reedited | [`tests/fixtures/issue11139/11139-2-Hwpx-reedited.hwpx`](../../../tests/fixtures/issue11139/11139-2-Hwpx-reedited.hwpx) | `9998ac379696b5a7f9f8110ed27b5ba5d1b4878c5fdd3a31fdb3fc4a875cbca8` | 포함 |
| 부록 11139-2-Hwpx-reedited-2020 | [`pdf/issue11139/11139-2-Hwpx-reedited-2020.pdf`](../../../pdf/issue11139/11139-2-Hwpx-reedited-2020.pdf) | `6ec94e1e0c18e278ce5e60083bb48d0b15105ea1dada5e743dcc3f0aed594765` | 포함 |
| 부록 issue3751-double-block | [`tests/fixtures/issue3751/issue3751-double-block.hwpx`](../../../tests/fixtures/issue3751/issue3751-double-block.hwpx) | `af90bca50d9d72a493a0c9fcc12f5d99500d39ab09c11d8c2a134e8d2d1babd5` | 포함 |
| 부록 issue3751-double-block-2020 | [`pdf/issue3751/issue3751-double-block-2020.pdf`](../../../pdf/issue3751/issue3751-double-block-2020.pdf) | `2d98cfdd9ada783a492191ea14a87c8a9cf4aa7984bbb32fb07f1b26ae334df5` | 포함 |
| 편집 전 원본 | [`samples/issue3751/vpos_reset_midparagraph_fit.hwpx`](../../../samples/issue3751/vpos_reset_midparagraph_fit.hwpx) | `7005846cca1e651e028c9882d4aa330c7173f3ed09ffdfe078ac3ffbf4de5809` | 포함 |
| 편집 전 원본 | [`samples/issue4599/36374873_night_guard_log.hwpx`](../../../samples/issue4599/36374873_night_guard_log.hwpx) | `932152d5f97ef07dcf5f5a4890b123cf31b7073ac80dafadacfa4edb1e01dc86` | 포함 |

</details>


## 조판 원칙 준수 검토

| 검토 항목 | 검토 후보에서 검토 근거 | 판정 |
|---|---|---|
| 제출 전 로컬 검증과 PR 상태 | 원 PR 상태·고정 SHA, 로컬 명령·환경·종료 코드 | 충족 |
| 기존 이슈·해결 PR의 선행 분석 | #11139·#3751과 별도 #11211·#11222 | 충족 |
| 구현 근거와 일반성 | 저장 줄 위치가 되감기는 문단과 정상 문단 | 충족 |
| 측정·배치 일관성 | 편집 직후와 재열기 후 표 시작점·꼬리 높이 | 충족 |
| 리베이스 반영 PR의 기능 보존 | 새 기준판과 후보의 기능·출력 및 반영 PR별 영향 | 충족 |
| 최종 출력 소비 계약 | HWP·HWPX 저장 및 재열기 결과 | 충족 |
| 분할·이어받기 계약 | 야간방호일지 마지막 행·2쪽 빈 두 칸 | 충족 |
| 줄 소속과 점유 높이 | 붙임의 소속과 채움 17 기준선 | 충족 |
| 사례와 증거의 독립성 | 1회·2회 삽입본과 2020·2024 인쇄 조건 구분 | 충족 |
| 기준값 변경 | baseline·golden·허용치 diff 또는 변경 없음 | 충족 |
| 회귀 추가·변경의 선행 조건 | 검사 추가 전 양 경로 측정과 판독, 수정 전 실패·수정 후 통과 | 충족 |
| 90% 통과 후 확대 판독 | 표 상단·마지막 행·이어지는 두 칸·붙임 | 충족 |
| 주장과 검증 범위 | 원 주장별 직접 근거, 남은 차이와 제외 범위 | 충족 |

## 시각 증적과 남은 차이

| 문서 | 경로 | 쪽 | 후보 | 대조 |
|---|---|---:|---:|---|
| reopened-line-positions | native | 1 | 100.00% | [나란히](../assets/open_20261231/11229/reopened-line-positions-native-001-review.png) · [겹침](../assets/open_20261231/11229/reopened-line-positions-native-001-overlay.png) |
| reopened-line-positions | native | 2 | 100.00% | [나란히](../assets/open_20261231/11229/reopened-line-positions-native-002-review.png) · [겹침](../assets/open_20261231/11229/reopened-line-positions-native-002-overlay.png) |
| reopened-line-positions | wasm | 1 | 100.00% | [나란히](../assets/open_20261231/11229/reopened-line-positions-wasm-001-review.png) · [겹침](../assets/open_20261231/11229/reopened-line-positions-wasm-001-overlay.png) |
| reopened-line-positions | wasm | 2 | 100.00% | [나란히](../assets/open_20261231/11229/reopened-line-positions-wasm-002-review.png) · [겹침](../assets/open_20261231/11229/reopened-line-positions-wasm-002-overlay.png) |

### 검토한 항목과 판정 기준

- 첫 문단만 편집한 경우와 셋째 문단에 한 번 더 넣은 경우를 따로 봅니다. 1쪽의 표 및 ‘문서번호’, ‘특이사항’의 중복·누락, 2쪽 위의 빈 두 칸과 ‘붙임’ 순서를 대조합니다. 96dpi 인쇄본에서 ‘붙임’ 중심은 1회 약 103.28px, 2회 약 148.03px입니다. 표를 두 번 추가한 경우 ‘붙임’의 쪽 소속과 148.03px 대비 1px 미만의 차이를 함께 검사합니다. 한 번 삽입한 대조군은 ‘문서번호’와 ‘붙임’의 중심을 335.19px와 103.28px로 다시 확인했으며 기존 1px 미만 허용치를 유지했습니다.
- HWP·HWPX의 기존 저장본, 새 저장본, 두 번째 편집본에서 여백이 한 번만 적용되는지 확인합니다. ‘채움 17’은 원 문단 소속과 앞줄의 누적 높이를 함께 확인합니다.

- PDFium 96dpi, 2px 이웃 raw 실루엣의 두 자리 표시값을 기준으로 쪽별·경로별 98.00% 이상을 확인합니다. 원 PR보다 낮은 쪽은 차이의 크기와 관계없이 전후 값·원인·보정 내역과 다시 측정한 근거를 남깁니다. devel보다 2%p 넘게 하락한 쪽도 별도 표시합니다.

- 통합 담당자가 [정본 보호 기준](../../manual/verification/visual_verification_governance.md)과 후보를 쪽·경로별로 비교하고 미확인 입력과 하락 여부를 기록합니다. 점수와 별개로 실제 누락이나 잘못된 배치가 남았는지 확인합니다.

## Merge 후 contributor PR comment 계획

병합하면 검토한 원 head에 한국어 존댓말로 정식 COMMENT 리뷰를 남깁니다. 통합 PR, 병합 SHA와 CI URL, 보정 사유와 검사 결과, Visual Sweep 표와 병합 SHA로 고정한 이미지 및 남은 차이를 연결합니다. 게시 후 API로 본문과 표시 상태를 확인하고 개인·팀 리뷰 요청과 원 PR 상태를 정리합니다. 연결 이슈는 각각의 해결 근거를 확인한 뒤 결과를 남깁니다.

> 표 위와 아래로 나뉜 두 줄의 위치를 보존해 주시고, 남은 사례도 문서별로 적어 주셔서 감사합니다. 두 번 삽입한 야간방호일지는 마지막 행의 글이 첫 쪽에 모두 들어가도 두 칸의 빈 테두리는 다음 쪽에 이어져야 했습니다. 이 분할 위치를 저장하도록 하고, ‘채움 17’까지 예전 줄 높이가 누적되던 편집 경로도 보완했습니다. #11211과 #11222의 다른 재현 조건은 구분해 두었습니다.

위 표의 문서, 경로, 쪽 및 수치와 일치하는 이미지 쌍을 병합 커밋에 고정해 연결합니다. 대표 비교는 reopened-line-positions 1쪽, reopened-line-positions 2쪽입니다.
