# PR #10535 리뷰 — 끝 행에서 닫히는 병합 칸의 저장 쪽 경계

## 최종 판정

**메인터너 보정 후 수용 가능**. 아래 실제 검증과 독립 기준을 근거로 통합 반영할 수 있다.

## 접수 및 주장 범위

- 원 PR [#10535](https://github.com/edwardkim/rhwp/pull/10535), planet6897, head `1eb48b1e931aeab1dfaffa46f886083da0c3b414`.
- #10528 자영업 생태계 보고서 113·114쪽, 쪽 끝 행에서 끝나는 병합 칸의 앞 저장 줄과 원본 재시작 줄의 소유 분리.
- 원 PR의 보조 A/B 대조 문서인 흩어진 머리행 표 HWP·HWPX, sample1, CBTA, 행위제한 연구 보고서에서 같은 변경 위치를 확인했다.

## 메인터너 보정

원 PR과 같은 한컴 2020 Print에서 자영업 보고서 69쪽의 기존 미달 원인을 두 곳에서 확인했다. `맑은 고딕`의 U+30FB 결측은 한컴 인쇄의 실제 HCRDotum 0.970em 공급과 일치하도록 기존 측정 공급자 경로를 재사용했다. 중점 보정 뒤에도 WASM이 97.73%였으므로 좌표와 저장 유닛을 다시 확인했다.

첫 표 상단의 일반 셀은 병합 행 블록의 이어받기에서 원본 Center 정렬을 잃었다. 원본의 실제 쪽 재시작부터 셀 끝까지 수용한 순수 저장 줄의 높이와 물리 상자에 기반해 원본 정렬을 유지했다. 관계형 회귀는 수정 전 위 1.880px, 아래 8.293px 차이로 실패했고 수정 후 통과한다.

- [중점 글꼴 공급 분석](../assets/integration_20261219_10534_10535/pr10535/middle-dot-cause.md) · [Print 글꼴 관측](../assets/integration_20261219_10534_10535/pr10535/middle-dot-print-observation.json)
- [이어받기 칸 정렬 분석](../assets/integration_20261219_10534_10535/pr10535/continued-row-center-cause.md) · [실제 관측](../assets/integration_20261219_10534_10535/pr10535/continued-row-center-observation.json)

## 독립 기준

자영업 생태계 원본의 한컴 2020 Print 130쪽을 그대로 사용했다. sample1의 Cairo PDF 및 HWPX의 한컴 2022 Creator 기준은 현행 지침에 맞춰 MCP 한컴 2020 Hancom PDF로 재인쇄했다. 흩어진 머리행 HWP는 기존 한컴 2024 Print를 보존했다. [MCP 영수증](../assets/integration_20261219_10534_10535/mcp-print-receipts.json).

## 원 PR 및 최신 기준 비교

Native 96dpi Print의 직접 주장 페이지는 69·113·114쪽 모두 100.00%이고 전130쪽 최저는 99.15%다. fresh WASM도 세 쪽 모두 100.00%이며 전130쪽 최저 99.16%다. 나머지 보조 문서의 변화 지점도 전쪽 비교에 포함한다.

기존 CBTA 11쪽과 행위제한 보고서 207쪽은 원 PR 이전부터 글꼴/출력 차이가 남아 있다. 최신 devel과 후보의 동일 기준에서 하락이 없는지 확인했으며 별도로 비교 조건과 전쪽 원값을 보존한다. CBTA 140·141쪽, 행위제한 보고서 191·192쪽이 원 PR의 주장 위치다. sample1 5쪽은 재인쇄 시 이미지 RGB 경계가 다른 원본으로 확인했다. 보조 원본 1490000-201100052 청년고용 실태조사는 원 PR에 원본이나 전쪽 TSV가 첨부되지 않아 새 전쪽 수치를 산출할 수 없다.


### 원 PR 동일 조건 전쪽 대조

원 head `1eb48b1e931aeab1dfaffa46f886083da0c3b414`를 별도로 빌드하고 같은 입력·독립 Print PDF·유효 글꼴 공급·96dpi·현재 Visual Sweep으로 모든 확보한 여섯 원본에 대해 재측정했다. Native 711쪽, fresh WASM 711쪽에서 원 head보다 하락한 페이지는 0쪽이다. 제출 TSV와 현재 수치가 다른 곳은 동일 조건 원 head 측정으로 확인했다.

| 문서 | Native 최저 | WASM 최저 | 원 head 대비 하락 |
| --- | ---: | ---: | ---: |
| 자영업 생태계 | 99.15 | 99.16 | 0 |
| 흩어진 머리행 HWP | 100.00 | 100.00 | 0 |
| 흩어진 머리행 HWPX | 98.15 | 98.14 | 0 |
| sample1 | 93.31 | 93.32 | 0 |
| CBTA | 88.59 | 88.71 | 0 |
| 행위제한 보고서 | 51.05 | 51.75 | 0 |

[Native 전쪽 대조](../assets/integration_20261219_10534_10535/pr10535/original-head-comparison-native.json) · [WASM 전쪽 대조](../assets/integration_20261219_10534_10535/pr10535/original-head-comparison-wasm.json). 행위제한 보고서는 직전 통합의 글꼴 공급 조건으로도 전쪽 재측정했으며 하락 0쪽, 191·192쪽 상승을 확인했다. [직전 공급 조건 비교](../assets/integration_20261219_10534_10535/pr10535/restriction/precedent-font-comparison.json).

## 실제 Studio 화면

로컬 글꼴 감지를 허용한 Chrome에서 보고서를 열어 69쪽의 중점 15개가 실제 Canvas2D screen tree에서 함초롬돋움을 공급받는 것을 확인했다. [화면 PNG](../assets/integration_20261219_10534_10535/pr10535/studio-p069-canvas2d.png). CanvasKit은 양쪽 소스의 실제 문서 preflight가 111쪽 완료 후 동일한 200,000 작업 한도에 도달해 준비 실패로 Canvas2D로 전환된다. CanvasKit의 화면 판정은 미검증이며 한도를 변경하지 않았다. [실제 공급 및 preflight 비교](../assets/integration_20261219_10534_10535/pr10535/studio-screen-validation.json).

## Merge 후 contributor PR comment 계획

원 head와 통합 PR을 연결하고, 원 PR에서 올린 113·114쪽 병합 칸 컷 보존을 먼저 인정한다. 메인터너 보정 두 커밋의 원인과 69쪽의 개선을 설명한다. 자영업 보고서 69·113·114, 보조 문서의 원 주장 페이지에 대한 Native와 fresh WASM 공식 전쪽 TSV를 연결하며, 동일 조건 원 head 재측정값 및 최신 devel 비교를 함께 적는다. 대표 69·113·114쪽의 각 backend review·overlay는 merge SHA raw 이미지를 본문에 표시한다. 보조 문서의 주장 페이지도 해당 페이지의 Native 및 WASM review·overlay를 접을 수 있는 단락에서 raw 이미지로 표시한다. 확인이 불가능한 청년고용 실태조사 원본은 확인 범위를 적는다. #10528의 113·114쪽 해결을 독립 Print와 회귀 검사로 설명하고 종료한다.

## 공통 검증 증적

[최종 검증 기록](../assets/integration_20261219_10534_10535/local-validation.json) · [보호 전쪽 5,264쪽 하락 0쪽](../assets/integration_20261219_10534_10535/protected-validation.json) · [기여자 공통 8조건](../assets/integration_20261219_10534_10535/contributor-gate.json).

#10538 리베이스 후 동일한 기능과 실제 출력의 보존을 확인했다. [최신 검증 및 증적 재사용 근거](../assets/integration_20261219_10534_10535/rebase-10538.md).
