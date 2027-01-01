# PR #11252 리뷰 — 병합 칸 옆 행의 쪽 경계와 가로 막대의 위치

## 최종 판정

**승인 — 병합 칸 옆 행 분할과 가로 막대의 로컬 검증 완료.** 행 선택 조건을 유지했습니다. 제목과 기호는 같은 글꼴 공급 조건으로 대조했습니다.

통합 PR의 원격 CI와 병합 결과는 별도로 기록합니다.

## 접수 정보

| 항목 | 기록 |
| --- | --- |
| 원 PR·작성자·대상 | [#11252](https://github.com/edwardkim/rhwp/pull/11252) · @planet6897 · devel · 일반 PR |
| 검토 head의 원 PR 규모 | 2커밋 · 변경 파일 27개 · +1,692 / −0줄 |
| 원격 기록 | 2027-01-01 00:02:10 KST · OPEN · 병합 상태 `clean` · 리뷰어 @jangster77 |
| 원 PR의 당시 검사 | 성공 33 · 건너뜀 7 · 실패 0 |
| 원 base → 검토 head | [`1144e12cca`](https://github.com/edwardkim/rhwp/commit/1144e12ccae04ed040a81380dba8583acdc8cddc) → [`cb4ee86223`](https://github.com/edwardkim/rhwp/commit/cb4ee862230e4430ce03f47031cae07d6bd69c8a) |
| 누적 체리픽 직후 | 11건 중 10번째 · [`bd56765eae`](https://github.com/edwardkim/rhwp/commit/bd56765eaed40dad21220d01512b9da01762b918) |
| 비교 기준 devel | [`43babb2e50`](https://github.com/edwardkim/rhwp/commit/43babb2e501b1eccf084cdfd49b014925fb36baa) |
| 제품 보정 → 회귀·입력 추가 | [`a41f53562a`](https://github.com/edwardkim/rhwp/commit/a41f53562a7feb8d7c42f528d42a88f3d1be908f) → [`d726da6ad8`](https://github.com/edwardkim/rhwp/commit/d726da6ad8c780cd4dc954d932379546e9041f8c) |
| 통합 검증 대상 | [`433d1be0f7`](https://github.com/edwardkim/rhwp/commit/433d1be0f729e59726faaa54cb5aa686b4f6418a) · 회귀 [`93681000e5`](https://github.com/edwardkim/rhwp/commit/93681000e53e1a7d37466c907396353ed6e7bb0f) · Native 수식 [`cafec37dfc`](https://github.com/edwardkim/rhwp/commit/cafec37dfcc13e31e1951c28c0c5687dfd09f0fc) |
| 관련 이슈 | 외부 문서 참조 · [planet6897/rhwp-issue-docs#820](https://github.com/planet6897/rhwp-issue-docs/issues/820) |

## 변경과 검토 범위

357쪽에서 행의 선언 높이는 35.32px로 남은 공간 32.97px를 넘지만 실제 글 높이 31.55px는 닫는 선까지의 31.64px 안에 들어갑니다. 이 행을 다음 쪽으로 보내면 뒤쪽의 행도 연이어 밀립니다. 원 PR은 앞쪽에서 이어진 병합 칸 옆에서 이 조건을 확인하고, 측정한 높이를 실제 배치에도 전달합니다. 별도 좌표 보정을 더할 근거는 찾지 못했습니다.

[행 끝과 막대의 회귀 검사](../../../tests/cases/docs_820_spanned_row_page_end.rs)를 기준으로 357쪽의 마지막 118행과 358쪽의 첫 119행, 358·359쪽에 걸친 141행을 구분했습니다. 행 번호는 0부터 셉니다. 이미 나뉜 행, 중첩 표를 담은 행, 편집된 문서는 같은 방식으로 줄이지 않습니다. 3쪽의 두 막대는 기준 줄이 앞 문단 바로 뒤에서 시작할 때만 줄 위끝에 둡니다. 개체가 실제로 줄을 밀어낸 경우는 기존 위치를 유지합니다.

## 통합 보정과 이유

원 PR의 행 선택 조건과 배치 전달을 유지했습니다. 제목 글꼴과 U+2024의 위치 차이는 같은 글꼴을 공급한 뒤 다시 확인합니다. 문서별 고정 이동량을 넣을 근거는 없습니다.

## 검증 입력과 결과

[통합 검증과 재사용 범위](../assets/open_20261231/README.md) · [쪽별 결과](../assets/open_20261231/pages.tsv) · [원 PR 동일 조건 대조](../assets/open_20261231/originals.tsv) · [확대 판독 자료](../assets/open_20261231/details.tsv)

아래 표의 원 PR 열은 제출 당시의 기록입니다. 동일 조건으로 원 PR을 재실행한 740행은 제출표보다 낮았던 후보 133행을 포함합니다. 같은 조건에서 원 PR보다 낮은 결과는 없었습니다.

357~359쪽의 분할 행과 막대, 제목 글꼴 및 기호를 구분했습니다. macOS에서 HMKMRHD를 공급한 결과와 기여자의 Windows 기록을 분리했습니다. 370쪽에서 같은 조건의 원 PR보다 낮아진 쪽이 없습니다.

### 전쪽 실루엣 비교

2px 이웃 raw 실루엣 일치율을 소수 둘째 자리까지 비교했다. 변화는 후보에서 같은 문서·출력 경로·쪽의 비교값을 뺀 값이다. 개선·동일·하락은 대조 가능한 쪽만 센다. 누락이 있는 전쪽 최저와 미달 수는 ‘미확인’으로 적고 확인 쪽수와 전체 쪽수를 병기했다.

| 구분 | 경로 | 문서 | 쪽 | 기준 최저 | 원 PR 최저 | 후보 최저 | 기준 대비 개선 / 동일 / 하락 | 원 PR 대비 개선 / 동일 / 하락 | 후보 98% 미만 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 원 PR | Native | 1 | 370 | 72.44% | 98.40% | 98.83% | 4 / 366 / 0 | 262 / 92 / 16 | 0 |
| 원 PR | WASM | 1 | 370 | 72.37% | 98.41% | 98.80% | 4 / 366 / 0 | 163 / 90 / 117 | 0 |

<details>
<summary>문서별 최저와 비교 가능한 쪽의 변화</summary>

| 구분 | 경로 | 입력 | 쪽 | 기준 최저 | 원 PR 최저 | 후보 최저 | 기준 대비 개선 / 동일 / 하락 | 원 PR 대비 개선 / 동일 / 하락 | 후보 98% 미만 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 원 PR | Native | regional-welfare-plan-2 | 370 | 72.44% | 98.40% | 98.83% | 4 / 366 / 0 | 262 / 92 / 16 | 0 |
| 원 PR | WASM | regional-welfare-plan-2 | 370 | 72.37% | 98.41% | 98.80% | 4 / 366 / 0 | 163 / 90 / 117 | 0 |

</details>

<details>
<summary>하락 또는 후보 98% 미만인 쪽 (133건)</summary>

| 입력 | 경로 | 쪽 | 기준 | 원 PR | 후보 | 기준 대비 | 원 PR 대비 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| regional-welfare-plan-2 | Native | 5 | 99.89% | 99.93% | 99.89% | +0.00%p | -0.04%p |
| regional-welfare-plan-2 | Native | 6 | 99.93% | 99.94% | 99.93% | +0.00%p | -0.01%p |
| regional-welfare-plan-2 | Native | 7 | 99.44% | 99.75% | 99.44% | +0.00%p | -0.31%p |
| regional-welfare-plan-2 | Native | 8 | 99.67% | 99.82% | 99.67% | +0.00%p | -0.15%p |
| regional-welfare-plan-2 | Native | 9 | 99.69% | 99.82% | 99.69% | +0.00%p | -0.13%p |
| regional-welfare-plan-2 | Native | 10 | 99.78% | 99.86% | 99.78% | +0.00%p | -0.08%p |
| regional-welfare-plan-2 | Native | 11 | 99.79% | 99.89% | 99.79% | +0.00%p | -0.10%p |
| regional-welfare-plan-2 | Native | 12 | 99.81% | 99.86% | 99.81% | +0.00%p | -0.05%p |
| regional-welfare-plan-2 | Native | 13 | 99.77% | 99.81% | 99.77% | +0.00%p | -0.04%p |
| regional-welfare-plan-2 | Native | 25 | 99.90% | 99.92% | 99.90% | +0.00%p | -0.02%p |
| regional-welfare-plan-2 | Native | 79 | 99.98% | 99.99% | 99.98% | +0.00%p | -0.01%p |
| regional-welfare-plan-2 | Native | 87 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| regional-welfare-plan-2 | Native | 102 | 99.95% | 99.96% | 99.95% | +0.00%p | -0.01%p |
| regional-welfare-plan-2 | Native | 111 | 99.98% | 99.99% | 99.98% | +0.00%p | -0.01%p |
| regional-welfare-plan-2 | Native | 119 | 99.98% | 99.99% | 99.98% | +0.00%p | -0.01%p |
| regional-welfare-plan-2 | Native | 277 | 99.68% | 99.69% | 99.68% | +0.00%p | -0.01%p |
| regional-welfare-plan-2 | WASM | 6 | 99.94% | 99.95% | 99.94% | +0.00%p | -0.01%p |
| regional-welfare-plan-2 | WASM | 15 | 99.79% | 99.94% | 99.79% | +0.00%p | -0.15%p |
| regional-welfare-plan-2 | WASM | 18 | 99.96% | 99.97% | 99.96% | +0.00%p | -0.01%p |
| regional-welfare-plan-2 | WASM | 19 | 99.87% | 99.97% | 99.87% | +0.00%p | -0.10%p |
| regional-welfare-plan-2 | WASM | 20 | 99.97% | 99.99% | 99.97% | +0.00%p | -0.02%p |
| regional-welfare-plan-2 | WASM | 22 | 99.94% | 99.96% | 99.94% | +0.00%p | -0.02%p |
| regional-welfare-plan-2 | WASM | 23 | 99.91% | 99.97% | 99.91% | +0.00%p | -0.06%p |
| regional-welfare-plan-2 | WASM | 26 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| regional-welfare-plan-2 | WASM | 27 | 99.95% | 99.99% | 99.95% | +0.00%p | -0.04%p |
| regional-welfare-plan-2 | WASM | 28 | 99.96% | 99.98% | 99.96% | +0.00%p | -0.02%p |
| regional-welfare-plan-2 | WASM | 29 | 99.97% | 100.00% | 99.97% | +0.00%p | -0.03%p |
| regional-welfare-plan-2 | WASM | 30 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| regional-welfare-plan-2 | WASM | 33 | 99.21% | 99.48% | 99.21% | +0.00%p | -0.27%p |
| regional-welfare-plan-2 | WASM | 43 | 99.97% | 99.98% | 99.97% | +0.00%p | -0.01%p |
| regional-welfare-plan-2 | WASM | 65 | 99.70% | 99.81% | 99.70% | +0.00%p | -0.11%p |
| regional-welfare-plan-2 | WASM | 67 | 99.97% | 99.98% | 99.97% | +0.00%p | -0.01%p |
| regional-welfare-plan-2 | WASM | 68 | 99.92% | 99.98% | 99.92% | +0.00%p | -0.06%p |
| regional-welfare-plan-2 | WASM | 70 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| regional-welfare-plan-2 | WASM | 71 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| regional-welfare-plan-2 | WASM | 74 | 99.98% | 99.99% | 99.98% | +0.00%p | -0.01%p |
| regional-welfare-plan-2 | WASM | 75 | 99.98% | 99.99% | 99.98% | +0.00%p | -0.01%p |
| regional-welfare-plan-2 | WASM | 79 | 99.97% | 99.99% | 99.97% | +0.00%p | -0.02%p |
| regional-welfare-plan-2 | WASM | 86 | 99.97% | 99.99% | 99.97% | +0.00%p | -0.02%p |
| regional-welfare-plan-2 | WASM | 87 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| regional-welfare-plan-2 | WASM | 90 | 99.97% | 99.98% | 99.97% | +0.00%p | -0.01%p |
| regional-welfare-plan-2 | WASM | 91 | 99.96% | 99.99% | 99.96% | +0.00%p | -0.03%p |
| regional-welfare-plan-2 | WASM | 94 | 99.97% | 99.99% | 99.97% | +0.00%p | -0.02%p |
| regional-welfare-plan-2 | WASM | 95 | 99.98% | 99.99% | 99.98% | +0.00%p | -0.01%p |
| regional-welfare-plan-2 | WASM | 96 | 99.97% | 99.98% | 99.97% | +0.00%p | -0.01%p |
| regional-welfare-plan-2 | WASM | 99 | 99.97% | 99.99% | 99.97% | +0.00%p | -0.02%p |
| regional-welfare-plan-2 | WASM | 101 | 99.96% | 99.97% | 99.96% | +0.00%p | -0.01%p |
| regional-welfare-plan-2 | WASM | 102 | 99.95% | 99.96% | 99.95% | +0.00%p | -0.01%p |
| regional-welfare-plan-2 | WASM | 104 | 99.94% | 99.99% | 99.94% | +0.00%p | -0.05%p |
| regional-welfare-plan-2 | WASM | 105 | 99.96% | 100.00% | 99.96% | +0.00%p | -0.04%p |
| regional-welfare-plan-2 | WASM | 106 | 99.96% | 99.99% | 99.96% | +0.00%p | -0.03%p |
| regional-welfare-plan-2 | WASM | 107 | 99.96% | 99.97% | 99.96% | +0.00%p | -0.01%p |
| regional-welfare-plan-2 | WASM | 108 | 99.91% | 99.95% | 99.91% | +0.00%p | -0.04%p |
| regional-welfare-plan-2 | WASM | 109 | 99.95% | 99.98% | 99.95% | +0.00%p | -0.03%p |
| regional-welfare-plan-2 | WASM | 110 | 99.95% | 99.98% | 99.95% | +0.00%p | -0.03%p |
| regional-welfare-plan-2 | WASM | 111 | 99.97% | 99.99% | 99.97% | +0.00%p | -0.02%p |
| regional-welfare-plan-2 | WASM | 113 | 99.94% | 99.96% | 99.94% | +0.00%p | -0.02%p |
| regional-welfare-plan-2 | WASM | 114 | 99.96% | 99.98% | 99.96% | +0.00%p | -0.02%p |
| regional-welfare-plan-2 | WASM | 115 | 99.93% | 99.96% | 99.93% | +0.00%p | -0.03%p |
| regional-welfare-plan-2 | WASM | 116 | 99.98% | 99.99% | 99.98% | +0.00%p | -0.01%p |
| regional-welfare-plan-2 | WASM | 117 | 99.96% | 99.97% | 99.96% | +0.00%p | -0.01%p |
| regional-welfare-plan-2 | WASM | 118 | 99.94% | 99.96% | 99.94% | +0.00%p | -0.02%p |
| regional-welfare-plan-2 | WASM | 119 | 99.96% | 99.99% | 99.96% | +0.00%p | -0.03%p |
| regional-welfare-plan-2 | WASM | 120 | 99.95% | 99.97% | 99.95% | +0.00%p | -0.02%p |
| regional-welfare-plan-2 | WASM | 122 | 99.95% | 99.99% | 99.95% | +0.00%p | -0.04%p |
| regional-welfare-plan-2 | WASM | 123 | 99.96% | 99.98% | 99.96% | +0.00%p | -0.02%p |
| regional-welfare-plan-2 | WASM | 124 | 99.96% | 99.98% | 99.96% | +0.00%p | -0.02%p |
| regional-welfare-plan-2 | WASM | 125 | 99.96% | 99.99% | 99.96% | +0.00%p | -0.03%p |
| regional-welfare-plan-2 | WASM | 126 | 99.96% | 99.97% | 99.96% | +0.00%p | -0.01%p |
| regional-welfare-plan-2 | WASM | 127 | 99.98% | 99.99% | 99.98% | +0.00%p | -0.01%p |
| regional-welfare-plan-2 | WASM | 128 | 99.96% | 99.98% | 99.96% | +0.00%p | -0.02%p |
| regional-welfare-plan-2 | WASM | 129 | 99.92% | 99.94% | 99.92% | +0.00%p | -0.02%p |
| regional-welfare-plan-2 | WASM | 131 | 99.96% | 99.99% | 99.96% | +0.00%p | -0.03%p |
| regional-welfare-plan-2 | WASM | 133 | 99.70% | 99.80% | 99.70% | +0.00%p | -0.10%p |
| regional-welfare-plan-2 | WASM | 136 | 99.96% | 100.00% | 99.96% | +0.00%p | -0.04%p |
| regional-welfare-plan-2 | WASM | 137 | 99.97% | 99.99% | 99.97% | +0.00%p | -0.02%p |
| regional-welfare-plan-2 | WASM | 139 | 99.90% | 99.98% | 99.90% | +0.00%p | -0.08%p |
| regional-welfare-plan-2 | WASM | 140 | 99.95% | 99.96% | 99.95% | +0.00%p | -0.01%p |
| regional-welfare-plan-2 | WASM | 146 | 99.98% | 99.99% | 99.98% | +0.00%p | -0.01%p |
| regional-welfare-plan-2 | WASM | 147 | 99.69% | 99.91% | 99.69% | +0.00%p | -0.22%p |
| regional-welfare-plan-2 | WASM | 153 | 99.74% | 99.75% | 99.74% | +0.00%p | -0.01%p |
| regional-welfare-plan-2 | WASM | 155 | 99.81% | 99.82% | 99.81% | +0.00%p | -0.01%p |
| regional-welfare-plan-2 | WASM | 159 | 99.92% | 99.94% | 99.92% | +0.00%p | -0.02%p |
| regional-welfare-plan-2 | WASM | 160 | 99.94% | 99.97% | 99.94% | +0.00%p | -0.03%p |
| regional-welfare-plan-2 | WASM | 161 | 99.85% | 99.87% | 99.85% | +0.00%p | -0.02%p |
| regional-welfare-plan-2 | WASM | 162 | 99.94% | 99.95% | 99.94% | +0.00%p | -0.01%p |
| regional-welfare-plan-2 | WASM | 164 | 99.93% | 99.95% | 99.93% | +0.00%p | -0.02%p |
| regional-welfare-plan-2 | WASM | 165 | 99.84% | 99.85% | 99.84% | +0.00%p | -0.01%p |
| regional-welfare-plan-2 | WASM | 166 | 99.94% | 99.95% | 99.94% | +0.00%p | -0.01%p |
| regional-welfare-plan-2 | WASM | 168 | 99.95% | 99.97% | 99.95% | +0.00%p | -0.02%p |
| regional-welfare-plan-2 | WASM | 169 | 99.85% | 99.87% | 99.85% | +0.00%p | -0.02%p |
| regional-welfare-plan-2 | WASM | 170 | 99.95% | 99.96% | 99.95% | +0.00%p | -0.01%p |
| regional-welfare-plan-2 | WASM | 183 | 99.96% | 99.97% | 99.96% | +0.00%p | -0.01%p |
| regional-welfare-plan-2 | WASM | 184 | 99.93% | 99.95% | 99.93% | +0.00%p | -0.02%p |
| regional-welfare-plan-2 | WASM | 187 | 99.94% | 99.97% | 99.94% | +0.00%p | -0.03%p |
| regional-welfare-plan-2 | WASM | 188 | 99.75% | 99.76% | 99.75% | +0.00%p | -0.01%p |
| regional-welfare-plan-2 | WASM | 191 | 99.92% | 99.93% | 99.92% | +0.00%p | -0.01%p |
| regional-welfare-plan-2 | WASM | 193 | 99.94% | 99.97% | 99.94% | +0.00%p | -0.03%p |
| regional-welfare-plan-2 | WASM | 195 | 99.93% | 99.94% | 99.93% | +0.00%p | -0.01%p |
| regional-welfare-plan-2 | WASM | 204 | 99.67% | 99.68% | 99.67% | +0.00%p | -0.01%p |
| regional-welfare-plan-2 | WASM | 207 | 99.94% | 99.96% | 99.94% | +0.00%p | -0.02%p |
| regional-welfare-plan-2 | WASM | 208 | 99.81% | 99.83% | 99.81% | +0.00%p | -0.02%p |
| regional-welfare-plan-2 | WASM | 211 | 99.96% | 99.97% | 99.96% | +0.00%p | -0.01%p |
| regional-welfare-plan-2 | WASM | 212 | 99.81% | 99.83% | 99.81% | +0.00%p | -0.02%p |
| regional-welfare-plan-2 | WASM | 217 | 99.90% | 99.94% | 99.90% | +0.00%p | -0.04%p |
| regional-welfare-plan-2 | WASM | 220 | 99.85% | 99.87% | 99.85% | +0.00%p | -0.02%p |
| regional-welfare-plan-2 | WASM | 224 | 99.84% | 99.85% | 99.84% | +0.00%p | -0.01%p |
| regional-welfare-plan-2 | WASM | 227 | 99.92% | 99.93% | 99.92% | +0.00%p | -0.01%p |
| regional-welfare-plan-2 | WASM | 231 | 99.96% | 100.00% | 99.96% | +0.00%p | -0.04%p |
| regional-welfare-plan-2 | WASM | 238 | 99.79% | 99.81% | 99.79% | +0.00%p | -0.02%p |
| regional-welfare-plan-2 | WASM | 249 | 99.93% | 99.94% | 99.93% | +0.00%p | -0.01%p |
| regional-welfare-plan-2 | WASM | 278 | 99.93% | 99.95% | 99.93% | +0.00%p | -0.02%p |
| regional-welfare-plan-2 | WASM | 288 | 99.30% | 99.31% | 99.30% | +0.00%p | -0.01%p |
| regional-welfare-plan-2 | WASM | 289 | 99.85% | 99.87% | 99.85% | +0.00%p | -0.02%p |
| regional-welfare-plan-2 | WASM | 290 | 99.92% | 99.94% | 99.92% | +0.00%p | -0.02%p |
| regional-welfare-plan-2 | WASM | 296 | 98.81% | 98.82% | 98.81% | +0.00%p | -0.01%p |
| regional-welfare-plan-2 | WASM | 300 | 99.93% | 99.94% | 99.93% | +0.00%p | -0.01%p |
| regional-welfare-plan-2 | WASM | 301 | 99.82% | 99.83% | 99.82% | +0.00%p | -0.01%p |
| regional-welfare-plan-2 | WASM | 307 | 99.98% | 99.99% | 99.98% | +0.00%p | -0.01%p |
| regional-welfare-plan-2 | WASM | 310 | 99.95% | 99.97% | 99.95% | +0.00%p | -0.02%p |
| regional-welfare-plan-2 | WASM | 312 | 99.80% | 99.94% | 99.80% | +0.00%p | -0.14%p |
| regional-welfare-plan-2 | WASM | 322 | 99.92% | 99.93% | 99.92% | +0.00%p | -0.01%p |
| regional-welfare-plan-2 | WASM | 328 | 99.97% | 100.00% | 99.97% | +0.00%p | -0.03%p |
| regional-welfare-plan-2 | WASM | 332 | 99.68% | 99.69% | 99.68% | +0.00%p | -0.01%p |
| regional-welfare-plan-2 | WASM | 335 | 99.89% | 99.93% | 99.89% | +0.00%p | -0.04%p |
| regional-welfare-plan-2 | WASM | 337 | 99.91% | 99.92% | 99.91% | +0.00%p | -0.01%p |
| regional-welfare-plan-2 | WASM | 339 | 99.94% | 99.95% | 99.94% | +0.00%p | -0.01%p |
| regional-welfare-plan-2 | WASM | 343 | 99.93% | 99.94% | 99.93% | +0.00%p | -0.01%p |
| regional-welfare-plan-2 | WASM | 347 | 99.83% | 99.93% | 99.83% | +0.00%p | -0.10%p |
| regional-welfare-plan-2 | WASM | 355 | 99.63% | 99.64% | 99.63% | +0.00%p | -0.01%p |
| regional-welfare-plan-2 | WASM | 358 | 72.57% | 99.78% | 99.77% | +27.20%p | -0.01%p |
| regional-welfare-plan-2 | WASM | 359 | 72.37% | 99.74% | 99.73% | +27.36%p | -0.01%p |
| regional-welfare-plan-2 | WASM | 361 | 99.60% | 99.64% | 99.60% | +0.00%p | -0.04%p |

</details>


### 출력 대조 조건

쪽수가 다른 자료는 기준 대비 증감에서 제외하고 후보와 인쇄본을 직접 대조합니다. 기여자의 원 제출값과 같은 조건으로 다시 실행한 원 PR의 값은 나눠 기록합니다.

Native Skia와 새로 빌드한 WASM Canvas2D는 입력·인쇄본·글꼴·도구 및 실제 렌더러를 고정해 전쪽을 대조합니다. 사용한 한컴 2020·2024 데스크톱 Hancom PDF Print의 제품·빌드·인쇄 기록을 대응시켰습니다. 2022 호환 조판 옵션은 PDF 출력 버전과 무관합니다. 초기 WASM에는 이전 차트 라이브러리가 섞여 최종 증거에서 제외합니다.

<details>
<summary>원 제출표 1종 · 경로당 370쪽</summary>

원 제출 TSV에 있는 최저 표시값과 해당 쪽입니다. 같은 최저값이 여러 번 나오면 처음 나온 쪽을 적었습니다. 새 통합 후보의 점수는 별도입니다.

| 문서 | 쪽수 | 제출 Native 최저 | 제출 WASM 최저 |
| --- | --- | --- | --- |
| regional-welfare-plan-2 | 370 | [98.40% · 176쪽](https://github.com/planet6897/rhwp/blob/cb4ee862230e4430ce03f47031cae07d6bd69c8a/mydocs/pr/assets/issue_820_spanned_row_page_end/native/regional-welfare-plan-2_silhouette.tsv) | [98.41% · 176쪽](https://github.com/planet6897/rhwp/blob/cb4ee862230e4430ce03f47031cae07d6bd69c8a/mydocs/pr/assets/issue_820_spanned_row_page_end/wasm/regional-welfare-plan-2_silhouette.tsv) |

</details>

<details>
<summary>대조 입력과 인쇄본 2개 파일 · SHA-256 및 검토 커밋 대조</summary>

측정 목록의 SHA-256 및 Git 객체를 대조했습니다. ‘포함’은 해당 파일과 검토 커밋의 Git 객체가 같다는 뜻입니다. 출력 결과는 별도입니다.

| 대상 | 저장소 경로 | SHA-256 | 검토 커밋 |
| --- | --- | --- | --- |
| regional-welfare-plan-2 | [`samples/docs820/regional-welfare-plan-2.hwp`](../../../samples/docs820/regional-welfare-plan-2.hwp) | `0c331a0895124cf131b3ee87b572d08206e06badb48c0337490ed1a32e497743` | 포함 |
| regional-welfare-plan-2 | [`pdf/docs820/regional-welfare-plan-2-2020.pdf`](../../../pdf/docs820/regional-welfare-plan-2-2020.pdf) | `23f9a8c3abd20206414b0fa3dcd95c8e37fdf915801024e9c0a0a0e13a8fc1c6` | 포함 |

</details>


## 조판 원칙 준수 검토

| 검토 항목 | 검토 후보에서 검토 근거 | 판정 |
|---|---|---|
| 제출 전 로컬 검증과 PR 상태 | 원 PR 상태·고정 SHA, 로컬 명령·환경·종료 코드 | 충족 |
| 기존 이슈·해결 PR의 선행 분석 | 외부 #820과 병합 칸·막대의 선행 처리 | 충족 |
| 구현 근거와 일반성 | 병합 칸 옆 행의 종료 조건과 막대 위치 | 충족 |
| 측정·배치 일관성 | 행의 마지막 글줄과 정렬 좌표 | 충족 |
| 리베이스 반영 PR의 기능 보존 | 새 기준판과 후보의 기능·출력 및 반영 PR별 영향 | 충족 |
| 최종 출력 소비 계약 | 막대·제목 글꼴·U+2024 출력 | 충족 |
| 분할·이어받기 계약 | 357~359쪽의 118·119·141행과 이월 | 충족 |
| 줄 소속과 점유 높이 | 행 점유와 다음 행 시작 위치 | 충족 |
| 사례와 증거의 독립성 | 작성자 Windows 기록과 Mac 실행 구별 | 충족 |
| 기준값 변경 | baseline·golden·허용치 diff 또는 변경 없음 | 충족 |
| 회귀 추가·변경의 선행 조건 | 검사 추가 전 양 경로 측정과 판독, 수정 전 실패·수정 후 통과 | 충족 |
| 90% 통과 후 확대 판독 | 357~359쪽 외 3·176·239·245쪽 | 충족 |
| 주장과 검증 범위 | 원 주장별 직접 근거, 남은 차이와 제외 범위 | 충족 |

## 시각 증적과 남은 차이

| 문서 | 경로 | 쪽 | 후보 | 대조 |
|---|---|---:|---:|---|
| regional-welfare-plan-2 | native | 3 | 100.00% | [나란히](../assets/open_20261231/11252/regional-welfare-plan-2-native-003-review.png) · [겹침](../assets/open_20261231/11252/regional-welfare-plan-2-native-003-overlay.png) |
| regional-welfare-plan-2 | wasm | 3 | 100.00% | [나란히](../assets/open_20261231/11252/regional-welfare-plan-2-wasm-003-review.png) · [겹침](../assets/open_20261231/11252/regional-welfare-plan-2-wasm-003-overlay.png) |
| regional-welfare-plan-2 | wasm | 358 | 99.77% | [나란히](../assets/open_20261231/11252/regional-welfare-plan-2-wasm-358-review.png) · [겹침](../assets/open_20261231/11252/regional-welfare-plan-2-wasm-358-overlay.png) |
| regional-welfare-plan-2 | wasm | 359 | 99.73% | [나란히](../assets/open_20261231/11252/regional-welfare-plan-2-wasm-359-review.png) · [겹침](../assets/open_20261231/11252/regional-welfare-plan-2-wasm-359-overlay.png) |

### 검토한 항목과 판정 기준

- 357~359쪽에서 0부터 세는 118·119·141행의 칸별 첫 줄·끝 줄과 다음 조각을 대조합니다. 앞서 갈린 행과 중첩 표, 편집 뒤 행은 별도 반례입니다.
- 3쪽 막대, 176쪽의 세부 차이, 239·245쪽 제목의 `HMKMRHD`, 358·359쪽 U+2024를 확대합니다. Windows에서 보고한 #7765·#7881과 새 입력의 IR 기준표는 각각 해당 환경·대상과 함께 기록합니다.

- PDFium 96dpi, 2px 이웃 raw 실루엣의 두 자리 표시값을 기준으로 쪽별·경로별 98.00% 이상을 확인합니다. 원 PR보다 낮은 쪽은 차이의 크기와 관계없이 전후 값·원인·보정 내역과 다시 측정한 근거를 남깁니다. devel보다 2%p 넘게 하락한 쪽도 별도 표시합니다.

- 통합 담당자가 [정본 보호 기준](../../manual/verification/visual_verification_governance.md)과 후보를 쪽·경로별로 비교하고 미확인 입력과 하락 여부를 기록합니다. 점수와 별개로 실제 누락이나 잘못된 배치가 남았는지 확인합니다.

## Merge 후 contributor PR comment 계획

병합하면 검토한 원 head에 한국어 존댓말로 정식 COMMENT 리뷰를 남깁니다. 통합 PR, 병합 SHA와 CI URL, 보정 사유와 검사 결과, Visual Sweep 표와 병합 SHA로 고정한 이미지 및 남은 차이를 연결합니다. 게시 후 API로 본문과 표시 상태를 확인하고 개인·팀 리뷰 요청과 원 PR 상태를 정리합니다. 참조한 이슈는 일괄 종료하지 않습니다.

> 357쪽에서 행의 선언 높이와 글줄이 실제로 차지한 높이를 모두 남겨 주셔서 감사합니다. 해당 행은 닫는 선 안에 글이 모두 들어가므로 제안해 주신 조건을 유지했습니다. 3쪽의 가로 막대는 글줄을 밀어낸 개체와 구분했고, 358·359쪽의 한 점 리더와 제목 글꼴 차이는 행이 옮겨진 문제와 따로 살폈습니다. Windows에서 보고해 주신 검사 내역과 통합 검토 환경의 결과도 구분해 기록했습니다.

위 표의 문서, 경로, 쪽 및 수치와 일치하는 이미지 쌍을 병합 커밋에 고정해 연결합니다. 대표 비교는 regional-welfare-plan-2 3쪽, regional-welfare-plan-2 358쪽, regional-welfare-plan-2 359쪽입니다.
