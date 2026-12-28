# PR #10989 검토 — 보고서의 표 분할과 각주 뒤 쪽 경계

## 최종 판정

**승인**

아래 원본 변경을 통합 후보에서 검증했다. 검증한 코드와 입력은 `86adadace9dd`이다. [통합 PR #11070](https://github.com/edwardkim/rhwp/pull/11070)의 [코드 제출본 `7bc15a150148`의 CI](https://github.com/edwardkim/rhwp/actions/runs/52259450797)가 통과했다. 최종 문서 커밋의 검사와 병합 가능 여부를 다시 확인한다.

## 반영 범위

[planet6897의 원 PR](https://github.com/edwardkim/rhwp/pull/10989)에서 검토한 head는 `e59e7342e2bc43c0ac09743e44bbe7fcf7723465`이다. [통합 검토 기록](../assets/layout9-20261228/README.md)의 기준판과 후보에서 확인했다. 원 저자와 커밋 메시지를 보존했다. #11051 반영 후 본문 초과 기준표 끝에서 충돌했다. #861의 3건에 이어 #885의 1건을 등록했다. 두 문서의 인쇄 근거와 기존 값을 유지했다. 소스 충돌은 없었다. 원본 fb9c462cdca2의 WMF 기준선 아래 높이 계산은 #11051에서 이미 반영됐다. 기준판과 파일이 같고 역패치 검사도 통과했다. 나머지 변경은 패치가 일치한다.

| 순서 | 원본 커밋 | 통합 커밋 |
| ---: | --- | --- |
| 9 | `d5750304a1d9664fc9d8642e39ed1a02b85e00a6` | `d99b8a766207869a84c7f7811f1e50e46d2eb3b5` |
| 10 | `fb9c462cdca286c1abee0224a591c44150a14308` | `b438f0a6c8e226962c690f3c447af6f567009b7f` |
| 11 | `113e816d71e6f236b4620c437d564c47502f931e` | `a8de5b476727effa21b45a721bf16bb07a338ae0` |
| 12 | `a1b54cdef3f3b354847c808f8998648f5db03764` | `149fb0ce6e02c190248a6472a1722da34660707b` |
| 13 | `2249c3cf8aa6d1d5b311b3f6b17cadb250bee265` | `4bea208104825cdcfb652a13579a3966368624c7` |
| 14 | `6aae6d58d6ead635764a26403336801c6ae3dbeb` | `204ceb52e3a267760b20b06dfdbcbe701f6c247e` |
| 15 | `e59e7342e2bc43c0ac09743e44bbe7fcf7723465` | `751d3a53466c49c9256fefd5a46c7713a7e243b9` |

## 조판 원칙과 구현 검증

외부 문서 이슈 [#888](https://github.com/planet6897/rhwp-issue-docs/issues/888)과 [#885](https://github.com/planet6897/rhwp-issue-docs/issues/885)의 원문은 조회 시 404였다. PR에 포함된 원본·독립 인쇄본·회귀 검사를 대조했다. `table/block/prepare.rs`에서 저장 쪽 시작과 오프셋·캡션·첫 조각·여백의 합을 확인한다. `entry.rs`에서 원점이 미확정인 표의 양수 오프셋도 수용 예산에 포함한다. 일반 줄과 달리, 이미 원점이 정해진 표는 해당 배치 결과를 따른다.

127쪽 보고서 31쪽은 캡션 아래에 표가 있고 끝 행의 뒷부분이 32쪽에 한 번 이어진다. 후속 표 앞의 여백과 45쪽 둘째 줄 앵커를 대조했다. 228쪽 보고서는 88~90쪽 상수도 표의 행 소속·순서와 인쇄 번호 82~84, 144쪽 표의 윗변을 확인했다. 198쪽 마지막 괘선은 원본 인쇄에도 본문 하단보다 아래에 있다. 기호의 전진 폭과 WMF 높이는 글꼴·그림 회귀로 별도 검사한다. 선행 의존성은 없다.

[`docs_885_table_after_footnote_page`](../../../tests/cases/docs_885_table_after_footnote_page.rs) 2건 · [`docs_888_table_offset_before_split`](../../../tests/cases/docs_888_table_offset_before_split.rs) 2건 통과. [메인테이너 보정과 반례](../assets/layout9-20261228/README.md)는 `f4b32307ad25`, 회귀 검사는 `ee356aa0626e`에 반영했다.

| 인쇄 대조 문서 | 쪽수 | Native 최저 | fresh WASM 최저 |
| --- | ---: | ---: | ---: |
| enterprise-budget-report | 228 | 91.47% | 90.64% |
| local-master-report | 127 | 96.63% | 96.62% |

[입력·독립 Print PDF](../assets/layout9-20261228/inputs.tsv)와 [전체 페이지 값](../assets/layout9-20261228/source-pages.tsv)을 확인했다. 기준판보다 낮아진 쪽과 쪽수 불일치는 없다. 제출값보다 낮은 495건은 같은 환경에서 원 head를 다시 빌드해 확인했다. 후보와 원 head의 PNG 해시가 전부 일치했다. [쪽별 수치와 재측정](../assets/layout9-20261228/drops.tsv)에서 PR 번호 10989을 확인할 수 있다.

## Merge 후 contributor PR comment 계획

원 head와 위 커밋 대조표를 기준으로 [통합 검토](pr_11070_review.md)의 병합 SHA, 원 저자, 보정 범위와 검증 결과를 Comment 리뷰에 남긴다.

127쪽 보고서에서 캡션 아래 표와 다음 쪽으로 이어진 행, 45쪽 둘째 줄 위치를 확인했습니다. 228쪽 보고서에서는 88~90쪽 행 순서와 인쇄 번호 82~84, 144쪽 표 위치를 확인했습니다. 198쪽 끝 괘선은 독립 인쇄본에서도 본문 아래에 있습니다. 2쪽의 글꼴 차이는 기준판 및 같은 환경의 원 PR과 같습니다. 통합 시 기존 초과 기록 두 건을 모두 유지했고 이미 반영된 WMF 변경도 대조했습니다.

독립 인쇄본과 대조한 아래 20개 출력의 [판독·겹침 이미지](../assets/layout9-20261228/closing/)를 병합 SHA에 고정한다. [전체 수치](../assets/layout9-20261228/closing.tsv)의 pixel match와 visual_accuracy_proxy_percent는 자동 일치율 보조값이다. 최종 판정에는 위 본문·개체 관계와 원본 대조를 함께 적용했다.

| 입력과 쪽 | 경로 | 픽셀 일치율(%) | 내용 픽셀 일치율(%) | 실루엣(%) |
| --- | --- | ---: | ---: | ---: |
| local-master-report 31쪽 | [native](../assets/layout9-20261228/closing/native/local-master-report-031.png) · [겹침](../assets/layout9-20261228/closing/native/local-master-report-031-overlay.png) | 90.96331 | 25.71352 | 99.39 |
| local-master-report 31쪽 | [wasm](../assets/layout9-20261228/closing/wasm/local-master-report-031.png) · [겹침](../assets/layout9-20261228/closing/wasm/local-master-report-031-overlay.png) | 93.44695 | 37.96727 | 100.00 |
| local-master-report 32쪽 | [native](../assets/layout9-20261228/closing/native/local-master-report-032.png) · [겹침](../assets/layout9-20261228/closing/native/local-master-report-032-overlay.png) | 92.65189 | 39.22610 | 99.30 |
| local-master-report 32쪽 | [wasm](../assets/layout9-20261228/closing/wasm/local-master-report-032.png) · [겹침](../assets/layout9-20261228/closing/wasm/local-master-report-032-overlay.png) | 94.48403 | 49.49433 | 100.00 |
| local-master-report 45쪽 | [native](../assets/layout9-20261228/closing/native/local-master-report-045.png) · [겹침](../assets/layout9-20261228/closing/native/local-master-report-045-overlay.png) | 92.17168 | 28.25841 | 99.25 |
| local-master-report 45쪽 | [wasm](../assets/layout9-20261228/closing/wasm/local-master-report-045.png) · [겹침](../assets/layout9-20261228/closing/wasm/local-master-report-045-overlay.png) | 94.38256 | 40.99002 | 99.98 |
| enterprise-budget-report 2쪽 | [native](../assets/layout9-20261228/closing/native/enterprise-budget-report-002.png) · [겹침](../assets/layout9-20261228/closing/native/enterprise-budget-report-002-overlay.png) | 96.85385 | 25.46538 | 91.47 |
| enterprise-budget-report 2쪽 | [wasm](../assets/layout9-20261228/closing/wasm/enterprise-budget-report-002.png) · [겹침](../assets/layout9-20261228/closing/wasm/enterprise-budget-report-002-overlay.png) | 96.97127 | 24.27381 | 90.64 |
| enterprise-budget-report 20쪽 | [native](../assets/layout9-20261228/closing/native/enterprise-budget-report-020.png) · [겹침](../assets/layout9-20261228/closing/native/enterprise-budget-report-020-overlay.png) | 95.47711 | 37.85972 | 99.81 |
| enterprise-budget-report 20쪽 | [wasm](../assets/layout9-20261228/closing/wasm/enterprise-budget-report-020.png) · [겹침](../assets/layout9-20261228/closing/wasm/enterprise-budget-report-020-overlay.png) | 95.67209 | 39.33634 | 99.87 |
| enterprise-budget-report 88쪽 | [native](../assets/layout9-20261228/closing/native/enterprise-budget-report-088.png) · [겹침](../assets/layout9-20261228/closing/native/enterprise-budget-report-088-overlay.png) | 91.77858 | 24.54257 | 99.99 |
| enterprise-budget-report 88쪽 | [wasm](../assets/layout9-20261228/closing/wasm/enterprise-budget-report-088.png) · [겹침](../assets/layout9-20261228/closing/wasm/enterprise-budget-report-088-overlay.png) | 92.18021 | 26.96546 | 100.00 |
| enterprise-budget-report 89쪽 | [native](../assets/layout9-20261228/closing/native/enterprise-budget-report-089.png) · [겹침](../assets/layout9-20261228/closing/native/enterprise-budget-report-089-overlay.png) | 91.76477 | 22.09964 | 99.99 |
| enterprise-budget-report 89쪽 | [wasm](../assets/layout9-20261228/closing/wasm/enterprise-budget-report-089.png) · [겹침](../assets/layout9-20261228/closing/wasm/enterprise-budget-report-089-overlay.png) | 92.13576 | 23.99405 | 100.00 |
| enterprise-budget-report 90쪽 | [native](../assets/layout9-20261228/closing/native/enterprise-budget-report-090.png) · [겹침](../assets/layout9-20261228/closing/native/enterprise-budget-report-090-overlay.png) | 95.20176 | 29.75069 | 99.99 |
| enterprise-budget-report 90쪽 | [wasm](../assets/layout9-20261228/closing/wasm/enterprise-budget-report-090.png) · [겹침](../assets/layout9-20261228/closing/wasm/enterprise-budget-report-090-overlay.png) | 95.37934 | 31.81607 | 100.00 |
| enterprise-budget-report 144쪽 | [native](../assets/layout9-20261228/closing/native/enterprise-budget-report-144.png) · [겹침](../assets/layout9-20261228/closing/native/enterprise-budget-report-144-overlay.png) | 92.82284 | 23.95366 | 99.76 |
| enterprise-budget-report 144쪽 | [wasm](../assets/layout9-20261228/closing/wasm/enterprise-budget-report-144.png) · [겹침](../assets/layout9-20261228/closing/wasm/enterprise-budget-report-144-overlay.png) | 94.20105 | 32.69977 | 99.98 |
| enterprise-budget-report 198쪽 | [native](../assets/layout9-20261228/closing/native/enterprise-budget-report-198.png) · [겹침](../assets/layout9-20261228/closing/native/enterprise-budget-report-198-overlay.png) | 91.16087 | 36.84789 | 99.99 |
| enterprise-budget-report 198쪽 | [wasm](../assets/layout9-20261228/closing/wasm/enterprise-budget-report-198.png) · [겹침](../assets/layout9-20261228/closing/wasm/enterprise-budget-report-198-overlay.png) | 91.92080 | 39.17126 | 100.00 |
