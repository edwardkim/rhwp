# PR #11257 리뷰 — 기업도약보장패키지 보고서의 저장 줄과 나뉜 행, 표를 담은 글상자

## 최종 판정

**승인 — #11233 해결 범위의 로컬 검증 완료.** 이미 적용한 49개 커밋과 겹치지 않는 3개를 반영했습니다. 427쪽의 인쇄본을 기준으로 비교했습니다.

통합 PR의 원격 CI와 병합 결과는 별도로 기록합니다.

## 접수 정보

| 항목 | 기록 |
| --- | --- |
| 원 PR·작성자·대상 | [#11257](https://github.com/edwardkim/rhwp/pull/11257) · @planet6897 · devel · 일반 PR |
| 검토 head의 원 PR 규모 | 52커밋 · 변경 파일 977개 · +24,277 / −667줄 |
| 원격 기록 | 2027-01-01 00:02:11 KST · OPEN · 병합 상태 `clean` · 리뷰어 @jangster77 |
| 원 PR의 당시 검사 | 성공 34 · 건너뜀 7 · 실패 0 |
| 원 base → 검토 head | [`1144e12cca`](https://github.com/edwardkim/rhwp/commit/1144e12ccae04ed040a81380dba8583acdc8cddc) → [`2c5281aab4`](https://github.com/edwardkim/rhwp/commit/2c5281aab41f8cd59917c0b627c8f6b4391f41ec) |
| 누적 체리픽 직후 | 11건 중 11번째 · [`237b3d3d18`](https://github.com/edwardkim/rhwp/commit/237b3d3d185dbaaf379e15e275f2273fadc711dc) |
| 비교 기준 devel | [`43babb2e50`](https://github.com/edwardkim/rhwp/commit/43babb2e501b1eccf084cdfd49b014925fb36baa) |
| 제품 보정 → 회귀·입력 추가 | [`a41f53562a`](https://github.com/edwardkim/rhwp/commit/a41f53562a7feb8d7c42f528d42a88f3d1be908f) → [`d726da6ad8`](https://github.com/edwardkim/rhwp/commit/d726da6ad8c780cd4dc954d932379546e9041f8c) |
| 통합 검증 대상 | [`433d1be0f7`](https://github.com/edwardkim/rhwp/commit/433d1be0f729e59726faaa54cb5aa686b4f6418a) · 회귀 [`93681000e5`](https://github.com/edwardkim/rhwp/commit/93681000e53e1a7d37466c907396353ed6e7bb0f) · Native 수식 [`cafec37dfc`](https://github.com/edwardkim/rhwp/commit/cafec37dfcc13e31e1951c28c0c5687dfd09f0fc) |
| 관련 이슈 | 통합 PR에서 종료 · [#11233](https://github.com/edwardkim/rhwp/issues/11233) |

## 변경과 검토 범위

427쪽이라는 전체 분량이 같아도 97쪽의 둘째 표가 한 줄 올라가고, 뒤쪽 표의 마지막 글줄이 앞쪽에 넘어올 수 있습니다. 원 PR은 표 아래에 별도로 남은 저장 줄, 나뉜 행의 실제 글줄 끝과 글상자가 커진 근거를 구분했습니다. 해당 조건을 유지했고, 277쪽의 글꼴 차이는 검증 환경에서 별도로 다뤘습니다.

선행 #11237·#11239를 반영한 뒤 `f087862b92`에 없는 세 커밋을 `b22ed5e805`, `8732ee42b7`, `237b3d3d18` 순으로 적용했습니다. [회귀 검사](../../../tests/cases/issue_11233_stored_host_line_flow.rs)에서 97쪽의 두 표 사이 간격, 100쪽 끝 행과 이어진 칸의 여백, 101·102쪽에 걸쳐 나뉜 ‘시스템 구축’의 줄 소속, 247~252쪽의 마지막 글줄, 266·267쪽 글상자의 높이와 내부 표의 위치를 구분했습니다. 원래 표 높이에 포함된 줄은 다시 세지 않고, 편집 후에는 예전 높이를 고정하지 않습니다. 4·6·8쪽 등에서 쪽 번호의 기본 글꼴은 글자 모양을 따로 지정하지 않은 경우에만 적용합니다.

## 통합 보정과 이유

원 PR 52커밋 중 앞선 #11237·#11239에 이미 담긴 49개를 중복 적용하지 않았습니다. 표의 저장 줄과 나뉜 행, 글상자의 개별 규칙을 유지합니다. 지금까지 글꼴 공급 차이를 근거로 제품에 별도의 좌표 보정을 넣지 않았습니다.

## 검증 입력과 결과

[통합 검증과 재사용 범위](../assets/open_20261231/README.md) · [쪽별 결과](../assets/open_20261231/pages.tsv) · [원 PR 동일 조건 대조](../assets/open_20261231/originals.tsv) · [확대 판독 자료](../assets/open_20261231/details.tsv)

아래 표의 원 PR 열은 제출 당시의 기록입니다. 동일 조건으로 원 PR을 재실행한 854행은 제출표보다 낮았던 후보 1행을 포함합니다. 같은 조건에서 원 PR보다 낮은 결과는 없었습니다.

최종 427쪽 기준으로 분할 행과 글상자를 비교했습니다. 277쪽은 인쇄본과 같은 윤고딕 140을 공급했을 때 기준판에서도 일치합니다. 별도 132쪽 인쇄본을 이 결과에 합산하지 않았습니다.

### 전쪽 실루엣 비교

2px 이웃 raw 실루엣 일치율을 소수 둘째 자리까지 비교했다. 변화는 후보에서 같은 문서·출력 경로·쪽의 비교값을 뺀 값이다. 개선·동일·하락은 대조 가능한 쪽만 센다. 누락이 있는 전쪽 최저와 미달 수는 ‘미확인’으로 적고 확인 쪽수와 전체 쪽수를 병기했다.

| 구분 | 경로 | 문서 | 쪽 | 기준 최저 | 원 PR 최저 | 후보 최저 | 기준 대비 개선 / 동일 / 하락 | 원 PR 대비 개선 / 동일 / 하락 | 후보 98% 미만 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 원 PR | Native | 1 | 427 | 64.86% | 79.67% | 99.41% | 15 / 412 / 0 | 15 / 412 / 0 | 0 |
| 원 PR | WASM | 1 | 427 | 64.77% | 79.57% | 99.38% | 11 / 416 / 0 | 54 / 372 / 1 | 0 |

<details>
<summary>문서별 최저와 비교 가능한 쪽의 변화</summary>

| 구분 | 경로 | 입력 | 쪽 | 기준 최저 | 원 PR 최저 | 후보 최저 | 기준 대비 개선 / 동일 / 하락 | 원 PR 대비 개선 / 동일 / 하락 | 후보 98% 미만 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 원 PR | Native | employment_leap_package_report | 427 | 64.86% | 79.67% | 99.41% | 15 / 412 / 0 | 15 / 412 / 0 | 0 |
| 원 PR | WASM | employment_leap_package_report | 427 | 64.77% | 79.57% | 99.38% | 11 / 416 / 0 | 54 / 372 / 1 | 0 |

</details>

<details>
<summary>하락 또는 후보 98% 미만인 쪽 (1건)</summary>

| 입력 | 경로 | 쪽 | 기준 | 원 PR | 후보 | 기준 대비 | 원 PR 대비 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| employment_leap_package_report | WASM | 276 | 99.95% | 100.00% | 99.95% | +0.00%p | -0.05%p |

</details>


### 출력 대조 조건

쪽수가 다른 자료는 기준 대비 증감에서 제외하고 후보와 인쇄본을 직접 대조합니다. 기여자의 원 제출값과 같은 조건으로 다시 실행한 원 PR의 값은 나눠 기록합니다.

Native Skia와 새로 빌드한 WASM Canvas2D는 입력·인쇄본·글꼴·도구 및 실제 렌더러를 고정해 전쪽을 대조합니다. 사용한 한컴 2020·2024 데스크톱 Hancom PDF Print의 제품·빌드·인쇄 기록을 대응시켰습니다. 2022 호환 조판 옵션은 PDF 출력 버전과 무관합니다. 초기 WASM에는 이전 차트 라이브러리가 섞여 최종 증거에서 제외합니다.

<details>
<summary>원 제출표 1종 · 경로당 427쪽</summary>

원 제출 TSV에 있는 최저 표시값과 해당 쪽입니다. 같은 최저값이 여러 번 나오면 처음 나온 쪽을 적었습니다. 새 통합 후보의 점수는 별도입니다.

| 문서 | 쪽수 | 제출 Native 최저 | 제출 WASM 최저 |
| --- | --- | --- | --- |
| employment_leap_package_report | 427 | [79.67% · 277쪽](https://github.com/planet6897/rhwp/blob/2c5281aab41f8cd59917c0b627c8f6b4391f41ec/mydocs/pr/assets/issue_11233/native/employment_leap_package_report_silhouette.tsv) | [79.57% · 277쪽](https://github.com/planet6897/rhwp/blob/2c5281aab41f8cd59917c0b627c8f6b4391f41ec/mydocs/pr/assets/issue_11233/wasm/employment_leap_package_report_silhouette.tsv) |

</details>

<details>
<summary>대조 입력과 인쇄본 2개 파일 · SHA-256 및 검토 커밋 대조</summary>

측정 목록의 SHA-256 및 Git 객체를 대조했습니다. ‘포함’은 해당 파일과 검토 커밋의 Git 객체가 같다는 뜻입니다. 출력 결과는 별도입니다.

| 대상 | 저장소 경로 | SHA-256 | 검토 커밋 |
| --- | --- | --- | --- |
| employment_leap_package_report | [`samples/issue11233/employment_leap_package_report.hwp`](../../../samples/issue11233/employment_leap_package_report.hwp) | `31542ef204302b6664f56d2e0326ff311593199a7a3bbf297039d98ff83eb815` | 포함 |
| employment_leap_package_report | [`pdf/issue11233/employment_leap_package_report-2020.pdf`](../../../pdf/issue11233/employment_leap_package_report-2020.pdf) | `3012e8618fc6143072208924d44dfaf12010d9f2cae25f5503e8c4281061f627` | 포함 |

</details>


## 조판 원칙 준수 검토

| 검토 항목 | 검토 후보에서 검토 근거 | 판정 |
|---|---|---|
| 제출 전 로컬 검증과 PR 상태 | 원 PR 상태·고정 SHA, 로컬 명령·환경·종료 코드 | 충족 |
| 기존 이슈·해결 PR의 선행 분석 | #11233과 #11237·#11239의 선행 49커밋 | 충족 |
| 구현 근거와 일반성 | 저장 줄·나뉜 행·늘어난 글상자의 적용 조건 | 충족 |
| 측정·배치 일관성 | 표 높이와 글상자 바깥 점유 | 충족 |
| 리베이스 반영 PR의 기능 보존 | 새 기준판과 후보의 기능·출력 및 반영 PR별 영향 | 충족 |
| 최종 출력 소비 계약 | 보고서 427쪽과 윤고딕 공급 차이 | 충족 |
| 분할·이어받기 계약 | 100쪽의 병합 칸·마지막 줄·뒤쪽 여백 | 충족 |
| 줄 소속과 점유 높이 | 97쪽의 두 표 사이 줄·글상자 소속 | 충족 |
| 사례와 증거의 독립성 | 427쪽 보고서와 별도 132쪽 문서 구별 | 충족 |
| 기준값 변경 | baseline·golden·허용치 diff 또는 변경 없음 | 충족 |
| 회귀 추가·변경의 선행 조건 | 검사 추가 전 양 경로 측정과 판독, 수정 전 실패·수정 후 통과 | 충족 |
| 90% 통과 후 확대 판독 | 97·100·101~102·192·247~252·266~267·276~277쪽 | 충족 |
| 주장과 검증 범위 | 원 주장별 직접 근거, 남은 차이와 제외 범위 | 충족 |

## 시각 증적과 남은 차이

| 문서 | 경로 | 쪽 | 후보 | 대조 |
|---|---|---:|---:|---|
| employment_leap_package_report | native | 97 | 100.00% | [나란히](../assets/open_20261231/11257/employment_leap_package_report-native-097-review.png) · [겹침](../assets/open_20261231/11257/employment_leap_package_report-native-097-overlay.png) |
| employment_leap_package_report | native | 275 | 100.00% | [나란히](../assets/open_20261231/11257/employment_leap_package_report-native-275-review.png) · [겹침](../assets/open_20261231/11257/employment_leap_package_report-native-275-overlay.png) |
| employment_leap_package_report | wasm | 97 | 100.00% | [나란히](../assets/open_20261231/11257/employment_leap_package_report-wasm-097-review.png) · [겹침](../assets/open_20261231/11257/employment_leap_package_report-wasm-097-overlay.png) |
| employment_leap_package_report | wasm | 275 | 100.00% | [나란히](../assets/open_20261231/11257/employment_leap_package_report-wasm-275-review.png) · [겹침](../assets/open_20261231/11257/employment_leap_package_report-wasm-275-overlay.png) |

### 검토한 항목과 판정 기준

- 97쪽 두 표 사이, 100쪽 끝 행, 101·102쪽 ‘시스템 구축’, 192쪽과 247~252쪽의 마지막 글줄, 266·267쪽의 표와 글상자를 양쪽에서 확인합니다.
- 58·104·276·277쪽과 쪽 번호의 글꼴명·실제 선택 경로를 대조합니다. 이전의 윤고딕 단독 대조와 글꼴을 모두 맞춘 전쪽 결과를 나눕니다.
- 별도 132쪽 자료의 83·84쪽이나 한글 2022 출력의 차이를 이번 427쪽 보고서의 해결 건수에 넣지 않습니다.

- PDFium 96dpi, 2px 이웃 raw 실루엣의 두 자리 표시값을 기준으로 쪽별·경로별 98.00% 이상을 확인합니다. 원 PR보다 낮은 쪽은 차이의 크기와 관계없이 전후 값·원인·보정 내역과 다시 측정한 근거를 남깁니다. devel보다 2%p 넘게 하락한 쪽도 별도 표시합니다.

- 통합 담당자가 [정본 보호 기준](../../manual/verification/visual_verification_governance.md)과 후보를 쪽·경로별로 비교하고 미확인 입력과 하락 여부를 기록합니다. 점수와 별개로 실제 누락이나 잘못된 배치가 남았는지 확인합니다.

## Merge 후 contributor PR comment 계획

병합하면 검토한 원 head에 한국어 존댓말로 정식 COMMENT 리뷰를 남깁니다. 통합 PR, 병합 SHA와 CI URL, 보정 사유와 검사 결과, Visual Sweep 표와 병합 SHA로 고정한 이미지 및 남은 차이를 연결합니다. 게시 후 API로 본문과 표시 상태를 확인하고 개인·팀 리뷰 요청과 원 PR 상태를 정리합니다. 연결 이슈는 각각의 해결 근거를 확인한 뒤 결과를 남깁니다.

> 쪽수가 같은 문서에서도 표와 글상자의 위치가 달라지는 지점을 자세히 짚어 주셔서 감사합니다. #11237·#11239의 선행 변경을 한 번만 반영하고 이번 세 커밋을 이어 적용했습니다. 97쪽의 표 사이 저장 줄과 뒤쪽 표의 마지막 글줄을 구분해 살폈습니다. 277쪽은 PDF와 같은 윤고딕 140을 공급하면 기준판에서도 일치하므로, 글꼴 공급에 따른 차이와 표 배치 개선을 나눠 기록했습니다.

위 표의 문서, 경로, 쪽 및 수치와 일치하는 이미지 쌍을 병합 커밋에 고정해 연결합니다. 대표 비교는 employment_leap_package_report 97쪽, employment_leap_package_report 275쪽입니다.
