# PR #10659 리뷰 — Age-Tech 인쇄의 글자 폭과 그림 테두리

## 최종 판정

**메인터너 보정 후 승인.** 원 PR의 요구와 필요한 추가 보정을 최종 Native 및 fresh WASM에서 확인했다. 통합 CI 성공 후 수용한다.

## 접수 정보 및 변경 범위

- [원 PR #10659](https://github.com/edwardkim/rhwp/pull/10659), planet6897, 원 head `4db5c7727583292a1a5d143f2b353100781554a9`.
- 한컴 2024의 실제 인쇄를 근거로 윤고딕 이름과 기호 전진, 기존 저장 줄과 굵기 전진의 관계, 인쇄 작업에 지정된 폭 0 그림 테두리를 반영한다. 원본 41쪽과 공식 한컴 2024 PDF 및 원 PR의 인쇄 작업 정보를 동일하게 사용했다.

## 메인터너 보정

WASM 표지에서 실제 헤드라인 글꼴 공급본의 차이를 확인해 H2HDRM-variant-2.TTF를 사용했다. 21쪽의 결측 U+2013과 U+2024만 실제 한컴 인쇄가 선택한 함초롬바탕의 전진으로 보정했다. 원본 한양신명조의 전각 기호는 유지한다.

보호문서 시행령에서 원 PR의 `measured_source_ttf` 조건이 TTF로 선언된 `한양중고딕`의 대체 프로그램 HY중고딕 대신 구형 HFT 폭표를 선택해 첫 표 행을 축소하는 회귀를 확인했다. 실제 TTF의 폭을 확인한 경우에만 새 조건을 적용하도록 범위를 좁혔다. 같은 PDF와 글꼴 조건에서 시행령 74쪽의 Native/fresh WASM 공식 하한 하락 0쪽을 확인했다. [실측 및 원인](../assets/issues-oldest-batch20-20261222/10659/analysis.md).

## 원 PR 대비 검토

동일 Mac·동일 글꼴 36개·동일 한컴 PDF 조건에서 원 PR head의 Native를 새로 빌드했다. 원 head와 보정 후 후보의 전 41쪽 비교에서 40쪽 PNG 바이트가 같고 21쪽은 99.12% → 99.99%로 상승했다. 원 PR 게시 4쪽 99.98%와 현재 99.97%의 차이는 통합 코드가 만든 하락이 아니다. 동일 환경에서 양쪽 모두 99.97%다. [원 head 비교](../assets/issues-oldest-batch20-20261222/10659/original-head-native-comparison.json) · [실행물 SHA](../assets/issues-oldest-batch20-20261222/10659/original-native-receipt.json).

Native 41쪽 최저 99.41%, fresh WASM 최저 99.40%이며, 원 PR의 게시 WASM 표시값 대비 하락 0쪽이다. [최종 전쪽 비교](../assets/issues-oldest-batch20-20261222/10659/page-comparison.tsv). 인쇄 작업의 폭 0 채움 전용 설정과 보통 그림의 경로를 구분한 기존 회귀 및 관련 경계의 추가 회귀를 검증한다.

검증 실행물 source SHA `e0ad4479da903dc4b66919b4acf0361c80f8230a`. 기존 검증과 동일한 입력·PDF·글꼴 조건으로 전쪽 결과를 다시 확인했다.

![21쪽 Native overlay](../assets/issues-oldest-batch20-20261222/10659/native/age-tech/overlay_021.png)
