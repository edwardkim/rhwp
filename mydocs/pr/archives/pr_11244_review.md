# PR #11244 리뷰 — 자리차지 표가 든 문단에서 아래 간격을 반영하는 위치

## 최종 판정

**메인터너 보정 후 수용 가능 — #11197 해결 범위의 로컬 검증 완료.** 표 아래로 밀린 빈 줄과 뒤 문단의 간격을 확인하고 원 작성자의 추가 커밋을 반영했습니다.

통합 PR의 원격 CI와 병합 결과는 별도로 기록합니다.

## 접수 정보

| 항목 | 기록 |
| --- | --- |
| 원 PR·작성자·대상 | [#11244](https://github.com/edwardkim/rhwp/pull/11244) · @turbobit · devel · 일반 PR |
| 검토 head의 원 PR 규모 | 4커밋 · 변경 파일 25개 · +107 / −9줄 |
| 원격 기록 | 2027-01-01 12:48 KST · OPEN · MERGEABLE · 리뷰어 @jangster77 |
| 원 PR의 당시 검사 | 추가 커밋 후 성공 32건, 건너뜀 9건, 중립 1건. CI Impact Policy 성공 |
| 공통 조상 → 검토 head | [`edf99d4958`](https://github.com/edwardkim/rhwp/commit/edf99d495816490330344e90a1c3076bffb9af44) → [`5b85d22fdb`](https://github.com/edwardkim/rhwp/commit/5b85d22fdb1e602d3855e71fb79322b8874ae3e7) |
| 누적 체리픽 직후 | 11건 중 8번째 · [`2ea19c4988`](https://github.com/edwardkim/rhwp/commit/2ea19c4988c523e197d9f2e9a066737213b91545) |
| 비교 기준 devel | [`43babb2e50`](https://github.com/edwardkim/rhwp/commit/43babb2e501b1eccf084cdfd49b014925fb36baa) |
| 제품 보정 → 회귀·입력 추가 | [`a41f53562a`](https://github.com/edwardkim/rhwp/commit/a41f53562a7feb8d7c42f528d42a88f3d1be908f) → [`d726da6ad8`](https://github.com/edwardkim/rhwp/commit/d726da6ad8c780cd4dc954d932379546e9041f8c) |
| 통합 검증 대상 | [`433d1be0f7`](https://github.com/edwardkim/rhwp/commit/433d1be0f729e59726faaa54cb5aa686b4f6418a) · 회귀 [`93681000e5`](https://github.com/edwardkim/rhwp/commit/93681000e53e1a7d37466c907396353ed6e7bb0f) · Native 수식 [`cafec37dfc`](https://github.com/edwardkim/rhwp/commit/cafec37dfcc13e31e1951c28c0c5687dfd09f0fc) |
| 관련 이슈 | 통합 PR에서 종료 · [#11197](https://github.com/edwardkim/rhwp/issues/11197) |

## 변경과 검토 범위

[원 작성자의 후속 설명](https://github.com/edwardkim/rhwp/pull/11244#issuecomment-8272250328)을 확인하고 [`5b85d22fdb`](https://github.com/edwardkim/rhwp/commit/5b85d22fdb1e602d3855e71fb79322b8874ae3e7)을 [`cb2af54e41`](https://github.com/edwardkim/rhwp/commit/cb2af54e4179cf102de4fe9af94dcf92f838470f)로 반영했습니다. 이 커밋이 앞서 통합 중 보완한 조건을 포함해, 표 아래로 내려간 줄의 문단 아래 간격 계산은 원 작성자의 연산 순서를 따랐습니다. 수정 전후의 제출표와 그림은 앞선 원 PR 검토 시점과 같습니다.

빈 문단에서는 표 아래에 같은 간격을 두 번 더하고, 본문이 있는 문단에서는 재열기 때 쪽 나눔에 간격이 빠지는 두 원인을 구분한 변경입니다. 들여쓴 빈 줄이 표 아래로 내려가는 경우에는 그 줄의 문단 간격이 남아야 해서 적용 조건을 보완했습니다.

빈 줄이 표 옆에 들어가면 표 아래끝과 ‘빈 줄 아래끝에 문단 아래 간격을 더한 위치’ 중 더 아래에서 다음 문단을 시작합니다. 본문이 있으면 쪽 나눔과 그리기에 같은 간격을 반영합니다. [#11197 회귀 검사](../../../tests/cases/issue_11197_spacing_after_table_host.rs)는 4행 빈 줄 3가지, 1행 빈 줄 2가지, 4행 본문 2가지를 구분합니다. 각 조건에서 편집 직후와 HWP·HWPX 재열기 후의 ‘우편사업의 환경’ 줄 위끝을 대조합니다.

## 통합 보정과 이유

관련 조정 커밋 · [`59c84171c8`](https://github.com/edwardkim/rhwp/commit/59c84171c83c1bd8daf59b67566db8374de33083)

초기 통합 후보에서 [#11201](https://github.com/edwardkim/rhwp/issues/11201)의 일곱 번째 사례는 다음 문단이 2쪽 276.7px에 놓여 한글 2024의 283.2px보다 6.5px 위에 있었습니다. `59c84171c8`은 빈 문단에서 첫 줄 들여쓰기가 양수이고 계산 결과 실제로 표 아래에 줄이 남을 때만 그 줄에 붙은 간격을 유지합니다. 왼쪽 여백만 있거나 빈 줄이 표 옆에 들어가면 표 바깥에 간격을 한 번 더 붙이지 않습니다. [들여쓰기 재현과 적용 범위](../assets/open_20261231/10963-analysis.md)

회귀·입력 커밋은 7조건의 HWP·HWPX 저장본과 대응하는 한컴 2020 인쇄본 각 14개를 포함합니다. 원본·한컴 2024의 판독 위치와 추가 인쇄본 14쌍의 결과를 구분합니다. 새로 입력한 편집과 이들 저장본의 재열기는 독립적으로 확인합니다.

## 검증 입력과 결과

[통합 검증과 재사용 범위](../assets/open_20261231/README.md) · [쪽별 결과](../assets/open_20261231/pages.tsv) · [원 PR 동일 조건 대조](../assets/open_20261231/originals.tsv) · [확대 판독 자료](../assets/open_20261231/details.tsv)

관련 보정 커밋은 [`59c84171c8`](https://github.com/edwardkim/rhwp/commit/59c84171c83c1bd8daf59b67566db8374de33083) · [`cb2af54e41`](https://github.com/edwardkim/rhwp/commit/cb2af54e4179cf102de4fe9af94dcf92f838470f)입니다.

두 경로에서 원본 2쪽 모두 100.00%입니다. 편집 뒤 저장본은 [추가 대조표](../assets/open_20261231/edits.tsv)로 구분했습니다. 빈 줄의 소속과 간격을 보존하는 추가 커밋까지 포함했습니다.

### 전쪽 실루엣 비교

2px 이웃 raw 실루엣 일치율을 소수 둘째 자리까지 비교했다. 변화는 후보에서 같은 문서·출력 경로·쪽의 비교값을 뺀 값이다. 개선·동일·하락은 대조 가능한 쪽만 센다. 누락이 있는 전쪽 최저와 미달 수는 ‘미확인’으로 적고 확인 쪽수와 전체 쪽수를 병기했다.

| 구분 | 경로 | 문서 | 쪽 | 기준 최저 | 원 PR 최저 | 후보 최저 | 기준 대비 개선 / 동일 / 하락 | 원 PR 대비 개선 / 동일 / 하락 | 후보 98% 미만 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 원 PR | Native | 1 | 2 | 10.04% | 100.00% | 100.00% | 2 / 0 / 0 | 0 / 2 / 0 | 0 |
| 원 PR | WASM | 1 | 2 | 10.06% | 100.00% | 100.00% | 2 / 0 / 0 | 0 / 2 / 0 | 0 |

<details>
<summary>문서별 최저와 비교 가능한 쪽의 변화</summary>

| 구분 | 경로 | 입력 | 쪽 | 기준 최저 | 원 PR 최저 | 후보 최저 | 기준 대비 개선 / 동일 / 하락 | 원 PR 대비 개선 / 동일 / 하락 | 후보 98% 미만 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 원 PR | Native | spacing-after-table-host | 2 | 10.04% | 100.00% | 100.00% | 2 / 0 / 0 | 0 / 2 / 0 | 0 |
| 원 PR | WASM | spacing-after-table-host | 2 | 10.06% | 100.00% | 100.00% | 2 / 0 / 0 | 0 / 2 / 0 | 0 |

</details>


### 추가 대조 입력 · 14쌍 28쪽

`d726da6ad8`에서 저장소에 추가한 검증 자료는 HWP 10개, HWPX 17개, PDF 28개로 총 55개 파일, 2,573,563바이트입니다. 기존 #8960의 HWPX 한 개를 합쳐 28쌍, 인쇄본 86쪽입니다. 26쌍은 MCP 인쇄 영수증과 입력·PDF 해시, 출력 엔진과 모드를 대조했습니다. #10922의 두 쌍은 기여자의 인쇄 기록과 해시를 사용했습니다. `9d746173fd`는 테스트 코드만 변경해 아래 입력과 인쇄본을 유지합니다. 기존 제출표와 겹친 쪽은 다시 더하지 않습니다. 28개 PDF 중 한글 2020 출력 27개와 한글 2024 출력 1개는 모두 Hancom PDF 1.3.0.550입니다. 14개 저장본은 7조건 × 2형식입니다. 편집 직후까지 포함한 위치 관찰 21건과 구분합니다.

<details>
<summary>이 PR에 해당하는 입력과 인쇄본의 출처</summary>

`Hwp 2020 11.0.0.9172` · Hancom PDF 1.3.0.550 · PDF 1.4 · MCP `hancom2020_pdf_driver_one_up` · `print_method=0`

| 구분 | 입력 | 대응 PDF | 쪽수 |
| --- | --- | --- | --- |
| 표 삽입 후 행 수·본문 유무·문단 아래 간격 조합 | [`spacing-1-empty-10000-hwp.hwp`](https://github.com/edwardkim/rhwp/blob/d726da6ad8c780cd4dc954d932379546e9041f8c/tests/fixtures/issue11197/spacing-1-empty-10000-hwp.hwp) | [`spacing-1-empty-10000-hwp-2020.pdf`](https://github.com/edwardkim/rhwp/blob/d726da6ad8c780cd4dc954d932379546e9041f8c/pdf/issue11197/spacing-1-empty-10000-hwp-2020.pdf) | 2 |
| 표 삽입 후 행 수·본문 유무·문단 아래 간격 조합 | [`spacing-1-empty-10000-hwpx.hwpx`](https://github.com/edwardkim/rhwp/blob/d726da6ad8c780cd4dc954d932379546e9041f8c/tests/fixtures/issue11197/spacing-1-empty-10000-hwpx.hwpx) | [`spacing-1-empty-10000-hwpx-2020.pdf`](https://github.com/edwardkim/rhwp/blob/d726da6ad8c780cd4dc954d932379546e9041f8c/pdf/issue11197/spacing-1-empty-10000-hwpx-2020.pdf) | 2 |
| 표 삽입 후 행 수·본문 유무·문단 아래 간격 조합 | [`spacing-1-empty-5000-hwp.hwp`](https://github.com/edwardkim/rhwp/blob/d726da6ad8c780cd4dc954d932379546e9041f8c/tests/fixtures/issue11197/spacing-1-empty-5000-hwp.hwp) | [`spacing-1-empty-5000-hwp-2020.pdf`](https://github.com/edwardkim/rhwp/blob/d726da6ad8c780cd4dc954d932379546e9041f8c/pdf/issue11197/spacing-1-empty-5000-hwp-2020.pdf) | 2 |
| 표 삽입 후 행 수·본문 유무·문단 아래 간격 조합 | [`spacing-1-empty-5000-hwpx.hwpx`](https://github.com/edwardkim/rhwp/blob/d726da6ad8c780cd4dc954d932379546e9041f8c/tests/fixtures/issue11197/spacing-1-empty-5000-hwpx.hwpx) | [`spacing-1-empty-5000-hwpx-2020.pdf`](https://github.com/edwardkim/rhwp/blob/d726da6ad8c780cd4dc954d932379546e9041f8c/pdf/issue11197/spacing-1-empty-5000-hwpx-2020.pdf) | 2 |
| 표 삽입 후 행 수·본문 유무·문단 아래 간격 조합 | [`spacing-4-empty-0-hwp.hwp`](https://github.com/edwardkim/rhwp/blob/d726da6ad8c780cd4dc954d932379546e9041f8c/tests/fixtures/issue11197/spacing-4-empty-0-hwp.hwp) | [`spacing-4-empty-0-hwp-2020.pdf`](https://github.com/edwardkim/rhwp/blob/d726da6ad8c780cd4dc954d932379546e9041f8c/pdf/issue11197/spacing-4-empty-0-hwp-2020.pdf) | 2 |
| 표 삽입 후 행 수·본문 유무·문단 아래 간격 조합 | [`spacing-4-empty-0-hwpx.hwpx`](https://github.com/edwardkim/rhwp/blob/d726da6ad8c780cd4dc954d932379546e9041f8c/tests/fixtures/issue11197/spacing-4-empty-0-hwpx.hwpx) | [`spacing-4-empty-0-hwpx-2020.pdf`](https://github.com/edwardkim/rhwp/blob/d726da6ad8c780cd4dc954d932379546e9041f8c/pdf/issue11197/spacing-4-empty-0-hwpx-2020.pdf) | 2 |
| 표 삽입 후 행 수·본문 유무·문단 아래 간격 조합 | [`spacing-4-empty-10000-hwp.hwp`](https://github.com/edwardkim/rhwp/blob/d726da6ad8c780cd4dc954d932379546e9041f8c/tests/fixtures/issue11197/spacing-4-empty-10000-hwp.hwp) | [`spacing-4-empty-10000-hwp-2020.pdf`](https://github.com/edwardkim/rhwp/blob/d726da6ad8c780cd4dc954d932379546e9041f8c/pdf/issue11197/spacing-4-empty-10000-hwp-2020.pdf) | 2 |
| 표 삽입 후 행 수·본문 유무·문단 아래 간격 조합 | [`spacing-4-empty-10000-hwpx.hwpx`](https://github.com/edwardkim/rhwp/blob/d726da6ad8c780cd4dc954d932379546e9041f8c/tests/fixtures/issue11197/spacing-4-empty-10000-hwpx.hwpx) | [`spacing-4-empty-10000-hwpx-2020.pdf`](https://github.com/edwardkim/rhwp/blob/d726da6ad8c780cd4dc954d932379546e9041f8c/pdf/issue11197/spacing-4-empty-10000-hwpx-2020.pdf) | 2 |
| 표 삽입 후 행 수·본문 유무·문단 아래 간격 조합 | [`spacing-4-empty-30000-hwp.hwp`](https://github.com/edwardkim/rhwp/blob/d726da6ad8c780cd4dc954d932379546e9041f8c/tests/fixtures/issue11197/spacing-4-empty-30000-hwp.hwp) | [`spacing-4-empty-30000-hwp-2020.pdf`](https://github.com/edwardkim/rhwp/blob/d726da6ad8c780cd4dc954d932379546e9041f8c/pdf/issue11197/spacing-4-empty-30000-hwp-2020.pdf) | 2 |
| 표 삽입 후 행 수·본문 유무·문단 아래 간격 조합 | [`spacing-4-empty-30000-hwpx.hwpx`](https://github.com/edwardkim/rhwp/blob/d726da6ad8c780cd4dc954d932379546e9041f8c/tests/fixtures/issue11197/spacing-4-empty-30000-hwpx.hwpx) | [`spacing-4-empty-30000-hwpx-2020.pdf`](https://github.com/edwardkim/rhwp/blob/d726da6ad8c780cd4dc954d932379546e9041f8c/pdf/issue11197/spacing-4-empty-30000-hwpx-2020.pdf) | 2 |
| 표 삽입 후 행 수·본문 유무·문단 아래 간격 조합 | [`spacing-4-text-0-hwp.hwp`](https://github.com/edwardkim/rhwp/blob/d726da6ad8c780cd4dc954d932379546e9041f8c/tests/fixtures/issue11197/spacing-4-text-0-hwp.hwp) | [`spacing-4-text-0-hwp-2020.pdf`](https://github.com/edwardkim/rhwp/blob/d726da6ad8c780cd4dc954d932379546e9041f8c/pdf/issue11197/spacing-4-text-0-hwp-2020.pdf) | 2 |
| 표 삽입 후 행 수·본문 유무·문단 아래 간격 조합 | [`spacing-4-text-0-hwpx.hwpx`](https://github.com/edwardkim/rhwp/blob/d726da6ad8c780cd4dc954d932379546e9041f8c/tests/fixtures/issue11197/spacing-4-text-0-hwpx.hwpx) | [`spacing-4-text-0-hwpx-2020.pdf`](https://github.com/edwardkim/rhwp/blob/d726da6ad8c780cd4dc954d932379546e9041f8c/pdf/issue11197/spacing-4-text-0-hwpx-2020.pdf) | 2 |
| 표 삽입 후 행 수·본문 유무·문단 아래 간격 조합 | [`spacing-4-text-10000-hwp.hwp`](https://github.com/edwardkim/rhwp/blob/d726da6ad8c780cd4dc954d932379546e9041f8c/tests/fixtures/issue11197/spacing-4-text-10000-hwp.hwp) | [`spacing-4-text-10000-hwp-2020.pdf`](https://github.com/edwardkim/rhwp/blob/d726da6ad8c780cd4dc954d932379546e9041f8c/pdf/issue11197/spacing-4-text-10000-hwp-2020.pdf) | 2 |
| 표 삽입 후 행 수·본문 유무·문단 아래 간격 조합 | [`spacing-4-text-10000-hwpx.hwpx`](https://github.com/edwardkim/rhwp/blob/d726da6ad8c780cd4dc954d932379546e9041f8c/tests/fixtures/issue11197/spacing-4-text-10000-hwpx.hwpx) | [`spacing-4-text-10000-hwpx-2020.pdf`](https://github.com/edwardkim/rhwp/blob/d726da6ad8c780cd4dc954d932379546e9041f8c/pdf/issue11197/spacing-4-text-10000-hwpx-2020.pdf) | 2 |

| 편집 전 원본 | SHA-256 |
| --- | --- |
| [`issue2808_report_physical_ladder.hwp`](https://github.com/edwardkim/rhwp/blob/d726da6ad8c780cd4dc954d932379546e9041f8c/samples/issue2808_report_physical_ladder.hwp) | `0e6b0e67a21844aa60060287d5dc13256a3d8f1f6e7b4ed64ba745445d35d8e5` |

</details>

### 출력 대조 조건

쪽수가 다른 자료는 기준 대비 증감에서 제외하고 후보와 인쇄본을 직접 대조합니다. 기여자의 원 제출값과 같은 조건으로 다시 실행한 원 PR의 값은 나눠 기록합니다.

Native Skia와 새로 빌드한 WASM Canvas2D는 입력·인쇄본·글꼴·도구 및 실제 렌더러를 고정해 전쪽을 대조합니다. 사용한 한컴 2020·2024 데스크톱 Hancom PDF Print의 제품·빌드·인쇄 기록을 대응시켰습니다. 2022 호환 조판 옵션은 PDF 출력 버전과 무관합니다. 초기 WASM에는 이전 차트 라이브러리가 섞여 최종 증거에서 제외합니다.

<details>
<summary>원 제출표 1종 · 경로당 2쪽</summary>

원 제출 TSV에 있는 최저 표시값과 해당 쪽입니다. 같은 최저값이 여러 번 나오면 처음 나온 쪽을 적었습니다. 새 통합 후보의 점수는 별도입니다.

| 문서 | 쪽수 | 제출 Native 최저 | 제출 WASM 최저 |
| --- | --- | --- | --- |
| spacing-after-table-host | 2 | [100.00% · 1쪽](https://github.com/turbobit/rhwp/blob/5b85d22fdb1e602d3855e71fb79322b8874ae3e7/mydocs/pr/assets/spacing-after-table-host/spacing-after-table-host-native-silhouette.tsv) | [100.00% · 1쪽](https://github.com/turbobit/rhwp/blob/5b85d22fdb1e602d3855e71fb79322b8874ae3e7/mydocs/pr/assets/spacing-after-table-host/spacing-after-table-host-wasm-silhouette.tsv) |

</details>

<details>
<summary>대조 입력과 인쇄본 31개 파일 · SHA-256 및 검토 커밋 대조</summary>

측정 목록의 SHA-256 및 Git 객체를 대조했습니다. ‘포함’은 해당 파일과 검토 커밋의 Git 객체가 같다는 뜻입니다. 출력 결과는 별도입니다.

| 대상 | 저장소 경로 | SHA-256 | 검토 커밋 |
| --- | --- | --- | --- |
| spacing-after-table-host | [`samples/spacing-after-table-host/spacing-after-table-host.hwpx`](../../../samples/spacing-after-table-host/spacing-after-table-host.hwpx) | `b9283e140c2dd0e2bd2c00884ce6d2921f72aa9c1a2b2174a088ade50eb47303` | 포함 |
| spacing-after-table-host | [`pdf/spacing-after-table-host/spacing-after-table-host-2024.pdf`](../../../pdf/spacing-after-table-host/spacing-after-table-host-2024.pdf) | `410f055931e43719bb683a90f8a74b733415d0e86328f68e5ac8c79c346ee3bc` | 포함 |
| 부록 spacing-1-empty-10000-hwp | [`tests/fixtures/issue11197/spacing-1-empty-10000-hwp.hwp`](../../../tests/fixtures/issue11197/spacing-1-empty-10000-hwp.hwp) | `03d1f3fc7378704239a88d1eff0bb79fc7dd472276a574f825e58aa96a1b559c` | 포함 |
| 부록 spacing-1-empty-10000-hwp-2020 | [`pdf/issue11197/spacing-1-empty-10000-hwp-2020.pdf`](../../../pdf/issue11197/spacing-1-empty-10000-hwp-2020.pdf) | `2f2baeb2005fa8f1b3e8bfddb600f3fbd5f2c8d00cc70648500da4e48c68b366` | 포함 |
| 부록 spacing-1-empty-10000-hwpx | [`tests/fixtures/issue11197/spacing-1-empty-10000-hwpx.hwpx`](../../../tests/fixtures/issue11197/spacing-1-empty-10000-hwpx.hwpx) | `6dde51b7f223f1748f30b79d142fc943ea736463914861b454c7acb33b5ff6af` | 포함 |
| 부록 spacing-1-empty-10000-hwpx-2020 | [`pdf/issue11197/spacing-1-empty-10000-hwpx-2020.pdf`](../../../pdf/issue11197/spacing-1-empty-10000-hwpx-2020.pdf) | `ef06dcbae612dbfef835f3188b657dd96700f2dddfad21e9d96c457afd6b8296` | 포함 |
| 부록 spacing-1-empty-5000-hwp | [`tests/fixtures/issue11197/spacing-1-empty-5000-hwp.hwp`](../../../tests/fixtures/issue11197/spacing-1-empty-5000-hwp.hwp) | `ee47015e603fba2a1c144dca441b8dfeffa760e98d5b267797b63436ca3c65d2` | 포함 |
| 부록 spacing-1-empty-5000-hwp-2020 | [`pdf/issue11197/spacing-1-empty-5000-hwp-2020.pdf`](../../../pdf/issue11197/spacing-1-empty-5000-hwp-2020.pdf) | `8177ed65cf1a8c5b8995a9a11d4e60ab6f307f1c169f5924373cce81b13603a1` | 포함 |
| 부록 spacing-1-empty-5000-hwpx | [`tests/fixtures/issue11197/spacing-1-empty-5000-hwpx.hwpx`](../../../tests/fixtures/issue11197/spacing-1-empty-5000-hwpx.hwpx) | `2631f75ee04fa19b5945ef2389df54603a0613067f3925c303b999c4d7bafc3d` | 포함 |
| 부록 spacing-1-empty-5000-hwpx-2020 | [`pdf/issue11197/spacing-1-empty-5000-hwpx-2020.pdf`](../../../pdf/issue11197/spacing-1-empty-5000-hwpx-2020.pdf) | `f03c13d030ad4c2f813ade625de1ac29bc0f1e6c86d4c221e3256ab9662fc2a4` | 포함 |
| 부록 spacing-4-empty-0-hwp | [`tests/fixtures/issue11197/spacing-4-empty-0-hwp.hwp`](../../../tests/fixtures/issue11197/spacing-4-empty-0-hwp.hwp) | `ddefd68484c96fbbe54c9b733d0494ecdea62d2d497da1b4a45ba5347423a8a2` | 포함 |
| 부록 spacing-4-empty-0-hwp-2020 | [`pdf/issue11197/spacing-4-empty-0-hwp-2020.pdf`](../../../pdf/issue11197/spacing-4-empty-0-hwp-2020.pdf) | `228d41010c1b4b6b772a4119f56c1451d85adae14f1fb6072abcaf93cb177d49` | 포함 |
| 부록 spacing-4-empty-0-hwpx | [`tests/fixtures/issue11197/spacing-4-empty-0-hwpx.hwpx`](../../../tests/fixtures/issue11197/spacing-4-empty-0-hwpx.hwpx) | `52e6efcab1cec963cec4af3e9e6f1d8cb4fbebd09533388830e5e1cc1e45ee20` | 포함 |
| 부록 spacing-4-empty-0-hwpx-2020 | [`pdf/issue11197/spacing-4-empty-0-hwpx-2020.pdf`](../../../pdf/issue11197/spacing-4-empty-0-hwpx-2020.pdf) | `d889f39526302ad5aaf36088e9e282dc86657290f4df206bf3f9c69aed6121b4` | 포함 |
| 부록 spacing-4-empty-10000-hwp | [`tests/fixtures/issue11197/spacing-4-empty-10000-hwp.hwp`](../../../tests/fixtures/issue11197/spacing-4-empty-10000-hwp.hwp) | `ed9f3fdd806f1dac99b592d7c01b48f337fc6f223b66bc7bb233a25b8bae7adc` | 포함 |
| 부록 spacing-4-empty-10000-hwp-2020 | [`pdf/issue11197/spacing-4-empty-10000-hwp-2020.pdf`](../../../pdf/issue11197/spacing-4-empty-10000-hwp-2020.pdf) | `3501bedbaef11a1b8afc18da0d4875d0c0480891249651a6ac19ef9fa6900213` | 포함 |
| 부록 spacing-4-empty-10000-hwpx | [`tests/fixtures/issue11197/spacing-4-empty-10000-hwpx.hwpx`](../../../tests/fixtures/issue11197/spacing-4-empty-10000-hwpx.hwpx) | `6106e54f2e8a3c2d0bfb31d31a7ca88b6c7d9013fab16ef1a4d484f60fd2f0c3` | 포함 |
| 부록 spacing-4-empty-10000-hwpx-2020 | [`pdf/issue11197/spacing-4-empty-10000-hwpx-2020.pdf`](../../../pdf/issue11197/spacing-4-empty-10000-hwpx-2020.pdf) | `2d60628f2d937867b015fa8d7e4d2f0f03d35ccac26cf60cb47813b07f817b52` | 포함 |
| 부록 spacing-4-empty-30000-hwp | [`tests/fixtures/issue11197/spacing-4-empty-30000-hwp.hwp`](../../../tests/fixtures/issue11197/spacing-4-empty-30000-hwp.hwp) | `a86e2aeb49f1cee639271a4a61fe1e0aade18d1776970a94a4e3b1900b457cfb` | 포함 |
| 부록 spacing-4-empty-30000-hwp-2020 | [`pdf/issue11197/spacing-4-empty-30000-hwp-2020.pdf`](../../../pdf/issue11197/spacing-4-empty-30000-hwp-2020.pdf) | `4e26547d60c6f7add6c5e562e8e28120cf9dfc065d9146797d75c67c99530e58` | 포함 |
| 부록 spacing-4-empty-30000-hwpx | [`tests/fixtures/issue11197/spacing-4-empty-30000-hwpx.hwpx`](../../../tests/fixtures/issue11197/spacing-4-empty-30000-hwpx.hwpx) | `decff63d73f0f4cc76a63af28692ae6435d2e75e32b6eef790b44e1db6d8fc68` | 포함 |
| 부록 spacing-4-empty-30000-hwpx-2020 | [`pdf/issue11197/spacing-4-empty-30000-hwpx-2020.pdf`](../../../pdf/issue11197/spacing-4-empty-30000-hwpx-2020.pdf) | `aea7f44774ee5310739a4cdb51600e00ea3f5878c6bf8a61f8eaf1f27b2f1b63` | 포함 |
| 부록 spacing-4-text-0-hwp | [`tests/fixtures/issue11197/spacing-4-text-0-hwp.hwp`](../../../tests/fixtures/issue11197/spacing-4-text-0-hwp.hwp) | `6f64ac56df1a9f2908cecfebc7463a842bd6dee8f9d3931f74f6ac853c0129a8` | 포함 |
| 부록 spacing-4-text-0-hwp-2020 | [`pdf/issue11197/spacing-4-text-0-hwp-2020.pdf`](../../../pdf/issue11197/spacing-4-text-0-hwp-2020.pdf) | `6ea90fd0b43a33f78614ffd5b329fb9f852454663b7236f00a487b0b7375ab2b` | 포함 |
| 부록 spacing-4-text-0-hwpx | [`tests/fixtures/issue11197/spacing-4-text-0-hwpx.hwpx`](../../../tests/fixtures/issue11197/spacing-4-text-0-hwpx.hwpx) | `eeb803b8b92a133f34da80edf3121796ac803d11913e4f39fffaf19b69d0850e` | 포함 |
| 부록 spacing-4-text-0-hwpx-2020 | [`pdf/issue11197/spacing-4-text-0-hwpx-2020.pdf`](../../../pdf/issue11197/spacing-4-text-0-hwpx-2020.pdf) | `0bcb55d00bd109c0a52267cf994fe2a32a33901124d5eb9f9c9ee331ae2b3547` | 포함 |
| 부록 spacing-4-text-10000-hwp | [`tests/fixtures/issue11197/spacing-4-text-10000-hwp.hwp`](../../../tests/fixtures/issue11197/spacing-4-text-10000-hwp.hwp) | `a26a224ae31c7104c608cd8d6c20d81d0e40786bb9f816a515dfd56b4f0007cb` | 포함 |
| 부록 spacing-4-text-10000-hwp-2020 | [`pdf/issue11197/spacing-4-text-10000-hwp-2020.pdf`](../../../pdf/issue11197/spacing-4-text-10000-hwp-2020.pdf) | `96937cc3787880d8b9251b6ba781492ec8b3f2bff1a4ef97c222b9f894b75bdb` | 포함 |
| 부록 spacing-4-text-10000-hwpx | [`tests/fixtures/issue11197/spacing-4-text-10000-hwpx.hwpx`](../../../tests/fixtures/issue11197/spacing-4-text-10000-hwpx.hwpx) | `93426c846ce097747c1a622bf45f45eded703f131008b831862d3c98248c1dd4` | 포함 |
| 부록 spacing-4-text-10000-hwpx-2020 | [`pdf/issue11197/spacing-4-text-10000-hwpx-2020.pdf`](../../../pdf/issue11197/spacing-4-text-10000-hwpx-2020.pdf) | `f6fbffff1030e4f615ea143a1708e28b913486c0251dfcdf8dfc1b7864eeaf28` | 포함 |
| 편집 전 원본 | [`samples/issue2808_report_physical_ladder.hwp`](../../../samples/issue2808_report_physical_ladder.hwp) | `0e6b0e67a21844aa60060287d5dc13256a3d8f1f6e7b4ed64ba745445d35d8e5` | 포함 |

</details>


## 조판 원칙 준수 검토

| 검토 항목 | 검토 후보에서 검토 근거 | 판정 |
|---|---|---|
| 제출 전 로컬 검증과 PR 상태 | 원 PR 상태·고정 SHA, 로컬 명령·환경·종료 코드 | 충족 |
| 기존 이슈·해결 PR의 선행 분석 | #11197·#11201 및 별도 #11234 | 충족 |
| 구현 근거와 일반성 | 표를 담은 문단과 독립 빈 문단 | 충족 |
| 측정·배치 일관성 | 문단 아래 간격 예약과 적용 위치 | 충족 |
| 리베이스 반영 PR의 기능 보존 | 새 기준판과 후보의 기능·출력 및 반영 PR별 영향 | 충족 |
| 최종 출력 소비 계약 | 저장 줄 정보 없는 HWPX와 편집한 결과 | 충족 |
| 분할·이어받기 계약 | 다음 쪽의 글줄 유지와 분할 표 적용 여부 | 충족 |
| 줄 소속과 점유 높이 | 들여쓴 빈 줄과 표 뒤 문단 소속 | 충족 |
| 사례와 증거의 독립성 | 7조건과 단계별 관찰 및 한컴 2024 인쇄 | 충족 |
| 기준값 변경 | baseline·golden·허용치 diff 또는 변경 없음 | 충족 |
| 회귀 추가·변경의 선행 조건 | 검사 추가 전 양 경로 측정과 판독, 수정 전 실패·수정 후 통과 | 충족 |
| 90% 통과 후 확대 판독 | 두 쪽 누적 간격과 편집 후 들여쓰기 | 충족 |
| 주장과 검증 범위 | 원 주장별 직접 근거, 남은 차이와 제외 범위 | 충족 |

## 시각 증적과 남은 차이

| 문서 | 경로 | 쪽 | 후보 | 대조 |
|---|---|---:|---:|---|
| spacing-after-table-host | native | 1 | 100.00% | [나란히](../assets/open_20261231/11244/spacing-after-table-host-native-001-review.png) · [겹침](../assets/open_20261231/11244/spacing-after-table-host-native-001-overlay.png) |
| spacing-after-table-host | native | 2 | 100.00% | [나란히](../assets/open_20261231/11244/spacing-after-table-host-native-002-review.png) · [겹침](../assets/open_20261231/11244/spacing-after-table-host-native-002-overlay.png) |
| spacing-after-table-host | wasm | 1 | 100.00% | [나란히](../assets/open_20261231/11244/spacing-after-table-host-wasm-001-review.png) · [겹침](../assets/open_20261231/11244/spacing-after-table-host-wasm-001-overlay.png) |
| spacing-after-table-host | wasm | 2 | 100.00% | [나란히](../assets/open_20261231/11244/spacing-after-table-host-wasm-002-review.png) · [겹침](../assets/open_20261231/11244/spacing-after-table-host-wasm-002-overlay.png) |

### 검토한 항목과 판정 기준

- 21회 관찰 시 뒤따르는 글줄의 쪽과 위끝, 표 아래의 간격이 빠지거나 두 번 반영되지 않는지 확인합니다. 인쇄 위치는 판독 근거로 쓰고, 회귀에서 사용하는 관계와 허용치를 구분합니다.
- #11201의 들여쓴 빈 줄, 왼쪽 여백만 있는 문단, 표 옆에 들어가는 빈 줄을 대조합니다. #10963의 저장된 둘째 줄과 #11139 편집·재열기에서 같은 공간을 중복 계산하지 않는지 확인합니다.

- PDFium 96dpi, 2px 이웃 raw 실루엣의 두 자리 표시값을 기준으로 쪽별·경로별 98.00% 이상을 확인합니다. 원 PR보다 낮은 쪽은 차이의 크기와 관계없이 전후 값·원인·보정 내역과 다시 측정한 근거를 남깁니다. devel보다 2%p 넘게 하락한 쪽도 별도 표시합니다.

- 통합 담당자가 [정본 보호 기준](../../manual/verification/visual_verification_governance.md)과 후보를 쪽·경로별로 비교하고 미확인 입력과 하락 여부를 기록합니다. 점수와 별개로 실제 누락이나 잘못된 배치가 남았는지 확인합니다.

## Merge 후 contributor PR comment 계획

병합하면 검토한 원 head에 한국어 존댓말로 정식 COMMENT 리뷰를 남깁니다. 통합 PR, 병합 SHA와 CI URL, 보정 사유와 검사 결과, Visual Sweep 표와 병합 SHA로 고정한 이미지 및 남은 차이를 연결합니다. 게시 후 API로 본문과 표시 상태를 확인하고 개인·팀 리뷰 요청과 원 PR 상태를 정리합니다. 연결 이슈는 각각의 해결 근거를 확인한 뒤 결과를 남깁니다.

> 빈 줄의 간격이 두 번 더해지는 경우와 본문이 있는 줄에서 재열기 후 간격이 사라지는 경우를 나눠 주셔서 감사합니다. 함께 검토한 들여쓰기 사례에서는 빈 줄이 표 옆에 들어가지 못하고 아래로 내려가면서 다음 문단이 6.5px 올라갔습니다. 이때만 줄에 딸린 간격을 남기도록 보완했습니다. 여러 쪽에 걸친 표의 마지막 조각은 말씀하신 대로 #11234로 구분했습니다.

위 표의 문서, 경로, 쪽 및 수치와 일치하는 이미지 쌍을 병합 커밋에 고정해 연결합니다. 대표 비교는 spacing-after-table-host 1쪽, spacing-after-table-host 2쪽입니다.
