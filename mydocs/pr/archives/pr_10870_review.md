# PR #10870 리뷰 — 글과 한 줄에 놓인 표와 양각·음각 글자

## 최종 판정

**메인터너 보정 후 수용 가능 — 문서 #1264와 영향 문서의 로컬 검증 완료.**

인라인 표 다음의 줄과 양각 글자에 대한 기여를 반영했다. 전쪽 대조 중 발견한 기호 폭, 저장 줄, 전화망 그림과 차트의 차이를 추가로 보정했다. 전화망의 사각 채움은 한컴 2020 인쇄 경로에만 적용된다. 2px 안의 색·획 차이는 남을 수 있다.

원 head `540368da4fa2a29f5b6b6e983004627439c87bd7`, 통합 검증 코드 `ea5ea3ba2784ec74f8772f3d6a2db9b094fb9148`. 메인터너 jangster77의 주요 보정은 `525025bf70`, `63dae849ad`, `9cb7f5ed6f`, `336a6f3a3d`, `2cca89a8e8`, `4d6140bcb9`, `dde47a1708`, `b09330950a`, `169dca8fc7`이다.

병합 직전에 원 PR의 변경 여부와 통합 PR 최신 head CI 및 병합 가능 여부를 재확인한다.

## 접수 정보

리뷰 요청, mergeable과 CI는 문서 작성 당시의 조회 결과다. 병합 전 원 head와 통합 PR의 최신 CI, 병합 가능 여부 및 승인 범위를 다시 확인한다.

| 항목 | 값 |
| --- | --- |
| 원 PR·작성자 | [#10870](https://github.com/edwardkim/rhwp/pull/10870) / planet6897 (Jaeuk Ryu) |
| 관련 이슈 | [문서 이슈 #1264](https://github.com/planet6897/rhwp-issue-docs/issues/1264) 참조. 원 PR에 자동 종료 대상으로 연결한 이슈는 없다. |
| 원 PR base | devel `23039c5b2673d7497ff39391a42128abc3108c78` |
| 원 head | `540368da4fa2a29f5b6b6e983004627439c87bd7` |
| reviewer·접수 상태 | jangster77, OPEN, 일반 PR. 조회 시 `MERGEABLE` |
| 원 PR CI | [원 head 검사](https://github.com/edwardkim/rhwp/pull/10870/checks) 조회 시 SUCCESS 32, SKIPPED 7, NEUTRAL 1 |
| 리베이스 후 적용 순서 | `4f41b0a0e4118c2cc39febffc45f98a5e92c6ee1` → `6a7b337b900b8c32e2eb005d83cbba3a4ca26bd5` → `fc7392782b5f9db3969d3034a8ffcdd727ac6d0b` |
| 해당 체리픽 변경량 | 131개 파일, 1,537줄 추가, 78줄 삭제 |
| 최초 비교 기준 | `87049403ba32bc0957f747955f3feed39730cb74` |
| 리베이스 기준 | `55b98d26fb3a56e394f838d21b570ae1662c2e66` |
| 통합 검증 후보 | `ea5ea3ba2784ec74f8772f3d6a2db9b094fb9148` |
| 리베이스 전후 후보 | `28faec09aa285e5d8cbb4d252617e9ee53d2d0ca` → `fbdb3bf7160614e0cb4cd3d185961544f78afe12` |

`review/integration-20261226-selection-table`에서 #10838·#10870·#10871·#10873·#10875·#10876을 번호순으로 적용했다. 리베이스한 17개 커밋은 충돌 없이 적용됐고 통합 트리는 사전 시뮬레이션과 같았다.

## 변경과 검토 범위

원 PR은 주요업무계획의 ‘전북행복교육 핵심정책’ 표 뒤 본문이 밀려 4·5·9·10쪽이 달라지는 현상과 1쪽 양각 제목의 인쇄 차이를 다룬다. 작성자는 표가 있는 줄의 높이를 한 번만 반영해 22쪽을 21쪽으로 줄였고, 양각·음각을 그리는 규칙을 통일했다.

[제출 증적](../assets/issue_1264_stored_inline_table_row/)에는 주요업무계획 전쪽과 추가 23종의 대상 쪽을 합쳐 출력 경로별 142쪽, [편람 Native 383쪽](../assets/issue_1264_stored_inline_table_row/handbook-native.tsv)이 있다. 추가 23종 대부분은 변경된 쪽만 비교했다. 별도로 언급한 #7091 변환본은 Native 100~110쪽만 확인한 기록이며 해당 TSV는 제출 묶음에 없다. 통합 검토에서는 원 PR이 보고한 하락과 98.00% 미만, 발췌 범위 밖에서 확인한 결함을 구분했다.

- 표와 뒤의 글이 같은 저장 줄에 들어가면 배치와 쪽 나눔이 모두 `stored_line_shares_visible_text`를 사용한다. 쪽 나눔에서 블록 표 높이를 중복 적용하던 경로를 막았다. 줄보다 넓은 표에는 이 규칙을 적용하지 않는다.
- `src/paint/text_relief.rs`는 600dpi 장치점으로 반올림한 글자 크기를 50으로 나누고 다시 반올림한다. 48pt는 400점이므로 간격 8점, 96dpi에서 1.28px다. 양각은 왼쪽 위 흰색과 오른쪽 아래 회색(`#999999`), 음각은 반대 방향으로 칠하고 본문색을 마지막에 그린다. SVG·Skia·Canvas·HTML·CanvasKit이 이 규칙을 공유한다.
- `tests/cases/docs_1264_stored_inline_table_row.rs`와 `tests/cases/docs_1264_text_relief.rs`가 표와 글의 배치, 다음 문단 시작점, HWPX·HWP 저장 후 재열기, 글자 크기별 간격·색·순서와 일반 글자 보존을 검사한다. 작성자 기록상 6건 중 5건은 변경 전에 실패했고 일반 글자 대조군은 전후 모두 통과했다.

## 검증 입력과 결과

- 원본 `samples/docs1264/weekly_work_plan.hwpx`, SHA-256 `81dcf741579d909eb2801a155b0164ff84ca89385cb181c7205a8b2ae440fd44`
- 기준 `pdf/docs1264/weekly_work_plan-2020.pdf`, SHA-256 `7bb58fbbcf685f90f2e4bc913c71eef6426a20d958a7711037cb2eed90d3452d`. Hwp 2020 11.0.0.9172, Hancom PDF 1.3.0.550, 21쪽
- [Native 제출 TSV](../assets/issue_1264_stored_inline_table_row/wk-native-fixed.tsv) · [fresh WASM 제출 TSV](../assets/issue_1264_stored_inline_table_row/wk-wasm-fixed.tsv) · [4쪽 Native 비교](../assets/issue_1264_stored_inline_table_row/p004-native-review.png) · [4쪽 WASM 겹침](../assets/issue_1264_stored_inline_table_row/p004-wasm-overlay.png)
- `scripts/visual_sweep.py --silhouette-only --compat 2022 --dpi 96`으로 인쇄 경로를 비교하고 WASM에는 해당 빌드의 `--wasm-pkg`를 지정했다. 한글 2024 인쇄본 대조 시에는 `--compat 2024`를 사용했다. 수치는 2px 이웃을 허용한 raw 실루엣을 소수 둘째 자리까지 반올림한 백분율이며, 각 칸은 Native / fresh WASM 순이다.

| 주요업무계획 | 원 PR 제출 후 | 최초 devel 재측정 | 원 head 재측정 | 중간 통합 r9 |
| --- | ---: | ---: | ---: | ---: |
| 1쪽 양각 | 99.56 / 99.56 | 99.56 / 96.35 | 99.56 / 99.56 | 99.56 / 99.56 |
| 2쪽 최저 | 99.17 / 99.17 | 99.17 / 99.18 | 99.17 / 99.18 | 99.17 / 99.18 |
| 4쪽 | 100.00 / 100.00 | 60.36 / 60.15 | 100.00 / 100.00 | 100.00 / 100.00 |
| 5쪽 | 99.98 / 99.94 | 60.93 / 61.21 | 99.98 / 99.96 | 99.98 / 99.96 |
| 9쪽 | 100.00 / 99.97 | 74.94 / 75.12 | 100.00 / 100.00 | 100.00 / 100.00 |
| 10쪽 | 100.00 / 100.00 | 77.59 / 77.22 | 100.00 / 100.00 | 100.00 / 100.00 |

작성자 기준의 4쪽은 양쪽 모두 60.33%에서 100.00%가 됐다. 최초 devel과 원 PR의 부모가 달라 이 수치를 통합 검토의 변경 전 값으로 대입하지 않았다. `r9`는 `9cb7f5ed6f` 단계다.

## 메인터너 보정과 이유

[통합 보정 분석](../assets/integration_10838_10875_20261226/analysis.md)에 원본의 저장값과 한컴 인쇄 좌표, 적용 범위와 대조군을 정리했다. 아래 수치는 각각 표시한 중간 실행 기록이다.

### 표·글줄과 글꼴

| 문서·쪽 | 관찰 결과와 조치 |
| --- | --- |
| 주요업무계획 19·21쪽 | #10876 통합 과정에서 `1. `의 폭이 25.8px에서 26.5px로 늘어 연도가 밀렸다. r6 Native 19·21쪽은 99.97%·99.99%, WASM 19쪽은 99.98%였다. `d69464ad48`에서 마침표 폭 보정을 여러 글자 안에서는 마침표가 이어지는 부분에만 적용해 r9 두 쪽 모두 양쪽 100.00%로 복원했다. |
| #6271 어울림 표 1쪽 | 제출 71.02 / 71.01, 원 head 재측정 75.22 / 75.16, r5 99.50 / 99.51. 문단 여백을 두 번 더하고 표의 상대 위치를 잘못 해석했다. 문단과 표의 왼쪽은 인쇄본에서 55.2px와 58.2px다. 저장 줄 양 끝과 다음 빈 줄의 폭을 확인해 문단 안쪽을 기준으로 표를 놓고 측정과 배치가 같은 아래끝을 쓰게 했다. |
| 강황 표준화 8쪽 | 제출 95.49 / 95.46, 원 head 재측정 95.36 / 95.47, r5 99.96 / 99.97. 모아 찍은 4쪽본 대신 `pdf/docs1264/turmeric_industry_standardization-2020.pdf` 8쪽본으로 대조했다. 15pt 본문의 글꼴 공백은 7.20px인데 10.08px로 처리했다. 해당 공백 폭을 고치고 일반 반각 공백은 보존했다. |
| 신청서 `21914167.hwpx` 5쪽 | 원 PR은 1쪽만 보고했다. 5쪽은 88.56 / 88.75에서 r5 100.00 / 100.00으로 개선됐다. 행 높이 합 64,693 HU가 선언 높이 63,474 HU를 넘었다. 중첩 표·글줄·여백이 모두 들어갈 때만 앞 행을 보존하고 마지막 행의 초과분을 조정했다. |
| 농촌행정 문서 13쪽 | 제출 범위는 58쪽이다. U+00AD의 한컴바탕 대체 폭 384/1024em을 반영해 13쪽이 96.29 / 96.37에서 r9 98.07 / 98.14가 됐다. |
| 통계청 주요업무계획 6·12·25쪽 | 6쪽 ‘원천자료’의 휴먼명조 일반체·굵은체 혼합 줄은 내용이 저장 폭 안에 들어가므로 원래 줄을 지켰다. 96.90 / 96.89에서 r9 99.94 / 99.94로 회복했다. 12·25쪽의 ‧는 HCI Poppy 다음 한컴바탕으로 그려도 반각 전진을 유지한다. 첫 대체가 한컴바탕인 과업지시서·최종보고서의 178/1024em과 구분했다. |
| 과업지시서 3·7·11쪽 | 기호 대체만 적은 JSON을 주면 CLI가 본문 글꼴 자동 선택을 생략했다. 기존 선택 결과에 인쇄본의 대체 순서를 더해 Native 3·11쪽이 97.43%·97.47%에서 99.90%·100.00%로 회복됐다. 7쪽은 같은 환경의 원 PR 97.60%에서 99.87%가 됐다. |

#9909 중대재해 사례 1쪽은 제출 95.78 / 95.89였으나 이 환경의 원 head 재측정과 r5가 모두 98.65 / 98.66이었다. 이 차이는 코드 보정 성과에 넣지 않았다.

### 최종보고서의 차트·수식·제목

`1411000-201000007_final_report.hwp`의 제출 범위는 111쪽 중 78쪽으로 양쪽 99.97%였다. 전쪽 대조에서 17쪽의 Arial 문자 기준선과 격자·범례가 서로 다른 원인으로 어긋났다. 높이 −11의 `TA_TOP` 문자는 Arial의 상승부 1854/2048을 반영한 10px 위치로 보정했다. Native 91.83%에서 96.78%까지 올랐지만 남은 2,410픽셀 중 2,350픽셀이 격자와 범례 주변에 있었다.

Excel.Chart.8의 WMF에 들어 있는 EMF에서 폭 0인 펜을 600dpi 인쇄 장치의 한 점인 0.12pt로 그리면서 가는 회색 선이 사라졌다. 한컴 2024 PDF에서 참조 장치의 한 점은 원래 크기에서 0.749pt, 축소된 25쪽에서 0.452pt다. 인쇄용 해당 개체에만 참조 장치 폭을 적용하고 `PS_DOT`은 2.88pt씩 그린 뒤 같은 길이를 비우고 끝을 둥글게 했다. 일반 EMF와 편집 화면의 펜은 유지했다.

| 쪽 | 차트 보정 전 Native | 독립 실험 Native | 2px 밖 픽셀 수 |
| ---: | ---: | ---: | ---: |
| 17 | 96.78% | 99.96% | 2,410 → 30 |
| 20 | 97.92% | 99.98% | 1,772 → 15 |
| 22 | 97.63% | 99.98% | 2,029 → 16 |
| 23 | 98.06% | 99.98% | 1,555 → 14 |
| 25 | 96.76% | 100.00% | 1,462 → 1 |

25쪽의 100.00%에는 반올림이 적용됐다. 회귀 검사는 첫 다섯 가로선의 두께, 17쪽 실선과 나머지 네 쪽의 점선, 점선 주기와 끝 모양을 확인한다. 33쪽은 인용문 밖 수식의 `==`를 `≡`로 처리해 96.96 / 96.94에서 r10 99.63 / 99.62가 됐다. 53쪽은 장평 95%·자간 0의 한양중고딕 굵은체에서 단어 끝의 전진 폭을 바로잡아 96.66 / 96.65에서 r10 100.00 / 100.00이 됐다.

### #7091 변환본의 101쪽 표와 50쪽 전화망 그림

- 원본 `tests/fixtures/issue_7091/pr7091-sample11-candidate-hancom.hwpx`, SHA-256 `56f36098d70369514ba759b69da3af5fa30672f7e0b4f3f0b8fd73a73a79dd97`
- 지정 MCP 한글 2020 인쇄본 `pdf/integration_10838_10875_20261226/pr7091-sample11-candidate-hancom-2020.pdf` 151쪽, SHA-256 `74f1f9b78c83673df50eef50d0dbfa0a729c8448eaccaaf6705877eb3a4ce79a`

작성자는 152쪽이 151쪽으로 줄었지만 101쪽 Native가 34.53%에서 30.57%로 하락했다고 기록했다. 새 한컴 인쇄본으로 원 head를 재측정한 결과는 28.45 / 28.60이었다. 네 표의 저장값에는 바깥 높이 1,560 HU만 남았다. 10pt·160% 줄간격에서 빠진 600 HU를 조판 사본의 표 뒤와 다음 줄 원점에 반영하고 쪽이 바뀌면 누적량을 초기화했다. r9 101쪽은 양쪽 100.00%였다. 26쪽의 명시적 폭 0 탭과 폭 미지정 탭, 117쪽 명조 일반체의 ┬·┴ 전각 폭도 구분했다.

50쪽(인쇄 쪽 번호 49)의 전화망 그림에서는 장치 아래 갈색 띠가 빠졌다. 원본과 변환본에서 다음 줄은 문자로 구성되어 있고 앞의 네 묶음과 자식의 행렬 192개는 모두 항등이다. 한컴 2020 인쇄본의 갈색 영역은 직전 묶음의 사각 그라데이션과 다음 줄의 반각 문자 이미지가 겹친 부분이었다. 면적이 있는 25개 띠와 문자 이미지의 교집합만 인쇄 배경에 반영했다. 원본 도형 ID로 합성 띠를 구분해 본문·머리말·꼬리말의 좌표 반올림에는 영향을 주지 않도록 했다. 문서명이나 쪽 번호를 조건으로 사용하지 않았고 저장 개체를 추가하지 않았다.

중간 단계에서 50쪽은 81.55 / 81.54에서 97.22 / 97.20까지 올랐다. `336a6f3a3d`의 Native 151쪽 재측정에서는 50쪽만 PNG가 바뀌고 해당 쪽의 2px 밖 차이가 1,915개에서 0개로 줄어 raw 100.00%가 됐다. 이 단계의 Native 전쪽 최저는 98.33%였다. 두 경로의 전쪽 비교는 [최종 검증](#최종-검증)에 구분한다.

## 시각 증적과 남은 차이

- 원 PR의 수치와 같은 코드의 재측정 수치가 다를 수 있다. 대표적으로 울산 교육서비스헌장 2쪽 Native는 제출 100.00%와 재측정 99.99%였다. 같은 환경의 최초 devel과 원 head 모두 2px 밖은 4픽셀이고 비교 대상 픽셀 수는 79,928개와 79,675개였다. 종자박람회 4쪽 WASM은 제출 99.91%, 최초 devel 99.83%, 원 head 99.82%였다. 후자의 두 실행은 2px 밖이 각각 202개이고 비교 대상은 116,205개와 114,675개였다. 따라서 제출값과 같은 조건으로 재측정한 원 head·devel 수치를 각각 비교한다.
- 기존 PDF에서 Creator가 Hwp 2022인 대조군 8종 중 7종은 지정 MCP 한글 2024 인쇄본을 최종 사용했다. 면접 자료는 아래 2020 인쇄본을 사용했다. 과업지시서는 `pdf/issue10359/research-task-order-toc-shadow-hancom2020.pdf`를 사용했다. 원 PR의 모든 대조 파일이 재측정본과 바이트 단위로 같다고 전제하지 않았다.
- 면접 자료 `samples/basic/interview.hwp` 2쪽의 비교 기준은 지정 MCP의 한글 2020 Print `pdf/integration_10838_10875_20261226/interview-2020.pdf`다. 버전 `11.0.0.9172`, 출력 방식 `hancom2020_pdf_driver_one_up`, 작업 `36f8a603-74d8-404f-a9df-7b3f4b14e510`이다. 입력 SHA-256은 `fc71c2a0ebced5e913fbcbbc39a28244f5d73144f74ba1a4ebc548998d408d3c`, PDF SHA-256은 `7989ab1e6b4523bec54d06ec96484572ffad0f3a85d2e07551c4f290f755029f`이다. [지정 MCP 인쇄 목록](../assets/integration_10838_10875_20261226/print-references.tsv)에서 원본·엔진·쪽수·해시를 대조할 수 있다.
- 작성자의 전체 nextest 16,142건 통과·43건 제외와 편람 Native 최저 99.97%(130쪽)는 제출 당시 기록이다. 통합본의 최종 검증 및 실제 Studio 출력은 별도 기록한다.

## 조판 원칙 준수 검토

원 PR의 인라인 표와 양각·음각, 전쪽 대조에서 추가로 수정한 표·글꼴·차트·문자 이미지에 적용한다. [통합 보정 분석](../assets/integration_10838_10875_20261226/analysis.md)은 저장값과 독립 인쇄값을 구분한다. 최종 후보의 실행 자료는 [최종 검증](#최종-검증)에서 대조한다.

| 검토 항목 | 검토 근거 | 판정 |
| --- | --- | --- |
| 제출 전 로컬 검증과 PR 상태 | 접수 표의 원 head와 통합 후보를 각각 검증했다. 최종 회귀와 원 PR CI는 별도로 기록했다. [근거](#최종-검증) | 충족 |
| 기존 이슈·해결 PR의 선행 분석 | [#6105](pr_6105_review.md)의 #6101은 표와 글을 같은 저장 줄에 적어도 둘이 들어갈 폭이 없으면 분리하는 경우다. [#7382](pr_7382_review.md) 보정 후보 `cd85bdf434`와 문서 #1264의 차이는 여백을 뺀 뒤에도 표 옆에 글을 놓을 수 있는지다. 4쪽 원 head 재측정은 두 경로 모두 100.00%였다. | 충족 |
| 구현 근거와 일반성 | `stored_line_shares_visible_text`는 합성 줄·편집으로 무효가 된 줄·글자 오프셋 불일치를 제외한다. 같은 저장 구간의 가시 글자 폭을 표와 양쪽 여백을 뺀 폭과 대조한다. #7091의 갈색 영역은 사각 채움과 다음 줄 반각 문자 이미지가 겹치는 인쇄 영역에만 반영한다. 저장 개체를 추가하지 않는다. | 충족 |
| 측정·배치 일관성 | `height_measurer.rs`와 `typeset.rs`가 같은 줄 판정을 사용해 표 높이를 한 번만 소비한다. #7091의 누락된 줄 간격은 조판 사본에서 표 뒤 간격과 후속 원점에 함께 반영하고 쪽 경계에서 누적을 끝낸다. 양각 간격은 `paint/text_relief.rs`의 600dpi 장치점에서 산출한다. | 충족 |
| 리베이스 반영 PR의 기능 보존 | 선행 #10881 기준과 후보에서 호환 PDF 6개 및 추출 텍스트가 바이트 단위로 같았다. 이 PR의 적용 결과는 아래 최종 검증에서 확인했다. [근거](#최종-검증) | 충족 |
| 최종 출력 소비 계약 | 실제 Studio에서 양각 글자와 4쪽을 확인했다. Native와 fresh WASM에서는 표, 글자, 그림을 각 인쇄본과 비교했다. [근거](#최종-검증) | 충족 |
| 분할·이어받기 계약 | 한 줄로 묶은 표와 글의 뒤 문단이 밀리지 않아 주요업무계획이 22쪽에서 21쪽으로 바뀐다. 인라인 표 앞뒤 문단의 4·5·9·10쪽 경계를 확인했다. #7091은 151쪽 중 마지막 표까지 쪽수가 유지됐다. [근거](#최종-검증) | 충족 |
| 줄 소속과 점유 높이 | 표와 보이는 글이 한 줄에 들어가지 않으면 블록 배치를 유지한다. #7091의 101쪽은 저장 바깥 높이 1,560HU와 빠진 간격 600HU의 합이 인쇄 간격 28.8px에 대응한다. 신청서 5쪽 마지막 행은 중첩 표와 글줄·여백이 남은 높이에 들어갈 때만 조정한다. | 충족 |
| 사례와 증거의 독립성 | 주요업무계획 원본과 Print, #7091 변환본과 지정 MCP 한컴 2020 인쇄본, 최종보고서의 Excel 개체와 한컴 2024 인쇄본을 각각 대조했다. 저장 높이를 바꾼 진단 사본은 원인 추적에만 사용한다. | 충족 |
| 기준값 변경 | `21914167.hwpx`는 검증 PDF와 11쪽 대 11쪽으로 신규 등록하는 항목이다. 기존 쪽수 허용치를 유지했다. 원본과 Print 출처 및 쪽수가 확인된 경우만 새로 등록했다. 보호문서 하한을 내리지 않았다. [근거](#최종-검증) | 충족 |
| 회귀 추가·변경의 선행 조건 | 회귀가 다루는 재현 문서의 독립 인쇄본과 최종 후보를 전쪽 대조했다. 해당 문서 최저 98.00% 이상을 확인했다. [근거](#최종-검증) | 충족 |
| 90% 통과 후 확대 판독 | 최종 검증에 연결한 원본·인쇄본 비교와 오버레이로 주요 차이의 위치 및 앞뒤 내용을 확인했다. [근거](#최종-검증) | 충족 |
| 주장과 검증 범위 | 인라인 표 다음의 줄과 양각 글자에 대한 기여를 반영했다. 전쪽 대조 중 발견한 기호 폭, 저장 줄, 전화망 그림과 차트의 차이를 추가로 보정했다. 측정 범위와 남은 차이는 최종 검증에 구분했다. [근거](#최종-검증) | 충족 |

## 최종 검증

### PR별 검증 결과

[전화망 그림의 네 영역](../assets/integration_10838_10875_20261226/7091-check.tsv)은 한컴 2020에서 직전 묶음의 사각 그라데이션과 다음 줄의 반각 연결선 글자가 겹친 자리다. 이 교차 부분에만 채움을 그렸다. 원 PR 빌드에서는 Native 81.55%, WASM 81.54%였다. 중간 보정본에서 각각 97.22%, 97.20%까지 올랐고 최종 두 경로는 100.00%였다. 중간 보정본 r10과 최종 r13을 비교하면 151쪽 중 50쪽만 바뀌었다. 2px 이웃 기준의 미일치 픽셀은 Native 1,915개, fresh WASM 1,916개에서 모두 0개가 됐다. RGB가 전부 같다는 의미는 아니다.

[Native 수정 전](../assets/integration_10838_10875_20261226/7091-before-native-review.png) · [WASM 수정 전](../assets/integration_10838_10875_20261226/7091-before-wasm-review.png) · [글꼴 공급 선언](../assets/integration_10838_10875_20261226/environments/) · [입력과 인쇄본](../assets/integration_10838_10875_20261226/documents.tsv)

| 출력 | 비교한 쪽 | 최저 | 상승 | 하락 |
| --- | --- | --- | --- | --- |
| native | 1054 | 98.04% (gne 1쪽) | 184 | 0 |
| wasm | 1054 | 98.06% (gne 1쪽) | 185 | 0 |

추가 대조에 사용한 편람 HWPX 383쪽을 포함한다. #10875의 편람 점검은 이 결과를 공유한다.

[제출표보다 낮은 8행](../assets/integration_10838_10875_20261226/submission-differences.tsv)을 원 PR과 동일한 조건에서 다시 비교했다. 이 가운데 7행은 [양쪽 RHWP PNG의 해시](../assets/integration_10838_10875_20261226/identical-inputs.tsv)까지 같았다. 새 후보가 같은 조건의 원 head보다 하락한 쪽은 없었다.

원 head 재측정 → 통합 후보 순이다. 단위는 %다.

| 문서와 쪽 | Native | fresh WASM |
| --- | --- | --- |
| wk 1 | 99.56 → 99.56 [review](../assets/integration_10838_10875_20261226/claims/wk/native/review_001.png) · [overlay](../assets/integration_10838_10875_20261226/claims/wk/native/overlay_001.png) | 99.56 → 99.56 [review](../assets/integration_10838_10875_20261226/claims/wk/wasm/review_001.png) · [overlay](../assets/integration_10838_10875_20261226/claims/wk/wasm/overlay_001.png) |
| wk 2 | 99.17 → 99.17 [review](../assets/integration_10838_10875_20261226/claims/wk/native/review_002.png) · [overlay](../assets/integration_10838_10875_20261226/claims/wk/native/overlay_002.png) | 99.18 → 99.18 [review](../assets/integration_10838_10875_20261226/claims/wk/wasm/review_002.png) · [overlay](../assets/integration_10838_10875_20261226/claims/wk/wasm/overlay_002.png) |
| wk 4 | 100.00 → 100.00 [review](../assets/integration_10838_10875_20261226/claims/wk/native/review_004.png) · [overlay](../assets/integration_10838_10875_20261226/claims/wk/native/overlay_004.png) | 100.00 → 100.00 [review](../assets/integration_10838_10875_20261226/claims/wk/wasm/review_004.png) · [overlay](../assets/integration_10838_10875_20261226/claims/wk/wasm/overlay_004.png) |
| wk 5 | 99.98 → 99.98 [review](../assets/integration_10838_10875_20261226/claims/wk/native/review_005.png) · [overlay](../assets/integration_10838_10875_20261226/claims/wk/native/overlay_005.png) | 99.96 → 99.96 [review](../assets/integration_10838_10875_20261226/claims/wk/wasm/review_005.png) · [overlay](../assets/integration_10838_10875_20261226/claims/wk/wasm/overlay_005.png) |
| wk 9 | 100.00 → 100.00 [review](../assets/integration_10838_10875_20261226/claims/wk/native/review_009.png) · [overlay](../assets/integration_10838_10875_20261226/claims/wk/native/overlay_009.png) | 100.00 → 100.00 [review](../assets/integration_10838_10875_20261226/claims/wk/wasm/review_009.png) · [overlay](../assets/integration_10838_10875_20261226/claims/wk/wasm/overlay_009.png) |
| wk 10 | 100.00 → 100.00 [review](../assets/integration_10838_10875_20261226/claims/wk/native/review_010.png) · [overlay](../assets/integration_10838_10875_20261226/claims/wk/native/overlay_010.png) | 100.00 → 100.00 [review](../assets/integration_10838_10875_20261226/claims/wk/wasm/review_010.png) · [overlay](../assets/integration_10838_10875_20261226/claims/wk/wasm/overlay_010.png) |
| wk 19 | 100.00 → 100.00 [review](../assets/integration_10838_10875_20261226/claims/wk/native/review_019.png) · [overlay](../assets/integration_10838_10875_20261226/claims/wk/native/overlay_019.png) | 100.00 → 100.00 [review](../assets/integration_10838_10875_20261226/claims/wk/wasm/review_019.png) · [overlay](../assets/integration_10838_10875_20261226/claims/wk/wasm/overlay_019.png) |
| wk 21 | 100.00 → 100.00 [review](../assets/integration_10838_10875_20261226/claims/wk/native/review_021.png) · [overlay](../assets/integration_10838_10875_20261226/claims/wk/native/overlay_021.png) | 100.00 → 100.00 [review](../assets/integration_10838_10875_20261226/claims/wk/wasm/review_021.png) · [overlay](../assets/integration_10838_10875_20261226/claims/wk/wasm/overlay_021.png) |
| pr7091 26 | 62.92 → 100.00 [review](../assets/integration_10838_10875_20261226/claims/pr7091/native/review_026.png) · [overlay](../assets/integration_10838_10875_20261226/claims/pr7091/native/overlay_026.png) | 63.08 → 100.00 [review](../assets/integration_10838_10875_20261226/claims/pr7091/wasm/review_026.png) · [overlay](../assets/integration_10838_10875_20261226/claims/pr7091/wasm/overlay_026.png) |
| pr7091 50 | 81.55 → 100.00 [review](../assets/integration_10838_10875_20261226/claims/pr7091/native/review_050.png) · [overlay](../assets/integration_10838_10875_20261226/claims/pr7091/native/overlay_050.png) | 81.54 → 100.00 [review](../assets/integration_10838_10875_20261226/claims/pr7091/wasm/review_050.png) · [overlay](../assets/integration_10838_10875_20261226/claims/pr7091/wasm/overlay_050.png) |
| pr7091 101 | 28.45 → 100.00 [review](../assets/integration_10838_10875_20261226/claims/pr7091/native/review_101.png) · [overlay](../assets/integration_10838_10875_20261226/claims/pr7091/native/overlay_101.png) | 28.60 → 100.00 [review](../assets/integration_10838_10875_20261226/claims/pr7091/wasm/review_101.png) · [overlay](../assets/integration_10838_10875_20261226/claims/pr7091/wasm/overlay_101.png) |
| pr7091 116 | 96.93 → 98.33 [review](../assets/integration_10838_10875_20261226/claims/pr7091/native/review_116.png) · [overlay](../assets/integration_10838_10875_20261226/claims/pr7091/native/overlay_116.png) | 96.89 → 98.31 [review](../assets/integration_10838_10875_20261226/claims/pr7091/wasm/review_116.png) · [overlay](../assets/integration_10838_10875_20261226/claims/pr7091/wasm/overlay_116.png) |
| tail 1 | 75.22 → 99.50 [review](../assets/integration_10838_10875_20261226/claims/tail/native/review_001.png) · [overlay](../assets/integration_10838_10875_20261226/claims/tail/native/overlay_001.png) | 75.16 → 99.51 [review](../assets/integration_10838_10875_20261226/claims/tail/wasm/review_001.png) · [overlay](../assets/integration_10838_10875_20261226/claims/tail/wasm/overlay_001.png) |
| gne 1 | 98.04 → 98.04 [review](../assets/integration_10838_10875_20261226/claims/gne/native/review_001.png) · [overlay](../assets/integration_10838_10875_20261226/claims/gne/native/overlay_001.png) | 98.06 → 98.06 [review](../assets/integration_10838_10875_20261226/claims/gne/wasm/review_001.png) · [overlay](../assets/integration_10838_10875_20261226/claims/gne/wasm/overlay_001.png) |
| fin 17 | 91.83 → 99.96 [review](../assets/integration_10838_10875_20261226/claims/fin/native/review_017.png) · [overlay](../assets/integration_10838_10875_20261226/claims/fin/native/overlay_017.png) | 91.71 → 99.96 [review](../assets/integration_10838_10875_20261226/claims/fin/wasm/review_017.png) · [overlay](../assets/integration_10838_10875_20261226/claims/fin/wasm/overlay_017.png) |
| fin 20 | 97.92 → 99.98 [review](../assets/integration_10838_10875_20261226/claims/fin/native/review_020.png) · [overlay](../assets/integration_10838_10875_20261226/claims/fin/native/overlay_020.png) | 97.86 → 99.99 [review](../assets/integration_10838_10875_20261226/claims/fin/wasm/review_020.png) · [overlay](../assets/integration_10838_10875_20261226/claims/fin/wasm/overlay_020.png) |
| fin 22 | 97.63 → 99.98 [review](../assets/integration_10838_10875_20261226/claims/fin/native/review_022.png) · [overlay](../assets/integration_10838_10875_20261226/claims/fin/native/overlay_022.png) | 97.53 → 99.98 [review](../assets/integration_10838_10875_20261226/claims/fin/wasm/review_022.png) · [overlay](../assets/integration_10838_10875_20261226/claims/fin/wasm/overlay_022.png) |
| fin 23 | 98.06 → 99.98 [review](../assets/integration_10838_10875_20261226/claims/fin/native/review_023.png) · [overlay](../assets/integration_10838_10875_20261226/claims/fin/native/overlay_023.png) | 98.00 → 99.98 [review](../assets/integration_10838_10875_20261226/claims/fin/wasm/review_023.png) · [overlay](../assets/integration_10838_10875_20261226/claims/fin/wasm/overlay_023.png) |
| fin 25 | 96.76 → 100.00 [review](../assets/integration_10838_10875_20261226/claims/fin/native/review_025.png) · [overlay](../assets/integration_10838_10875_20261226/claims/fin/native/overlay_025.png) | 96.51 → 100.00 [review](../assets/integration_10838_10875_20261226/claims/fin/wasm/review_025.png) · [overlay](../assets/integration_10838_10875_20261226/claims/fin/wasm/overlay_025.png) |
| fin 33 | 96.96 → 99.63 [review](../assets/integration_10838_10875_20261226/claims/fin/native/review_033.png) · [overlay](../assets/integration_10838_10875_20261226/claims/fin/native/overlay_033.png) | 96.94 → 99.62 [review](../assets/integration_10838_10875_20261226/claims/fin/wasm/review_033.png) · [overlay](../assets/integration_10838_10875_20261226/claims/fin/wasm/overlay_033.png) |
| fin 53 | 96.66 → 100.00 [review](../assets/integration_10838_10875_20261226/claims/fin/native/review_053.png) · [overlay](../assets/integration_10838_10875_20261226/claims/fin/native/overlay_053.png) | 96.65 → 100.00 [review](../assets/integration_10838_10875_20261226/claims/fin/wasm/review_053.png) · [overlay](../assets/integration_10838_10875_20261226/claims/fin/wasm/overlay_053.png) |
| fin 109 | 99.38 → 99.38 [review](../assets/integration_10838_10875_20261226/claims/fin/native/review_109.png) · [overlay](../assets/integration_10838_10875_20261226/claims/fin/native/overlay_109.png) | 99.38 → 99.38 [review](../assets/integration_10838_10875_20261226/claims/fin/wasm/review_109.png) · [overlay](../assets/integration_10838_10875_20261226/claims/fin/wasm/overlay_109.png) |
| w24 12 | 99.79 → 99.95 [review](../assets/integration_10838_10875_20261226/claims/w24/native/review_012.png) · [overlay](../assets/integration_10838_10875_20261226/claims/w24/native/overlay_012.png) | 99.80 → 99.96 [review](../assets/integration_10838_10875_20261226/claims/w24/wasm/review_012.png) · [overlay](../assets/integration_10838_10875_20261226/claims/w24/wasm/overlay_012.png) |
| w24 25 | 98.70 → 98.92 [review](../assets/integration_10838_10875_20261226/claims/w24/native/review_025.png) · [overlay](../assets/integration_10838_10875_20261226/claims/w24/native/overlay_025.png) | 98.72 → 98.93 [review](../assets/integration_10838_10875_20261226/claims/w24/wasm/review_025.png) · [overlay](../assets/integration_10838_10875_20261226/claims/w24/wasm/overlay_025.png) |
| toc 7 | 97.60 → 99.87 [review](../assets/integration_10838_10875_20261226/claims/toc/native/review_007.png) · [overlay](../assets/integration_10838_10875_20261226/claims/toc/native/overlay_007.png) | 97.46 → 99.83 [review](../assets/integration_10838_10875_20261226/claims/toc/wasm/review_007.png) · [overlay](../assets/integration_10838_10875_20261226/claims/toc/wasm/overlay_007.png) |
| rda 13 | 96.29 → 98.07 [review](../assets/integration_10838_10875_20261226/claims/rda/native/review_013.png) · [overlay](../assets/integration_10838_10875_20261226/claims/rda/native/overlay_013.png) | 96.37 → 98.14 [review](../assets/integration_10838_10875_20261226/claims/rda/wasm/review_013.png) · [overlay](../assets/integration_10838_10875_20261226/claims/rda/wasm/overlay_013.png) |
| bnd 5 | 88.56 → 100.00 [review](../assets/integration_10838_10875_20261226/claims/bnd/native/review_005.png) · [overlay](../assets/integration_10838_10875_20261226/claims/bnd/native/overlay_005.png) | 88.75 → 100.00 [review](../assets/integration_10838_10875_20261226/claims/bnd/wasm/review_005.png) · [overlay](../assets/integration_10838_10875_20261226/claims/bnd/wasm/overlay_005.png) |

### 통합 회귀·측정 증거

검증 입력 커밋 확인 **충족**. 코드 측정 후 원본과 인쇄본을 보존한 커밋은 기준 입력과 새 입력을 함께 확인한 `a237449d70a333b4ff4d4980f99633392e2f6626`다. [원본·인쇄본 해시](../assets/integration_10838_10875_20261226/documents.tsv), [신규 Print](../assets/integration_10838_10875_20261226/print-references.tsv), [편집본](../assets/integration_10838_10875_20261226/form-evidence/sources.tsv), [선택 재현본](../assets/integration_10838_10875_20261226/selection-inputs.tsv)의 저장소 경로와 Git 파일을 대조했다. 작업 폴더에서 먼저 검증한 사본은 커밋의 파일과 바이트가 같다.

집중 회귀 120건, 전체 nextest 16,178건 통과. Native Skia의 CI 대상과 검사 목록 대조, Clippy, 문서 테스트, release 빌드·라이브러리 검사까지 마쳤다. [통합 검증과 실행 범위](../assets/integration_10838_10875_20261226/README.md) · [보호문서 24종 5,264행](../assets/integration_10838_10875_20261226/protected/summary.tsv) · [쪽별 대조](../assets/integration_10838_10875_20261226/pages.tsv) · [선행 PDF 내보내기](../assets/integration_10838_10875_20261226/pdf-preservation.tsv).

[검증 입력과 커밋 대조](../assets/integration_10838_10875_20261226/README.md#검증-입력)는 코드와 증적의 범위를 구분한다. 측정 코드는 `ea5ea3ba2784ec74f8772f3d6a2db9b094fb9148`이다. WASM은 Mac에서 새로 만든 로컬 빌드를 썼다. Studio는 Canvas2D와 CanvasKit으로 같은 문서를 열고 [실제 렌더러와 화면](../assets/integration_10838_10875_20261226/selection-evidence/README.md)을 확인했다.

## 통합 PR 반영

[통합 PR #10901](https://github.com/edwardkim/rhwp/pull/10901)의 코드 후보 `38e05151af86b30c5653cd55fa6ba5a431e57688`에서 [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/51971103387/job/160695440186)와 [정책 검사](https://github.com/edwardkim/rhwp/actions/runs/51974200218)가 통과했다. [통합 검토](pr_10901_review.md)에 전체 결과를 기록했다. 이 문서 커밋 이후의 검사와 병합은 별도로 확인한다.

## Merge 후 contributor PR comment 계획

병합 후 원 PR에 한국어 존댓말로 기여에 감사드리고 통합 PR·병합 SHA·CI·검증 기록을 안내한다. 주요업무계획 1·4·5·9·10쪽에서의 원 PR 기여와 #7091의 50쪽 전화망·101쪽 표, 최종보고서 차트에서 추가로 보정한 이유를 나눠 설명한다.

[Visual Sweep 판정 방법](https://github.com/edwardkim/rhwp/blob/devel/mydocs/manual/verification/visual_sweep_guide.md#github-merge-comment)과 함께 문서별 실제 쪽수, 후보 수, 출력 경로별 raw 지표와 직접 판독 결과를 적는다.
대표 review·overlay는 `mydocs/pr/assets/integration_10838_10875_20261226/` 아래의 해당 쪽 자료를 쓴다. `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/integration_10838_10875_20261226/<PNG 상대 경로>` 형식으로 병합 커밋에 고정하고 응답·이미지·해시를 확인한다.

임시 검증 위치는 `output/pr-review/integration-10838-10873-20261226/`이다. 병합 후에는 아래의 저장소 증적을 사용한다.

| 입력과 쪽 | 출력 | raw % | pixel match % | 잉크 일치율 % | 검출 항목 수 | 최종 그림 |
| --- | --- | --- | --- | --- | --- | --- |
| pr7091 50 | native | 100.00 | 94.67216 | 31.15772 | 0 | [review](../assets/integration_10838_10875_20261226/claims/pr7091/native/review_050.png) · [overlay](../assets/integration_10838_10875_20261226/claims/pr7091/native/overlay_050.png) |
| pr7091 101 | native | 100.00 | 95.16775 | 24.18281 | 0 | [review](../assets/integration_10838_10875_20261226/claims/pr7091/native/review_101.png) · [overlay](../assets/integration_10838_10875_20261226/claims/pr7091/native/overlay_101.png) |
| wk 1 | native | 99.56 | 98.68387 | 67.6391 | 0 | [review](../assets/integration_10838_10875_20261226/claims/wk/native/review_001.png) · [overlay](../assets/integration_10838_10875_20261226/claims/wk/native/overlay_001.png) |
| wk 4 | native | 100.00 | 94.29343 | 24.87698 | 0 | [review](../assets/integration_10838_10875_20261226/claims/wk/native/review_004.png) · [overlay](../assets/integration_10838_10875_20261226/claims/wk/native/overlay_004.png) |
| wk 5 | native | 99.98 | 89.87987 | 26.95106 | 0 | [review](../assets/integration_10838_10875_20261226/claims/wk/native/review_005.png) · [overlay](../assets/integration_10838_10875_20261226/claims/wk/native/overlay_005.png) |
| wk 9 | native | 100.00 | 91.65555 | 21.22124 | 0 | [review](../assets/integration_10838_10875_20261226/claims/wk/native/review_009.png) · [overlay](../assets/integration_10838_10875_20261226/claims/wk/native/overlay_009.png) |
| wk 10 | native | 100.00 | 95.6264 | 30.54971 | 0 | [review](../assets/integration_10838_10875_20261226/claims/wk/native/review_010.png) · [overlay](../assets/integration_10838_10875_20261226/claims/wk/native/overlay_010.png) |
| gne 1 | native | 98.04 | 93.72354 | 53.32521 | 0 | [review](../assets/integration_10838_10875_20261226/claims/gne/native/review_001.png) · [overlay](../assets/integration_10838_10875_20261226/claims/gne/native/overlay_001.png) |
| fin 17 | native | 99.96 | 95.6026 | 48.54062 | 0 | [review](../assets/integration_10838_10875_20261226/claims/fin/native/review_017.png) · [overlay](../assets/integration_10838_10875_20261226/claims/fin/native/overlay_017.png) |
| fin 25 | native | 100.00 | 97.91383 | 59.54858 | 0 | [review](../assets/integration_10838_10875_20261226/claims/fin/native/review_025.png) · [overlay](../assets/integration_10838_10875_20261226/claims/fin/native/overlay_025.png) |
| fin 33 | native | 99.63 | 98.40987 | 49.63916 | 0 | [review](../assets/integration_10838_10875_20261226/claims/fin/native/review_033.png) · [overlay](../assets/integration_10838_10875_20261226/claims/fin/native/overlay_033.png) |
| pr7091 50 | wasm | 100.00 | 94.70213 | 31.0872 | 0 | [review](../assets/integration_10838_10875_20261226/claims/pr7091/wasm/review_050.png) · [overlay](../assets/integration_10838_10875_20261226/claims/pr7091/wasm/overlay_050.png) |
| pr7091 101 | wasm | 100.00 | 95.12015 | 22.83676 | 0 | [review](../assets/integration_10838_10875_20261226/claims/pr7091/wasm/review_101.png) · [overlay](../assets/integration_10838_10875_20261226/claims/pr7091/wasm/overlay_101.png) |
| wk 1 | wasm | 99.56 | 98.73202 | 68.99174 | 0 | [review](../assets/integration_10838_10875_20261226/claims/wk/wasm/review_001.png) · [overlay](../assets/integration_10838_10875_20261226/claims/wk/wasm/overlay_001.png) |
| wk 4 | wasm | 100.00 | 93.5775 | 22.3653 | 0 | [review](../assets/integration_10838_10875_20261226/claims/wk/wasm/review_004.png) · [overlay](../assets/integration_10838_10875_20261226/claims/wk/wasm/overlay_004.png) |
| wk 5 | wasm | 99.96 | 89.44715 | 26.00219 | 0 | [review](../assets/integration_10838_10875_20261226/claims/wk/wasm/review_005.png) · [overlay](../assets/integration_10838_10875_20261226/claims/wk/wasm/overlay_005.png) |
| wk 9 | wasm | 100.00 | 91.47371 | 21.38562 | 0 | [review](../assets/integration_10838_10875_20261226/claims/wk/wasm/review_009.png) · [overlay](../assets/integration_10838_10875_20261226/claims/wk/wasm/overlay_009.png) |
| wk 10 | wasm | 100.00 | 95.73697 | 34.84758 | 0 | [review](../assets/integration_10838_10875_20261226/claims/wk/wasm/review_010.png) · [overlay](../assets/integration_10838_10875_20261226/claims/wk/wasm/overlay_010.png) |
| gne 1 | wasm | 98.06 | 92.8215 | 48.20188 | 0 | [review](../assets/integration_10838_10875_20261226/claims/gne/wasm/review_001.png) · [overlay](../assets/integration_10838_10875_20261226/claims/gne/wasm/overlay_001.png) |
| fin 17 | wasm | 99.96 | 95.57499 | 48.0845 | 0 | [review](../assets/integration_10838_10875_20261226/claims/fin/wasm/review_017.png) · [overlay](../assets/integration_10838_10875_20261226/claims/fin/wasm/overlay_017.png) |
| fin 25 | wasm | 100.00 | 98.12902 | 62.28789 | 0 | [review](../assets/integration_10838_10875_20261226/claims/fin/wasm/review_025.png) · [overlay](../assets/integration_10838_10875_20261226/claims/fin/wasm/overlay_025.png) |
| fin 33 | wasm | 99.62 | 98.42401 | 50.0942 | 0 | [review](../assets/integration_10838_10875_20261226/claims/fin/wasm/review_033.png) · [overlay](../assets/integration_10838_10875_20261226/claims/fin/wasm/overlay_033.png) |

전쪽 실행에서 얻은 점수와 그림이다. 잉크 일치율은 `visual_accuracy_proxy_percent`다. 검출 항목 수만 해당 쪽을 골라 수행한 상세 검사의 결과다. [전쪽과 상세 검사 구분](../assets/integration_10838_10875_20261226/panel-metrics.tsv)에 두 실행의 픽셀 및 raw 차이를 남겼다. [WASM 발췌 차이 분석](../assets/integration_10838_10875_20261226/wasm-selection-delta/README.md)에서는 작업자별 글꼴 공급에 따른 차이를 검산했다. raw는 2px 이웃 기준이므로 100%여도 색·획 차이는 있을 수 있다.

검증 자료의 devel 반영을 확인한 뒤 `--body-file`로 게시하고 API와 화면에서 본문과 증적 링크를 확인한다.
