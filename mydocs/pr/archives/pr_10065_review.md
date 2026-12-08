# PR #10065 검토 — TAC 표 호스트 문단의 되감긴 줄 용지 기준 그림과 표 아래 그림 배치 (#10019)

## 최종 판정

**승인 — 원 PR의 변경 동작을 통합 후보에서 확인했다.**

| 항목 | 값 |
| --- | --- |
| 원 PR | [#10065](https://github.com/edwardkim/rhwp/pull/10065) · planet6897 |
| 원 head | `e56fe97f3384f14f90b5f0cf4dd6dae789be3a7d` |
| 비교 기준 | `65f4039b159d20d40ea30e9302c62b0fb2fc2d4e` |
| 체리픽 | `647c18115a844b1335915c581a24352d0bf54f6b` |
| 1차 Native·WASM | `572317d6c8fe7f6816b0f8efccec7e3e7a90c35b` |

## 변경과 검증

되감긴 TAC 표 호스트 문단의 원래 용지 기준 그림과 표 뒤 그림의 위치를 확인했다. 20쪽 중 4쪽의 최저 점수와 그 외 원 PR 제출표보다 낮았던 행을 동일 조건으로 재측정했다.

1차 최소 글꼴 전체 회귀에서 이 PR의 명시 회귀 3건이 통과했다.


4쪽은 용지 전체를 덮는 JPEG 그림 한 개로 구성되고 인쇄 PDF에는 대응 그림을
12개 JPEG 띠로 인코딩했다. PDF에 별도 문자 객체가 없다. 원본 크기 2,894×4,093에서
크기 변경 없이 띠를 이어 대조해 채널 평균 1.61214 단계의 JPEG 차이를 확인했다.
같은 쪽의 최종 raw는 Native와 fresh WASM 모두 97.93%, 색상 경계 진단값은 98.54%다.
[4쪽 그림 프로그램·디코딩 검증](../assets/integration_20261208_seo_planet_mars_arc/claims/10065/franchise_survey/p004-image-provenance.json)

## 최종 공통 검증

비교 기준은 `65f4039b159d20d40ea30e9302c62b0fb2fc2d4e`, Native·fresh WASM 생산 소스는 `fd8dc5b89eddc1ad7eaafa24db6b3b297d4ad2c0`다. 최소 글꼴 환경에서 코드 검증 HEAD `bc9ed7d4471546b01753548d95acfe36259f8c8a`의 전체 회귀 14,806건과 Native Skia 검사를 통과했다. 두 SHA 사이 변경은 테스트 전용 초기값이다. [통합 검증 기록](../assets/integration_20261208_seo_planet_mars_arc/README.md)

## 최종 전쪽 Visual Sweep

Windows 데스크톱 한컴 2020·2024의 Hancom PDF 인쇄본을 사용했다. 아래 표에는 페이지별 보정 전 raw 실루엣의 두 자리 표시값을 기록했다. [원본·기준 PDF·조건·모든 증적](../assets/integration_20261208_seo_planet_mars_arc/claims/index.json)

| 입력 | 검증 경로 | 쪽수 | 최저 raw | 전쪽 TSV | 같은 쪽 review·overlay |
| --- | --- | ---: | ---: | --- | --- |
| `franchise_survey` | Native | 20 | 97.93% | [devel](../assets/integration_20261208_seo_planet_mars_arc/claims/10065/franchise_survey/native/png/devel.tsv) · [후보](../assets/integration_20261208_seo_planet_mars_arc/claims/10065/franchise_survey/native/png/candidate.tsv) | 3쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10065/franchise_survey/native/png/p003/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10065/franchise_survey/native/png/p003/overlay.png) · 4쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10065/franchise_survey/native/png/p004/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10065/franchise_survey/native/png/p004/overlay.png) · 6쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10065/franchise_survey/native/png/p006/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10065/franchise_survey/native/png/p006/overlay.png) · 19쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10065/franchise_survey/native/png/p019/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10065/franchise_survey/native/png/p019/overlay.png) |
| `franchise_survey` | fresh WASM | 20 | 97.93% | [devel](../assets/integration_20261208_seo_planet_mars_arc/claims/10065/franchise_survey/wasm/png/devel.tsv) · [후보](../assets/integration_20261208_seo_planet_mars_arc/claims/10065/franchise_survey/wasm/png/candidate.tsv) | 3쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10065/franchise_survey/wasm/png/p003/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10065/franchise_survey/wasm/png/p003/overlay.png) · 4쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10065/franchise_survey/wasm/png/p004/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10065/franchise_survey/wasm/png/p004/overlay.png) · 6쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10065/franchise_survey/wasm/png/p006/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10065/franchise_survey/wasm/png/p006/overlay.png) · 19쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10065/franchise_survey/wasm/png/p019/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10065/franchise_survey/wasm/png/p019/overlay.png) |

### 원 PR head 동일 조건 비교

| 입력·출력 | 쪽수 | 원 제출표 대비 후보 하락 | 같은 Mac의 원 head 대비 후보 하락 |
| --- | ---: | ---: | ---: |
| `franchise_survey · native · png` | 20 | 8 | 0 |
| `franchise_survey · wasm · png` | 20 | 11 | 0 |

[원 head·전쪽 비교·조건](../assets/integration_20261208_seo_planet_mars_arc/claims/original-source-comparison.json)

## Merge 후 contributor PR comment 계획

원 head e56fe97f3384f14f90b5f0cf4dd6dae789be3a7d의 변경을 확인하고 통합 PR #10082의 병합 SHA와 [정확한 코드 후보의 CI](../assets/integration_20261208_seo_planet_mars_arc/code-ci.json)를 연결한다.

같은 쪽의 raw PNG·한컴 PDF PNG·review·overlay를 본문에서 보이게 첨부한다.

- Native 4쪽 raw 97.93% · [raw](../assets/integration_20261208_seo_planet_mars_arc/claims/10065/franchise_survey/native/png/p004/raw.png) · [한컴 PDF PNG](../assets/integration_20261208_seo_planet_mars_arc/claims/10065/franchise_survey/native/png/p004/pdf.png) · [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10065/franchise_survey/native/png/p004/review.png) · [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10065/franchise_survey/native/png/p004/overlay.png)
- fresh WASM 4쪽 raw 97.93% · [raw](../assets/integration_20261208_seo_planet_mars_arc/claims/10065/franchise_survey/wasm/png/p004/raw.png) · [한컴 PDF PNG](../assets/integration_20261208_seo_planet_mars_arc/claims/10065/franchise_survey/wasm/png/p004/pdf.png) · [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10065/franchise_survey/wasm/png/p004/review.png) · [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10065/franchise_survey/wasm/png/p004/overlay.png)
