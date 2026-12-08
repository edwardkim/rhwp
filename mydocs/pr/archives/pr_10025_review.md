# PR #10025 검토 — 정부 업무계획 한컴 PDF 회귀 사례 추가

## 최종 판정

**승인 — 원 PR의 변경 동작을 통합 후보에서 확인했다.**

| 항목 | 값 |
| --- | --- |
| 원 PR | [#10025](https://github.com/edwardkim/rhwp/pull/10025) · seo-rii |
| 원 head | `e1683d29854458dcb64b9448787805160337fb40` |
| 비교 기준 | `65f4039b159d20d40ea30e9302c62b0fb2fc2d4e` |
| 체리픽 | `1160dd7b61cd99df23858fc16c2a6e780f45a605`, `00808ca4c8e6c5da65450de9f0acb14473ab414f` |
| 1차 Native·WASM | `572317d6c8fe7f6816b0f8efccec7e3e7a90c35b` |

## 변경과 검증

여성가족부·농촌진흥청 업무계획을 한컴 2020 Print로 대조했다. 그림 색상 경계가 있는 여성가족부 원본 10쪽을 포함해 Native 24쪽, fresh WASM 24쪽을 확인했다. 원 PR head를 같은 Mac에서 다시 산출한 결과 Native·fresh WASM 24쪽씩 모두 하락이 없었다.


여성가족부 10쪽과 농촌진흥청 5쪽의 원 head와 최종 후보는 두 backend에서 각 PNG가
일치했다. 여성가족부 10쪽의 PDF에는 남은 색상 경계 주변 그림을 포함하는 PDF JPEG와
별도 마스크가 있으며, 전쪽 점수는 등가의 지원 자료로 보존했다.
[대표 쪽 PNG 해시](../assets/integration_20261208_seo_planet_mars_arc/claims/10025/original-page-witnesses.json)

## 최종 공통 검증

비교 기준은 `65f4039b159d20d40ea30e9302c62b0fb2fc2d4e`, Native·fresh WASM 생산 소스는 `fd8dc5b89eddc1ad7eaafa24db6b3b297d4ad2c0`다. 최소 글꼴 환경에서 코드 검증 HEAD `bc9ed7d4471546b01753548d95acfe36259f8c8a`의 전체 회귀 14,806건과 Native Skia 검사를 통과했다. 두 SHA 사이 변경은 테스트 전용 초기값이다. [통합 검증 기록](../assets/integration_20261208_seo_planet_mars_arc/README.md)

## 최종 전쪽 Visual Sweep

Windows 데스크톱 한컴 2020·2024의 Hancom PDF 인쇄본을 사용했다. 아래 표에는 페이지별 보정 전 raw 실루엣의 두 자리 표시값을 기록했다. [원본·기준 PDF·조건·모든 증적](../assets/integration_20261208_seo_planet_mars_arc/claims/index.json)

| 입력 | 검증 경로 | 쪽수 | 최저 raw | 전쪽 TSV | 같은 쪽 review·overlay |
| --- | --- | ---: | ---: | --- | --- |
| `mogef-2025-work-plan` | Native | 18 | 95.73% | [devel](../assets/integration_20261208_seo_planet_mars_arc/claims/10025/mogef-2025-work-plan/native/png/devel.tsv) · [후보](../assets/integration_20261208_seo_planet_mars_arc/claims/10025/mogef-2025-work-plan/native/png/candidate.tsv) | 9쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10025/mogef-2025-work-plan/native/png/p009/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10025/mogef-2025-work-plan/native/png/p009/overlay.png) · 10쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10025/mogef-2025-work-plan/native/png/p010/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10025/mogef-2025-work-plan/native/png/p010/overlay.png) · 11쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10025/mogef-2025-work-plan/native/png/p011/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10025/mogef-2025-work-plan/native/png/p011/overlay.png) · 15쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10025/mogef-2025-work-plan/native/png/p015/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10025/mogef-2025-work-plan/native/png/p015/overlay.png) |
| `rda-2025-work-plan-brief` | Native | 6 | 98.85% | [devel](../assets/integration_20261208_seo_planet_mars_arc/claims/10025/rda-2025-work-plan-brief/native/png/devel.tsv) · [후보](../assets/integration_20261208_seo_planet_mars_arc/claims/10025/rda-2025-work-plan-brief/native/png/candidate.tsv) | 1쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10025/rda-2025-work-plan-brief/native/png/p001/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10025/rda-2025-work-plan-brief/native/png/p001/overlay.png) · 4쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10025/rda-2025-work-plan-brief/native/png/p004/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10025/rda-2025-work-plan-brief/native/png/p004/overlay.png) · 5쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10025/rda-2025-work-plan-brief/native/png/p005/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10025/rda-2025-work-plan-brief/native/png/p005/overlay.png) |
| `mogef-2025-work-plan` | fresh WASM | 18 | 95.74% | [devel](../assets/integration_20261208_seo_planet_mars_arc/claims/10025/mogef-2025-work-plan/wasm/png/devel.tsv) · [후보](../assets/integration_20261208_seo_planet_mars_arc/claims/10025/mogef-2025-work-plan/wasm/png/candidate.tsv) | 9쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10025/mogef-2025-work-plan/wasm/png/p009/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10025/mogef-2025-work-plan/wasm/png/p009/overlay.png) · 10쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10025/mogef-2025-work-plan/wasm/png/p010/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10025/mogef-2025-work-plan/wasm/png/p010/overlay.png) · 11쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10025/mogef-2025-work-plan/wasm/png/p011/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10025/mogef-2025-work-plan/wasm/png/p011/overlay.png) · 15쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10025/mogef-2025-work-plan/wasm/png/p015/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10025/mogef-2025-work-plan/wasm/png/p015/overlay.png) |
| `rda-2025-work-plan-brief` | fresh WASM | 6 | 98.87% | [devel](../assets/integration_20261208_seo_planet_mars_arc/claims/10025/rda-2025-work-plan-brief/wasm/png/devel.tsv) · [후보](../assets/integration_20261208_seo_planet_mars_arc/claims/10025/rda-2025-work-plan-brief/wasm/png/candidate.tsv) | 1쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10025/rda-2025-work-plan-brief/wasm/png/p001/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10025/rda-2025-work-plan-brief/wasm/png/p001/overlay.png) · 4쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10025/rda-2025-work-plan-brief/wasm/png/p004/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10025/rda-2025-work-plan-brief/wasm/png/p004/overlay.png) · 5쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10025/rda-2025-work-plan-brief/wasm/png/p005/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10025/rda-2025-work-plan-brief/wasm/png/p005/overlay.png) |

### 원 PR head 동일 조건 비교

| 입력·출력 | 쪽수 | 원 제출표 대비 후보 하락 | 같은 Mac의 원 head 대비 후보 하락 |
| --- | ---: | ---: | ---: |
| `mogef-2025-work-plan · native · png` | 18 | 0 | 0 |
| `mogef-2025-work-plan · wasm · png` | 18 | 4 | 0 |
| `rda-2025-work-plan-brief · native · png` | 6 | 2 | 0 |
| `rda-2025-work-plan-brief · wasm · png` | 6 | 2 | 0 |

[원 head·전쪽 비교·조건](../assets/integration_20261208_seo_planet_mars_arc/claims/original-source-comparison.json)

## Merge 후 contributor PR comment 계획

원 head e1683d29854458dcb64b9448787805160337fb40의 변경을 확인하고 통합 PR #10082의 병합 SHA와 [정확한 코드 후보의 CI](../assets/integration_20261208_seo_planet_mars_arc/code-ci.json)를 연결한다.

같은 쪽의 raw PNG·한컴 PDF PNG·review·overlay를 본문에서 보이게 첨부한다.

- Native 10쪽 raw 95.73% · [raw](../assets/integration_20261208_seo_planet_mars_arc/claims/10025/mogef-2025-work-plan/native/png/p010/raw.png) · [한컴 PDF PNG](../assets/integration_20261208_seo_planet_mars_arc/claims/10025/mogef-2025-work-plan/native/png/p010/pdf.png) · [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10025/mogef-2025-work-plan/native/png/p010/review.png) · [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10025/mogef-2025-work-plan/native/png/p010/overlay.png)
- fresh WASM 10쪽 raw 95.74% · [raw](../assets/integration_20261208_seo_planet_mars_arc/claims/10025/mogef-2025-work-plan/wasm/png/p010/raw.png) · [한컴 PDF PNG](../assets/integration_20261208_seo_planet_mars_arc/claims/10025/mogef-2025-work-plan/wasm/png/p010/pdf.png) · [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10025/mogef-2025-work-plan/wasm/png/p010/review.png) · [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10025/mogef-2025-work-plan/wasm/png/p010/overlay.png)
