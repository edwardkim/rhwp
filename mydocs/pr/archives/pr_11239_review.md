# PR #11239 리뷰 — 35개 문서 이슈의 표와 글줄, 그림·차트, 글꼴 폭

## 최종 판정

**메인터너 보정 후 수용 가능 — 표·글줄·그림·차트 및 글꼴 폭의 로컬 검증 완료.** 수식 별표의 획과 쪽 첫 그림 뒤의 문단 위 간격을 보완했습니다. 그림 다음 설명 문단에 앞 그림의 간격을 또 적용하지 않도록 했습니다.

통합 PR의 원격 CI와 병합 결과는 별도로 기록합니다.

## 접수 정보

| 항목 | 기록 |
| --- | --- |
| 원 PR·작성자·대상 | [#11239](https://github.com/edwardkim/rhwp/pull/11239) · @planet6897 · devel · 일반 PR |
| 검토 head의 원 PR 규모 | 49커밋 · 변경 파일 934개 · +22,535 / −650줄 |
| 원격 기록 | 2027-01-01 00:01:57 KST · OPEN · 병합 상태 `clean` · 리뷰어 @jangster77 |
| 원 PR의 당시 검사 | 성공 34 · 건너뜀 8 · 실패 0 |
| 원 base → 검토 head | [`1144e12cca`](https://github.com/edwardkim/rhwp/commit/1144e12ccae04ed040a81380dba8583acdc8cddc) → [`f087862b92`](https://github.com/edwardkim/rhwp/commit/f087862b92b63c12ef049f25f865944caf373df0) |
| 누적 체리픽 직후 | 11건 중 7번째 · [`4d129ec652`](https://github.com/edwardkim/rhwp/commit/4d129ec652b5578559e2cd04e46de4f25a8f17fe) |
| 비교 기준 devel | [`43babb2e50`](https://github.com/edwardkim/rhwp/commit/43babb2e501b1eccf084cdfd49b014925fb36baa) |
| 제품 보정 → 회귀·입력 추가 | [`a41f53562a`](https://github.com/edwardkim/rhwp/commit/a41f53562a7feb8d7c42f528d42a88f3d1be908f) → [`d726da6ad8`](https://github.com/edwardkim/rhwp/commit/d726da6ad8c780cd4dc954d932379546e9041f8c) |
| 통합 검증 대상 | [`433d1be0f7`](https://github.com/edwardkim/rhwp/commit/433d1be0f729e59726faaa54cb5aa686b4f6418a) · 회귀 [`93681000e5`](https://github.com/edwardkim/rhwp/commit/93681000e53e1a7d37466c907396353ed6e7bb0f) · Native 수식 [`cafec37dfc`](https://github.com/edwardkim/rhwp/commit/cafec37dfcc13e31e1951c28c0c5687dfd09f0fc) |
| 관련 이슈 | 외부 문서 이슈 35건 참조 · 아래 목록 |

<details>
<summary>기여자가 참조한 외부 문서 이슈 35건</summary>

[#520](https://github.com/planet6897/rhwp-issue-docs/issues/520) [#165](https://github.com/planet6897/rhwp-issue-docs/issues/165) [#77](https://github.com/planet6897/rhwp-issue-docs/issues/77) [#342](https://github.com/planet6897/rhwp-issue-docs/issues/342) [#355](https://github.com/planet6897/rhwp-issue-docs/issues/355) [#360](https://github.com/planet6897/rhwp-issue-docs/issues/360) [#346](https://github.com/planet6897/rhwp-issue-docs/issues/346) [#279](https://github.com/planet6897/rhwp-issue-docs/issues/279) [#386](https://github.com/planet6897/rhwp-issue-docs/issues/386) [#749](https://github.com/planet6897/rhwp-issue-docs/issues/749) [#593](https://github.com/planet6897/rhwp-issue-docs/issues/593) [#767](https://github.com/planet6897/rhwp-issue-docs/issues/767) [#629](https://github.com/planet6897/rhwp-issue-docs/issues/629) [#630](https://github.com/planet6897/rhwp-issue-docs/issues/630) [#617](https://github.com/planet6897/rhwp-issue-docs/issues/617) [#723](https://github.com/planet6897/rhwp-issue-docs/issues/723) [#568](https://github.com/planet6897/rhwp-issue-docs/issues/568) [#51](https://github.com/planet6897/rhwp-issue-docs/issues/51) [#242](https://github.com/planet6897/rhwp-issue-docs/issues/242) [#635](https://github.com/planet6897/rhwp-issue-docs/issues/635) [#679](https://github.com/planet6897/rhwp-issue-docs/issues/679) [#798](https://github.com/planet6897/rhwp-issue-docs/issues/798) [#791](https://github.com/planet6897/rhwp-issue-docs/issues/791) [#639](https://github.com/planet6897/rhwp-issue-docs/issues/639) [#626](https://github.com/planet6897/rhwp-issue-docs/issues/626) [#554](https://github.com/planet6897/rhwp-issue-docs/issues/554) [#680](https://github.com/planet6897/rhwp-issue-docs/issues/680) [#610](https://github.com/planet6897/rhwp-issue-docs/issues/610) [#649](https://github.com/planet6897/rhwp-issue-docs/issues/649) [#779](https://github.com/planet6897/rhwp-issue-docs/issues/779) [#634](https://github.com/planet6897/rhwp-issue-docs/issues/634) [#746](https://github.com/planet6897/rhwp-issue-docs/issues/746) [#616](https://github.com/planet6897/rhwp-issue-docs/issues/616) [#619](https://github.com/planet6897/rhwp-issue-docs/issues/619) [#557](https://github.com/planet6897/rhwp-issue-docs/issues/557)

</details>

## 변경과 검토 범위

원 PR은 표가 다음 쪽으로 이어질 때의 글줄과 번호, 그림·차트의 출력 위치, 글꼴별 문자 폭을 함께 다룹니다. 통합 대조에서는 칸의 글이 끝난 뒤에도 테두리만 다음 쪽에 남는 경우와 색·투명도 표본의 간격이 다른 그림에서 추가 보정이 필요했습니다.

[기여자가 알려 주신 갱신](https://github.com/edwardkim/rhwp/pull/11239#issuecomment-8251814070)을 반영해 `8a7468946f`와 `f087862b92`의 제출 TSV 74개를 대조했습니다. 경로와 Git blob이 모두 같습니다. 먼저 적용한 #11237의 EMF 마스크 합성 조건을 유지하고, 뒤에 올라온 #11257에서는 겹치지 않는 세 커밋만 반영했습니다. 표 앞뒤의 빈 문단, 구역을 잇는 개요 번호, 표 칸의 자동 번호, 차트의 선과 레이블, 그림의 잘림, 글자 폭은 각각 별도 검토 대상으로 구분했습니다.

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

관련 조정 커밋 · [`f622774c17`](https://github.com/edwardkim/rhwp/commit/f622774c17535aabd613070ee42444770e6ff9dd) · [`d1f82a7481`](https://github.com/edwardkim/rhwp/commit/d1f82a7481b18c9c7b201eae4ea5469aa0d43001) · [`e43010693d`](https://github.com/edwardkim/rhwp/commit/e43010693d9dbd167a696ff76294215305dba2d8) · [`4f0d018eb3`](https://github.com/edwardkim/rhwp/commit/4f0d018eb379c36d8b9bc08ed9379869c5408d8f) · [`91e301d4cb`](https://github.com/edwardkim/rhwp/commit/91e301d4cb626fb6c6bee7c63f90986d90a72840) · [`67ff6bb114`](https://github.com/edwardkim/rhwp/commit/67ff6bb114a29d2416b3668f4c766391bd94ee87) · [`b12004b3cb`](https://github.com/edwardkim/rhwp/commit/b12004b3cbbeb83d65af6c0225e48e3c6b4c4131) · [`a41f53562a`](https://github.com/edwardkim/rhwp/commit/a41f53562a7feb8d7c42f528d42a88f3d1be908f)

[요약 표가 밀리던 경우](../assets/open_20261231/7626-analysis.md)에는 앞 표의 바깥 여백을 한 번만 반영했습니다. [한 칸 표](../assets/open_20261231/aift-analysis.md)는 남은 높이와 바깥 여백이 다음 문단의 저장 위치와 맞을 때만 빈 끝 조각을 보존합니다. [태고딕의 방점](../assets/open_20261231/tae-analysis.md)이 뒤 음절을 밀지 않도록 하고, 전각 공백은 신명 태고딕과 `#태고딕`의 서로 다른 폭을 유지했습니다.

[인쇄 그림](../assets/open_20261231/print-transfer-analysis.md)은 전체 BMP와 실제로 자른 그림의 전송 범위를 구분했습니다. 색인 PNG는 색 한 칸에 마스크 네 점이 대응할 때 네 점의 피복률을 사용합니다. [맑은 고딕 인쇄 좌표](../assets/open_20261231/malgun-analysis.md)는 한컴 2024에서 단색 채움 뒤 원본 TrueType 글꼴을 쓸 때 반올림합니다. `b12004b3cb`에서 자동 선택한 동일 글꼴에도 이 조건을 적용했습니다. 물리 밀도가 없고 두 축의 자르기 끝이 원본 격자에 맞는 24비트 BMP는 전송 크기만 복원하고 원래 잘림 경계를 남겼습니다.

[관계 기호 여백](../../../src/renderer/equation/layout/symbol_spacing.rs)과 [행렬 배치](../../../src/renderer/equation/layout/matrix_geometry.rs)에서 명시 공백으로 들여쓴 첫 관계 기호의 0.21em 여백과 정렬 표식을 구별합니다. 인접한 식의 대괄호까지 일괄 이동하지 않습니다. [BMP의 JPEG 전송](../../../src/renderer/image_resolver/print_jpeg_encode.rs)과 [잘림 영역](../../../src/paint/builder.rs)은 두 축을 자른 경우 같은 600dpi 장치 원점을 사용합니다. 115쪽의 WMF에는 이 BMP 조건을 적용하지 않습니다.

## 검증 입력과 결과

[통합 검증과 재사용 범위](../assets/open_20261231/README.md) · [쪽별 결과](../assets/open_20261231/pages.tsv) · [원 PR 동일 조건 대조](../assets/open_20261231/originals.tsv) · [확대 판독 자료](../assets/open_20261231/details.tsv)

관련 보정 커밋은 [`b12004b3cb`](https://github.com/edwardkim/rhwp/commit/b12004b3cbbeb83d65af6c0225e48e3c6b4c4131) · [`a41f53562a`](https://github.com/edwardkim/rhwp/commit/a41f53562a7feb8d7c42f528d42a88f3d1be908f) · [`c043a029b3`](https://github.com/edwardkim/rhwp/commit/c043a029b31190bdc35d968944dca7909d7dd253) · [`433d1be0f7`](https://github.com/edwardkim/rhwp/commit/433d1be0f729e59726faaa54cb5aa686b4f6418a) · [`93681000e5`](https://github.com/edwardkim/rhwp/commit/93681000e53e1a7d37466c907396353ed6e7bb0f)입니다.

아래 표의 원 PR 열은 제출 당시의 기록입니다. 동일 조건으로 원 PR을 재실행한 4,864행은 제출표보다 낮았던 후보 881행을 포함합니다. 같은 조건에서 원 PR보다 낮은 결과는 없었습니다.

기술기획 보고서 115쪽에서 devel에만 남은 세로선(x=653, y=794–968)을 확인했습니다. 인쇄본에 없는 선을 제거해 Native 98.74%, WASM 98.82%입니다. 원 제출은 각각 96.54%, 96.62%였습니다. [그림 뒤 간격](../assets/open_20261231/picture-spacing/native.tsv)과 리콜 3쪽 및 표가 다음 쪽으로 이어지는 조건을 구분했습니다. 기준판과 인쇄본 쪽수가 다른 두 문서는 같은 번호로 점수 차를 내지 않았습니다.

### 전쪽 실루엣 비교

2px 이웃 raw 실루엣 일치율을 소수 둘째 자리까지 비교했다. 변화는 후보에서 같은 문서·출력 경로·쪽의 비교값을 뺀 값이다. 개선·동일·하락은 대조 가능한 쪽만 센다. 누락이 있는 전쪽 최저와 미달 수는 ‘미확인’으로 적고 확인 쪽수와 전체 쪽수를 병기했다.

| 구분 | 경로 | 문서 | 쪽 | 기준 최저 | 원 PR 최저 | 후보 최저 | 기준 대비 개선 / 동일 / 하락 | 원 PR 대비 개선 / 동일 / 하락 | 후보 98% 미만 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 원 PR | Native | 37 | 2432 | 미확인 (2417/2432) | 91.52% | 98.27% | 221 / 2193 / 3 (미확인 15) | 436 / 1568 / 428 | 0 |
| 원 PR | WASM | 37 | 2432 | 미확인 (2417/2432) | 91.65% | 98.20% | 189 / 2224 / 4 (미확인 15) | 592 / 1387 / 453 | 0 |
| 추가 대조 | Native | 7 | 126 | 20.43% | 미확인 (0/126) | 98.37% | 6 / 120 / 0 | 미확인 | 0 |
| 추가 대조 | WASM | 7 | 126 | 20.70% | 미확인 (0/126) | 98.50% | 6 / 120 / 0 | 미확인 | 0 |

<details>
<summary>문서별 최저와 비교 가능한 쪽의 변화</summary>

| 구분 | 경로 | 입력 | 쪽 | 기준 최저 | 원 PR 최저 | 후보 최저 | 기준 대비 개선 / 동일 / 하락 | 원 PR 대비 개선 / 동일 / 하락 | 후보 98% 미만 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 원 PR | Native | 156767332-broadcast-revenue-attachment | 8 | 96.58% | 99.98% | 99.98% | 3 / 5 / 0 | 0 / 8 / 0 | 0 |
| 원 PR | WASM | 156767332-broadcast-revenue-attachment | 8 | 96.59% | 99.98% | 99.99% | 3 / 5 / 0 | 2 / 6 / 0 | 0 |
| 원 PR | Native | authority-delegation-table | 5 | 미확인 (0/5) | 99.97% | 99.96% | 미확인 | 0 / 4 / 1 | 0 |
| 원 PR | WASM | authority-delegation-table | 5 | 미확인 (0/5) | 99.97% | 99.97% | 미확인 | 0 / 5 / 0 | 0 |
| 원 PR | Native | childcare-accreditation-study | 207 | 48.54% | 99.19% | 99.18% | 9 / 198 / 0 | 14 / 169 / 24 | 0 |
| 원 PR | WASM | childcare-accreditation-study | 207 | 48.64% | 99.22% | 99.24% | 8 / 199 / 0 | 84 / 98 / 25 | 0 |
| 원 PR | Native | co2-policy-research-report | 30 | 63.03% | 98.35% | 98.40% | 2 / 28 / 0 | 13 / 12 / 5 | 0 |
| 원 PR | WASM | co2-policy-research-report | 30 | 63.03% | 98.34% | 98.41% | 2 / 28 / 0 | 10 / 11 / 9 | 0 |
| 원 PR | Native | culture-arts-industry-interim-report | 338 | 46.97% | 98.58% | 99.02% | 68 / 270 / 0 | 66 / 117 / 155 | 0 |
| 원 PR | WASM | culture-arts-industry-interim-report | 338 | 46.96% | 98.59% | 98.59% | 71 / 267 / 0 | 51 / 130 / 157 | 0 |
| 원 PR | Native | derivatives-supervision-midterm-report | 113 | 84.87% | 99.02% | 99.02% | 5 / 108 / 0 | 11 / 25 / 77 | 0 |
| 원 PR | WASM | derivatives-supervision-midterm-report | 113 | 88.78% | 99.02% | 99.05% | 5 / 108 / 0 | 15 / 31 / 67 | 0 |
| 원 PR | Native | dietary-education-basic-plan | 26 | 93.47% | 99.27% | 99.41% | 5 / 21 / 0 | 6 / 16 / 4 | 0 |
| 원 PR | WASM | dietary-education-basic-plan | 26 | 93.49% | 99.26% | 99.41% | 5 / 21 / 0 | 17 / 9 / 0 | 0 |
| 원 PR | Native | dual-use-technology-proposal | 56 | 31.73% | 95.88% | 99.28% | 4 / 52 / 0 | 56 / 0 / 0 | 0 |
| 원 PR | WASM | dual-use-technology-proposal | 56 | 31.64% | 95.52% | 99.29% | 4 / 52 / 0 | 56 / 0 / 0 | 0 |
| 원 PR | Native | education-research-report | 150 | 45.54% | 95.40% | 98.74% | 30 / 120 / 0 | 18 / 132 / 0 | 0 |
| 원 PR | WASM | education-research-report | 150 | 45.66% | 95.35% | 98.70% | 9 / 141 / 0 | 24 / 125 / 1 | 0 |
| 원 PR | Native | emergency-resource-survey-form | 26 | 81.61% | 99.17% | 99.20% | 1 / 25 / 0 | 4 / 22 / 0 | 0 |
| 원 PR | WASM | emergency-resource-survey-form | 26 | 81.64% | 99.17% | 99.18% | 1 / 25 / 0 | 6 / 19 / 1 | 0 |
| 원 PR | Native | facility-use-permit-form | 2 | 84.98% | 100.00% | 100.00% | 1 / 1 / 0 | 0 / 2 / 0 | 0 |
| 원 PR | WASM | facility-use-permit-form | 2 | 85.03% | 100.00% | 100.00% | 1 / 1 / 0 | 0 / 2 / 0 | 0 |
| 원 PR | Native | functional-ingredient-policy-plan | 22 | 97.94% | 98.44% | 98.40% | 1 / 21 / 0 | 7 / 12 / 3 | 0 |
| 원 PR | WASM | functional-ingredient-policy-plan | 22 | 98.04% | 98.43% | 98.40% | 1 / 21 / 0 | 10 / 7 / 5 | 0 |
| 원 PR | Native | hanja-education-survey-report | 65 | 19.43% | 99.46% | 99.60% | 1 / 64 / 0 | 7 / 47 / 11 | 0 |
| 원 PR | WASM | hanja-education-survey-report | 65 | 19.83% | 98.92% | 99.06% | 1 / 64 / 0 | 9 / 35 / 21 | 0 |
| 원 PR | Native | health-insurance-decree-briefing | 25 | 51.05% | 99.63% | 99.64% | 2 / 23 / 0 | 12 / 12 / 1 | 0 |
| 원 PR | WASM | health-insurance-decree-briefing | 25 | 51.25% | 99.64% | 99.62% | 2 / 23 / 0 | 2 / 6 / 17 | 0 |
| 원 PR | Native | heritage-science-summary | 15 | 98.82% | 99.63% | 99.61% | 1 / 14 / 0 | 5 / 7 / 3 | 0 |
| 원 PR | WASM | heritage-science-summary | 15 | 98.55% | 99.60% | 99.64% | 1 / 14 / 0 | 6 / 5 / 4 | 0 |
| 원 PR | Native | livestock-heritage-survey-proposal | 34 | 79.62% | 91.52% | 99.60% | 17 / 17 / 0 | 28 / 5 / 1 | 0 |
| 원 PR | WASM | livestock-heritage-survey-proposal | 34 | 79.62% | 91.65% | 99.60% | 17 / 17 / 0 | 30 / 3 / 1 | 0 |
| 원 PR | Native | manufacturing-supply-trend | 36 | 99.77% | 99.80% | 99.77% | 1 / 35 / 0 | 3 / 22 / 11 | 0 |
| 원 PR | WASM | manufacturing-supply-trend | 36 | 99.79% | 99.82% | 99.79% | 0 / 36 / 0 | 6 / 23 / 7 | 0 |
| 원 PR | Native | military-design-research-proposal | 4 | 80.45% | 99.54% | 99.54% | 2 / 2 / 0 | 1 / 2 / 1 | 0 |
| 원 PR | WASM | military-design-research-proposal | 4 | 80.80% | 99.53% | 99.49% | 2 / 2 / 0 | 1 / 2 / 1 | 0 |
| 원 PR | Native | mine-cleanup-final-report | 144 | 53.33% | 99.73% | 99.77% | 2 / 142 / 0 | 84 / 52 / 8 | 0 |
| 원 PR | WASM | mine-cleanup-final-report | 144 | 53.37% | 99.75% | 99.77% | 2 / 142 / 0 | 73 / 58 / 13 | 0 |
| 원 PR | Native | national-technology-planning-report | 173 | 8.06% | 96.54% | 98.57% | 5 / 167 / 1 | 8 / 119 / 46 | 0 |
| 원 PR | WASM | national-technology-planning-report | 173 | 8.24% | 96.62% | 98.55% | 5 / 167 / 1 | 63 / 73 / 37 | 0 |
| 원 PR | Native | personnel-research-task-order | 10 | 미확인 (0/10) | 99.36% | 99.36% | 미확인 | 0 / 8 / 2 | 0 |
| 원 PR | WASM | personnel-research-task-order | 10 | 미확인 (0/10) | 99.34% | 99.10% | 미확인 | 3 / 1 / 6 | 0 |
| 원 PR | Native | pigeon-management-guide | 33 | 64.16% | 98.49% | 98.42% | 3 / 30 / 0 | 9 / 15 / 9 | 0 |
| 원 PR | WASM | pigeon-management-guide | 33 | 64.15% | 98.47% | 98.39% | 3 / 30 / 0 | 5 / 18 / 10 | 0 |
| 원 PR | Native | policy-research-committee-minutes | 18 | 99.46% | 99.75% | 99.46% | 0 / 18 / 0 | 1 / 11 / 6 | 0 |
| 원 PR | WASM | policy-research-committee-minutes | 18 | 99.46% | 99.74% | 99.46% | 0 / 18 / 0 | 15 / 1 / 2 | 0 |
| 원 PR | Native | product-recall-press-release | 12 | 84.60% | 98.40% | 98.40% | 1 / 11 / 0 | 2 / 10 / 0 | 0 |
| 원 PR | WASM | product-recall-press-release | 12 | 84.76% | 98.39% | 98.39% | 1 / 11 / 0 | 3 / 8 / 1 | 0 |
| 원 PR | Native | railway-police-fitness-standard-study | 80 | 34.06% | 98.89% | 98.43% | 6 / 74 / 0 | 24 / 14 / 42 | 0 |
| 원 PR | WASM | railway-police-fitness-standard-study | 80 | 34.06% | 98.82% | 98.28% | 6 / 74 / 0 | 28 / 13 / 39 | 0 |
| 원 PR | Native | regional-employment-survey-report | 69 | 84.37% | 97.59% | 99.41% | 6 / 63 / 0 | 6 / 62 / 1 | 0 |
| 원 PR | WASM | regional-employment-survey-report | 69 | 82.85% | 97.59% | 98.20% | 6 / 62 / 1 | 10 / 59 / 0 | 0 |
| 원 PR | Native | research-progress-checklist | 2 | 65.87% | 100.00% | 100.00% | 2 / 0 / 0 | 0 / 2 / 0 | 0 |
| 원 PR | WASM | research-progress-checklist | 2 | 64.69% | 100.00% | 99.99% | 2 / 0 / 0 | 0 / 1 / 1 | 0 |
| 원 PR | Native | smoke-free-sports-facility-study | 419 | 81.73% | 95.64% | 99.12% | 11 / 408 / 0 | 12 / 404 / 3 | 0 |
| 원 PR | WASM | smoke-free-sports-facility-study | 419 | 81.70% | 95.68% | 99.12% | 11 / 408 / 0 | 3 / 413 / 3 | 0 |
| 원 PR | Native | social-service-job-evaluation | 23 | 94.53% | 99.72% | 99.72% | 3 / 20 / 0 | 0 / 23 / 0 | 0 |
| 원 PR | WASM | social-service-job-evaluation | 23 | 94.80% | 99.72% | 99.73% | 3 / 20 / 0 | 11 / 12 / 0 | 0 |
| 원 PR | Native | sports-facility-regulation-impact-analysis | 20 | 81.20% | 99.73% | 99.62% | 2 / 18 / 0 | 0 / 18 / 2 | 0 |
| 원 PR | WASM | sports-facility-regulation-impact-analysis | 20 | 81.22% | 99.73% | 99.74% | 2 / 18 / 0 | 5 / 15 / 0 | 0 |
| 원 PR | Native | textbox-outline-numbering | 2 | 78.43% | 100.00% | 100.00% | 1 / 1 / 0 | 0 / 2 / 0 | 0 |
| 원 PR | WASM | textbox-outline-numbering | 2 | 67.32% | 100.00% | 100.00% | 2 / 0 / 0 | 0 / 2 / 0 | 0 |
| 원 PR | Native | traffic-safety-regulation-impact-analysis | 25 | 5.24% | 98.71% | 98.71% | 14 / 11 / 0 | 16 / 9 / 0 | 0 |
| 원 PR | WASM | traffic-safety-regulation-impact-analysis | 25 | 5.46% | 98.74% | 98.75% | 2 / 23 / 0 | 11 / 8 / 6 | 0 |
| 원 PR | Native | vocational-curriculum-proposal | 56 | 99.66% | 99.66% | 99.66% | 0 / 56 / 0 | 1 / 53 / 2 | 0 |
| 원 PR | WASM | vocational-curriculum-proposal | 56 | 99.65% | 99.65% | 99.65% | 0 / 56 / 0 | 1 / 50 / 5 | 0 |
| 원 PR | Native | wastewater-toxicity-summary | 68 | 54.91% | 98.27% | 98.27% | 2 / 66 / 0 | 6 / 62 / 0 | 0 |
| 원 PR | WASM | wastewater-toxicity-summary | 68 | 55.07% | 98.27% | 98.30% | 2 / 66 / 0 | 8 / 60 / 0 | 0 |
| 원 PR | Native | weather-act-amendment-briefing | 43 | 82.25% | 98.66% | 98.63% | 3 / 40 / 0 | 14 / 20 / 9 | 0 |
| 원 PR | WASM | weather-act-amendment-briefing | 43 | 82.06% | 98.66% | 98.65% | 3 / 40 / 0 | 22 / 9 / 12 | 0 |
| 원 PR | Native | women-development-oda-plan | 71 | 82.91% | 99.52% | 99.52% | 7 / 64 / 0 | 0 / 70 / 1 | 0 |
| 원 PR | WASM | women-development-oda-plan | 71 | 82.89% | 99.09% | 98.69% | 6 / 65 / 0 | 0 / 69 / 2 | 0 |
| 원 PR | Native | tacline | 2 | 98.33% | 97.90% | 98.30% | 0 / 0 / 2 | 2 / 0 / 0 | 0 |
| 원 PR | WASM | tacline | 2 | 98.34% | 97.93% | 98.31% | 0 / 0 / 2 | 2 / 0 / 0 | 0 |
| 추가 대조 | Native | hft-sharp_taegothic-probe | 4 | 97.50% | 미확인 (0/4) | 99.13% | 1 / 3 / 0 | 미확인 | 0 |
| 추가 대조 | WASM | hft-sharp_taegothic-probe | 4 | 97.53% | 미확인 (0/4) | 99.10% | 1 / 3 / 0 | 미확인 | 0 |
| 추가 대조 | Native | hft-sinmyeong_taegothic-probe | 4 | 97.99% | 미확인 (0/4) | 99.20% | 1 / 3 / 0 | 미확인 | 0 |
| 추가 대조 | WASM | hft-sinmyeong_taegothic-probe | 4 | 98.04% | 미확인 (0/4) | 99.17% | 1 / 3 / 0 | 미확인 | 0 |
| 추가 대조 | Native | aift | 74 | 20.43% | 미확인 (0/74) | 98.49% | 2 / 72 / 0 | 미확인 | 0 |
| 추가 대조 | WASM | aift | 74 | 20.70% | 미확인 (0/74) | 98.50% | 2 / 72 / 0 | 미확인 | 0 |
| 추가 대조 | Native | end-run-two-lines | 2 | 64.18% | 미확인 (0/2) | 100.00% | 1 / 1 / 0 | 미확인 | 0 |
| 추가 대조 | WASM | end-run-two-lines | 2 | 62.77% | 미확인 (0/2) | 100.00% | 1 / 1 / 0 | 미확인 | 0 |
| 추가 대조 | Native | exam_math | 20 | 98.39% | 미확인 (0/20) | 98.39% | 0 / 20 / 0 | 미확인 | 0 |
| 추가 대조 | WASM | exam_math | 20 | 98.60% | 미확인 (0/20) | 98.60% | 0 / 20 / 0 | 미확인 | 0 |
| 추가 대조 | Native | exam_math_no | 20 | 98.37% | 미확인 (0/20) | 98.37% | 0 / 20 / 0 | 미확인 | 0 |
| 추가 대조 | WASM | exam_math_no | 20 | 98.57% | 미확인 (0/20) | 98.57% | 0 / 20 / 0 | 미확인 | 0 |
| 추가 대조 | Native | sample-document | 2 | 64.18% | 미확인 (0/2) | 100.00% | 1 / 1 / 0 | 미확인 | 0 |
| 추가 대조 | WASM | sample-document | 2 | 62.77% | 미확인 (0/2) | 100.00% | 1 / 1 / 0 | 미확인 | 0 |

</details>

<details>
<summary>하락 또는 후보 98% 미만인 쪽 (888건)</summary>

| 입력 | 경로 | 쪽 | 기준 | 원 PR | 후보 | 기준 대비 | 원 PR 대비 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| authority-delegation-table | Native | 4 | 미확인 | 99.97% | 99.96% | 미확인 | -0.01%p |
| childcare-accreditation-study | Native | 29 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| childcare-accreditation-study | Native | 74 | 99.97% | 99.98% | 99.97% | +0.00%p | -0.01%p |
| childcare-accreditation-study | Native | 75 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| childcare-accreditation-study | Native | 94 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| childcare-accreditation-study | Native | 95 | 99.98% | 99.99% | 99.98% | +0.00%p | -0.01%p |
| childcare-accreditation-study | Native | 128 | 99.91% | 99.99% | 99.91% | +0.00%p | -0.08%p |
| childcare-accreditation-study | Native | 133 | 99.96% | 100.00% | 99.96% | +0.00%p | -0.04%p |
| childcare-accreditation-study | Native | 134 | 99.97% | 99.99% | 99.97% | +0.00%p | -0.02%p |
| childcare-accreditation-study | Native | 135 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| childcare-accreditation-study | Native | 136 | 99.97% | 99.99% | 99.97% | +0.00%p | -0.02%p |
| childcare-accreditation-study | Native | 138 | 99.96% | 99.97% | 99.96% | +0.00%p | -0.01%p |
| childcare-accreditation-study | Native | 139 | 99.88% | 99.97% | 99.88% | +0.00%p | -0.09%p |
| childcare-accreditation-study | Native | 140 | 99.98% | 99.99% | 99.98% | +0.00%p | -0.01%p |
| childcare-accreditation-study | Native | 141 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| childcare-accreditation-study | Native | 143 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| childcare-accreditation-study | Native | 144 | 99.97% | 100.00% | 99.97% | +0.00%p | -0.03%p |
| childcare-accreditation-study | Native | 155 | 99.77% | 99.78% | 99.77% | +0.00%p | -0.01%p |
| childcare-accreditation-study | Native | 159 | 99.76% | 99.78% | 99.76% | +0.00%p | -0.02%p |
| childcare-accreditation-study | Native | 160 | 99.90% | 99.92% | 99.90% | +0.00%p | -0.02%p |
| childcare-accreditation-study | Native | 177 | 99.95% | 99.96% | 99.95% | +0.00%p | -0.01%p |
| childcare-accreditation-study | Native | 184 | 99.49% | 99.50% | 99.49% | +0.00%p | -0.01%p |
| childcare-accreditation-study | Native | 191 | 97.77% | 99.74% | 99.62% | +1.85%p | -0.12%p |
| childcare-accreditation-study | Native | 198 | 90.13% | 99.19% | 99.18% | +9.05%p | -0.01%p |
| childcare-accreditation-study | Native | 199 | 98.30% | 99.78% | 99.71% | +1.41%p | -0.07%p |
| childcare-accreditation-study | WASM | 1 | 99.88% | 99.91% | 99.88% | +0.00%p | -0.03%p |
| childcare-accreditation-study | WASM | 24 | 99.95% | 99.96% | 99.95% | +0.00%p | -0.01%p |
| childcare-accreditation-study | WASM | 45 | 99.95% | 99.96% | 99.95% | +0.00%p | -0.01%p |
| childcare-accreditation-study | WASM | 74 | 99.87% | 99.88% | 99.87% | +0.00%p | -0.01%p |
| childcare-accreditation-study | WASM | 75 | 99.97% | 99.98% | 99.97% | +0.00%p | -0.01%p |
| childcare-accreditation-study | WASM | 92 | 99.95% | 99.96% | 99.95% | +0.00%p | -0.01%p |
| childcare-accreditation-study | WASM | 94 | 99.94% | 99.95% | 99.94% | +0.00%p | -0.01%p |
| childcare-accreditation-study | WASM | 95 | 99.78% | 99.81% | 99.78% | +0.00%p | -0.03%p |
| childcare-accreditation-study | WASM | 96 | 99.89% | 99.90% | 99.89% | +0.00%p | -0.01%p |
| childcare-accreditation-study | WASM | 104 | 99.88% | 99.89% | 99.88% | +0.00%p | -0.01%p |
| childcare-accreditation-study | WASM | 128 | 99.86% | 99.93% | 99.86% | +0.00%p | -0.07%p |
| childcare-accreditation-study | WASM | 133 | 99.95% | 99.98% | 99.95% | +0.00%p | -0.03%p |
| childcare-accreditation-study | WASM | 134 | 99.91% | 99.93% | 99.91% | +0.00%p | -0.02%p |
| childcare-accreditation-study | WASM | 135 | 99.92% | 99.93% | 99.92% | +0.00%p | -0.01%p |
| childcare-accreditation-study | WASM | 136 | 99.97% | 100.00% | 99.97% | +0.00%p | -0.03%p |
| childcare-accreditation-study | WASM | 138 | 99.91% | 99.94% | 99.91% | +0.00%p | -0.03%p |
| childcare-accreditation-study | WASM | 139 | 99.85% | 99.93% | 99.85% | +0.00%p | -0.08%p |
| childcare-accreditation-study | WASM | 140 | 99.93% | 99.94% | 99.93% | +0.00%p | -0.01%p |
| childcare-accreditation-study | WASM | 141 | 99.97% | 99.99% | 99.97% | +0.00%p | -0.02%p |
| childcare-accreditation-study | WASM | 143 | 99.92% | 99.94% | 99.92% | +0.00%p | -0.02%p |
| childcare-accreditation-study | WASM | 144 | 99.97% | 100.00% | 99.97% | +0.00%p | -0.03%p |
| childcare-accreditation-study | WASM | 170 | 92.36% | 99.96% | 99.95% | +7.59%p | -0.01%p |
| childcare-accreditation-study | WASM | 177 | 99.95% | 99.96% | 99.95% | +0.00%p | -0.01%p |
| childcare-accreditation-study | WASM | 191 | 97.65% | 99.73% | 99.67% | +2.02%p | -0.06%p |
| childcare-accreditation-study | WASM | 198 | 90.31% | 99.32% | 99.24% | +8.93%p | -0.08%p |
| co2-policy-research-report | Native | 10 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| co2-policy-research-report | Native | 11 | 99.97% | 100.00% | 99.97% | +0.00%p | -0.03%p |
| co2-policy-research-report | Native | 12 | 99.94% | 99.99% | 99.94% | +0.00%p | -0.05%p |
| co2-policy-research-report | Native | 23 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| co2-policy-research-report | Native | 30 | 99.92% | 99.93% | 99.92% | +0.00%p | -0.01%p |
| co2-policy-research-report | WASM | 5 | 99.96% | 99.97% | 99.96% | +0.00%p | -0.01%p |
| co2-policy-research-report | WASM | 7 | 99.95% | 99.96% | 99.95% | +0.00%p | -0.01%p |
| co2-policy-research-report | WASM | 8 | 99.98% | 99.99% | 99.98% | +0.00%p | -0.01%p |
| co2-policy-research-report | WASM | 9 | 99.96% | 99.98% | 99.96% | +0.00%p | -0.02%p |
| co2-policy-research-report | WASM | 12 | 99.94% | 100.00% | 99.94% | +0.00%p | -0.06%p |
| co2-policy-research-report | WASM | 21 | 63.03% | 100.00% | 99.99% | +36.96%p | -0.01%p |
| co2-policy-research-report | WASM | 23 | 99.98% | 99.99% | 99.98% | +0.00%p | -0.01%p |
| co2-policy-research-report | WASM | 28 | 99.73% | 99.74% | 99.73% | +0.00%p | -0.01%p |
| co2-policy-research-report | WASM | 30 | 99.87% | 99.94% | 99.87% | +0.00%p | -0.07%p |
| culture-arts-industry-interim-report | Native | 1 | 99.80% | 99.81% | 99.80% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | Native | 2 | 99.87% | 99.88% | 99.87% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | Native | 5 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | Native | 6 | 99.93% | 99.98% | 99.94% | +0.01%p | -0.04%p |
| culture-arts-industry-interim-report | Native | 8 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | Native | 10 | 99.93% | 99.99% | 99.93% | +0.00%p | -0.06%p |
| culture-arts-industry-interim-report | Native | 11 | 99.85% | 99.99% | 99.85% | +0.00%p | -0.14%p |
| culture-arts-industry-interim-report | Native | 12 | 99.83% | 99.89% | 99.83% | +0.00%p | -0.06%p |
| culture-arts-industry-interim-report | Native | 13 | 99.89% | 99.98% | 99.90% | +0.01%p | -0.08%p |
| culture-arts-industry-interim-report | Native | 14 | 99.86% | 99.98% | 99.86% | +0.00%p | -0.12%p |
| culture-arts-industry-interim-report | Native | 15 | 99.96% | 100.00% | 99.97% | +0.01%p | -0.03%p |
| culture-arts-industry-interim-report | Native | 16 | 99.87% | 99.97% | 99.96% | +0.09%p | -0.01%p |
| culture-arts-industry-interim-report | Native | 20 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | Native | 25 | 99.89% | 99.98% | 99.89% | +0.00%p | -0.09%p |
| culture-arts-industry-interim-report | Native | 26 | 99.97% | 99.99% | 99.97% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | Native | 30 | 99.96% | 99.99% | 99.96% | +0.00%p | -0.03%p |
| culture-arts-industry-interim-report | Native | 32 | 99.97% | 100.00% | 99.97% | +0.00%p | -0.03%p |
| culture-arts-industry-interim-report | Native | 34 | 99.98% | 99.99% | 99.98% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | Native | 35 | 99.97% | 99.98% | 99.97% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | Native | 36 | 99.98% | 99.99% | 99.98% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | Native | 44 | 99.96% | 100.00% | 99.96% | +0.00%p | -0.04%p |
| culture-arts-industry-interim-report | Native | 46 | 99.97% | 99.99% | 99.97% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | Native | 48 | 99.05% | 99.09% | 99.05% | +0.00%p | -0.04%p |
| culture-arts-industry-interim-report | Native | 56 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | Native | 63 | 99.87% | 99.90% | 99.87% | +0.00%p | -0.03%p |
| culture-arts-industry-interim-report | Native | 64 | 99.82% | 99.88% | 99.82% | +0.00%p | -0.06%p |
| culture-arts-industry-interim-report | Native | 65 | 99.81% | 99.83% | 99.81% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | Native | 66 | 99.84% | 99.86% | 99.84% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | Native | 67 | 99.79% | 99.82% | 99.79% | +0.00%p | -0.03%p |
| culture-arts-industry-interim-report | Native | 68 | 99.90% | 99.91% | 99.90% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | Native | 69 | 99.98% | 99.99% | 99.98% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | Native | 70 | 99.96% | 99.97% | 99.96% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | Native | 71 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | Native | 83 | 99.98% | 100.00% | 99.99% | +0.01%p | -0.01%p |
| culture-arts-industry-interim-report | Native | 85 | 99.92% | 99.96% | 99.92% | +0.00%p | -0.04%p |
| culture-arts-industry-interim-report | Native | 87 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | Native | 88 | 99.85% | 99.97% | 99.85% | +0.00%p | -0.12%p |
| culture-arts-industry-interim-report | Native | 89 | 99.87% | 99.96% | 99.87% | +0.00%p | -0.09%p |
| culture-arts-industry-interim-report | Native | 90 | 99.92% | 99.99% | 99.92% | +0.00%p | -0.07%p |
| culture-arts-industry-interim-report | Native | 91 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | Native | 92 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | Native | 95 | 99.77% | 99.96% | 99.77% | +0.00%p | -0.19%p |
| culture-arts-industry-interim-report | Native | 96 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | Native | 97 | 99.96% | 100.00% | 99.98% | +0.02%p | -0.02%p |
| culture-arts-industry-interim-report | Native | 98 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | Native | 99 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | Native | 100 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | Native | 101 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | Native | 102 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | Native | 105 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | Native | 106 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | Native | 108 | 99.96% | 100.00% | 99.96% | +0.00%p | -0.04%p |
| culture-arts-industry-interim-report | Native | 110 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | Native | 111 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | Native | 112 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | Native | 113 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | Native | 114 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | Native | 115 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | Native | 116 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | Native | 117 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | Native | 118 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | Native | 119 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | Native | 120 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | Native | 121 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | Native | 122 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | Native | 123 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | Native | 124 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | Native | 125 | 99.97% | 100.00% | 99.97% | +0.00%p | -0.03%p |
| culture-arts-industry-interim-report | Native | 126 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | Native | 132 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | Native | 133 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | Native | 134 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | Native | 135 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | Native | 136 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | Native | 137 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | Native | 138 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | Native | 139 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | Native | 140 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | Native | 141 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | Native | 142 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | Native | 143 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | Native | 144 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | Native | 145 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | Native | 146 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | Native | 147 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | Native | 148 | 99.97% | 100.00% | 99.97% | +0.00%p | -0.03%p |
| culture-arts-industry-interim-report | Native | 149 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | Native | 150 | 99.28% | 100.00% | 99.60% | +0.32%p | -0.40%p |
| culture-arts-industry-interim-report | Native | 151 | 99.95% | 100.00% | 99.95% | +0.00%p | -0.05%p |
| culture-arts-industry-interim-report | Native | 152 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | Native | 155 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | Native | 156 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | Native | 157 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | Native | 158 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | Native | 159 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | Native | 160 | 99.80% | 100.00% | 99.80% | +0.00%p | -0.20%p |
| culture-arts-industry-interim-report | Native | 161 | 99.97% | 100.00% | 99.97% | +0.00%p | -0.03%p |
| culture-arts-industry-interim-report | Native | 162 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | Native | 163 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | Native | 164 | 99.97% | 100.00% | 99.97% | +0.00%p | -0.03%p |
| culture-arts-industry-interim-report | Native | 165 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | Native | 166 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | Native | 167 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | Native | 179 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | Native | 180 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | Native | 183 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | Native | 189 | 99.97% | 100.00% | 99.97% | +0.00%p | -0.03%p |
| culture-arts-industry-interim-report | Native | 190 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | Native | 191 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | Native | 192 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | Native | 193 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | Native | 195 | 99.97% | 99.99% | 99.97% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | Native | 197 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | Native | 198 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | Native | 199 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | Native | 201 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | Native | 202 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | Native | 203 | 99.97% | 100.00% | 99.97% | +0.00%p | -0.03%p |
| culture-arts-industry-interim-report | Native | 204 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | Native | 207 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | Native | 212 | 99.97% | 100.00% | 99.97% | +0.00%p | -0.03%p |
| culture-arts-industry-interim-report | Native | 213 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | Native | 216 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | Native | 217 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | Native | 218 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | Native | 219 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | Native | 222 | 99.90% | 99.96% | 99.92% | +0.02%p | -0.04%p |
| culture-arts-industry-interim-report | Native | 223 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | Native | 226 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | Native | 229 | 99.82% | 100.00% | 99.99% | +0.17%p | -0.01%p |
| culture-arts-industry-interim-report | Native | 230 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | Native | 231 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | Native | 232 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | Native | 234 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | Native | 241 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | Native | 256 | 99.96% | 100.00% | 99.99% | +0.03%p | -0.01%p |
| culture-arts-industry-interim-report | Native | 257 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | Native | 259 | 99.97% | 99.99% | 99.97% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | Native | 262 | 99.96% | 99.99% | 99.96% | +0.00%p | -0.03%p |
| culture-arts-industry-interim-report | Native | 263 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | Native | 264 | 99.96% | 99.99% | 99.96% | +0.00%p | -0.03%p |
| culture-arts-industry-interim-report | Native | 267 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | Native | 268 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | Native | 269 | 99.98% | 99.99% | 99.98% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | Native | 278 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | Native | 284 | 99.62% | 99.88% | 99.62% | +0.00%p | -0.26%p |
| culture-arts-industry-interim-report | Native | 292 | 98.96% | 100.00% | 99.76% | +0.80%p | -0.24%p |
| culture-arts-industry-interim-report | Native | 294 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | Native | 299 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | Native | 304 | 99.51% | 99.55% | 99.51% | +0.00%p | -0.04%p |
| culture-arts-industry-interim-report | Native | 307 | 92.85% | 100.00% | 99.97% | +7.12%p | -0.03%p |
| culture-arts-industry-interim-report | Native | 311 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | Native | 315 | 55.53% | 100.00% | 99.99% | +44.46%p | -0.01%p |
| culture-arts-industry-interim-report | Native | 318 | 48.50% | 100.00% | 99.98% | +51.48%p | -0.02%p |
| culture-arts-industry-interim-report | Native | 338 | 95.66% | 99.74% | 99.63% | +3.97%p | -0.11%p |
| culture-arts-industry-interim-report | WASM | 2 | 99.87% | 99.88% | 99.87% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | WASM | 5 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | WASM | 6 | 99.94% | 99.98% | 99.94% | +0.00%p | -0.04%p |
| culture-arts-industry-interim-report | WASM | 8 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | WASM | 10 | 99.93% | 99.99% | 99.93% | +0.00%p | -0.06%p |
| culture-arts-industry-interim-report | WASM | 11 | 99.85% | 99.99% | 99.85% | +0.00%p | -0.14%p |
| culture-arts-industry-interim-report | WASM | 12 | 99.83% | 99.90% | 99.83% | +0.00%p | -0.07%p |
| culture-arts-industry-interim-report | WASM | 13 | 99.90% | 99.98% | 99.90% | +0.00%p | -0.08%p |
| culture-arts-industry-interim-report | WASM | 14 | 99.86% | 99.97% | 99.86% | +0.00%p | -0.11%p |
| culture-arts-industry-interim-report | WASM | 15 | 99.97% | 100.00% | 99.97% | +0.00%p | -0.03%p |
| culture-arts-industry-interim-report | WASM | 16 | 99.84% | 99.97% | 99.96% | +0.12%p | -0.01%p |
| culture-arts-industry-interim-report | WASM | 19 | 99.96% | 100.00% | 99.96% | +0.00%p | -0.04%p |
| culture-arts-industry-interim-report | WASM | 23 | 99.84% | 99.96% | 99.90% | +0.06%p | -0.06%p |
| culture-arts-industry-interim-report | WASM | 25 | 99.89% | 99.97% | 99.89% | +0.00%p | -0.08%p |
| culture-arts-industry-interim-report | WASM | 26 | 99.97% | 99.99% | 99.97% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | WASM | 28 | 99.82% | 99.87% | 99.82% | +0.00%p | -0.05%p |
| culture-arts-industry-interim-report | WASM | 29 | 99.92% | 99.99% | 99.92% | +0.00%p | -0.07%p |
| culture-arts-industry-interim-report | WASM | 30 | 99.96% | 99.98% | 99.96% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | WASM | 32 | 99.97% | 99.99% | 99.97% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | WASM | 34 | 99.91% | 99.99% | 99.91% | +0.00%p | -0.08%p |
| culture-arts-industry-interim-report | WASM | 35 | 99.93% | 99.99% | 99.93% | +0.00%p | -0.06%p |
| culture-arts-industry-interim-report | WASM | 36 | 99.98% | 99.99% | 99.98% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | WASM | 37 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | WASM | 38 | 99.92% | 99.96% | 99.92% | +0.00%p | -0.04%p |
| culture-arts-industry-interim-report | WASM | 44 | 99.96% | 100.00% | 99.96% | +0.00%p | -0.04%p |
| culture-arts-industry-interim-report | WASM | 48 | 99.05% | 99.14% | 99.05% | +0.00%p | -0.09%p |
| culture-arts-industry-interim-report | WASM | 56 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | WASM | 63 | 99.87% | 99.90% | 99.87% | +0.00%p | -0.03%p |
| culture-arts-industry-interim-report | WASM | 64 | 99.82% | 99.88% | 99.82% | +0.00%p | -0.06%p |
| culture-arts-industry-interim-report | WASM | 65 | 99.81% | 99.84% | 99.81% | +0.00%p | -0.03%p |
| culture-arts-industry-interim-report | WASM | 66 | 99.84% | 99.86% | 99.84% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | WASM | 67 | 99.79% | 99.83% | 99.79% | +0.00%p | -0.04%p |
| culture-arts-industry-interim-report | WASM | 68 | 99.90% | 99.91% | 99.90% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | WASM | 70 | 99.96% | 99.97% | 99.96% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | WASM | 71 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | WASM | 72 | 99.93% | 99.94% | 99.93% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | WASM | 83 | 99.96% | 100.00% | 99.99% | +0.03%p | -0.01%p |
| culture-arts-industry-interim-report | WASM | 85 | 99.89% | 99.96% | 99.94% | +0.05%p | -0.02%p |
| culture-arts-industry-interim-report | WASM | 87 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | WASM | 88 | 99.85% | 99.96% | 99.85% | +0.00%p | -0.11%p |
| culture-arts-industry-interim-report | WASM | 89 | 99.87% | 99.95% | 99.87% | +0.00%p | -0.08%p |
| culture-arts-industry-interim-report | WASM | 90 | 99.88% | 100.00% | 99.92% | +0.04%p | -0.08%p |
| culture-arts-industry-interim-report | WASM | 91 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | WASM | 92 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | WASM | 95 | 99.77% | 99.95% | 99.77% | +0.00%p | -0.18%p |
| culture-arts-industry-interim-report | WASM | 96 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | WASM | 97 | 99.95% | 100.00% | 99.98% | +0.03%p | -0.02%p |
| culture-arts-industry-interim-report | WASM | 98 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | WASM | 99 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | WASM | 100 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | WASM | 101 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | WASM | 105 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | WASM | 106 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | WASM | 108 | 99.96% | 100.00% | 99.96% | +0.00%p | -0.04%p |
| culture-arts-industry-interim-report | WASM | 110 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | WASM | 111 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | WASM | 112 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | WASM | 113 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | WASM | 114 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | WASM | 115 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | WASM | 116 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | WASM | 117 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | WASM | 118 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | WASM | 119 | 99.98% | 99.99% | 99.98% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | WASM | 120 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | WASM | 121 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | WASM | 122 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | WASM | 123 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | WASM | 124 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | WASM | 125 | 99.97% | 100.00% | 99.97% | +0.00%p | -0.03%p |
| culture-arts-industry-interim-report | WASM | 126 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | WASM | 132 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | WASM | 133 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | WASM | 134 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | WASM | 135 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | WASM | 136 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | WASM | 137 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | WASM | 138 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | WASM | 139 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | WASM | 140 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | WASM | 141 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | WASM | 142 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | WASM | 143 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | WASM | 144 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | WASM | 145 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | WASM | 146 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | WASM | 147 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | WASM | 148 | 99.97% | 100.00% | 99.97% | +0.00%p | -0.03%p |
| culture-arts-industry-interim-report | WASM | 149 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | WASM | 150 | 99.24% | 100.00% | 99.60% | +0.36%p | -0.40%p |
| culture-arts-industry-interim-report | WASM | 151 | 99.95% | 100.00% | 99.95% | +0.00%p | -0.05%p |
| culture-arts-industry-interim-report | WASM | 152 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | WASM | 155 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | WASM | 156 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | WASM | 157 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | WASM | 158 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | WASM | 160 | 99.80% | 100.00% | 99.80% | +0.00%p | -0.20%p |
| culture-arts-industry-interim-report | WASM | 161 | 99.97% | 100.00% | 99.97% | +0.00%p | -0.03%p |
| culture-arts-industry-interim-report | WASM | 162 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | WASM | 163 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | WASM | 164 | 99.97% | 100.00% | 99.97% | +0.00%p | -0.03%p |
| culture-arts-industry-interim-report | WASM | 165 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | WASM | 166 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | WASM | 167 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | WASM | 179 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | WASM | 180 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | WASM | 183 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | WASM | 189 | 99.97% | 100.00% | 99.97% | +0.00%p | -0.03%p |
| culture-arts-industry-interim-report | WASM | 190 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | WASM | 191 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | WASM | 192 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | WASM | 193 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | WASM | 195 | 99.97% | 99.99% | 99.97% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | WASM | 197 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | WASM | 198 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | WASM | 199 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | WASM | 201 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | WASM | 202 | 99.93% | 100.00% | 99.98% | +0.05%p | -0.02%p |
| culture-arts-industry-interim-report | WASM | 203 | 99.97% | 100.00% | 99.97% | +0.00%p | -0.03%p |
| culture-arts-industry-interim-report | WASM | 204 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | WASM | 207 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | WASM | 212 | 99.97% | 100.00% | 99.97% | +0.00%p | -0.03%p |
| culture-arts-industry-interim-report | WASM | 213 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | WASM | 216 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | WASM | 217 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | WASM | 218 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | WASM | 219 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | WASM | 222 | 99.90% | 99.96% | 99.92% | +0.02%p | -0.04%p |
| culture-arts-industry-interim-report | WASM | 226 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | WASM | 227 | 99.97% | 100.00% | 99.97% | +0.00%p | -0.03%p |
| culture-arts-industry-interim-report | WASM | 229 | 99.79% | 100.00% | 99.99% | +0.20%p | -0.01%p |
| culture-arts-industry-interim-report | WASM | 230 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | WASM | 232 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | WASM | 234 | 99.94% | 100.00% | 99.98% | +0.04%p | -0.02%p |
| culture-arts-industry-interim-report | WASM | 256 | 99.93% | 100.00% | 99.99% | +0.06%p | -0.01%p |
| culture-arts-industry-interim-report | WASM | 257 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | WASM | 259 | 99.97% | 100.00% | 99.97% | +0.00%p | -0.03%p |
| culture-arts-industry-interim-report | WASM | 261 | 99.91% | 99.99% | 99.98% | +0.07%p | -0.01%p |
| culture-arts-industry-interim-report | WASM | 262 | 99.96% | 99.99% | 99.96% | +0.00%p | -0.03%p |
| culture-arts-industry-interim-report | WASM | 263 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | WASM | 264 | 99.96% | 99.99% | 99.96% | +0.00%p | -0.03%p |
| culture-arts-industry-interim-report | WASM | 265 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | WASM | 266 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | WASM | 267 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | WASM | 268 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | WASM | 269 | 99.98% | 99.99% | 99.98% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | WASM | 278 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | WASM | 284 | 99.62% | 99.89% | 99.62% | +0.00%p | -0.27%p |
| culture-arts-industry-interim-report | WASM | 292 | 98.95% | 100.00% | 99.76% | +0.81%p | -0.24%p |
| culture-arts-industry-interim-report | WASM | 294 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| culture-arts-industry-interim-report | WASM | 299 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | WASM | 304 | 99.51% | 99.56% | 99.51% | +0.00%p | -0.05%p |
| culture-arts-industry-interim-report | WASM | 307 | 92.85% | 100.00% | 99.97% | +7.12%p | -0.03%p |
| culture-arts-industry-interim-report | WASM | 311 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| culture-arts-industry-interim-report | WASM | 315 | 55.52% | 100.00% | 99.99% | +44.47%p | -0.01%p |
| culture-arts-industry-interim-report | WASM | 318 | 48.50% | 100.00% | 99.98% | +51.48%p | -0.02%p |
| culture-arts-industry-interim-report | WASM | 338 | 95.64% | 99.71% | 99.65% | +4.01%p | -0.06%p |
| derivatives-supervision-midterm-report | Native | 1 | 99.97% | 99.99% | 99.97% | +0.00%p | -0.02%p |
| derivatives-supervision-midterm-report | Native | 26 | 99.97% | 100.00% | 99.97% | +0.00%p | -0.03%p |
| derivatives-supervision-midterm-report | Native | 28 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| derivatives-supervision-midterm-report | Native | 29 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| derivatives-supervision-midterm-report | Native | 30 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| derivatives-supervision-midterm-report | Native | 31 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| derivatives-supervision-midterm-report | Native | 32 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| derivatives-supervision-midterm-report | Native | 34 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| derivatives-supervision-midterm-report | Native | 38 | 99.91% | 99.99% | 99.91% | +0.00%p | -0.08%p |
| derivatives-supervision-midterm-report | Native | 39 | 99.91% | 100.00% | 99.91% | +0.00%p | -0.09%p |
| derivatives-supervision-midterm-report | Native | 40 | 99.81% | 99.86% | 99.81% | +0.00%p | -0.05%p |
| derivatives-supervision-midterm-report | Native | 41 | 99.47% | 99.57% | 99.47% | +0.00%p | -0.10%p |
| derivatives-supervision-midterm-report | Native | 42 | 99.92% | 100.00% | 99.92% | +0.00%p | -0.08%p |
| derivatives-supervision-midterm-report | Native | 43 | 99.95% | 100.00% | 99.95% | +0.00%p | -0.05%p |
| derivatives-supervision-midterm-report | Native | 44 | 99.89% | 99.95% | 99.89% | +0.00%p | -0.06%p |
| derivatives-supervision-midterm-report | Native | 45 | 99.90% | 99.94% | 99.90% | +0.00%p | -0.04%p |
| derivatives-supervision-midterm-report | Native | 46 | 84.87% | 99.89% | 99.85% | +14.98%p | -0.04%p |
| derivatives-supervision-midterm-report | Native | 47 | 99.97% | 100.00% | 99.97% | +0.00%p | -0.03%p |
| derivatives-supervision-midterm-report | Native | 48 | 99.91% | 99.94% | 99.91% | +0.00%p | -0.03%p |
| derivatives-supervision-midterm-report | Native | 49 | 99.92% | 99.98% | 99.92% | +0.00%p | -0.06%p |
| derivatives-supervision-midterm-report | Native | 50 | 99.84% | 99.94% | 99.84% | +0.00%p | -0.10%p |
| derivatives-supervision-midterm-report | Native | 51 | 99.87% | 100.00% | 99.87% | +0.00%p | -0.13%p |
| derivatives-supervision-midterm-report | Native | 52 | 99.85% | 99.99% | 99.85% | +0.00%p | -0.14%p |
| derivatives-supervision-midterm-report | Native | 53 | 99.81% | 99.84% | 99.81% | +0.00%p | -0.03%p |
| derivatives-supervision-midterm-report | Native | 54 | 99.91% | 100.00% | 99.91% | +0.00%p | -0.09%p |
| derivatives-supervision-midterm-report | Native | 55 | 99.85% | 99.94% | 99.85% | +0.00%p | -0.09%p |
| derivatives-supervision-midterm-report | Native | 56 | 99.91% | 100.00% | 99.91% | +0.00%p | -0.09%p |
| derivatives-supervision-midterm-report | Native | 57 | 99.91% | 99.97% | 99.91% | +0.00%p | -0.06%p |
| derivatives-supervision-midterm-report | Native | 58 | 99.81% | 99.88% | 99.81% | +0.00%p | -0.07%p |
| derivatives-supervision-midterm-report | Native | 59 | 99.83% | 99.93% | 99.83% | +0.00%p | -0.10%p |
| derivatives-supervision-midterm-report | Native | 60 | 99.96% | 99.99% | 99.96% | +0.00%p | -0.03%p |
| derivatives-supervision-midterm-report | Native | 61 | 99.90% | 99.99% | 99.90% | +0.00%p | -0.09%p |
| derivatives-supervision-midterm-report | Native | 62 | 99.92% | 100.00% | 99.92% | +0.00%p | -0.08%p |
| derivatives-supervision-midterm-report | Native | 63 | 99.90% | 100.00% | 99.90% | +0.00%p | -0.10%p |
| derivatives-supervision-midterm-report | Native | 64 | 99.84% | 99.94% | 99.84% | +0.00%p | -0.10%p |
| derivatives-supervision-midterm-report | Native | 65 | 99.76% | 99.77% | 99.76% | +0.00%p | -0.01%p |
| derivatives-supervision-midterm-report | Native | 66 | 99.88% | 100.00% | 99.88% | +0.00%p | -0.12%p |
| derivatives-supervision-midterm-report | Native | 67 | 99.95% | 100.00% | 99.95% | +0.00%p | -0.05%p |
| derivatives-supervision-midterm-report | Native | 68 | 99.88% | 100.00% | 99.88% | +0.00%p | -0.12%p |
| derivatives-supervision-midterm-report | Native | 70 | 99.94% | 99.99% | 99.94% | +0.00%p | -0.05%p |
| derivatives-supervision-midterm-report | Native | 71 | 99.93% | 99.96% | 99.93% | +0.00%p | -0.03%p |
| derivatives-supervision-midterm-report | Native | 73 | 99.95% | 99.98% | 99.95% | +0.00%p | -0.03%p |
| derivatives-supervision-midterm-report | Native | 75 | 99.86% | 99.98% | 99.86% | +0.00%p | -0.12%p |
| derivatives-supervision-midterm-report | Native | 76 | 99.91% | 100.00% | 99.91% | +0.00%p | -0.09%p |
| derivatives-supervision-midterm-report | Native | 77 | 99.95% | 99.98% | 99.95% | +0.00%p | -0.03%p |
| derivatives-supervision-midterm-report | Native | 78 | 99.89% | 100.00% | 99.89% | +0.00%p | -0.11%p |
| derivatives-supervision-midterm-report | Native | 79 | 99.94% | 100.00% | 99.94% | +0.00%p | -0.06%p |
| derivatives-supervision-midterm-report | Native | 80 | 99.94% | 100.00% | 99.94% | +0.00%p | -0.06%p |
| derivatives-supervision-midterm-report | Native | 81 | 99.92% | 99.99% | 99.92% | +0.00%p | -0.07%p |
| derivatives-supervision-midterm-report | Native | 82 | 99.89% | 100.00% | 99.89% | +0.00%p | -0.11%p |
| derivatives-supervision-midterm-report | Native | 83 | 99.95% | 100.00% | 99.95% | +0.00%p | -0.05%p |
| derivatives-supervision-midterm-report | Native | 84 | 99.95% | 100.00% | 99.95% | +0.00%p | -0.05%p |
| derivatives-supervision-midterm-report | Native | 85 | 99.85% | 100.00% | 99.85% | +0.00%p | -0.15%p |
| derivatives-supervision-midterm-report | Native | 86 | 99.83% | 99.94% | 99.83% | +0.00%p | -0.11%p |
| derivatives-supervision-midterm-report | Native | 87 | 99.86% | 99.99% | 99.86% | +0.00%p | -0.13%p |
| derivatives-supervision-midterm-report | Native | 88 | 99.90% | 100.00% | 99.90% | +0.00%p | -0.10%p |
| derivatives-supervision-midterm-report | Native | 89 | 99.71% | 99.73% | 99.71% | +0.00%p | -0.02%p |
| derivatives-supervision-midterm-report | Native | 90 | 99.63% | 99.64% | 99.63% | +0.00%p | -0.01%p |
| derivatives-supervision-midterm-report | Native | 92 | 88.96% | 99.70% | 99.69% | +10.73%p | -0.01%p |
| derivatives-supervision-midterm-report | Native | 93 | 99.89% | 99.99% | 99.89% | +0.00%p | -0.10%p |
| derivatives-supervision-midterm-report | Native | 94 | 99.89% | 100.00% | 99.89% | +0.00%p | -0.11%p |
| derivatives-supervision-midterm-report | Native | 95 | 99.89% | 99.99% | 99.89% | +0.00%p | -0.10%p |
| derivatives-supervision-midterm-report | Native | 96 | 99.92% | 100.00% | 99.92% | +0.00%p | -0.08%p |
| derivatives-supervision-midterm-report | Native | 98 | 99.81% | 99.85% | 99.81% | +0.00%p | -0.04%p |
| derivatives-supervision-midterm-report | Native | 99 | 99.93% | 100.00% | 99.93% | +0.00%p | -0.07%p |
| derivatives-supervision-midterm-report | Native | 100 | 99.92% | 100.00% | 99.92% | +0.00%p | -0.08%p |
| derivatives-supervision-midterm-report | Native | 101 | 99.93% | 100.00% | 99.93% | +0.00%p | -0.07%p |
| derivatives-supervision-midterm-report | Native | 102 | 99.91% | 100.00% | 99.91% | +0.00%p | -0.09%p |
| derivatives-supervision-midterm-report | Native | 103 | 99.92% | 100.00% | 99.92% | +0.00%p | -0.08%p |
| derivatives-supervision-midterm-report | Native | 104 | 99.89% | 100.00% | 99.89% | +0.00%p | -0.11%p |
| derivatives-supervision-midterm-report | Native | 105 | 99.94% | 100.00% | 99.94% | +0.00%p | -0.06%p |
| derivatives-supervision-midterm-report | Native | 106 | 98.61% | 99.74% | 99.54% | +0.93%p | -0.20%p |
| derivatives-supervision-midterm-report | Native | 108 | 96.17% | 99.99% | 99.97% | +3.80%p | -0.02%p |
| derivatives-supervision-midterm-report | Native | 109 | 99.70% | 99.82% | 99.70% | +0.00%p | -0.12%p |
| derivatives-supervision-midterm-report | Native | 110 | 99.75% | 99.82% | 99.75% | +0.00%p | -0.07%p |
| derivatives-supervision-midterm-report | Native | 111 | 99.61% | 99.71% | 99.61% | +0.00%p | -0.10%p |
| derivatives-supervision-midterm-report | Native | 112 | 99.97% | 100.00% | 99.97% | +0.00%p | -0.03%p |
| derivatives-supervision-midterm-report | WASM | 38 | 99.91% | 99.98% | 99.91% | +0.00%p | -0.07%p |
| derivatives-supervision-midterm-report | WASM | 39 | 99.91% | 100.00% | 99.91% | +0.00%p | -0.09%p |
| derivatives-supervision-midterm-report | WASM | 40 | 99.83% | 99.84% | 99.83% | +0.00%p | -0.01%p |
| derivatives-supervision-midterm-report | WASM | 41 | 99.54% | 99.58% | 99.54% | +0.00%p | -0.04%p |
| derivatives-supervision-midterm-report | WASM | 42 | 99.92% | 100.00% | 99.92% | +0.00%p | -0.08%p |
| derivatives-supervision-midterm-report | WASM | 43 | 99.95% | 100.00% | 99.95% | +0.00%p | -0.05%p |
| derivatives-supervision-midterm-report | WASM | 44 | 99.92% | 99.96% | 99.92% | +0.00%p | -0.04%p |
| derivatives-supervision-midterm-report | WASM | 45 | 99.92% | 99.94% | 99.92% | +0.00%p | -0.02%p |
| derivatives-supervision-midterm-report | WASM | 47 | 99.97% | 100.00% | 99.97% | +0.00%p | -0.03%p |
| derivatives-supervision-midterm-report | WASM | 48 | 99.94% | 99.95% | 99.94% | +0.00%p | -0.01%p |
| derivatives-supervision-midterm-report | WASM | 49 | 99.95% | 99.98% | 99.95% | +0.00%p | -0.03%p |
| derivatives-supervision-midterm-report | WASM | 50 | 99.90% | 99.94% | 99.90% | +0.00%p | -0.04%p |
| derivatives-supervision-midterm-report | WASM | 51 | 99.87% | 100.00% | 99.87% | +0.00%p | -0.13%p |
| derivatives-supervision-midterm-report | WASM | 52 | 99.85% | 99.99% | 99.85% | +0.00%p | -0.14%p |
| derivatives-supervision-midterm-report | WASM | 53 | 99.50% | 99.71% | 99.50% | +0.00%p | -0.21%p |
| derivatives-supervision-midterm-report | WASM | 54 | 99.92% | 100.00% | 99.92% | +0.00%p | -0.08%p |
| derivatives-supervision-midterm-report | WASM | 55 | 99.84% | 99.93% | 99.84% | +0.00%p | -0.09%p |
| derivatives-supervision-midterm-report | WASM | 56 | 99.92% | 99.98% | 99.92% | +0.00%p | -0.06%p |
| derivatives-supervision-midterm-report | WASM | 57 | 99.90% | 99.95% | 99.90% | +0.00%p | -0.05%p |
| derivatives-supervision-midterm-report | WASM | 58 | 99.70% | 99.86% | 99.70% | +0.00%p | -0.16%p |
| derivatives-supervision-midterm-report | WASM | 59 | 99.80% | 99.91% | 99.80% | +0.00%p | -0.11%p |
| derivatives-supervision-midterm-report | WASM | 60 | 99.96% | 100.00% | 99.96% | +0.00%p | -0.04%p |
| derivatives-supervision-midterm-report | WASM | 61 | 99.90% | 99.95% | 99.90% | +0.00%p | -0.05%p |
| derivatives-supervision-midterm-report | WASM | 62 | 99.92% | 100.00% | 99.92% | +0.00%p | -0.08%p |
| derivatives-supervision-midterm-report | WASM | 63 | 99.90% | 100.00% | 99.90% | +0.00%p | -0.10%p |
| derivatives-supervision-midterm-report | WASM | 64 | 99.84% | 99.94% | 99.84% | +0.00%p | -0.10%p |
| derivatives-supervision-midterm-report | WASM | 65 | 99.68% | 99.77% | 99.68% | +0.00%p | -0.09%p |
| derivatives-supervision-midterm-report | WASM | 66 | 99.89% | 100.00% | 99.89% | +0.00%p | -0.11%p |
| derivatives-supervision-midterm-report | WASM | 67 | 99.95% | 100.00% | 99.95% | +0.00%p | -0.05%p |
| derivatives-supervision-midterm-report | WASM | 68 | 99.88% | 100.00% | 99.88% | +0.00%p | -0.12%p |
| derivatives-supervision-midterm-report | WASM | 70 | 99.94% | 99.97% | 99.94% | +0.00%p | -0.03%p |
| derivatives-supervision-midterm-report | WASM | 71 | 99.93% | 99.94% | 99.93% | +0.00%p | -0.01%p |
| derivatives-supervision-midterm-report | WASM | 73 | 99.95% | 99.99% | 99.95% | +0.00%p | -0.04%p |
| derivatives-supervision-midterm-report | WASM | 75 | 99.87% | 99.98% | 99.87% | +0.00%p | -0.11%p |
| derivatives-supervision-midterm-report | WASM | 76 | 99.91% | 100.00% | 99.91% | +0.00%p | -0.09%p |
| derivatives-supervision-midterm-report | WASM | 77 | 99.95% | 99.98% | 99.95% | +0.00%p | -0.03%p |
| derivatives-supervision-midterm-report | WASM | 78 | 99.89% | 100.00% | 99.89% | +0.00%p | -0.11%p |
| derivatives-supervision-midterm-report | WASM | 79 | 99.94% | 100.00% | 99.94% | +0.00%p | -0.06%p |
| derivatives-supervision-midterm-report | WASM | 80 | 99.94% | 100.00% | 99.94% | +0.00%p | -0.06%p |
| derivatives-supervision-midterm-report | WASM | 81 | 99.92% | 99.96% | 99.92% | +0.00%p | -0.04%p |
| derivatives-supervision-midterm-report | WASM | 82 | 99.89% | 100.00% | 99.89% | +0.00%p | -0.11%p |
| derivatives-supervision-midterm-report | WASM | 83 | 99.95% | 100.00% | 99.95% | +0.00%p | -0.05%p |
| derivatives-supervision-midterm-report | WASM | 84 | 99.95% | 100.00% | 99.95% | +0.00%p | -0.05%p |
| derivatives-supervision-midterm-report | WASM | 85 | 99.85% | 100.00% | 99.85% | +0.00%p | -0.15%p |
| derivatives-supervision-midterm-report | WASM | 86 | 99.89% | 99.92% | 99.89% | +0.00%p | -0.03%p |
| derivatives-supervision-midterm-report | WASM | 87 | 99.87% | 99.99% | 99.87% | +0.00%p | -0.12%p |
| derivatives-supervision-midterm-report | WASM | 88 | 99.91% | 100.00% | 99.91% | +0.00%p | -0.09%p |
| derivatives-supervision-midterm-report | WASM | 89 | 99.72% | 99.74% | 99.72% | +0.00%p | -0.02%p |
| derivatives-supervision-midterm-report | WASM | 90 | 99.62% | 99.65% | 99.62% | +0.00%p | -0.03%p |
| derivatives-supervision-midterm-report | WASM | 92 | 88.78% | 99.75% | 99.69% | +10.91%p | -0.06%p |
| derivatives-supervision-midterm-report | WASM | 93 | 99.89% | 99.99% | 99.89% | +0.00%p | -0.10%p |
| derivatives-supervision-midterm-report | WASM | 94 | 99.89% | 100.00% | 99.89% | +0.00%p | -0.11%p |
| derivatives-supervision-midterm-report | WASM | 95 | 99.89% | 99.99% | 99.89% | +0.00%p | -0.10%p |
| derivatives-supervision-midterm-report | WASM | 96 | 99.92% | 100.00% | 99.92% | +0.00%p | -0.08%p |
| derivatives-supervision-midterm-report | WASM | 98 | 99.81% | 99.83% | 99.81% | +0.00%p | -0.02%p |
| derivatives-supervision-midterm-report | WASM | 99 | 99.93% | 100.00% | 99.93% | +0.00%p | -0.07%p |
| derivatives-supervision-midterm-report | WASM | 100 | 99.92% | 100.00% | 99.92% | +0.00%p | -0.08%p |
| derivatives-supervision-midterm-report | WASM | 101 | 99.93% | 100.00% | 99.93% | +0.00%p | -0.07%p |
| derivatives-supervision-midterm-report | WASM | 102 | 99.91% | 100.00% | 99.91% | +0.00%p | -0.09%p |
| derivatives-supervision-midterm-report | WASM | 103 | 99.92% | 99.99% | 99.92% | +0.00%p | -0.07%p |
| derivatives-supervision-midterm-report | WASM | 104 | 99.89% | 100.00% | 99.89% | +0.00%p | -0.11%p |
| derivatives-supervision-midterm-report | WASM | 105 | 99.94% | 100.00% | 99.94% | +0.00%p | -0.06%p |
| derivatives-supervision-midterm-report | WASM | 106 | 98.61% | 99.72% | 99.53% | +0.92%p | -0.19%p |
| derivatives-supervision-midterm-report | WASM | 108 | 95.98% | 99.98% | 99.97% | +3.99%p | -0.01%p |
| derivatives-supervision-midterm-report | WASM | 109 | 99.74% | 99.83% | 99.74% | +0.00%p | -0.09%p |
| derivatives-supervision-midterm-report | WASM | 110 | 99.75% | 99.81% | 99.75% | +0.00%p | -0.06%p |
| derivatives-supervision-midterm-report | WASM | 111 | 99.65% | 99.74% | 99.65% | +0.00%p | -0.09%p |
| dietary-education-basic-plan | Native | 2 | 99.89% | 99.93% | 99.89% | +0.00%p | -0.04%p |
| dietary-education-basic-plan | Native | 3 | 99.87% | 99.90% | 99.87% | +0.00%p | -0.03%p |
| dietary-education-basic-plan | Native | 5 | 99.50% | 99.51% | 99.50% | +0.00%p | -0.01%p |
| dietary-education-basic-plan | Native | 11 | 99.98% | 99.99% | 99.98% | +0.00%p | -0.01%p |
| education-research-report | WASM | 1 | 99.29% | 99.30% | 99.29% | +0.00%p | -0.01%p |
| emergency-resource-survey-form | WASM | 12 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| functional-ingredient-policy-plan | Native | 12 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| functional-ingredient-policy-plan | Native | 15 | 98.40% | 98.44% | 98.40% | +0.00%p | -0.04%p |
| functional-ingredient-policy-plan | Native | 19 | 99.95% | 99.97% | 99.95% | +0.00%p | -0.02%p |
| functional-ingredient-policy-plan | WASM | 9 | 99.97% | 99.99% | 99.97% | +0.00%p | -0.02%p |
| functional-ingredient-policy-plan | WASM | 12 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| functional-ingredient-policy-plan | WASM | 15 | 98.40% | 98.43% | 98.40% | +0.00%p | -0.03%p |
| functional-ingredient-policy-plan | WASM | 21 | 99.86% | 99.87% | 99.86% | +0.00%p | -0.01%p |
| functional-ingredient-policy-plan | WASM | 22 | 99.89% | 99.91% | 99.89% | +0.00%p | -0.02%p |
| hanja-education-survey-report | Native | 4 | 99.95% | 99.97% | 99.95% | +0.00%p | -0.02%p |
| hanja-education-survey-report | Native | 7 | 99.97% | 99.98% | 99.97% | +0.00%p | -0.01%p |
| hanja-education-survey-report | Native | 13 | 99.95% | 100.00% | 99.95% | +0.00%p | -0.05%p |
| hanja-education-survey-report | Native | 14 | 99.94% | 100.00% | 99.94% | +0.00%p | -0.06%p |
| hanja-education-survey-report | Native | 18 | 99.96% | 100.00% | 99.96% | +0.00%p | -0.04%p |
| hanja-education-survey-report | Native | 19 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| hanja-education-survey-report | Native | 25 | 99.92% | 99.94% | 99.92% | +0.00%p | -0.02%p |
| hanja-education-survey-report | Native | 28 | 99.95% | 99.96% | 99.95% | +0.00%p | -0.01%p |
| hanja-education-survey-report | Native | 29 | 99.91% | 99.93% | 99.91% | +0.00%p | -0.02%p |
| hanja-education-survey-report | Native | 31 | 99.98% | 99.99% | 99.98% | +0.00%p | -0.01%p |
| hanja-education-survey-report | Native | 50 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| hanja-education-survey-report | WASM | 3 | 99.97% | 99.98% | 99.97% | +0.00%p | -0.01%p |
| hanja-education-survey-report | WASM | 4 | 99.95% | 99.98% | 99.95% | +0.00%p | -0.03%p |
| hanja-education-survey-report | WASM | 7 | 99.97% | 99.98% | 99.97% | +0.00%p | -0.01%p |
| hanja-education-survey-report | WASM | 9 | 99.96% | 99.97% | 99.96% | +0.00%p | -0.01%p |
| hanja-education-survey-report | WASM | 13 | 99.95% | 100.00% | 99.95% | +0.00%p | -0.05%p |
| hanja-education-survey-report | WASM | 14 | 99.94% | 100.00% | 99.94% | +0.00%p | -0.06%p |
| hanja-education-survey-report | WASM | 18 | 99.96% | 100.00% | 99.96% | +0.00%p | -0.04%p |
| hanja-education-survey-report | WASM | 19 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| hanja-education-survey-report | WASM | 25 | 99.92% | 99.94% | 99.92% | +0.00%p | -0.02%p |
| hanja-education-survey-report | WASM | 34 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| hanja-education-survey-report | WASM | 50 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| hanja-education-survey-report | WASM | 51 | 99.79% | 99.80% | 99.79% | +0.00%p | -0.01%p |
| hanja-education-survey-report | WASM | 52 | 99.81% | 99.88% | 99.81% | +0.00%p | -0.07%p |
| hanja-education-survey-report | WASM | 54 | 99.86% | 99.92% | 99.86% | +0.00%p | -0.06%p |
| hanja-education-survey-report | WASM | 55 | 99.86% | 99.91% | 99.86% | +0.00%p | -0.05%p |
| hanja-education-survey-report | WASM | 57 | 99.77% | 99.79% | 99.77% | +0.00%p | -0.02%p |
| hanja-education-survey-report | WASM | 58 | 99.87% | 99.91% | 99.87% | +0.00%p | -0.04%p |
| hanja-education-survey-report | WASM | 60 | 99.85% | 99.93% | 99.85% | +0.00%p | -0.08%p |
| hanja-education-survey-report | WASM | 61 | 99.86% | 99.91% | 99.86% | +0.00%p | -0.05%p |
| hanja-education-survey-report | WASM | 63 | 99.69% | 99.71% | 99.69% | +0.00%p | -0.02%p |
| hanja-education-survey-report | WASM | 64 | 99.88% | 99.92% | 99.88% | +0.00%p | -0.04%p |
| health-insurance-decree-briefing | Native | 1 | 99.97% | 99.98% | 99.97% | +0.00%p | -0.01%p |
| health-insurance-decree-briefing | WASM | 1 | 99.97% | 99.98% | 99.97% | +0.00%p | -0.01%p |
| health-insurance-decree-briefing | WASM | 3 | 99.85% | 99.87% | 99.85% | +0.00%p | -0.02%p |
| health-insurance-decree-briefing | WASM | 4 | 99.76% | 99.78% | 99.76% | +0.00%p | -0.02%p |
| health-insurance-decree-briefing | WASM | 5 | 99.62% | 99.64% | 99.62% | +0.00%p | -0.02%p |
| health-insurance-decree-briefing | WASM | 6 | 99.68% | 99.71% | 99.68% | +0.00%p | -0.03%p |
| health-insurance-decree-briefing | WASM | 7 | 99.91% | 99.94% | 99.91% | +0.00%p | -0.03%p |
| health-insurance-decree-briefing | WASM | 8 | 99.96% | 99.97% | 99.96% | +0.00%p | -0.01%p |
| health-insurance-decree-briefing | WASM | 9 | 86.99% | 99.88% | 99.86% | +12.87%p | -0.02%p |
| health-insurance-decree-briefing | WASM | 10 | 51.25% | 99.83% | 99.82% | +48.57%p | -0.01%p |
| health-insurance-decree-briefing | WASM | 11 | 99.66% | 99.67% | 99.66% | +0.00%p | -0.01%p |
| health-insurance-decree-briefing | WASM | 12 | 99.69% | 99.70% | 99.69% | +0.00%p | -0.01%p |
| health-insurance-decree-briefing | WASM | 13 | 99.88% | 99.89% | 99.88% | +0.00%p | -0.01%p |
| health-insurance-decree-briefing | WASM | 14 | 99.89% | 99.90% | 99.89% | +0.00%p | -0.01%p |
| health-insurance-decree-briefing | WASM | 15 | 99.87% | 99.90% | 99.87% | +0.00%p | -0.03%p |
| health-insurance-decree-briefing | WASM | 18 | 99.96% | 99.98% | 99.96% | +0.00%p | -0.02%p |
| health-insurance-decree-briefing | WASM | 22 | 99.91% | 99.92% | 99.91% | +0.00%p | -0.01%p |
| health-insurance-decree-briefing | WASM | 23 | 99.92% | 99.93% | 99.92% | +0.00%p | -0.01%p |
| heritage-science-summary | Native | 8 | 99.61% | 99.63% | 99.61% | +0.00%p | -0.02%p |
| heritage-science-summary | Native | 10 | 99.93% | 99.94% | 99.93% | +0.00%p | -0.01%p |
| heritage-science-summary | Native | 15 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| heritage-science-summary | WASM | 4 | 99.98% | 99.99% | 99.98% | +0.00%p | -0.01%p |
| heritage-science-summary | WASM | 10 | 99.93% | 99.94% | 99.93% | +0.00%p | -0.01%p |
| heritage-science-summary | WASM | 13 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| heritage-science-summary | WASM | 15 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| livestock-heritage-survey-proposal | Native | 9 | 99.95% | 99.96% | 99.95% | +0.00%p | -0.01%p |
| livestock-heritage-survey-proposal | WASM | 9 | 99.95% | 99.96% | 99.95% | +0.00%p | -0.01%p |
| manufacturing-supply-trend | Native | 1 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| manufacturing-supply-trend | Native | 2 | 99.77% | 99.85% | 99.77% | +0.00%p | -0.08%p |
| manufacturing-supply-trend | Native | 5 | 99.92% | 99.93% | 99.92% | +0.00%p | -0.01%p |
| manufacturing-supply-trend | Native | 8 | 99.81% | 99.83% | 99.81% | +0.00%p | -0.02%p |
| manufacturing-supply-trend | Native | 9 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| manufacturing-supply-trend | Native | 11 | 99.97% | 100.00% | 99.97% | +0.00%p | -0.03%p |
| manufacturing-supply-trend | Native | 12 | 99.84% | 99.90% | 99.84% | +0.00%p | -0.06%p |
| manufacturing-supply-trend | Native | 13 | 99.97% | 100.00% | 99.97% | +0.00%p | -0.03%p |
| manufacturing-supply-trend | Native | 34 | 99.94% | 99.96% | 99.94% | +0.00%p | -0.02%p |
| manufacturing-supply-trend | Native | 35 | 99.96% | 99.98% | 99.96% | +0.00%p | -0.02%p |
| manufacturing-supply-trend | Native | 36 | 99.96% | 99.98% | 99.97% | +0.01%p | -0.01%p |
| manufacturing-supply-trend | WASM | 1 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| manufacturing-supply-trend | WASM | 2 | 99.79% | 99.84% | 99.79% | +0.00%p | -0.05%p |
| manufacturing-supply-trend | WASM | 6 | 99.87% | 99.88% | 99.87% | +0.00%p | -0.01%p |
| manufacturing-supply-trend | WASM | 9 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| manufacturing-supply-trend | WASM | 11 | 99.97% | 100.00% | 99.97% | +0.00%p | -0.03%p |
| manufacturing-supply-trend | WASM | 12 | 99.86% | 99.89% | 99.86% | +0.00%p | -0.03%p |
| manufacturing-supply-trend | WASM | 13 | 99.97% | 100.00% | 99.97% | +0.00%p | -0.03%p |
| military-design-research-proposal | Native | 1 | 98.25% | 100.00% | 99.99% | +1.74%p | -0.01%p |
| military-design-research-proposal | WASM | 2 | 99.49% | 99.53% | 99.49% | +0.00%p | -0.04%p |
| mine-cleanup-final-report | Native | 6 | 99.94% | 99.96% | 99.94% | +0.00%p | -0.02%p |
| mine-cleanup-final-report | Native | 32 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| mine-cleanup-final-report | Native | 47 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| mine-cleanup-final-report | Native | 67 | 99.98% | 99.99% | 99.98% | +0.00%p | -0.01%p |
| mine-cleanup-final-report | Native | 81 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| mine-cleanup-final-report | Native | 82 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| mine-cleanup-final-report | Native | 84 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| mine-cleanup-final-report | Native | 85 | 99.96% | 100.00% | 99.96% | +0.00%p | -0.04%p |
| mine-cleanup-final-report | WASM | 4 | 99.97% | 99.98% | 99.97% | +0.00%p | -0.01%p |
| mine-cleanup-final-report | WASM | 5 | 99.93% | 99.94% | 99.93% | +0.00%p | -0.01%p |
| mine-cleanup-final-report | WASM | 6 | 99.94% | 99.95% | 99.94% | +0.00%p | -0.01%p |
| mine-cleanup-final-report | WASM | 32 | 99.98% | 99.99% | 99.98% | +0.00%p | -0.01%p |
| mine-cleanup-final-report | WASM | 40 | 99.77% | 99.78% | 99.77% | +0.00%p | -0.01%p |
| mine-cleanup-final-report | WASM | 46 | 99.96% | 99.97% | 99.96% | +0.00%p | -0.01%p |
| mine-cleanup-final-report | WASM | 47 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| mine-cleanup-final-report | WASM | 67 | 99.97% | 99.98% | 99.97% | +0.00%p | -0.01%p |
| mine-cleanup-final-report | WASM | 81 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| mine-cleanup-final-report | WASM | 82 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| mine-cleanup-final-report | WASM | 84 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| mine-cleanup-final-report | WASM | 85 | 99.96% | 100.00% | 99.96% | +0.00%p | -0.04%p |
| mine-cleanup-final-report | WASM | 120 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| national-technology-planning-report | Native | 8 | 99.98% | 99.99% | 99.98% | +0.00%p | -0.01%p |
| national-technology-planning-report | Native | 9 | 99.97% | 99.99% | 99.97% | +0.00%p | -0.02%p |
| national-technology-planning-report | Native | 23 | 99.89% | 99.96% | 99.89% | +0.00%p | -0.07%p |
| national-technology-planning-report | Native | 25 | 99.76% | 100.00% | 99.76% | +0.00%p | -0.24%p |
| national-technology-planning-report | Native | 26 | 99.97% | 100.00% | 99.97% | +0.00%p | -0.03%p |
| national-technology-planning-report | Native | 30 | 99.92% | 99.96% | 99.92% | +0.00%p | -0.04%p |
| national-technology-planning-report | Native | 32 | 99.82% | 99.84% | 99.82% | +0.00%p | -0.02%p |
| national-technology-planning-report | Native | 40 | 99.89% | 99.92% | 99.89% | +0.00%p | -0.03%p |
| national-technology-planning-report | Native | 41 | 99.98% | 99.99% | 99.98% | +0.00%p | -0.01%p |
| national-technology-planning-report | Native | 44 | 99.77% | 99.99% | 99.77% | +0.00%p | -0.22%p |
| national-technology-planning-report | Native | 63 | 99.92% | 99.94% | 99.92% | +0.00%p | -0.02%p |
| national-technology-planning-report | Native | 64 | 99.96% | 99.98% | 99.96% | +0.00%p | -0.02%p |
| national-technology-planning-report | Native | 65 | 99.96% | 99.97% | 99.96% | +0.00%p | -0.01%p |
| national-technology-planning-report | Native | 66 | 99.95% | 99.96% | 99.95% | +0.00%p | -0.01%p |
| national-technology-planning-report | Native | 68 | 99.96% | 99.98% | 99.96% | +0.00%p | -0.02%p |
| national-technology-planning-report | Native | 70 | 99.94% | 99.95% | 99.94% | +0.00%p | -0.01%p |
| national-technology-planning-report | Native | 71 | 99.95% | 99.98% | 99.95% | +0.00%p | -0.03%p |
| national-technology-planning-report | Native | 73 | 99.94% | 99.97% | 99.94% | +0.00%p | -0.03%p |
| national-technology-planning-report | Native | 76 | 99.95% | 99.97% | 99.95% | +0.00%p | -0.02%p |
| national-technology-planning-report | Native | 77 | 99.95% | 99.98% | 99.95% | +0.00%p | -0.03%p |
| national-technology-planning-report | Native | 78 | 99.95% | 99.98% | 99.95% | +0.00%p | -0.03%p |
| national-technology-planning-report | Native | 79 | 99.96% | 99.98% | 99.96% | +0.00%p | -0.02%p |
| national-technology-planning-report | Native | 80 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| national-technology-planning-report | Native | 81 | 99.94% | 99.95% | 99.94% | +0.00%p | -0.01%p |
| national-technology-planning-report | Native | 82 | 99.96% | 99.98% | 99.96% | +0.00%p | -0.02%p |
| national-technology-planning-report | Native | 84 | 99.96% | 99.97% | 99.96% | +0.00%p | -0.01%p |
| national-technology-planning-report | Native | 85 | 99.95% | 99.96% | 99.95% | +0.00%p | -0.01%p |
| national-technology-planning-report | Native | 86 | 99.94% | 99.95% | 99.94% | +0.00%p | -0.01%p |
| national-technology-planning-report | Native | 87 | 99.93% | 99.95% | 99.93% | +0.00%p | -0.02%p |
| national-technology-planning-report | Native | 88 | 99.98% | 99.99% | 99.98% | +0.00%p | -0.01%p |
| national-technology-planning-report | Native | 90 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| national-technology-planning-report | Native | 99 | 99.98% | 99.99% | 99.98% | +0.00%p | -0.01%p |
| national-technology-planning-report | Native | 104 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| national-technology-planning-report | Native | 115 | 99.65% | 96.54% | 98.74% | -0.91%p | +2.20%p |
| national-technology-planning-report | Native | 122 | 99.97% | 99.98% | 99.97% | +0.00%p | -0.01%p |
| national-technology-planning-report | Native | 142 | 99.93% | 99.95% | 99.93% | +0.00%p | -0.02%p |
| national-technology-planning-report | Native | 144 | 99.93% | 99.98% | 99.93% | +0.00%p | -0.05%p |
| national-technology-planning-report | Native | 148 | 99.92% | 99.94% | 99.92% | +0.00%p | -0.02%p |
| national-technology-planning-report | Native | 149 | 99.93% | 99.94% | 99.93% | +0.00%p | -0.01%p |
| national-technology-planning-report | Native | 150 | 99.90% | 99.91% | 99.90% | +0.00%p | -0.01%p |
| national-technology-planning-report | Native | 153 | 99.97% | 99.98% | 99.97% | +0.00%p | -0.01%p |
| national-technology-planning-report | Native | 154 | 99.91% | 99.92% | 99.91% | +0.00%p | -0.01%p |
| national-technology-planning-report | Native | 155 | 99.87% | 99.90% | 99.87% | +0.00%p | -0.03%p |
| national-technology-planning-report | Native | 156 | 99.88% | 99.89% | 99.88% | +0.00%p | -0.01%p |
| national-technology-planning-report | Native | 157 | 99.95% | 99.96% | 99.95% | +0.00%p | -0.01%p |
| national-technology-planning-report | Native | 161 | 99.94% | 99.95% | 99.94% | +0.00%p | -0.01%p |
| national-technology-planning-report | Native | 162 | 99.94% | 100.00% | 99.94% | +0.00%p | -0.06%p |
| national-technology-planning-report | WASM | 8 | 99.98% | 99.99% | 99.98% | +0.00%p | -0.01%p |
| national-technology-planning-report | WASM | 9 | 99.97% | 99.99% | 99.97% | +0.00%p | -0.02%p |
| national-technology-planning-report | WASM | 23 | 99.89% | 99.96% | 99.89% | +0.00%p | -0.07%p |
| national-technology-planning-report | WASM | 25 | 99.77% | 100.00% | 99.77% | +0.00%p | -0.23%p |
| national-technology-planning-report | WASM | 26 | 99.97% | 100.00% | 99.97% | +0.00%p | -0.03%p |
| national-technology-planning-report | WASM | 30 | 99.94% | 99.97% | 99.94% | +0.00%p | -0.03%p |
| national-technology-planning-report | WASM | 32 | 99.83% | 99.84% | 99.83% | +0.00%p | -0.01%p |
| national-technology-planning-report | WASM | 37 | 99.94% | 99.95% | 99.94% | +0.00%p | -0.01%p |
| national-technology-planning-report | WASM | 40 | 99.89% | 99.92% | 99.89% | +0.00%p | -0.03%p |
| national-technology-planning-report | WASM | 41 | 99.98% | 99.99% | 99.98% | +0.00%p | -0.01%p |
| national-technology-planning-report | WASM | 44 | 99.77% | 99.98% | 99.77% | +0.00%p | -0.21%p |
| national-technology-planning-report | WASM | 63 | 99.92% | 99.94% | 99.92% | +0.00%p | -0.02%p |
| national-technology-planning-report | WASM | 65 | 99.95% | 99.97% | 99.95% | +0.00%p | -0.02%p |
| national-technology-planning-report | WASM | 66 | 99.95% | 99.96% | 99.95% | +0.00%p | -0.01%p |
| national-technology-planning-report | WASM | 68 | 99.96% | 99.98% | 99.96% | +0.00%p | -0.02%p |
| national-technology-planning-report | WASM | 70 | 99.94% | 99.95% | 99.94% | +0.00%p | -0.01%p |
| national-technology-planning-report | WASM | 71 | 99.95% | 99.98% | 99.95% | +0.00%p | -0.03%p |
| national-technology-planning-report | WASM | 73 | 99.95% | 99.97% | 99.95% | +0.00%p | -0.02%p |
| national-technology-planning-report | WASM | 76 | 99.95% | 99.97% | 99.95% | +0.00%p | -0.02%p |
| national-technology-planning-report | WASM | 77 | 99.95% | 99.96% | 99.95% | +0.00%p | -0.01%p |
| national-technology-planning-report | WASM | 78 | 99.95% | 99.97% | 99.95% | +0.00%p | -0.02%p |
| national-technology-planning-report | WASM | 79 | 99.96% | 99.98% | 99.96% | +0.00%p | -0.02%p |
| national-technology-planning-report | WASM | 80 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| national-technology-planning-report | WASM | 82 | 99.96% | 99.98% | 99.96% | +0.00%p | -0.02%p |
| national-technology-planning-report | WASM | 84 | 99.96% | 99.97% | 99.96% | +0.00%p | -0.01%p |
| national-technology-planning-report | WASM | 85 | 99.95% | 99.96% | 99.95% | +0.00%p | -0.01%p |
| national-technology-planning-report | WASM | 86 | 99.94% | 99.95% | 99.94% | +0.00%p | -0.01%p |
| national-technology-planning-report | WASM | 87 | 99.94% | 99.95% | 99.94% | +0.00%p | -0.01%p |
| national-technology-planning-report | WASM | 88 | 99.98% | 99.99% | 99.98% | +0.00%p | -0.01%p |
| national-technology-planning-report | WASM | 90 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| national-technology-planning-report | WASM | 115 | 99.70% | 96.62% | 98.82% | -0.88%p | +2.20%p |
| national-technology-planning-report | WASM | 144 | 99.94% | 99.98% | 99.94% | +0.00%p | -0.04%p |
| national-technology-planning-report | WASM | 148 | 99.92% | 99.95% | 99.92% | +0.00%p | -0.03%p |
| national-technology-planning-report | WASM | 150 | 99.88% | 99.91% | 99.88% | +0.00%p | -0.03%p |
| national-technology-planning-report | WASM | 153 | 99.97% | 99.98% | 99.97% | +0.00%p | -0.01%p |
| national-technology-planning-report | WASM | 160 | 99.83% | 99.84% | 99.83% | +0.00%p | -0.01%p |
| national-technology-planning-report | WASM | 162 | 99.94% | 100.00% | 99.94% | +0.00%p | -0.06%p |
| national-technology-planning-report | WASM | 172 | 99.96% | 99.98% | 99.96% | +0.00%p | -0.02%p |
| personnel-research-task-order | Native | 2 | 미확인 | 99.72% | 99.69% | 미확인 | -0.03%p |
| personnel-research-task-order | Native | 9 | 미확인 | 99.99% | 99.95% | 미확인 | -0.04%p |
| personnel-research-task-order | WASM | 2 | 미확인 | 99.71% | 99.67% | 미확인 | -0.04%p |
| personnel-research-task-order | WASM | 3 | 미확인 | 99.96% | 99.93% | 미확인 | -0.03%p |
| personnel-research-task-order | WASM | 4 | 미확인 | 99.39% | 99.10% | 미확인 | -0.29%p |
| personnel-research-task-order | WASM | 5 | 미확인 | 99.34% | 99.24% | 미확인 | -0.10%p |
| personnel-research-task-order | WASM | 6 | 미확인 | 99.75% | 99.66% | 미확인 | -0.09%p |
| personnel-research-task-order | WASM | 9 | 미확인 | 99.99% | 99.95% | 미확인 | -0.04%p |
| pigeon-management-guide | Native | 5 | 99.71% | 99.73% | 99.71% | +0.00%p | -0.02%p |
| pigeon-management-guide | Native | 9 | 99.72% | 99.75% | 99.72% | +0.00%p | -0.03%p |
| pigeon-management-guide | Native | 11 | 99.73% | 99.76% | 99.73% | +0.00%p | -0.03%p |
| pigeon-management-guide | Native | 16 | 99.50% | 99.72% | 99.50% | +0.00%p | -0.22%p |
| pigeon-management-guide | Native | 17 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| pigeon-management-guide | Native | 26 | 99.54% | 99.58% | 99.54% | +0.00%p | -0.04%p |
| pigeon-management-guide | Native | 27 | 98.42% | 98.49% | 98.42% | +0.00%p | -0.07%p |
| pigeon-management-guide | Native | 31 | 99.84% | 99.87% | 99.84% | +0.00%p | -0.03%p |
| pigeon-management-guide | Native | 32 | 64.16% | 99.91% | 99.87% | +35.71%p | -0.04%p |
| pigeon-management-guide | WASM | 5 | 99.71% | 99.73% | 99.71% | +0.00%p | -0.02%p |
| pigeon-management-guide | WASM | 9 | 99.72% | 99.75% | 99.72% | +0.00%p | -0.03%p |
| pigeon-management-guide | WASM | 11 | 99.73% | 99.77% | 99.73% | +0.00%p | -0.04%p |
| pigeon-management-guide | WASM | 16 | 99.49% | 99.73% | 99.49% | +0.00%p | -0.24%p |
| pigeon-management-guide | WASM | 17 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| pigeon-management-guide | WASM | 26 | 99.54% | 99.59% | 99.54% | +0.00%p | -0.05%p |
| pigeon-management-guide | WASM | 27 | 98.39% | 98.47% | 98.39% | +0.00%p | -0.08%p |
| pigeon-management-guide | WASM | 31 | 99.84% | 99.87% | 99.84% | +0.00%p | -0.03%p |
| pigeon-management-guide | WASM | 32 | 64.15% | 99.91% | 99.87% | +35.72%p | -0.04%p |
| pigeon-management-guide | WASM | 33 | 99.37% | 99.99% | 99.98% | +0.61%p | -0.01%p |
| policy-research-committee-minutes | Native | 1 | 99.50% | 99.75% | 99.50% | +0.00%p | -0.25%p |
| policy-research-committee-minutes | Native | 2 | 99.46% | 99.89% | 99.46% | +0.00%p | -0.43%p |
| policy-research-committee-minutes | Native | 7 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| policy-research-committee-minutes | Native | 9 | 99.98% | 99.99% | 99.98% | +0.00%p | -0.01%p |
| policy-research-committee-minutes | Native | 16 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| policy-research-committee-minutes | Native | 18 | 99.98% | 99.99% | 99.98% | +0.00%p | -0.01%p |
| policy-research-committee-minutes | WASM | 1 | 99.56% | 99.74% | 99.56% | +0.00%p | -0.18%p |
| policy-research-committee-minutes | WASM | 2 | 99.46% | 99.83% | 99.46% | +0.00%p | -0.37%p |
| product-recall-press-release | WASM | 10 | 99.96% | 99.99% | 99.96% | +0.00%p | -0.03%p |
| railway-police-fitness-standard-study | Native | 5 | 99.37% | 99.40% | 99.37% | +0.00%p | -0.03%p |
| railway-police-fitness-standard-study | Native | 6 | 99.93% | 99.97% | 99.93% | +0.00%p | -0.04%p |
| railway-police-fitness-standard-study | Native | 8 | 99.97% | 99.98% | 99.97% | +0.00%p | -0.01%p |
| railway-police-fitness-standard-study | Native | 9 | 98.92% | 98.94% | 98.92% | +0.00%p | -0.02%p |
| railway-police-fitness-standard-study | Native | 11 | 99.84% | 99.99% | 99.84% | +0.00%p | -0.15%p |
| railway-police-fitness-standard-study | Native | 12 | 99.91% | 99.98% | 99.91% | +0.00%p | -0.07%p |
| railway-police-fitness-standard-study | Native | 16 | 99.88% | 99.95% | 99.88% | +0.00%p | -0.07%p |
| railway-police-fitness-standard-study | Native | 17 | 99.95% | 99.98% | 99.95% | +0.00%p | -0.03%p |
| railway-police-fitness-standard-study | Native | 19 | 99.80% | 99.83% | 99.80% | +0.00%p | -0.03%p |
| railway-police-fitness-standard-study | Native | 20 | 99.81% | 99.88% | 99.81% | +0.00%p | -0.07%p |
| railway-police-fitness-standard-study | Native | 23 | 99.74% | 99.78% | 99.74% | +0.00%p | -0.04%p |
| railway-police-fitness-standard-study | Native | 24 | 99.81% | 99.88% | 99.81% | +0.00%p | -0.07%p |
| railway-police-fitness-standard-study | Native | 25 | 99.96% | 99.97% | 99.96% | +0.00%p | -0.01%p |
| railway-police-fitness-standard-study | Native | 26 | 99.95% | 99.96% | 99.95% | +0.00%p | -0.01%p |
| railway-police-fitness-standard-study | Native | 27 | 99.92% | 99.95% | 99.92% | +0.00%p | -0.03%p |
| railway-police-fitness-standard-study | Native | 34 | 99.76% | 99.91% | 99.76% | +0.00%p | -0.15%p |
| railway-police-fitness-standard-study | Native | 38 | 86.90% | 99.98% | 99.93% | +13.03%p | -0.05%p |
| railway-police-fitness-standard-study | Native | 40 | 34.06% | 100.00% | 99.89% | +65.83%p | -0.11%p |
| railway-police-fitness-standard-study | Native | 42 | 99.93% | 99.98% | 99.93% | +0.00%p | -0.05%p |
| railway-police-fitness-standard-study | Native | 45 | 99.54% | 99.55% | 99.54% | +0.00%p | -0.01%p |
| railway-police-fitness-standard-study | Native | 46 | 99.84% | 99.85% | 99.84% | +0.00%p | -0.01%p |
| railway-police-fitness-standard-study | Native | 48 | 99.87% | 99.99% | 99.87% | +0.00%p | -0.12%p |
| railway-police-fitness-standard-study | Native | 49 | 99.95% | 100.00% | 99.95% | +0.00%p | -0.05%p |
| railway-police-fitness-standard-study | Native | 50 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| railway-police-fitness-standard-study | Native | 51 | 99.72% | 99.75% | 99.72% | +0.00%p | -0.03%p |
| railway-police-fitness-standard-study | Native | 60 | 99.96% | 99.97% | 99.96% | +0.00%p | -0.01%p |
| railway-police-fitness-standard-study | Native | 61 | 99.51% | 99.53% | 99.51% | +0.00%p | -0.02%p |
| railway-police-fitness-standard-study | Native | 62 | 99.93% | 99.97% | 99.93% | +0.00%p | -0.04%p |
| railway-police-fitness-standard-study | Native | 64 | 94.86% | 98.89% | 98.43% | +3.57%p | -0.46%p |
| railway-police-fitness-standard-study | Native | 65 | 98.92% | 98.95% | 98.92% | +0.00%p | -0.03%p |
| railway-police-fitness-standard-study | Native | 66 | 99.02% | 99.07% | 99.02% | +0.00%p | -0.05%p |
| railway-police-fitness-standard-study | Native | 68 | 99.30% | 99.35% | 99.30% | +0.00%p | -0.05%p |
| railway-police-fitness-standard-study | Native | 69 | 99.55% | 99.63% | 99.55% | +0.00%p | -0.08%p |
| railway-police-fitness-standard-study | Native | 70 | 98.96% | 99.29% | 98.96% | +0.00%p | -0.33%p |
| railway-police-fitness-standard-study | Native | 71 | 99.65% | 99.66% | 99.65% | +0.00%p | -0.01%p |
| railway-police-fitness-standard-study | Native | 72 | 99.81% | 99.99% | 99.81% | +0.00%p | -0.18%p |
| railway-police-fitness-standard-study | Native | 73 | 99.83% | 99.99% | 99.83% | +0.00%p | -0.16%p |
| railway-police-fitness-standard-study | Native | 74 | 99.82% | 99.98% | 99.82% | +0.00%p | -0.16%p |
| railway-police-fitness-standard-study | Native | 75 | 99.92% | 99.98% | 99.92% | +0.00%p | -0.06%p |
| railway-police-fitness-standard-study | Native | 76 | 99.86% | 99.97% | 99.86% | +0.00%p | -0.11%p |
| railway-police-fitness-standard-study | Native | 77 | 99.79% | 99.87% | 99.79% | +0.00%p | -0.08%p |
| railway-police-fitness-standard-study | Native | 79 | 99.95% | 99.96% | 99.95% | +0.00%p | -0.01%p |
| railway-police-fitness-standard-study | WASM | 5 | 99.37% | 99.41% | 99.37% | +0.00%p | -0.04%p |
| railway-police-fitness-standard-study | WASM | 6 | 99.93% | 99.97% | 99.93% | +0.00%p | -0.04%p |
| railway-police-fitness-standard-study | WASM | 8 | 99.97% | 99.98% | 99.97% | +0.00%p | -0.01%p |
| railway-police-fitness-standard-study | WASM | 11 | 99.85% | 99.99% | 99.85% | +0.00%p | -0.14%p |
| railway-police-fitness-standard-study | WASM | 12 | 99.91% | 99.98% | 99.91% | +0.00%p | -0.07%p |
| railway-police-fitness-standard-study | WASM | 16 | 99.88% | 99.96% | 99.88% | +0.00%p | -0.08%p |
| railway-police-fitness-standard-study | WASM | 17 | 99.95% | 99.99% | 99.95% | +0.00%p | -0.04%p |
| railway-police-fitness-standard-study | WASM | 19 | 99.80% | 99.83% | 99.80% | +0.00%p | -0.03%p |
| railway-police-fitness-standard-study | WASM | 20 | 99.81% | 99.89% | 99.81% | +0.00%p | -0.08%p |
| railway-police-fitness-standard-study | WASM | 24 | 99.81% | 99.88% | 99.81% | +0.00%p | -0.07%p |
| railway-police-fitness-standard-study | WASM | 25 | 99.96% | 99.97% | 99.96% | +0.00%p | -0.01%p |
| railway-police-fitness-standard-study | WASM | 26 | 99.95% | 99.96% | 99.95% | +0.00%p | -0.01%p |
| railway-police-fitness-standard-study | WASM | 27 | 99.92% | 99.94% | 99.92% | +0.00%p | -0.02%p |
| railway-police-fitness-standard-study | WASM | 30 | 99.97% | 99.98% | 99.97% | +0.00%p | -0.01%p |
| railway-police-fitness-standard-study | WASM | 34 | 99.76% | 99.91% | 99.76% | +0.00%p | -0.15%p |
| railway-police-fitness-standard-study | WASM | 38 | 86.90% | 99.98% | 99.93% | +13.03%p | -0.05%p |
| railway-police-fitness-standard-study | WASM | 40 | 34.06% | 99.98% | 99.89% | +65.83%p | -0.09%p |
| railway-police-fitness-standard-study | WASM | 42 | 99.93% | 99.97% | 99.93% | +0.00%p | -0.04%p |
| railway-police-fitness-standard-study | WASM | 46 | 99.84% | 99.85% | 99.84% | +0.00%p | -0.01%p |
| railway-police-fitness-standard-study | WASM | 48 | 99.87% | 100.00% | 99.87% | +0.00%p | -0.13%p |
| railway-police-fitness-standard-study | WASM | 49 | 99.95% | 99.99% | 99.95% | +0.00%p | -0.04%p |
| railway-police-fitness-standard-study | WASM | 51 | 99.72% | 99.75% | 99.72% | +0.00%p | -0.03%p |
| railway-police-fitness-standard-study | WASM | 60 | 99.96% | 99.97% | 99.96% | +0.00%p | -0.01%p |
| railway-police-fitness-standard-study | WASM | 61 | 99.51% | 99.56% | 99.51% | +0.00%p | -0.05%p |
| railway-police-fitness-standard-study | WASM | 62 | 99.93% | 99.97% | 99.93% | +0.00%p | -0.04%p |
| railway-police-fitness-standard-study | WASM | 64 | 95.23% | 98.82% | 98.28% | +3.05%p | -0.54%p |
| railway-police-fitness-standard-study | WASM | 65 | 98.92% | 98.97% | 98.92% | +0.00%p | -0.05%p |
| railway-police-fitness-standard-study | WASM | 66 | 99.02% | 99.11% | 99.02% | +0.00%p | -0.09%p |
| railway-police-fitness-standard-study | WASM | 68 | 99.30% | 99.38% | 99.30% | +0.00%p | -0.08%p |
| railway-police-fitness-standard-study | WASM | 69 | 99.55% | 99.63% | 99.55% | +0.00%p | -0.08%p |
| railway-police-fitness-standard-study | WASM | 70 | 98.96% | 99.29% | 98.96% | +0.00%p | -0.33%p |
| railway-police-fitness-standard-study | WASM | 71 | 99.65% | 99.68% | 99.65% | +0.00%p | -0.03%p |
| railway-police-fitness-standard-study | WASM | 72 | 99.81% | 99.99% | 99.81% | +0.00%p | -0.18%p |
| railway-police-fitness-standard-study | WASM | 73 | 99.83% | 99.99% | 99.83% | +0.00%p | -0.16%p |
| railway-police-fitness-standard-study | WASM | 74 | 99.83% | 99.99% | 99.83% | +0.00%p | -0.16%p |
| railway-police-fitness-standard-study | WASM | 75 | 99.92% | 99.99% | 99.92% | +0.00%p | -0.07%p |
| railway-police-fitness-standard-study | WASM | 76 | 99.86% | 99.98% | 99.86% | +0.00%p | -0.12%p |
| railway-police-fitness-standard-study | WASM | 77 | 99.79% | 99.86% | 99.79% | +0.00%p | -0.07%p |
| railway-police-fitness-standard-study | WASM | 79 | 99.95% | 99.96% | 99.95% | +0.00%p | -0.01%p |
| regional-employment-survey-report | Native | 32 | 99.96% | 99.97% | 99.96% | +0.00%p | -0.01%p |
| regional-employment-survey-report | WASM | 23 | 99.78% | 99.74% | 99.77% | -0.01%p | +0.03%p |
| research-progress-checklist | WASM | 2 | 64.69% | 100.00% | 99.99% | +35.30%p | -0.01%p |
| smoke-free-sports-facility-study | Native | 4 | 99.86% | 99.87% | 99.86% | +0.00%p | -0.01%p |
| smoke-free-sports-facility-study | Native | 47 | 99.42% | 99.50% | 99.42% | +0.00%p | -0.08%p |
| smoke-free-sports-facility-study | Native | 317 | 99.95% | 99.96% | 99.95% | +0.00%p | -0.01%p |
| smoke-free-sports-facility-study | WASM | 47 | 99.43% | 99.73% | 99.43% | +0.00%p | -0.30%p |
| smoke-free-sports-facility-study | WASM | 48 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| smoke-free-sports-facility-study | WASM | 224 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| sports-facility-regulation-impact-analysis | Native | 12 | 99.79% | 99.81% | 99.79% | +0.00%p | -0.02%p |
| sports-facility-regulation-impact-analysis | Native | 13 | 99.62% | 99.73% | 99.62% | +0.00%p | -0.11%p |
| traffic-safety-regulation-impact-analysis | WASM | 8 | 99.94% | 99.95% | 99.94% | +0.00%p | -0.01%p |
| traffic-safety-regulation-impact-analysis | WASM | 9 | 99.98% | 100.00% | 99.98% | +0.00%p | -0.02%p |
| traffic-safety-regulation-impact-analysis | WASM | 13 | 99.88% | 99.92% | 99.88% | +0.00%p | -0.04%p |
| traffic-safety-regulation-impact-analysis | WASM | 21 | 99.91% | 99.93% | 99.91% | +0.00%p | -0.02%p |
| traffic-safety-regulation-impact-analysis | WASM | 23 | 99.82% | 99.86% | 99.82% | +0.00%p | -0.04%p |
| traffic-safety-regulation-impact-analysis | WASM | 24 | 99.58% | 99.61% | 99.58% | +0.00%p | -0.03%p |
| vocational-curriculum-proposal | Native | 1 | 99.97% | 100.00% | 99.97% | +0.00%p | -0.03%p |
| vocational-curriculum-proposal | Native | 5 | 99.93% | 99.98% | 99.93% | +0.00%p | -0.05%p |
| vocational-curriculum-proposal | WASM | 1 | 99.94% | 100.00% | 99.94% | +0.00%p | -0.06%p |
| vocational-curriculum-proposal | WASM | 3 | 99.96% | 99.98% | 99.96% | +0.00%p | -0.02%p |
| vocational-curriculum-proposal | WASM | 4 | 99.96% | 99.97% | 99.96% | +0.00%p | -0.01%p |
| vocational-curriculum-proposal | WASM | 5 | 99.88% | 99.98% | 99.88% | +0.00%p | -0.10%p |
| vocational-curriculum-proposal | WASM | 56 | 99.95% | 100.00% | 99.95% | +0.00%p | -0.05%p |
| weather-act-amendment-briefing | Native | 5 | 99.12% | 99.74% | 99.73% | +0.61%p | -0.01%p |
| weather-act-amendment-briefing | Native | 7 | 99.81% | 99.92% | 99.81% | +0.00%p | -0.11%p |
| weather-act-amendment-briefing | Native | 11 | 98.63% | 98.66% | 98.63% | +0.00%p | -0.03%p |
| weather-act-amendment-briefing | Native | 12 | 99.44% | 99.55% | 99.44% | +0.00%p | -0.11%p |
| weather-act-amendment-briefing | Native | 17 | 99.55% | 99.56% | 99.55% | +0.00%p | -0.01%p |
| weather-act-amendment-briefing | Native | 18 | 99.49% | 99.76% | 99.49% | +0.00%p | -0.27%p |
| weather-act-amendment-briefing | Native | 21 | 99.66% | 99.71% | 99.66% | +0.00%p | -0.05%p |
| weather-act-amendment-briefing | Native | 27 | 99.10% | 99.11% | 99.10% | +0.00%p | -0.01%p |
| weather-act-amendment-briefing | Native | 29 | 99.16% | 99.23% | 99.16% | +0.00%p | -0.07%p |
| weather-act-amendment-briefing | WASM | 6 | 99.75% | 99.76% | 99.75% | +0.00%p | -0.01%p |
| weather-act-amendment-briefing | WASM | 7 | 99.81% | 99.92% | 99.81% | +0.00%p | -0.11%p |
| weather-act-amendment-briefing | WASM | 8 | 99.80% | 99.82% | 99.80% | +0.00%p | -0.02%p |
| weather-act-amendment-briefing | WASM | 9 | 99.66% | 99.68% | 99.66% | +0.00%p | -0.02%p |
| weather-act-amendment-briefing | WASM | 10 | 99.72% | 99.73% | 99.72% | +0.00%p | -0.01%p |
| weather-act-amendment-briefing | WASM | 11 | 98.65% | 98.66% | 98.65% | +0.00%p | -0.01%p |
| weather-act-amendment-briefing | WASM | 12 | 99.45% | 99.52% | 99.45% | +0.00%p | -0.07%p |
| weather-act-amendment-briefing | WASM | 17 | 99.55% | 99.56% | 99.55% | +0.00%p | -0.01%p |
| weather-act-amendment-briefing | WASM | 18 | 99.48% | 99.76% | 99.48% | +0.00%p | -0.28%p |
| weather-act-amendment-briefing | WASM | 21 | 99.67% | 99.70% | 99.67% | +0.00%p | -0.03%p |
| weather-act-amendment-briefing | WASM | 22 | 98.78% | 98.87% | 98.78% | +0.00%p | -0.09%p |
| weather-act-amendment-briefing | WASM | 29 | 99.15% | 99.19% | 99.15% | +0.00%p | -0.04%p |
| women-development-oda-plan | Native | 1 | 99.99% | 100.00% | 99.99% | +0.00%p | -0.01%p |
| women-development-oda-plan | WASM | 15 | 92.05% | 99.09% | 98.69% | +6.64%p | -0.40%p |
| women-development-oda-plan | WASM | 16 | 99.00% | 99.93% | 99.90% | +0.90%p | -0.03%p |
| tacline | Native | 1 | 98.33% | 97.90% | 98.30% | -0.03%p | +0.40%p |
| tacline | Native | 2 | 98.73% | 98.69% | 98.70% | -0.03%p | +0.01%p |
| tacline | WASM | 1 | 98.34% | 97.93% | 98.31% | -0.03%p | +0.38%p |
| tacline | WASM | 2 | 98.72% | 98.69% | 98.70% | -0.02%p | +0.01%p |

</details>

<details>
<summary>미확인 항목과 이유</summary>

| 입력 | 경로 | 항목 | 사유 | 쪽 |
| --- | --- | --- | --- | --- |
| aift | Native | 원 PR | 원 PR 쪽별 자료 없음 | 1–74 |
| aift | WASM | 원 PR | 원 PR 쪽별 자료 없음 | 1–74 |
| authority-delegation-table | Native | 기준판 | 기준판 4쪽·PDF 5쪽으로 대응 불가 | 1–5 |
| authority-delegation-table | WASM | 기준판 | 기준판 4쪽·PDF 5쪽으로 대응 불가 | 1–5 |
| end-run-two-lines | Native | 원 PR | 원 PR 쪽별 자료 없음 | 1–2 |
| end-run-two-lines | WASM | 원 PR | 원 PR 쪽별 자료 없음 | 1–2 |
| exam_math | Native | 원 PR | 원 PR 쪽별 자료 없음 | 1–20 |
| exam_math | WASM | 원 PR | 원 PR 쪽별 자료 없음 | 1–20 |
| exam_math_no | Native | 원 PR | 원 PR 쪽별 자료 없음 | 1–20 |
| exam_math_no | WASM | 원 PR | 원 PR 쪽별 자료 없음 | 1–20 |
| hft-sharp_taegothic-probe | Native | 원 PR | 원 PR 쪽별 자료 없음 | 1–4 |
| hft-sharp_taegothic-probe | WASM | 원 PR | 원 PR 쪽별 자료 없음 | 1–4 |
| hft-sinmyeong_taegothic-probe | Native | 원 PR | 원 PR 쪽별 자료 없음 | 1–4 |
| hft-sinmyeong_taegothic-probe | WASM | 원 PR | 원 PR 쪽별 자료 없음 | 1–4 |
| personnel-research-task-order | Native | 기준판 | 기준판 11쪽·PDF 10쪽으로 대응 불가 | 1–10 |
| personnel-research-task-order | WASM | 기준판 | 기준판 11쪽·PDF 10쪽으로 대응 불가 | 1–10 |
| sample-document | Native | 원 PR | 원 PR 쪽별 자료 없음 | 1–2 |
| sample-document | WASM | 원 PR | 원 PR 쪽별 자료 없음 | 1–2 |

</details>


### 추가 대조 입력 · 1쌍 2쪽

`d726da6ad8`에서 저장소에 추가한 검증 자료는 HWP 10개, HWPX 17개, PDF 28개로 총 55개 파일, 2,573,563바이트입니다. 기존 #8960의 HWPX 한 개를 합쳐 28쌍, 인쇄본 86쪽입니다. 26쌍은 MCP 인쇄 영수증과 입력·PDF 해시, 출력 엔진과 모드를 대조했습니다. #10922의 두 쌍은 기여자의 인쇄 기록과 해시를 사용했습니다. `9d746173fd`는 테스트 코드만 변경해 아래 입력과 인쇄본을 유지합니다. 기존 제출표와 겹친 쪽은 다시 더하지 않습니다. 28개 PDF 중 한글 2020 출력 27개와 한글 2024 출력 1개는 모두 Hancom PDF 1.3.0.550입니다.

**#8960의 2024 인쇄본은 이번 통합 대조에만 사용합니다.** 기존 [MANIFEST.json](../../../samples/issue8960/MANIFEST.json)과 [설명](../../../samples/issue8960/README.md) 및 기존 검사는 파일명에 2020이 들어간 Creator 2022의 PDF를 참조합니다. 이번에는 같은 HWPX를 한컴 2024로 인쇄했습니다. 기존 회귀의 인쇄본이나 수치 기준을 교체한 것으로 해석하지 않습니다. 구분선 표와 ‘접수’ 줄은 두 쪽을 모두 확인합니다.

<details>
<summary>이 PR에 해당하는 입력과 인쇄본의 출처</summary>

`Hwp 2024 13.0.0.4225` · Hancom PDF 1.3.0.550 · PDF 1.4 · MCP `hancom2024_pdf_driver_one_up` · `print_method=0`

| 구분 | 입력 | 대응 PDF | 쪽수 |
| --- | --- | --- | --- |
| 기존 2022 Print 대체용 2024 인쇄 대조 | [`36439173-empty-tac-line-baseline.hwpx`](https://github.com/edwardkim/rhwp/blob/d726da6ad8c780cd4dc954d932379546e9041f8c/samples/issue8960/36439173-empty-tac-line-baseline.hwpx) | [`36439173-empty-tac-line-baseline-2024.pdf`](https://github.com/edwardkim/rhwp/blob/d726da6ad8c780cd4dc954d932379546e9041f8c/pdf/issue8960/36439173-empty-tac-line-baseline-2024.pdf) | 2 |

| 편집 전 원본 | SHA-256 |
| --- | --- |
| [`36439173-empty-tac-line-baseline.hwpx`](https://github.com/edwardkim/rhwp/blob/d726da6ad8c780cd4dc954d932379546e9041f8c/samples/issue8960/36439173-empty-tac-line-baseline.hwpx) | `23c994d726238de000fc06cfec794142cbe1710472b837bc25034b282f6676e8` |

</details>

### 출력 대조 조건

쪽수가 다른 자료는 기준 대비 증감에서 제외하고 후보와 인쇄본을 직접 대조합니다. 기여자의 원 제출값과 같은 조건으로 다시 실행한 원 PR의 값은 나눠 기록합니다.

Native Skia와 새로 빌드한 WASM Canvas2D는 입력·인쇄본·글꼴·도구 및 실제 렌더러를 고정해 전쪽을 대조합니다. 사용한 한컴 2020·2024 데스크톱 Hancom PDF Print의 제품·빌드·인쇄 기록을 대응시켰습니다. 2022 호환 조판 옵션은 PDF 출력 버전과 무관합니다. 초기 WASM에는 이전 차트 라이브러리가 섞여 최종 증거에서 제외합니다.

<details>
<summary>원 제출표 37종 · 경로당 2,432쪽</summary>

원 제출 TSV에 있는 최저 표시값과 해당 쪽입니다. 같은 최저값이 여러 번 나오면 처음 나온 쪽을 적었습니다. 새 통합 후보의 점수는 별도입니다.

| 문서 | 쪽수 | 제출 Native 최저 | 제출 WASM 최저 |
| --- | --- | --- | --- |
| 156767332-broadcast-revenue-attachment | 8 | [99.98% · 7쪽](https://github.com/planet6897/rhwp/blob/f087862b92b63c12ef049f25f865944caf373df0/mydocs/pr/assets/issue_520_repeated_spaces/broadcast/broadcast-native-fixed.tsv) | [99.98% · 7쪽](https://github.com/planet6897/rhwp/blob/f087862b92b63c12ef049f25f865944caf373df0/mydocs/pr/assets/issue_520_repeated_spaces/broadcast/broadcast-wasm-fixed.tsv) |
| authority-delegation-table | 5 | [99.97% · 4쪽](https://github.com/planet6897/rhwp/blob/f087862b92b63c12ef049f25f865944caf373df0/mydocs/pr/assets/issue_386_page_tail/delegation/delegation-native-fixed.tsv) | [99.97% · 4쪽](https://github.com/planet6897/rhwp/blob/f087862b92b63c12ef049f25f865944caf373df0/mydocs/pr/assets/issue_386_page_tail/delegation/delegation-wasm-fixed.tsv) |
| childcare-accreditation-study | 207 | [99.19% · 198쪽](https://github.com/planet6897/rhwp/blob/f087862b92b63c12ef049f25f865944caf373df0/mydocs/pr/assets/issue_746_outline_flow/childcare/childcare-native-fixed.tsv) | [99.22% · 190쪽](https://github.com/planet6897/rhwp/blob/f087862b92b63c12ef049f25f865944caf373df0/mydocs/pr/assets/issue_746_outline_flow/childcare/childcare-wasm-fixed.tsv) |
| co2-policy-research-report | 30 | [98.35% · 2쪽](https://github.com/planet6897/rhwp/blob/f087862b92b63c12ef049f25f865944caf373df0/mydocs/pr/assets/issue_767_saved_row_cut/co2/co2-native-fixed.tsv) | [98.34% · 2쪽](https://github.com/planet6897/rhwp/blob/f087862b92b63c12ef049f25f865944caf373df0/mydocs/pr/assets/issue_767_saved_row_cut/co2/co2-wasm-fixed.tsv) |
| culture-arts-industry-interim-report | 338 | [98.58% · 286쪽](https://github.com/planet6897/rhwp/blob/f087862b92b63c12ef049f25f865944caf373df0/mydocs/pr/assets/issue_746_outline_flow/culture/culture-native-fixed.tsv) | [98.59% · 286쪽](https://github.com/planet6897/rhwp/blob/f087862b92b63c12ef049f25f865944caf373df0/mydocs/pr/assets/issue_746_outline_flow/culture/culture-wasm-fixed.tsv) |
| derivatives-supervision-midterm-report | 113 | [99.02% · 91쪽](https://github.com/planet6897/rhwp/blob/f087862b92b63c12ef049f25f865944caf373df0/mydocs/pr/assets/issue_626_whole_floats/derivatives/derivatives-native-fixed.tsv) | [99.02% · 91쪽](https://github.com/planet6897/rhwp/blob/f087862b92b63c12ef049f25f865944caf373df0/mydocs/pr/assets/issue_626_whole_floats/derivatives/derivatives-wasm-fixed.tsv) |
| dietary-education-basic-plan | 26 | [99.27% · 1쪽](https://github.com/planet6897/rhwp/blob/f087862b92b63c12ef049f25f865944caf373df0/mydocs/pr/assets/issue_360_paired_rewind/dietary/dietary-native-fixed.tsv) | [99.26% · 1쪽](https://github.com/planet6897/rhwp/blob/f087862b92b63c12ef049f25f865944caf373df0/mydocs/pr/assets/issue_360_paired_rewind/dietary/dietary-wasm-fixed.tsv) |
| dual-use-technology-proposal | 56 | [95.88% · 19쪽](https://github.com/planet6897/rhwp/blob/f087862b92b63c12ef049f25f865944caf373df0/mydocs/pr/assets/issue_767_saved_row_cut/technology/technology-native-fixed.tsv) | [95.52% · 19쪽](https://github.com/planet6897/rhwp/blob/f087862b92b63c12ef049f25f865944caf373df0/mydocs/pr/assets/issue_767_saved_row_cut/technology/technology-wasm-fixed.tsv) |
| education-research-report | 150 | [95.40% · 64쪽](https://github.com/planet6897/rhwp/blob/f087862b92b63c12ef049f25f865944caf373df0/mydocs/pr/assets/issue_746_outline_flow/education/education-native-fixed.tsv) | [95.35% · 64쪽](https://github.com/planet6897/rhwp/blob/f087862b92b63c12ef049f25f865944caf373df0/mydocs/pr/assets/issue_746_outline_flow/education/education-wasm-fixed.tsv) |
| emergency-resource-survey-form | 26 | [99.17% · 3쪽](https://github.com/planet6897/rhwp/blob/f087862b92b63c12ef049f25f865944caf373df0/mydocs/pr/assets/issue_767_saved_row_cut/rescue/rescue-native-fixed.tsv) | [99.17% · 3쪽](https://github.com/planet6897/rhwp/blob/f087862b92b63c12ef049f25f865944caf373df0/mydocs/pr/assets/issue_767_saved_row_cut/rescue/rescue-wasm-fixed.tsv) |
| facility-use-permit-form | 2 | [100.00% · 1쪽](https://github.com/planet6897/rhwp/blob/f087862b92b63c12ef049f25f865944caf373df0/mydocs/pr/assets/issue_520_repeated_spaces/permit/permit-native-fixed.tsv) | [100.00% · 1쪽](https://github.com/planet6897/rhwp/blob/f087862b92b63c12ef049f25f865944caf373df0/mydocs/pr/assets/issue_520_repeated_spaces/permit/permit-wasm-fixed.tsv) |
| functional-ingredient-policy-plan | 22 | [98.44% · 15쪽](https://github.com/planet6897/rhwp/blob/f087862b92b63c12ef049f25f865944caf373df0/mydocs/pr/assets/issue_635_page_ends/ingredient/ingredient-native-fixed.tsv) | [98.43% · 15쪽](https://github.com/planet6897/rhwp/blob/f087862b92b63c12ef049f25f865944caf373df0/mydocs/pr/assets/issue_635_page_ends/ingredient/ingredient-wasm-fixed.tsv) |
| hanja-education-survey-report | 65 | [99.46% · 48쪽](https://github.com/planet6897/rhwp/blob/f087862b92b63c12ef049f25f865944caf373df0/mydocs/pr/assets/issue_626_whole_floats/hanja/hanja-native-fixed.tsv) | [98.92% · 1쪽](https://github.com/planet6897/rhwp/blob/f087862b92b63c12ef049f25f865944caf373df0/mydocs/pr/assets/issue_626_whole_floats/hanja/hanja-wasm-fixed.tsv) |
| health-insurance-decree-briefing | 25 | [99.63% · 5쪽](https://github.com/planet6897/rhwp/blob/f087862b92b63c12ef049f25f865944caf373df0/mydocs/pr/assets/issue_360_paired_rewind/insurance/insurance-native-fixed.tsv) | [99.64% · 5쪽](https://github.com/planet6897/rhwp/blob/f087862b92b63c12ef049f25f865944caf373df0/mydocs/pr/assets/issue_360_paired_rewind/insurance/insurance-wasm-fixed.tsv) |
| heritage-science-summary | 15 | [99.63% · 8쪽](https://github.com/planet6897/rhwp/blob/f087862b92b63c12ef049f25f865944caf373df0/mydocs/pr/assets/issue_767_saved_row_cut/heritage/heritage-native-fixed.tsv) | [99.60% · 8쪽](https://github.com/planet6897/rhwp/blob/f087862b92b63c12ef049f25f865944caf373df0/mydocs/pr/assets/issue_767_saved_row_cut/heritage/heritage-wasm-fixed.tsv) |
| livestock-heritage-survey-proposal | 34 | [91.52% · 1쪽](https://github.com/planet6897/rhwp/blob/f087862b92b63c12ef049f25f865944caf373df0/mydocs/pr/assets/issue_767_saved_row_cut/livestock/livestock-native-fixed.tsv) | [91.65% · 1쪽](https://github.com/planet6897/rhwp/blob/f087862b92b63c12ef049f25f865944caf373df0/mydocs/pr/assets/issue_767_saved_row_cut/livestock/livestock-wasm-fixed.tsv) |
| manufacturing-supply-trend | 36 | [99.80% · 10쪽](https://github.com/planet6897/rhwp/blob/f087862b92b63c12ef049f25f865944caf373df0/mydocs/pr/assets/issue_767_saved_row_cut/supply/supply-native-fixed.tsv) | [99.82% · 10쪽](https://github.com/planet6897/rhwp/blob/f087862b92b63c12ef049f25f865944caf373df0/mydocs/pr/assets/issue_767_saved_row_cut/supply/supply-wasm-fixed.tsv) |
| military-design-research-proposal | 4 | [99.54% · 2쪽](https://github.com/planet6897/rhwp/blob/f087862b92b63c12ef049f25f865944caf373df0/mydocs/pr/assets/issue_635_page_ends/military/military-native-fixed.tsv) | [99.53% · 2쪽](https://github.com/planet6897/rhwp/blob/f087862b92b63c12ef049f25f865944caf373df0/mydocs/pr/assets/issue_635_page_ends/military/military-wasm-fixed.tsv) |
| mine-cleanup-final-report | 144 | [99.73% · 122쪽](https://github.com/planet6897/rhwp/blob/f087862b92b63c12ef049f25f865944caf373df0/mydocs/pr/assets/issue_779_vertical_drift/mine/mine-native-fixed.tsv) | [99.75% · 122쪽](https://github.com/planet6897/rhwp/blob/f087862b92b63c12ef049f25f865944caf373df0/mydocs/pr/assets/issue_779_vertical_drift/mine/mine-wasm-fixed.tsv) |
| national-technology-planning-report | 173 | [96.54% · 115쪽](https://github.com/planet6897/rhwp/blob/f087862b92b63c12ef049f25f865944caf373df0/mydocs/pr/assets/issue_386_page_tail/planning/planning-native-fixed.tsv) | [96.62% · 115쪽](https://github.com/planet6897/rhwp/blob/f087862b92b63c12ef049f25f865944caf373df0/mydocs/pr/assets/issue_386_page_tail/planning/planning-wasm-fixed.tsv) |
| personnel-research-task-order | 10 | [99.36% · 5쪽](https://github.com/planet6897/rhwp/blob/f087862b92b63c12ef049f25f865944caf373df0/mydocs/pr/assets/issue_635_page_ends/personnel/personnel-native-fixed.tsv) | [99.34% · 5쪽](https://github.com/planet6897/rhwp/blob/f087862b92b63c12ef049f25f865944caf373df0/mydocs/pr/assets/issue_635_page_ends/personnel/personnel-wasm-fixed.tsv) |
| pigeon-management-guide | 33 | [98.49% · 27쪽](https://github.com/planet6897/rhwp/blob/f087862b92b63c12ef049f25f865944caf373df0/mydocs/pr/assets/issue_626_whole_floats/pigeon/pigeon-native-fixed.tsv) | [98.47% · 27쪽](https://github.com/planet6897/rhwp/blob/f087862b92b63c12ef049f25f865944caf373df0/mydocs/pr/assets/issue_626_whole_floats/pigeon/pigeon-wasm-fixed.tsv) |
| policy-research-committee-minutes | 18 | [99.75% · 1쪽](https://github.com/planet6897/rhwp/blob/f087862b92b63c12ef049f25f865944caf373df0/mydocs/pr/assets/issue_626_whole_floats/minutes/minutes-native-fixed.tsv) | [99.74% · 1쪽](https://github.com/planet6897/rhwp/blob/f087862b92b63c12ef049f25f865944caf373df0/mydocs/pr/assets/issue_626_whole_floats/minutes/minutes-wasm-fixed.tsv) |
| product-recall-press-release | 12 | [98.40% · 3쪽](https://github.com/planet6897/rhwp/blob/f087862b92b63c12ef049f25f865944caf373df0/mydocs/pr/assets/issue_520_repeated_spaces/recall/recall-native-fixed.tsv) | [98.39% · 3쪽](https://github.com/planet6897/rhwp/blob/f087862b92b63c12ef049f25f865944caf373df0/mydocs/pr/assets/issue_520_repeated_spaces/recall/recall-wasm-fixed.tsv) |
| railway-police-fitness-standard-study | 80 | [98.89% · 64쪽](https://github.com/planet6897/rhwp/blob/f087862b92b63c12ef049f25f865944caf373df0/mydocs/pr/assets/issue_635_page_ends/railway/railway-native-fixed.tsv) | [98.82% · 64쪽](https://github.com/planet6897/rhwp/blob/f087862b92b63c12ef049f25f865944caf373df0/mydocs/pr/assets/issue_635_page_ends/railway/railway-wasm-fixed.tsv) |
| regional-employment-survey-report | 69 | [97.59% · 1쪽](https://github.com/planet6897/rhwp/blob/f087862b92b63c12ef049f25f865944caf373df0/mydocs/pr/assets/issue_767_saved_row_cut/employment/employment-native-fixed.tsv) | [97.59% · 1쪽](https://github.com/planet6897/rhwp/blob/f087862b92b63c12ef049f25f865944caf373df0/mydocs/pr/assets/issue_767_saved_row_cut/employment/employment-wasm-fixed.tsv) |
| research-progress-checklist | 2 | [100.00% · 1쪽](https://github.com/planet6897/rhwp/blob/f087862b92b63c12ef049f25f865944caf373df0/mydocs/pr/assets/issue_626_whole_floats/checklist/checklist-native-fixed.tsv) | [100.00% · 1쪽](https://github.com/planet6897/rhwp/blob/f087862b92b63c12ef049f25f865944caf373df0/mydocs/pr/assets/issue_626_whole_floats/checklist/checklist-wasm-fixed.tsv) |
| smoke-free-sports-facility-study | 419 | [95.64% · 355쪽](https://github.com/planet6897/rhwp/blob/f087862b92b63c12ef049f25f865944caf373df0/mydocs/pr/assets/issue_746_outline_flow/sports/sports-native-fixed.tsv) | [95.68% · 355쪽](https://github.com/planet6897/rhwp/blob/f087862b92b63c12ef049f25f865944caf373df0/mydocs/pr/assets/issue_746_outline_flow/sports/sports-wasm-fixed.tsv) |
| social-service-job-evaluation | 23 | [99.72% · 14쪽](https://github.com/planet6897/rhwp/blob/f087862b92b63c12ef049f25f865944caf373df0/mydocs/pr/assets/issue_386_page_tail/evaluation/evaluation-native-fixed.tsv) | [99.72% · 14쪽](https://github.com/planet6897/rhwp/blob/f087862b92b63c12ef049f25f865944caf373df0/mydocs/pr/assets/issue_386_page_tail/evaluation/evaluation-wasm-fixed.tsv) |
| sports-facility-regulation-impact-analysis | 20 | [99.73% · 13쪽](https://github.com/planet6897/rhwp/blob/f087862b92b63c12ef049f25f865944caf373df0/mydocs/pr/assets/issue_520_repeated_spaces/sports/sports-native-fixed.tsv) | [99.73% · 13쪽](https://github.com/planet6897/rhwp/blob/f087862b92b63c12ef049f25f865944caf373df0/mydocs/pr/assets/issue_520_repeated_spaces/sports/sports-wasm-fixed.tsv) |
| tacline | 2 | [97.90% · 1쪽](https://github.com/planet6897/rhwp/blob/f087862b92b63c12ef049f25f865944caf373df0/mydocs/pr/assets/issue_767_saved_row_cut/tacline/tacline-native-fixed.tsv) | [97.93% · 1쪽](https://github.com/planet6897/rhwp/blob/f087862b92b63c12ef049f25f865944caf373df0/mydocs/pr/assets/issue_767_saved_row_cut/tacline/tacline-wasm-fixed.tsv) |
| textbox-outline-numbering | 2 | [100.00% · 1쪽](https://github.com/planet6897/rhwp/blob/f087862b92b63c12ef049f25f865944caf373df0/mydocs/pr/assets/issue_746_outline_flow/boxes/boxes-native-fixed.tsv) | [100.00% · 1쪽](https://github.com/planet6897/rhwp/blob/f087862b92b63c12ef049f25f865944caf373df0/mydocs/pr/assets/issue_746_outline_flow/boxes/boxes-wasm-fixed.tsv) |
| traffic-safety-regulation-impact-analysis | 25 | [98.71% · 5쪽](https://github.com/planet6897/rhwp/blob/f087862b92b63c12ef049f25f865944caf373df0/mydocs/pr/assets/issue_520_repeated_spaces/traffic/traffic-native-fixed.tsv) | [98.74% · 5쪽](https://github.com/planet6897/rhwp/blob/f087862b92b63c12ef049f25f865944caf373df0/mydocs/pr/assets/issue_520_repeated_spaces/traffic/traffic-wasm-fixed.tsv) |
| vocational-curriculum-proposal | 56 | [99.66% · 2쪽](https://github.com/planet6897/rhwp/blob/f087862b92b63c12ef049f25f865944caf373df0/mydocs/pr/assets/issue_767_saved_row_cut/curriculum/curriculum-native-fixed.tsv) | [99.65% · 2쪽](https://github.com/planet6897/rhwp/blob/f087862b92b63c12ef049f25f865944caf373df0/mydocs/pr/assets/issue_767_saved_row_cut/curriculum/curriculum-wasm-fixed.tsv) |
| wastewater-toxicity-summary | 68 | [98.27% · 49쪽](https://github.com/planet6897/rhwp/blob/f087862b92b63c12ef049f25f865944caf373df0/mydocs/pr/assets/issue_635_page_ends/wastewater/wastewater-native-fixed.tsv) | [98.27% · 49쪽](https://github.com/planet6897/rhwp/blob/f087862b92b63c12ef049f25f865944caf373df0/mydocs/pr/assets/issue_635_page_ends/wastewater/wastewater-wasm-fixed.tsv) |
| weather-act-amendment-briefing | 43 | [98.66% · 11쪽](https://github.com/planet6897/rhwp/blob/f087862b92b63c12ef049f25f865944caf373df0/mydocs/pr/assets/issue_360_paired_rewind/weather/weather-native-fixed.tsv) | [98.66% · 11쪽](https://github.com/planet6897/rhwp/blob/f087862b92b63c12ef049f25f865944caf373df0/mydocs/pr/assets/issue_360_paired_rewind/weather/weather-wasm-fixed.tsv) |
| women-development-oda-plan | 71 | [99.52% · 66쪽](https://github.com/planet6897/rhwp/blob/f087862b92b63c12ef049f25f865944caf373df0/mydocs/pr/assets/issue_779_vertical_drift/women/women-native-fixed.tsv) | [99.09% · 15쪽](https://github.com/planet6897/rhwp/blob/f087862b92b63c12ef049f25f865944caf373df0/mydocs/pr/assets/issue_779_vertical_drift/women/women-wasm-fixed.tsv) |

</details>

<details>
<summary>대조 입력과 인쇄본 88개 파일 · SHA-256 및 검토 커밋 대조</summary>

측정 목록의 SHA-256 및 Git 객체를 대조했습니다. ‘포함’은 해당 파일과 검토 커밋의 Git 객체가 같다는 뜻입니다. 출력 결과는 별도입니다.

| 대상 | 저장소 경로 | SHA-256 | 검토 커밋 |
| --- | --- | --- | --- |
| 156767332-broadcast-revenue-attachment | [`samples/issue6879/156767332-broadcast-revenue-attachment.hwp`](../../../samples/issue6879/156767332-broadcast-revenue-attachment.hwp) | `958272e13220f4296755e0f7cfa0f477e013f8dee411080e500b46e68c2d9634` | 포함 |
| 156767332-broadcast-revenue-attachment | [`pdf/issue6879/156767332-broadcast-revenue-attachment-2020.pdf`](../../../pdf/issue6879/156767332-broadcast-revenue-attachment-2020.pdf) | `271e1005ce297a16ed68a3b6267c2f4de626cad078a7bcad95ce7aed60c6eacc` | 포함 |
| aift | [`samples/hwpx/aift.hwpx`](../../../samples/hwpx/aift.hwpx) | `5e27ee51825d10f0f51bd04935f0f9f8fc24f930a010367d822638964fefd491` | 포함 |
| aift | [`pdf/issue5961-axis/aift-2020.pdf`](../../../pdf/issue5961-axis/aift-2020.pdf) | `cccf1955714f60faf17eefee2f75dad184cbb6861b2c2cdba4c8c44308ab8794` | 포함 |
| authority-delegation-table | [`samples/docs386/authority-delegation-table.hwp`](../../../samples/docs386/authority-delegation-table.hwp) | `1f793eb0fd3f842cae5c6fea3d48e36121f47b7255cfc8bd55fd28ded9a2ae52` | 포함 |
| authority-delegation-table | [`pdf/docs386/authority-delegation-table-2020.pdf`](../../../pdf/docs386/authority-delegation-table-2020.pdf) | `26715a23e812c7eb85fa3c171f7b42e7de4c5fcb794c9e62f392dadde025cac4` | 포함 |
| childcare-accreditation-study | [`samples/docs619/childcare-accreditation-study.hwp`](../../../samples/docs619/childcare-accreditation-study.hwp) | `e0e6b44878f76129a3cdea1f7654ca5fdcc41730ca6e780c6dd59dd2d3f8aa33` | 포함 |
| childcare-accreditation-study | [`pdf/docs619/childcare-accreditation-study-2020.pdf`](../../../pdf/docs619/childcare-accreditation-study-2020.pdf) | `1a6537133c68c2a6f15b2b7dd2d63fbfbec2f49c68b14293bbfa98e67fcb0592` | 포함 |
| co2-policy-research-report | [`samples/docs767/co2-policy-research-report.hwp`](../../../samples/docs767/co2-policy-research-report.hwp) | `55e7702d48be06d40dc3d51cf5ed3db147a592bfe35574965418774d194d51fc` | 포함 |
| co2-policy-research-report | [`pdf/docs767/co2-policy-research-report-2020.pdf`](../../../pdf/docs767/co2-policy-research-report-2020.pdf) | `b0b5c7074b207cdef4bbcbf4dd537b4bf8a5a526391717da59729234e1fd9bbc` | 포함 |
| culture-arts-industry-interim-report | [`samples/docs557/culture-arts-industry-interim-report.hwp`](../../../samples/docs557/culture-arts-industry-interim-report.hwp) | `f3decb79a9b96c8933e5b3976024320152d917372f4ff32f0e5bfd4e8f01603a` | 포함 |
| culture-arts-industry-interim-report | [`pdf/docs557/culture-arts-industry-interim-report-2020.pdf`](../../../pdf/docs557/culture-arts-industry-interim-report-2020.pdf) | `caf6132f55a8108e084cfb08b7a75d7771a628c88cb83f166db46b4785fab69b` | 포함 |
| derivatives-supervision-midterm-report | [`samples/docs626/derivatives-supervision-midterm-report.hwp`](../../../samples/docs626/derivatives-supervision-midterm-report.hwp) | `c95d7f6487e8b767cf4bdb90fc71646eaa2f362da3c3762f2a7b264c6e39bf10` | 포함 |
| derivatives-supervision-midterm-report | [`pdf/docs626/derivatives-supervision-midterm-report-2020.pdf`](../../../pdf/docs626/derivatives-supervision-midterm-report-2020.pdf) | `dc2077b2da7c48139fb2ea511017e86d5a2ee06486912949de4a58bf945e30d6` | 포함 |
| dietary-education-basic-plan | [`samples/docs360/dietary-education-basic-plan.hwp`](../../../samples/docs360/dietary-education-basic-plan.hwp) | `d31d86a3584a9d21bffb8ed837ba4c3d623e008996e58a28024823a932b2bf4b` | 포함 |
| dietary-education-basic-plan | [`pdf/docs360/dietary-education-basic-plan-2020.pdf`](../../../pdf/docs360/dietary-education-basic-plan-2020.pdf) | `d0a6fede513145fb131ddc02041862b329f50ffc6abeafdc7da7341a01b7ee11` | 포함 |
| dual-use-technology-proposal | [`samples/docs767/dual-use-technology-proposal.hwp`](../../../samples/docs767/dual-use-technology-proposal.hwp) | `9cb89d634141a510cc715dfbcd0c539c8ab8e0986827dbfd6e03eb857c631f75` | 포함 |
| dual-use-technology-proposal | [`pdf/docs767/dual-use-technology-proposal-2020.pdf`](../../../pdf/docs767/dual-use-technology-proposal-2020.pdf) | `cf8dce928d7e49d8dfe49aa4c3368e83af73c0e01208001789f576a6e92cb6a6` | 포함 |
| education-research-report | [`samples/docs616/education-research-report.hwp`](../../../samples/docs616/education-research-report.hwp) | `654b7dc8378aa8a42a5a174c5d9f87900605d8dff98c9aed6fb893660252bdbf` | 포함 |
| education-research-report | [`pdf/docs616/education-research-report-2020.pdf`](../../../pdf/docs616/education-research-report-2020.pdf) | `8ca21ffd38b5838e749034b3baf8ee067b98ae3bc83e4b3202cbe9049843982e` | 포함 |
| emergency-resource-survey-form | [`samples/docs767/emergency-resource-survey-form.hwpx`](../../../samples/docs767/emergency-resource-survey-form.hwpx) | `08d1964301f6f7d03f6e2ccc1eb4131a3cc523b2093b96af26e8fae170a46a77` | 포함 |
| emergency-resource-survey-form | [`pdf/docs767/emergency-resource-survey-form-2020.pdf`](../../../pdf/docs767/emergency-resource-survey-form-2020.pdf) | `4a640379be8f49f89301ca0688907a3db5acd464db613ee6401240696b7eb4ca` | 포함 |
| end-run-two-lines | [`samples/issue7626/end-run-two-lines.hwpx`](../../../samples/issue7626/end-run-two-lines.hwpx) | `444ca7fe666cf64e9d044718f17a20959d1e42a7a318a739e34c3f6e85e7d16f` | 포함 |
| end-run-two-lines | [`pdf/issue7626/end-run-two-lines-hwpx-2020.pdf`](../../../pdf/issue7626/end-run-two-lines-hwpx-2020.pdf) | `f79a1795430cf2af645ef8724e8f3a1d2e5bcd0cc1ee0d5a1d4e00c4f214bff8` | 포함 |
| exam_math | [`samples/exam_math.hwp`](../../../samples/exam_math.hwp) | `e40e3d675373c8efb3a844fc71f209600d3b0db987a04b3808b8e74a6b1671fe` | 포함 |
| exam_math | [`pdf/issue7642-exam-print/exam-04-exam_math-hwp-print-2020.pdf`](../../../pdf/issue7642-exam-print/exam-04-exam_math-hwp-print-2020.pdf) | `21e1b6930f2fbd9a8be3c1d839f45be84396697b03d4b3b682efa23d765d836b` | 포함 |
| exam_math_no | [`samples/exam_math_no.hwp`](../../../samples/exam_math_no.hwp) | `f4cb91a4deee10c7f2dd704fc96e500c9597c45cb430af9aa730014eb06bbeea` | 포함 |
| exam_math_no | [`pdf/issue7642-exam-print/exam-06-exam_math_no-hwp-print-2020.pdf`](../../../pdf/issue7642-exam-print/exam-06-exam_math_no-hwp-print-2020.pdf) | `c24467189b8e27ca780417865df3d388c3bbdda77d780acb409909c9566c8125` | 포함 |
| facility-use-permit-form | [`samples/docs520/facility-use-permit-form.hwp`](../../../samples/docs520/facility-use-permit-form.hwp) | `ba5e60bc30e7d2615b17e0016d35cf28126ec28842ac25b5e73db49172aea74b` | 포함 |
| facility-use-permit-form | [`pdf/docs520/facility-use-permit-form-2020.pdf`](../../../pdf/docs520/facility-use-permit-form-2020.pdf) | `6a90530725c097c1d9ca2e2b61852049c4b829a560d7e882e054c8861dc4ba59` | 포함 |
| functional-ingredient-policy-plan | [`samples/docs635/functional-ingredient-policy-plan.hwp`](../../../samples/docs635/functional-ingredient-policy-plan.hwp) | `9df964f5c02b1922530e3768d6ca1f57b2427522cd8b18a84113ab359d74a4f2` | 포함 |
| functional-ingredient-policy-plan | [`pdf/docs635/functional-ingredient-policy-plan-2020.pdf`](../../../pdf/docs635/functional-ingredient-policy-plan-2020.pdf) | `04e5d8287570bec36f1fa78d0f29eafa815cd4a69528a8bc100752a9f1e78c45` | 포함 |
| hanja-education-survey-report | [`samples/docs626/hanja-education-survey-report.hwp`](../../../samples/docs626/hanja-education-survey-report.hwp) | `e6f8f32b6d970f8adedaff998de779572e5df7696301f69e67923c1e5cd5d27d` | 포함 |
| hanja-education-survey-report | [`pdf/docs626/hanja-education-survey-report-2020.pdf`](../../../pdf/docs626/hanja-education-survey-report-2020.pdf) | `f11713fc50e05430e7d7bab63fa67d4c63249c15ac557771e9ecfdf9583d5dd2` | 포함 |
| health-insurance-decree-briefing | [`samples/docs360/health-insurance-decree-briefing.hwp`](../../../samples/docs360/health-insurance-decree-briefing.hwp) | `9d71c6f3643e985378ada165c43146adc15b9cb296984af77c73e8cdc8064113` | 포함 |
| health-insurance-decree-briefing | [`pdf/docs360/health-insurance-decree-briefing-2020.pdf`](../../../pdf/docs360/health-insurance-decree-briefing-2020.pdf) | `dd5f330b991732182ca21126f6f88f800795eedfa1cf05cd9c4a86fb1b1311df` | 포함 |
| heritage-science-summary | [`samples/docs767/heritage-science-summary.hwp`](../../../samples/docs767/heritage-science-summary.hwp) | `c7152cccd385ef09f44f737381d12460374f182947b0244ddd8ca68c5fff841a` | 포함 |
| heritage-science-summary | [`pdf/docs767/heritage-science-summary-2020.pdf`](../../../pdf/docs767/heritage-science-summary-2020.pdf) | `3ea36f5f785300a189fbdbab14879dd35e12741613f892861d249b2569f179d4` | 포함 |
| hft-sharp_taegothic-probe | [`samples/docs557/hft-sharp_taegothic-probe.hwpx`](../../../samples/docs557/hft-sharp_taegothic-probe.hwpx) | `f8c434062d0d5e631e4cba557137b0196a390445fbfbc8852a2b5eaa90ccacd5` | 포함 |
| hft-sharp_taegothic-probe | [`pdf/docs557/hft-sharp_taegothic-probe-2020.pdf`](../../../pdf/docs557/hft-sharp_taegothic-probe-2020.pdf) | `5db94841042765dafb0c6aeb630ad6c714399b090666170771cf1c478dfe7c27` | 포함 |
| hft-sinmyeong_taegothic-probe | [`samples/docs557/hft-sinmyeong_taegothic-probe.hwpx`](../../../samples/docs557/hft-sinmyeong_taegothic-probe.hwpx) | `676da38a68749ecfdecb808ad54fa70bede3daa5d32cc6201cca6e755d422b86` | 포함 |
| hft-sinmyeong_taegothic-probe | [`pdf/docs557/hft-sinmyeong_taegothic-probe-2020.pdf`](../../../pdf/docs557/hft-sinmyeong_taegothic-probe-2020.pdf) | `3f549395157d93d1666654572b0559138d931f67499fb7f1d42d48ad3cd4458c` | 포함 |
| livestock-heritage-survey-proposal | [`samples/docs767/livestock-heritage-survey-proposal.hwp`](../../../samples/docs767/livestock-heritage-survey-proposal.hwp) | `4becb614bf5e0b581947f2aed49a6a620b92726c934567699980e7dd5834d35b` | 포함 |
| livestock-heritage-survey-proposal | [`pdf/docs767/livestock-heritage-survey-proposal-2020.pdf`](../../../pdf/docs767/livestock-heritage-survey-proposal-2020.pdf) | `b673ced853de67ae1a1a63c6094d98b7290666052af89e523bae5ee8c7d4c614` | 포함 |
| manufacturing-supply-trend | [`samples/docs767/manufacturing-supply-trend.hwpx`](../../../samples/docs767/manufacturing-supply-trend.hwpx) | `0ff8f7c152842e14d40fec26510d74fc7cfcd8ef812e605c678141dbdb81c22f` | 포함 |
| manufacturing-supply-trend | [`pdf/docs767/manufacturing-supply-trend-2020.pdf`](../../../pdf/docs767/manufacturing-supply-trend-2020.pdf) | `7d8b8604bbeccba97091485f43494b14738815c1400abfd1d201727ca758f597` | 포함 |
| military-design-research-proposal | [`samples/docs635/military-design-research-proposal.hwp`](../../../samples/docs635/military-design-research-proposal.hwp) | `8795325f8edd2b817a8533ba7a3272f690b29af54509a0c2c2b3ec0a7f9d88c2` | 포함 |
| military-design-research-proposal | [`pdf/docs635/military-design-research-proposal-2020.pdf`](../../../pdf/docs635/military-design-research-proposal-2020.pdf) | `6ef6effa9cfc440423d3a26d35058f035460446baf29a465fd9ed5375e877e19` | 포함 |
| mine-cleanup-final-report | [`samples/docs779/mine-cleanup-final-report.hwp`](../../../samples/docs779/mine-cleanup-final-report.hwp) | `90e77052b9bb1d8d5e0a798c4e8a2d69745724d481eda866430a3e040d96cb79` | 포함 |
| mine-cleanup-final-report | [`pdf/docs779/mine-cleanup-final-report-2020.pdf`](../../../pdf/docs779/mine-cleanup-final-report-2020.pdf) | `b40352bd0a3168900ea1f39ad3f253856cb01d1511a76e48d762648b7a9c9d5d` | 포함 |
| national-technology-planning-report | [`samples/docs593/national-technology-planning-report.hwp`](../../../samples/docs593/national-technology-planning-report.hwp) | `26bd719e0131f0d9a2d2b265358ca9dbe749a5015a92f1e79c30e66774cddd7f` | 포함 |
| national-technology-planning-report | [`pdf/docs593/national-technology-planning-report-2020.pdf`](../../../pdf/docs593/national-technology-planning-report-2020.pdf) | `915561af5447f95083d94509413ae028a3351f5d8bbf6bb68bca701d82d3c320` | 포함 |
| personnel-research-task-order | [`samples/docs635/personnel-research-task-order.hwp`](../../../samples/docs635/personnel-research-task-order.hwp) | `eabdaaff8d81722fb678f7d6f461c6509153d31f4bc73cfe825faf910977dde3` | 포함 |
| personnel-research-task-order | [`pdf/docs635/personnel-research-task-order-2020.pdf`](../../../pdf/docs635/personnel-research-task-order-2020.pdf) | `4299cbacf38432e971609c7455ff86fe5abb377bc81e0b1ce4d5b606e9e1796d` | 포함 |
| pigeon-management-guide | [`samples/docs626/pigeon-management-guide.hwp`](../../../samples/docs626/pigeon-management-guide.hwp) | `401849018654fe75d5df31b7404c738dab99cc5cbccadcda2aa7366e0a57e8c0` | 포함 |
| pigeon-management-guide | [`pdf/docs626/pigeon-management-guide-2020.pdf`](../../../pdf/docs626/pigeon-management-guide-2020.pdf) | `a6b9ec629fbf677c3c9828e40cd821f7daf6ede20eed4deae930250d547bf3d3` | 포함 |
| policy-research-committee-minutes | [`samples/docs626/policy-research-committee-minutes.hwp`](../../../samples/docs626/policy-research-committee-minutes.hwp) | `184e8aa39e7aa60201981f493a0d9675acf3bb1d6148dfff197a7c12f2627777` | 포함 |
| policy-research-committee-minutes | [`pdf/docs626/policy-research-committee-minutes-2020.pdf`](../../../pdf/docs626/policy-research-committee-minutes-2020.pdf) | `eda497615ac3f41e6acf3cc5256a5537dfe6aaa3f5caefd7d9832661499108a4` | 포함 |
| product-recall-press-release | [`samples/docs520/product-recall-press-release.hwp`](../../../samples/docs520/product-recall-press-release.hwp) | `a621049b8b1a4e316ed376cf3fdb9e5891528f95428151c772e5e04ea4d56391` | 포함 |
| product-recall-press-release | [`pdf/docs520/product-recall-press-release-2020.pdf`](../../../pdf/docs520/product-recall-press-release-2020.pdf) | `724a748efad8ee8544caca46cb6dfdb34f2c6f246e05531c966e2d1b07152f5c` | 포함 |
| railway-police-fitness-standard-study | [`samples/docs635/railway-police-fitness-standard-study.hwp`](../../../samples/docs635/railway-police-fitness-standard-study.hwp) | `54ef12931c9abe43ef2a2f26bfff868307a44c1165a85ef2e798029039a5cbf9` | 포함 |
| railway-police-fitness-standard-study | [`pdf/docs635/railway-police-fitness-standard-study-2020.pdf`](../../../pdf/docs635/railway-police-fitness-standard-study-2020.pdf) | `d39356846812d99d52c81d8bbf13dea9af2f33c446752c877157d581ed9d2198` | 포함 |
| regional-employment-survey-report | [`samples/docs767/regional-employment-survey-report.hwp`](../../../samples/docs767/regional-employment-survey-report.hwp) | `d6515ce4513277fbae9a3bcd5432fdfaf510289a627f3b1847bfb921d4ac1991` | 포함 |
| regional-employment-survey-report | [`pdf/docs767/regional-employment-survey-report-2020.pdf`](../../../pdf/docs767/regional-employment-survey-report-2020.pdf) | `2e0fb94c4685b216f41244ee4be72a63ed7970c6579c458d218a1344b07b1db1` | 포함 |
| research-progress-checklist | [`samples/docs626/research-progress-checklist.hwp`](../../../samples/docs626/research-progress-checklist.hwp) | `f56ce420901d7cdf4dd489a583c614d0c10fe185d8ee4122d777b8456caed8fd` | 포함 |
| research-progress-checklist | [`pdf/docs626/research-progress-checklist-2020.pdf`](../../../pdf/docs626/research-progress-checklist-2020.pdf) | `a9d71a1137bcfbd6224537ec0cecbd7ccbd1b547e10440feed7f5ad9007dfe30` | 포함 |
| sample-document | [`samples/issue7626/sample-document.hwpx`](../../../samples/issue7626/sample-document.hwpx) | `8fa018bafb94ae023ed1a9be50cd710bec2a09ee19d76dbc755bb1ba0310ed92` | 포함 |
| sample-document | [`pdf/issue7626/sample-document-hwpx-2020.pdf`](../../../pdf/issue7626/sample-document-hwpx-2020.pdf) | `2fd348b692e2c555bc33dd26c4feb2f5ed5f33e2f3a7ce2214b515836e5d1546` | 포함 |
| smoke-free-sports-facility-study | [`samples/docs746/smoke-free-sports-facility-study.hwp`](../../../samples/docs746/smoke-free-sports-facility-study.hwp) | `3ad05a5f6d42e41cbe293bd131107fef7cc48555eb075cf510f12d94899a6a1a` | 포함 |
| smoke-free-sports-facility-study | [`pdf/docs746/smoke-free-sports-facility-study-2020.pdf`](../../../pdf/docs746/smoke-free-sports-facility-study-2020.pdf) | `8c4be5ec857b659ff89a538fbfd70b2878184bf5a7501f45ce8e7b6145bffaac` | 포함 |
| social-service-job-evaluation | [`samples/docs749/social-service-job-evaluation.hwp`](../../../samples/docs749/social-service-job-evaluation.hwp) | `149e1ec4a9c89758556fe4174e8eef7cc5e4e926e3506ac8b98d3f98f3b247b1` | 포함 |
| social-service-job-evaluation | [`pdf/docs749/social-service-job-evaluation-2020.pdf`](../../../pdf/docs749/social-service-job-evaluation-2020.pdf) | `ecf8ae31df9e35f54e09b2e0404b699009c3922a308a903eeaf36a166589ad1b` | 포함 |
| sports-facility-regulation-impact-analysis | [`samples/docs520/sports-facility-regulation-impact-analysis.hwp`](../../../samples/docs520/sports-facility-regulation-impact-analysis.hwp) | `783fa5b764441f6474d64ccac4ec312a04e139e448bf910fd448f63686c62d47` | 포함 |
| sports-facility-regulation-impact-analysis | [`pdf/docs520/sports-facility-regulation-impact-analysis-2020.pdf`](../../../pdf/docs520/sports-facility-regulation-impact-analysis-2020.pdf) | `8ba2a8fb683bc696cc6b7022ea5b967ca918f94ea13bb9bcd4fca4cfad307c13` | 포함 |
| tacline | [`samples/issue8960/36439173-empty-tac-line-baseline.hwpx`](../../../samples/issue8960/36439173-empty-tac-line-baseline.hwpx) | `23c994d726238de000fc06cfec794142cbe1710472b837bc25034b282f6676e8` | 포함 |
| tacline | [`pdf/issue8960/36439173-empty-tac-line-baseline-2024.pdf`](../../../pdf/issue8960/36439173-empty-tac-line-baseline-2024.pdf) | `2fcc60c69ef99dfad833387b20268f902cf917a9d04f8b259ca05951e7d095e3` | 포함 |
| textbox-outline-numbering | [`samples/docs746/textbox-outline-numbering.hwpx`](../../../samples/docs746/textbox-outline-numbering.hwpx) | `a35899a5ff22cdf9e6d9eb9c0995cb5b1bd2b0e73abab49fa5f4db7d857ede6f` | 포함 |
| textbox-outline-numbering | [`pdf/docs746/textbox-outline-numbering-2020.pdf`](../../../pdf/docs746/textbox-outline-numbering-2020.pdf) | `2cbb8f197aebe88924bdd4c8e946ad7a4d55c007a79b08cd36ed9acb5e46f7a1` | 포함 |
| traffic-safety-regulation-impact-analysis | [`samples/docs520/traffic-safety-regulation-impact-analysis.hwp`](../../../samples/docs520/traffic-safety-regulation-impact-analysis.hwp) | `cc7c2faf5a9032d377989bbde2403315596e354ba269c711d449acaa84b23518` | 포함 |
| traffic-safety-regulation-impact-analysis | [`pdf/docs520/traffic-safety-regulation-impact-analysis-2020.pdf`](../../../pdf/docs520/traffic-safety-regulation-impact-analysis-2020.pdf) | `0173e1099de36b350f9032843eb55a3387fa0f995f4f9f1a789e7738a4cbcd56` | 포함 |
| vocational-curriculum-proposal | [`samples/docs767/vocational-curriculum-proposal.hwp`](../../../samples/docs767/vocational-curriculum-proposal.hwp) | `850045f9ad6b70268c3d66053be059e9e61fc679ed76508b68db94356411a70d` | 포함 |
| vocational-curriculum-proposal | [`pdf/docs767/vocational-curriculum-proposal-2020.pdf`](../../../pdf/docs767/vocational-curriculum-proposal-2020.pdf) | `386ea68c35001ac048071fed7c5809990df174c230ccd9878e10fa6a5f60ac04` | 포함 |
| wastewater-toxicity-summary | [`samples/docs635/wastewater-toxicity-summary.hwp`](../../../samples/docs635/wastewater-toxicity-summary.hwp) | `b1076f054f191508d020c8691cf8d50e2a6010742fcdba002c13d1fcc793965e` | 포함 |
| wastewater-toxicity-summary | [`pdf/docs635/wastewater-toxicity-summary-2020.pdf`](../../../pdf/docs635/wastewater-toxicity-summary-2020.pdf) | `c2ef7f6c0a0188a374a73d256a927c1d12de2efbe9ad5593ad51443474fa7c42` | 포함 |
| weather-act-amendment-briefing | [`samples/docs360/weather-act-amendment-briefing.hwp`](../../../samples/docs360/weather-act-amendment-briefing.hwp) | `69451c012704b3477b197387c7a2408fef064f768410f522e1e2e048797c39ed` | 포함 |
| weather-act-amendment-briefing | [`pdf/docs360/weather-act-amendment-briefing-2020.pdf`](../../../pdf/docs360/weather-act-amendment-briefing-2020.pdf) | `7c0a6a66d1d3806e00149076ff73169f770589415d5d96f273c0ae72f5d56148` | 포함 |
| women-development-oda-plan | [`samples/docs779/women-development-oda-plan.hwp`](../../../samples/docs779/women-development-oda-plan.hwp) | `df569bdf60f56ba3dcbee41a58ef92edbb5bf9499226baa67a7cb18316e32cbb` | 포함 |
| women-development-oda-plan | [`pdf/docs779/women-development-oda-plan-2020.pdf`](../../../pdf/docs779/women-development-oda-plan-2020.pdf) | `24d82782ff98d30466adf1c3a35ea0bd9a481748b334cd123669208d3dae2cc0` | 포함 |

</details>


## 조판 원칙 준수 검토

| 검토 항목 | 검토 후보에서 검토 근거 | 판정 |
|---|---|---|
| 제출 전 로컬 검증과 PR 상태 | 원 PR 상태·고정 SHA, 로컬 명령·환경·종료 코드 | 충족 |
| 기존 이슈·해결 PR의 선행 분석 | 외부 35건과 #11237의 중복 이력 | 충족 |
| 구현 근거와 일반성 | 표·글줄·그림·차트·기호별 분기와 예외 | 충족 |
| 측정·배치 일관성 | 글꼴 슬롯과 그림 원점·클리핑 좌표 | 충족 |
| 리베이스 반영 PR의 기능 보존 | 새 기준판과 후보의 기능·출력 및 반영 PR별 영향 | 충족 |
| 최종 출력 소비 계약 | 리콜 3쪽의 실제 차트와 그림·기호 경로 | 충족 |
| 분할·이어받기 계약 | 기준 쪽수가 다른 두 문서와 표의 행 이월 | 충족 |
| 줄 소속과 점유 높이 | 법제교육 3~5쪽, 표 뒤 글줄 | 충족 |
| 사례와 증거의 독립성 | 37종과 추가 대조 7종 및 인쇄 버전 구별 | 충족 |
| 기준값 변경 | baseline·golden·허용치 diff 또는 변경 없음 | 충족 |
| 회귀 추가·변경의 선행 조건 | 검사 추가 전 양 경로 측정과 판독, 수정 전 실패·수정 후 통과 | 충족 |
| 90% 통과 후 확대 판독 | 기술기획 91·115·121쪽, 파생상품 92·107쪽 | 충족 |
| 주장과 검증 범위 | 원 주장별 직접 근거, 남은 차이와 제외 범위 | 충족 |

## 시각 증적과 남은 차이

| 문서 | 경로 | 쪽 | 후보 | 대조 |
|---|---|---:|---:|---|
| aift | native | 19 | 98.49% | [나란히](../assets/open_20261231/11239/aift-native-019-review.png) · [겹침](../assets/open_20261231/11239/aift-native-019-overlay.png) |
| education-research-report | native | 71 | 98.74% | [나란히](../assets/open_20261231/11239/education-research-report-native-071-review.png) · [겹침](../assets/open_20261231/11239/education-research-report-native-071-overlay.png) |
| smoke-free-sports-facility-study | native | 47 | 99.42% | [나란히](../assets/open_20261231/11239/smoke-free-sports-facility-study-native-047-review.png) · [겹침](../assets/open_20261231/11239/smoke-free-sports-facility-study-native-047-overlay.png) |
| national-technology-planning-report | native | 115 | 98.74% | [나란히](../assets/open_20261231/11239/national-technology-planning-report-native-115-review.png) · [겹침](../assets/open_20261231/11239/national-technology-planning-report-native-115-overlay.png) |
| authority-delegation-table | native | 4 | 99.96% | [나란히](../assets/open_20261231/11239/authority-delegation-table-native-004-review.png) · [겹침](../assets/open_20261231/11239/authority-delegation-table-native-004-overlay.png) |
| authority-delegation-table | native | 5 | 100.00% | [나란히](../assets/open_20261231/11239/authority-delegation-table-native-005-review.png) · [겹침](../assets/open_20261231/11239/authority-delegation-table-native-005-overlay.png) |
| personnel-research-task-order | native | 9 | 99.95% | [나란히](../assets/open_20261231/11239/personnel-research-task-order-native-009-review.png) · [겹침](../assets/open_20261231/11239/personnel-research-task-order-native-009-overlay.png) |
| personnel-research-task-order | native | 10 | 100.00% | [나란히](../assets/open_20261231/11239/personnel-research-task-order-native-010-review.png) · [겹침](../assets/open_20261231/11239/personnel-research-task-order-native-010-overlay.png) |
| weather-act-amendment-briefing | native | 5 | 99.73% | [나란히](../assets/open_20261231/11239/weather-act-amendment-briefing-native-005-review.png) · [겹침](../assets/open_20261231/11239/weather-act-amendment-briefing-native-005-overlay.png) |
| tacline | native | 1 | 98.30% | [나란히](../assets/open_20261231/11239/tacline-native-001-review.png) · [겹침](../assets/open_20261231/11239/tacline-native-001-overlay.png) |
| tacline | native | 2 | 98.70% | [나란히](../assets/open_20261231/11239/tacline-native-002-review.png) · [겹침](../assets/open_20261231/11239/tacline-native-002-overlay.png) |
| product-recall-press-release | native | 3 | 98.40% | [나란히](../assets/open_20261231/11239/product-recall-press-release-native-003-review.png) · [겹침](../assets/open_20261231/11239/product-recall-press-release-native-003-overlay.png) |
| dietary-education-basic-plan | native | 23 | 100.00% | [나란히](../assets/open_20261231/11239/dietary-education-basic-plan-native-023-review.png) · [겹침](../assets/open_20261231/11239/dietary-education-basic-plan-native-023-overlay.png) |
| manufacturing-supply-trend | native | 13 | 99.97% | [나란히](../assets/open_20261231/11239/manufacturing-supply-trend-native-013-review.png) · [겹침](../assets/open_20261231/11239/manufacturing-supply-trend-native-013-overlay.png) |
| railway-police-fitness-standard-study | native | 40 | 99.89% | [나란히](../assets/open_20261231/11239/railway-police-fitness-standard-study-native-040-review.png) · [겹침](../assets/open_20261231/11239/railway-police-fitness-standard-study-native-040-overlay.png) |
| railway-police-fitness-standard-study | native | 64 | 98.43% | [나란히](../assets/open_20261231/11239/railway-police-fitness-standard-study-native-064-review.png) · [겹침](../assets/open_20261231/11239/railway-police-fitness-standard-study-native-064-overlay.png) |
| policy-research-committee-minutes | native | 16 | 99.99% | [나란히](../assets/open_20261231/11239/policy-research-committee-minutes-native-016-review.png) · [겹침](../assets/open_20261231/11239/policy-research-committee-minutes-native-016-overlay.png) |
| pigeon-management-guide | native | 32 | 99.87% | [나란히](../assets/open_20261231/11239/pigeon-management-guide-native-032-review.png) · [겹침](../assets/open_20261231/11239/pigeon-management-guide-native-032-overlay.png) |
| derivatives-supervision-midterm-report | native | 46 | 99.85% | [나란히](../assets/open_20261231/11239/derivatives-supervision-midterm-report-native-046-review.png) · [겹침](../assets/open_20261231/11239/derivatives-supervision-midterm-report-native-046-overlay.png) |
| derivatives-supervision-midterm-report | native | 92 | 99.69% | [나란히](../assets/open_20261231/11239/derivatives-supervision-midterm-report-native-092-review.png) · [겹침](../assets/open_20261231/11239/derivatives-supervision-midterm-report-native-092-overlay.png) |
| women-development-oda-plan | native | 23 | 100.00% | [나란히](../assets/open_20261231/11239/women-development-oda-plan-native-023-review.png) · [겹침](../assets/open_20261231/11239/women-development-oda-plan-native-023-overlay.png) |
| aift | wasm | 19 | 98.50% | [나란히](../assets/open_20261231/11239/aift-wasm-019-review.png) · [겹침](../assets/open_20261231/11239/aift-wasm-019-overlay.png) |
| education-research-report | wasm | 71 | 98.70% | [나란히](../assets/open_20261231/11239/education-research-report-wasm-071-review.png) · [겹침](../assets/open_20261231/11239/education-research-report-wasm-071-overlay.png) |
| smoke-free-sports-facility-study | wasm | 47 | 99.43% | [나란히](../assets/open_20261231/11239/smoke-free-sports-facility-study-wasm-047-review.png) · [겹침](../assets/open_20261231/11239/smoke-free-sports-facility-study-wasm-047-overlay.png) |
| national-technology-planning-report | wasm | 115 | 98.82% | [나란히](../assets/open_20261231/11239/national-technology-planning-report-wasm-115-review.png) · [겹침](../assets/open_20261231/11239/national-technology-planning-report-wasm-115-overlay.png) |
| authority-delegation-table | wasm | 4 | 99.97% | [나란히](../assets/open_20261231/11239/authority-delegation-table-wasm-004-review.png) · [겹침](../assets/open_20261231/11239/authority-delegation-table-wasm-004-overlay.png) |
| authority-delegation-table | wasm | 5 | 100.00% | [나란히](../assets/open_20261231/11239/authority-delegation-table-wasm-005-review.png) · [겹침](../assets/open_20261231/11239/authority-delegation-table-wasm-005-overlay.png) |
| personnel-research-task-order | wasm | 9 | 99.95% | [나란히](../assets/open_20261231/11239/personnel-research-task-order-wasm-009-review.png) · [겹침](../assets/open_20261231/11239/personnel-research-task-order-wasm-009-overlay.png) |
| personnel-research-task-order | wasm | 10 | 100.00% | [나란히](../assets/open_20261231/11239/personnel-research-task-order-wasm-010-review.png) · [겹침](../assets/open_20261231/11239/personnel-research-task-order-wasm-010-overlay.png) |
| weather-act-amendment-briefing | wasm | 8 | 99.80% | [나란히](../assets/open_20261231/11239/weather-act-amendment-briefing-wasm-008-review.png) · [겹침](../assets/open_20261231/11239/weather-act-amendment-briefing-wasm-008-overlay.png) |
| tacline | wasm | 1 | 98.31% | [나란히](../assets/open_20261231/11239/tacline-wasm-001-review.png) · [겹침](../assets/open_20261231/11239/tacline-wasm-001-overlay.png) |
| tacline | wasm | 2 | 98.70% | [나란히](../assets/open_20261231/11239/tacline-wasm-002-review.png) · [겹침](../assets/open_20261231/11239/tacline-wasm-002-overlay.png) |
| product-recall-press-release | wasm | 3 | 98.39% | [나란히](../assets/open_20261231/11239/product-recall-press-release-wasm-003-review.png) · [겹침](../assets/open_20261231/11239/product-recall-press-release-wasm-003-overlay.png) |
| research-progress-checklist | wasm | 2 | 99.99% | [나란히](../assets/open_20261231/11239/research-progress-checklist-wasm-002-review.png) · [겹침](../assets/open_20261231/11239/research-progress-checklist-wasm-002-overlay.png) |
| health-insurance-decree-briefing | wasm | 9 | 99.86% | [나란히](../assets/open_20261231/11239/health-insurance-decree-briefing-wasm-009-review.png) · [겹침](../assets/open_20261231/11239/health-insurance-decree-briefing-wasm-009-overlay.png) |
| health-insurance-decree-briefing | wasm | 10 | 99.82% | [나란히](../assets/open_20261231/11239/health-insurance-decree-briefing-wasm-010-review.png) · [겹침](../assets/open_20261231/11239/health-insurance-decree-briefing-wasm-010-overlay.png) |
| dietary-education-basic-plan | wasm | 23 | 100.00% | [나란히](../assets/open_20261231/11239/dietary-education-basic-plan-wasm-023-review.png) · [겹침](../assets/open_20261231/11239/dietary-education-basic-plan-wasm-023-overlay.png) |
| co2-policy-research-report | wasm | 21 | 99.99% | [나란히](../assets/open_20261231/11239/co2-policy-research-report-wasm-021-review.png) · [겹침](../assets/open_20261231/11239/co2-policy-research-report-wasm-021-overlay.png) |
| manufacturing-supply-trend | wasm | 13 | 99.97% | [나란히](../assets/open_20261231/11239/manufacturing-supply-trend-wasm-013-review.png) · [겹침](../assets/open_20261231/11239/manufacturing-supply-trend-wasm-013-overlay.png) |
| railway-police-fitness-standard-study | wasm | 40 | 99.89% | [나란히](../assets/open_20261231/11239/railway-police-fitness-standard-study-wasm-040-review.png) · [겹침](../assets/open_20261231/11239/railway-police-fitness-standard-study-wasm-040-overlay.png) |
| railway-police-fitness-standard-study | wasm | 64 | 98.28% | [나란히](../assets/open_20261231/11239/railway-police-fitness-standard-study-wasm-064-review.png) · [겹침](../assets/open_20261231/11239/railway-police-fitness-standard-study-wasm-064-overlay.png) |
| pigeon-management-guide | wasm | 32 | 99.87% | [나란히](../assets/open_20261231/11239/pigeon-management-guide-wasm-032-review.png) · [겹침](../assets/open_20261231/11239/pigeon-management-guide-wasm-032-overlay.png) |
| derivatives-supervision-midterm-report | wasm | 92 | 99.69% | [나란히](../assets/open_20261231/11239/derivatives-supervision-midterm-report-wasm-092-review.png) · [겹침](../assets/open_20261231/11239/derivatives-supervision-midterm-report-wasm-092-overlay.png) |
| women-development-oda-plan | wasm | 15 | 98.69% | [나란히](../assets/open_20261231/11239/women-development-oda-plan-wasm-015-review.png) · [겹침](../assets/open_20261231/11239/women-development-oda-plan-wasm-015-overlay.png) |
| women-development-oda-plan | wasm | 23 | 100.00% | [나란히](../assets/open_20261231/11239/women-development-oda-plan-wasm-023-review.png) · [겹침](../assets/open_20261231/11239/women-development-oda-plan-wasm-023-overlay.png) |
| regional-employment-survey-report | native | 23 | 99.77% | [나란히](../assets/open_20261231/11239/regional-employment-survey-report-native-023-review.png) · [겹침](../assets/open_20261231/11239/regional-employment-survey-report-native-023-overlay.png) |
| regional-employment-survey-report | wasm | 23 | 99.77% | [나란히](../assets/open_20261231/11239/regional-employment-survey-report-wasm-023-review.png) · [겹침](../assets/open_20261231/11239/regional-employment-survey-report-wasm-023-overlay.png) |

### 검토한 항목과 판정 기준

- [표와 개체](../../../tests/cases/docs_626_whole_floats_and_stored_cells.rs)에서 법제교육 3~5쪽, 한 칸 표 20·25쪽, #557 방점과 전각 공백을 확인합니다. 외부 #616은 64·71쪽, #746은 355쪽의 색·마스크와 띠를 구분합니다.
- [BMP 인쇄 검사](../../../tests/cases/issue_10298_cropped_bmp_print_bands.rs)에서 기술기획 91·121쪽 전송 크기·클립·JPEG 양자화 표, 115쪽 검은 선을 비교합니다. 91·121쪽의 전송 창과 클립 값은 한컴 인쇄 명령의 pt 수치에 근거해 원본 및 두 경로 확대 판독을 연결해야 합니다. 파생상품 92·106·107쪽은 기호와 둘째 줄 원점을 확대합니다.
- 리콜 3쪽은 새 WASM의 차트·엔진 재컴파일 기록과 함께 눈금과 값 5개를 확인합니다. TAC는 기존 2022 자료를 대조 이력으로 두고 한컴 2024 인쇄본과의 대응을 명시합니다.
- 쪽수가 다른 두 문서는 쪽별 대응이 확보된 범위만 기준 대비 증감을 계산합니다. 별도 대조군 7종의 수치를 원 PR 제출표에 합산하지 않습니다.

- PDFium 96dpi, 2px 이웃 raw 실루엣의 두 자리 표시값을 기준으로 쪽별·경로별 98.00% 이상을 확인합니다. 원 PR보다 낮은 쪽은 차이의 크기와 관계없이 전후 값·원인·보정 내역과 다시 측정한 근거를 남깁니다. devel보다 2%p 넘게 하락한 쪽도 별도 표시합니다.

- 통합 담당자가 [정본 보호 기준](../../manual/verification/visual_verification_governance.md)과 후보를 쪽·경로별로 비교하고 미확인 입력과 하락 여부를 기록합니다. 점수와 별개로 실제 누락이나 잘못된 배치가 남았는지 확인합니다.

## Merge 후 contributor PR comment 계획

병합하면 검토한 원 head에 한국어 존댓말로 정식 COMMENT 리뷰를 남깁니다. 통합 PR, 병합 SHA와 CI URL, 보정 사유와 검사 결과, Visual Sweep 표와 병합 SHA로 고정한 이미지 및 남은 차이를 연결합니다. 게시 후 API로 본문과 표시 상태를 확인하고 개인·팀 리뷰 요청과 원 PR 상태를 정리합니다. 참조한 이슈는 일괄 종료하지 않습니다.

> 문서별 재현 위치와 갱신한 커밋을 알려 주셔서 감사합니다. 갱신 전후 제출표 74개가 동일한 것을 확인했고, 먼저 적용한 #11237의 그림 합성 조건도 유지했습니다. 통합하면서 표 안의 글이 끝나도 다음 쪽에 테두리만 이어지는 경우와 색인 PNG의 반투명 영역이 사라지는 경우를 더 확인했습니다. 다음 문단의 저장 위치와 실제 마스크 표본을 근거로 보완했습니다. 태고딕 방점 뒤의 음절 위치와 일부 BMP의 잘림 경계, 한컴 2024에서 원본 맑은 고딕을 자동으로 고를 때의 반올림도 함께 고쳤습니다. 파생상품 식의 명시 공백 뒤에서 등호가 왼쪽으로 가던 경우와 기술기획 보고서에서 잘린 그림의 첫 선이 빠지던 경우도 확인해, 두 조건에 맞춰 보완했습니다.

위 표의 문서, 경로, 쪽 및 수치와 일치하는 이미지 쌍을 병합 커밋에 고정해 연결합니다. 대표 비교는 aift 19쪽, education-research-report 71쪽, smoke-free-sports-facility-study 47쪽, national-technology-planning-report 115쪽, authority-delegation-table 4쪽, authority-delegation-table 5쪽, personnel-research-task-order 9쪽, personnel-research-task-order 10쪽, weather-act-amendment-briefing 5쪽, tacline 1쪽, tacline 2쪽, product-recall-press-release 3쪽, dietary-education-basic-plan 23쪽, manufacturing-supply-trend 13쪽, railway-police-fitness-standard-study 40쪽, railway-police-fitness-standard-study 64쪽, policy-research-committee-minutes 16쪽, pigeon-management-guide 32쪽, derivatives-supervision-midterm-report 46쪽, derivatives-supervision-midterm-report 92쪽, women-development-oda-plan 23쪽, weather-act-amendment-briefing 8쪽, research-progress-checklist 2쪽, health-insurance-decree-briefing 9쪽, health-insurance-decree-briefing 10쪽, co2-policy-research-report 21쪽, women-development-oda-plan 15쪽, regional-employment-survey-report 23쪽입니다.
