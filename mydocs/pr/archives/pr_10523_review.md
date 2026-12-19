# PR #10523 리뷰 — 각주 표의 첫 저장 프레임과 뒤쪽 분할

## 최종 판정

**메인터너 보정 후 수용 가능 — #10520 해결 범위의 로컬 검증 완료.**

## 접수 정보

- 원 PR [#10523](https://github.com/edwardkim/rhwp/pull/10523), planet6897, head `350a07b0f676356196f5b4f504b00e0bddce7975`.
- 최신 통합 base `c502cd8ed5dcdd1ab245555a6c0521add717dcc5`. 체리픽 병합 충돌 없음.

## 변경 및 검토 범위

RowBreak 첫 저장 프레임의 각주 높이·병합 칸의 이어지는 본문과 빈 조각 회피. #10520 해결, #10522 별도 남은 쪽 유지.

## 독립 Print 대조

원 PR과 동일한 HWP/HWPX 및 데스크톱 한컴 2020·2024 Hancom PDF Print를 사용한다. 입력·PDF SHA 및 실제 제품 빌드 확인은 공통 기록을 참조한다.

| 입력 | backend | 원 PR 최저(%) | 최신 devel 최저(%) | 최종 후보 최저(%) | 전쪽 TSV |
| --- | --- | ---: | ---: | ---: | --- |
| restriction_overseas_study | native | 51.05 | 35.40 | 51.05 | [TSV](../assets/integration_20261219_10519_10532/pr10523/restriction_overseas_study/native/silhouette.tsv) |
| restriction_overseas_study | wasm | 51.74 | 35.61 | 51.75 | [TSV](../assets/integration_20261219_10519_10532/pr10523/restriction_overseas_study/wasm/silhouette.tsv) |
| facility_pollution_study | native | 54.32 | 54.42 | 54.42 | [TSV](../assets/integration_20261219_10519_10532/pr10523/facility_pollution_study/native/silhouette.tsv) |
| facility_pollution_study | wasm | 54.41 | 54.47 | 54.47 | [TSV](../assets/integration_20261219_10519_10532/pr10523/facility_pollution_study/wasm/silhouette.tsv) |
| issue1937_rowbreak_footnote_overpagination | native | 99.19 | 99.34 | 99.34 | [TSV](../assets/integration_20261219_10519_10532/pr10523/issue1937_rowbreak_footnote_overpagination/native/silhouette.tsv) |
| issue1937_rowbreak_footnote_overpagination | wasm | 99.39 | 99.34 | 99.34 | [TSV](../assets/integration_20261219_10519_10532/pr10523/issue1937_rowbreak_footnote_overpagination/wasm/silhouette.tsv) |

## 메인터너 보정

참여연구진 3쪽 Native 86.12%였던 원본 HFT 한양견명조 굵기 전진 계약을 확인하고 기존 원본+실제 프로그램 인증에 등록했다. 변경 후 100.00%, 원 PR 99.41%. 같은 227쪽 전쪽 비교에서 Native 3쪽만 상승했다. WASM 1쪽은 실제 Windows H2HDRM 공급본으로 대조 조건을 맞춰 99.74%로 회복했다. 3쪽 WASM은 99.94%다.
[원인·이전/이후 증거](../assets/integration_20261219_10519_10532/pr10523/gyeonmyeongjo-tracking-cause.md).

## 원 PR 대비 검사 및 직접 판독

원 PR의 exact head WASM을 새로 빌드하고 실제 Mac의 동일한 글꼴 공급으로 원본 227·241·50쪽을 다시 측정했다. 원 head의 note-shape metadata CLI 출력과 최종 Mac metadata CLI 출력 SHA가 세 원본 모두 일치함을 확인했다. 실제 렌더는 원 head package를 사용했다. 전체 518쪽 대비 하락 0쪽, 상승 9쪽이다. [Mac WASM 원 head 전쪽 비교](../assets/integration_20261219_10519_10532/pr10523/original-head-control/mac-wasm/comparison.json).

Native 최초 Linux 대조에서 8·21쪽 반각 낫표가 사라지는 현상을 확인했다. 원본 글꼴 공급 목록에 없던 시스템의 과거 가공 파일에 U+FF62/FF63의 빈 윤곽이 존재했다. 그 파일을 제외한 동일 환경의 양쪽 8·21쪽은 모두 99.97%로 일치했다. [원인·실제 review 및 overlay](../assets/integration_20261219_10519_10532/pr10523/font-environment-cause/README.md).

원 PR의 별도 #10522에 등록된 기존 차트 및 기타 시각 차이 때문에 두 큰 원본의 자동 90% 하한 검사는 계속 비정상 종료한다. 전쪽 TSV와 양쪽 비교는 실제 완료했으며 별도 결함 범위의 낮은 점수를 승인으로 바꾸거나 보호 기준을 낮추지 않았다. 현재 개선 대상의 각주 표 소유·빈 행 조각·페이지 분할과 사용자가 확인한 3쪽 보정은 독립 Print와 대조했다.

실제 Studio restriction 119·121쪽은 최신 devel 및 최종 후보 모두 문서 검사 200,000 작업 한도에 도달해 Canvas2D로 전환한다. [양쪽 실제 backend 검증](../assets/integration_20261219_10519_10532/studio/actual-backend-comparison.json).

실제 공급 프로그램 및 OS 기본 글꼴을 사용하는 동일 Linux 환경의 원 head·후보 Native 518쪽 대조를 마쳤다. 9쪽 상승이며, 시설오염 12쪽에 추가 Linux 진단 raw 0.01%p 차이가 있다(99.91→99.90%). 해당 쪽은 원 PR 게시값과 최종 Mac 후보 모두 99.90%를 유지한다. 독립 Print 원점은 후보가 더 정확하다('펄' 시작 오차 1.178→0.278px). [실측 좌표와 review·overlay](../assets/integration_20261219_10519_10532/pr10523/en-dash-p12/README.md) 및 [정합 Native 전쪽 비교](../assets/integration_20261219_10519_10532/pr10523/original-head-control/native-clean/comparison.json). 원 PR의 글자 폭 개선과 독립 Print 조판 원칙을 유지한다.

## 접수·적용 기록

[원 head와 체리픽 SHA 매핑](../assets/integration_20261219_10519_10532/cherry-pick-map.json). 리뷰어 jangster77 지정 및 충돌 없는 체리픽 완료.

## 병합 후 처리

통합 병합 SHA와 CI를 확인한 뒤 각 원 PR의 검토 결과 및 고정 raw 이미지를 존댓말 코멘트에 기록한다.
