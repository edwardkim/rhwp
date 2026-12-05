# PR #9891 리뷰 — 심결제도 연구보고서 표 조각과 각주

## 최종 판정

**메인터너 보정 후 수용 가능 — #8688 해결 범위의 로컬 검증 완료.** 나눔고딕을 사용한 새 한컴 Print에서 원 PR과 통합 후보의 전쪽 비교를 완료했다.

## 접수 정보

| 항목 | 값 |
| --- | --- |
| 원 PR과 작성자 | [#9891](https://github.com/edwardkim/rhwp/pull/9891) · planet6897님 |
| 원 head | `05db608e4acf72372c93d60cca754ce156caeda3` |
| 원 PR 시각 검증 코드 | `bd9d75d9b40b5b75de2cd4d84c59269b66de5275` |
| 검증 기준 `devel` | `b120fedb4f5ef4e2251215f3182517e12be47b63` |
| 관련 이슈 | [#8688](https://github.com/edwardkim/rhwp/issues/8688), [#8627](https://github.com/edwardkim/rhwp/issues/8627) |

## 변경과 검토 범위

연구보고서의 1×1 표 이어받기 조각, 그림을 다음 조각으로 넘기는 행, 줄 아래 각주와 쪽 번호의 소유를 검토한다. 원 커밋을 체리픽할 때 호출되지 않는 `.pia` 작업 파일 세 개를 제외했다. 제출 TSV의 값은 보존하고 CRLF를 LF로 통일했다.

## 검증 입력과 결과

검증 원본은 `samples/issue8688/1079930-202300001_simgyeol_report.hwp`이며 SHA-256은 `c3f2472ec0546f25674727b9db7e3aacc05f8802d66aaec5abc39ca490eb917d`다. 기준 Print와 후보 출력은 132쪽이다. 최초 원 PR의 한컴 2024 Print는 문서에 지정된 나눔고딕을 준비하지 못해 한컴바탕으로 대체했다. 같은 엔진 `13.0.0.4225`와 `Hancom PDF 1.3.0.550`에서 나눔고딕을 공급한 뒤 1-up으로 재인쇄했다. 새 PDF SHA-256은 `1dbe5914a9eb5fff882fc589aeb12d899077cce40812b64d5e45154b05588cec`이다. 132쪽의 쪽 크기와 내용 대응을 확인했다.

같은 원본, 새 기준 PDF, 글꼴 목록, 96 DPI로 원 PR 코드와 통합 후보를 각각 실행했다. 132쪽 Native의 통합 후보 `b62a153b73`은 115쪽이 100.00%다. fresh WASM은 114쪽이 100.00%다. 양쪽 모두 최저는 53쪽의 98.86%다. 같은 새 Print에서 원 PR보다 Native·fresh WASM 각각 15쪽이 오르고 하락한 쪽은 없다. #8472 그림 행 분할 대조군은 Native와 fresh WASM에서 두 쪽 모두 100.00%다.

원 PR의 Windows Visual Sweep 경로 비교와 CP949 로그 처리는 `win10-ted`에서 Windows SSH cmd/Python 3.12.10으로 재현 전후를 확인했다. 기여자가 보고한 #7765 실패의 해당 시험 묶음은 고정 `devel`과 원 PR 체리픽 검토 시점에 각각 5건을 실행해 통과했다.

## 메인터너 보정

- 36쪽의 가운데 정렬 제목에 저장 인라인 각주 번호의 폭을 포함한다. 새 Print의 Native와 fresh WASM에서 100.00%를 확인했다.
- 77·102쪽은 빈 호스트 줄이 저장한 표의 바깥 상자와 괘선의 원점을 구분한다. 77쪽의 음수 오프셋과 102쪽의 쪽 번호 위치 제어를 근거로 검사한다.
- 105쪽은 저장 문단의 윗변과 개체 오프셋으로 증명한 첫 표 조각의 바깥 위 여백을 적용한다. 108쪽의 줄 하나도 원본 첫 조각 안에서 가운데로 맞춘다. 두 쪽 모두 Native 100.00%다.
- 42·43쪽의 원본 기호 U+F0034·U+F0036에는 한컴 Print와 HBATANG 프로그램에서 확인한 전각 폭을 사용한다. Native는 99.97%·99.96%이며 화살표의 가로 위치 차이가 크게 줄었다.
- 107쪽 나눔고딕에 없는 U+2027은 확인된 HBATANG의 178/1024em 전진과 글리프를 사용한다. Native는 99.92%에서 100.00%로 올랐다.

## 두 Print의 차이와 보호문서 검증

최초 원 PR PDF에서 111쪽 문장 전체는 Haansoft Batang으로 인쇄됐다. 이 PDF를 그대로 대조하면 해당 쪽이 99.61%에서 99.60%로 내려간다. 나눔고딕을 공급한 Print에서는 문장이 NanumGothic이고 이어점만 Haansoft Batang이다. 이 기준에서는 확인한 111쪽 Native가 원 PR·통합 후보 모두 100.00%다.

새 Print 대조에서 남은 가장 큰 차이는 53쪽 그림과 80쪽 영문 각주다. 53쪽의 한컴 Print는 24비트 원본 BMP의 일부를 잘라 JPEG로 보관했다. 80쪽 영문 각주는 원문 Arial Unicode MS를 이 Mac에서 사용하지만 기준 Print는 Haansoft Batang으로 인쇄했다. 72·97쪽의 그림 띠와 일부 그림 제목·표 선 가장자리에 추가로 차이가 남아 있다.

최종 기준에서 23종의 Native와 fresh WASM 각각 2,023쪽을 확인했다. 보호 표시값 및 동일 PDF를 쓴 기준 devel보다 낮아진 쪽은 없다. 원 PR에 첨부한 편람 HWPX Native 383쪽과 #8472 Native·fresh WASM 각 2쪽도 전쪽을 대조해 하락이 없었다. [보호 비교](../assets/pr9849_9888_9891_9892_20261205/protected-page-comparison.tsv) · [원 PR 대조군 비교](../assets/pr9849_9888_9891_9892_20261205/9891/additional-origin-comparison.json)

[한컴 2024 Print](../../../pdf/issue8688/hancom-print-nanum/1079930-202300001_simgyeol_report-2024.pdf) · [Native 전쪽 TSV 비교](../assets/pr9849_9888_9891_9892_20261205/9891/native/comparison.json) · [WASM 전쪽 TSV 비교](../assets/pr9849_9888_9891_9892_20261205/9891/wasm/comparison.json)

[36쪽 Native review](../assets/pr9849_9888_9891_9892_20261205/9891/native/review_036.png) · [Native overlay](../assets/pr9849_9888_9891_9892_20261205/9891/native/overlay_036.png) · [WASM review](../assets/pr9849_9888_9891_9892_20261205/9891/wasm/review_036.png) · [WASM overlay](../assets/pr9849_9888_9891_9892_20261205/9891/wasm/overlay_036.png)

## 적용한 원 커밋

- `4dff37c29f7d3fd230613f009a4e7f8c354d7d42` → `06637cb290`
- `d758669eb3b75cea6f4783101a786b62af43f8f0` → `29671ee2b2`
- `0d9f0ef226866853882ab3d3847a26803adbe98c` → `ba3356145e`
- `bb7cdd709e64e6d65104a47e88d9f531aed9c6b5` → `228f0afa76`
- `d30faa2b724ce6878e133e6f3b09be432c7aac71` → `490617ac5e`
- `d2c4c7c96a74fd39ee9754bbd47eb0a29540464f` → `ba12ca4bb8`
- `70172f11ea595a88e32d9f3a6977c29358e45bb4` → `2bc4e14100`
- `6131cb19cc9b528a3a2c89fac8fd5bb0df7a4151` → `62aeb87799`
- `bd9d75d9b40b5b75de2cd4d84c59269b66de5275` → `3f9add9f94`
- `05db608e4acf72372c93d60cca754ce156caeda3` → `57ecbab2a9`

통합 후보의 구현은 `b62a153b735b2878210b9895aba8ba3483341a87`에서 검증했다. 이후 증적·보호 자료 갱신에서 저장과 렌더러 구현은 유지됐다. 통합 PR의 최신 CI는 병합 전에 확인한다.

## Merge 후 contributor PR comment 계획

표 조각·각주·쪽 번호와 Windows Visual Sweep을 개선해 주신 데 감사드린다. 원본·새 기준 PDF·두 제출본의 전쪽 비교를 제시한다. 36쪽 제목, 42·43쪽 화살표, 77·102·105쪽 표, 107쪽 이어점과 108쪽 한 줄은 해당 쪽의 한컴 PDF·Native/fresh WASM raw·review·overlay를 병합 SHA에 고정해 첨부한다.

## 원 PR 그림 행 분할 증적

98~101쪽은 원 PR이 첨부한 모든 그림 행 조각을 최종 출력으로 다시 판독했다. [Native 측정](../assets/pr9849_9888_9891_9892_20261205/9891/native/picture-row-claim-measurements.json) · [fresh WASM 측정](../assets/pr9849_9888_9891_9892_20261205/9891/wasm/picture-row-claim-measurements.json)

- 98쪽 native [review](../assets/pr9849_9888_9891_9892_20261205/9891/native/review_098.png) · [overlay](../assets/pr9849_9888_9891_9892_20261205/9891/native/overlay_098.png).
- 101쪽 wasm [review](../assets/pr9849_9888_9891_9892_20261205/9891/wasm/review_101.png) · [overlay](../assets/pr9849_9888_9891_9892_20261205/9891/wasm/overlay_101.png).
- #8472 2쪽 native [review](../assets/pr9849_9888_9891_9892_20261205/9891/issue8472/native/review_002.png) · [overlay](../assets/pr9849_9888_9891_9892_20261205/9891/issue8472/native/overlay_002.png).
- #8472 2쪽 wasm [review](../assets/pr9849_9888_9891_9892_20261205/9891/issue8472/wasm/review_002.png) · [overlay](../assets/pr9849_9888_9891_9892_20261205/9891/issue8472/wasm/overlay_002.png).
