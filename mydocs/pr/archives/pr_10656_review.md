# PR #10656 리뷰 — RowBreak 표의 저장 줄과 조각 경계

## 최종 판정

**메인터너 보정 후 승인.** 원 PR의 요구와 필요한 추가 보정을 최종 Native 및 fresh WASM에서 확인했다. 통합 CI 성공 후 수용한다.

## 접수 정보 및 변경 범위

- [원 PR #10656](https://github.com/edwardkim/rhwp/pull/10656), planet6897, 원 head `0c0e56ea993116e5532ce7505d10e2397beebb9f`. [관련 이슈 #10639](https://github.com/edwardkim/rhwp/issues/10639).
- 글자처럼 취급한 내부 표가 첫 저장 줄을 소유하는 경우, 분할 행의 닫는 선, 부모 셀을 넘는 중첩 표의 clip을 수정했다. 해당 원 PR의 세 경계를 검토했다.

## 기준 PDF 및 실제 글꼴 공급

원 PR의 [원본 HWP](../../../samples/issue10639/gwangju_redevelopment_forms.hwp)와 기존 한컴 2020 Print PDF를 보존했다. 당시 나눔명조가 없어 한컴에서 Haansoft Batang으로 대체했고 원 제출 Native/fresh WASM 최저 88.42%/89.13%가 기록되어 있다. MCP 서버와 win10-ted에 나눔명조 Regular·Bold·ExtraBold를 동일 SHA로 등록한 뒤 한컴 2020 `Hancom PDF`로 같은 원본을 재인쇄했다. 새 PDF에는 NanumMyeongjo 및 NanumMyeongjoBold가 실제 임베드되었다. [새 비교 자료](../../../pdf/issue10639/gwangju_redevelopment_forms-nanum-2020.pdf), [인쇄·공급 정보](../assets/issues-oldest-batch20-20261222/10656/print-provenance.json).

MCP의 `input_preprocess=scripts_disabled`는 인쇄 실행 기록에 명시되어 있다. 설치 전에 같은 방식으로 재인쇄한 27쪽은 원 PR 한컴 Print와 96 DPI에서 전쪽 픽셀이 동일했다. 동일 입력과 실제 인쇄·글꼴 조건을 이 증거로 확인했으며 현재 영수증 자동 색인에 해당 preprocessing 기록을 등록하지 않았다.

## 메인터너 보정 및 직접 비교

나눔명조의 결측 U+2024에 독립 인쇄에서 사용한 한컴바탕 전진을 적용하고, 7쪽 두 전각 큰따옴표의 원 프로그램 전진을 보존했다. 원본 글자와 저장 구조는 유지한다. [원인 분석](../assets/issues-oldest-batch20-20261222/10656/analysis.md).

최종 후보의 27쪽 전체 Native와 fresh WASM 최저는 각각 99.93%, 99.93%다. 4·6·7·15·18쪽은 양쪽 모두 100.00%이며 16쪽은 99.93%다. 새 기준에서 글꼴 예외를 적용하지 않는다. 원 PR의 관련 표 소유 관계, 이어받은 행 끝과 중첩 표 경계 회귀 및 기호 전진을 추가 검사한다.

[최종 전쪽 비교](../assets/issues-oldest-batch20-20261222/10656/page-comparison.tsv).

검증 실행물 source SHA `e0ad4479da903dc4b66919b4acf0361c80f8230a`. 기존 검증과 동일한 입력·PDF·글꼴 조건으로 전쪽 결과를 다시 확인했다.

![7쪽 Native overlay](../assets/issues-oldest-batch20-20261222/10656/native/gwangju/overlay_007.png)
