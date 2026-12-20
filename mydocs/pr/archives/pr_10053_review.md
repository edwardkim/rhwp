# PR #10053 검토 — 농촌진흥청 업무계획 표의 행과 그림 배치 보정

## 최종 판정

**승인 — 원 PR의 변경 동작을 통합 후보에서 확인했다.**

| 항목 | 값 |
| --- | --- |
| 원 PR | [#10053](https://github.com/edwardkim/rhwp/pull/10053) · seo-rii |
| 원 head | `8a10a7475e05a58c4a30b5a77d84ac575ae5d4b2` |
| 비교 기준 | `65f4039b159d20d40ea30e9302c62b0fb2fc2d4e` |
| 체리픽 | `7b5825d4bccd5bd86fec22f94e445e331d8b7d29`, `dbc10575c76f2fecf0da1e0dda0ab9b0cd9ef35f`, `7989e289c94248c193e3a6e878137f9eb1000229`, `13caed364216181265e8e8a855f81765c3fa9a9f`, `ef43b25976c4aa999779b4e4ca681da7c4b44885` |
| 1차 Native·WASM | `572317d6c8fe7f6816b0f8efccec7e3e7a90c35b` |

## 변경과 검증

농촌진흥청 업무계획 21쪽의 인라인 표에 적용되는 저장 행 경계와 마지막 줄의 숫자·트랙터 이미지 위치를 확인했다. Mac에서 중복 글꼴 공급을 정리한 같은 폰트 계획으로 fresh WASM 21쪽을 완료했다. 1차 후보의 원 PR 제출표 대비 하락은 Native·WASM 모두 0쪽이다.

1차 최소 글꼴 전체 회귀에서 이 PR의 명시 회귀 1건이 통과했다.

## 최종 공통 검증

비교 기준은 `65f4039b159d20d40ea30e9302c62b0fb2fc2d4e`, Native·fresh WASM 생산 소스는 `fd8dc5b89eddc1ad7eaafa24db6b3b297d4ad2c0`다. 최소 글꼴 환경에서 코드 검증 HEAD `bc9ed7d4471546b01753548d95acfe36259f8c8a`의 전체 회귀 14,806건과 Native Skia 검사를 통과했다. 두 SHA 사이 변경은 테스트 전용 초기값이다. [통합 검증 기록](../assets/integration_20261208_seo_planet_mars_arc/README.md)

## 최종 전쪽 Visual Sweep

Windows 데스크톱 한컴 2020·2024의 Hancom PDF 인쇄본을 사용했다. 아래 표에는 페이지별 보정 전 raw 실루엣의 두 자리 표시값을 기록했다. [원본·기준 PDF·조건·모든 증적](../assets/integration_20261208_seo_planet_mars_arc/claims/index.json)

| 입력 | 검증 경로 | 쪽수 | 최저 raw | 전쪽 TSV | 같은 쪽 review·overlay |
| --- | --- | ---: | ---: | --- | --- |
| `rda-2025-work-plan` | Native | 21 | 99.20% | [devel](../assets/integration_20261208_seo_planet_mars_arc/claims/10053/rda-2025-work-plan/native/png/devel.tsv) · [후보](../assets/integration_20261208_seo_planet_mars_arc/claims/10053/rda-2025-work-plan/native/png/candidate.tsv) | 21쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10053/rda-2025-work-plan/native/png/p021/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10053/rda-2025-work-plan/native/png/p021/overlay.png) |
| `rda-2025-work-plan` | fresh WASM | 21 | 99.21% | [devel](../assets/integration_20261208_seo_planet_mars_arc/claims/10053/rda-2025-work-plan/wasm/png/devel.tsv) · [후보](../assets/integration_20261208_seo_planet_mars_arc/claims/10053/rda-2025-work-plan/wasm/png/candidate.tsv) | 21쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10053/rda-2025-work-plan/wasm/png/p021/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10053/rda-2025-work-plan/wasm/png/p021/overlay.png) |

## Merge 후 contributor PR comment 계획

원 head 8a10a7475e05a58c4a30b5a77d84ac575ae5d4b2의 변경을 확인하고 통합 PR #10082의 병합 SHA와 [정확한 코드 후보의 CI](../assets/integration_20261208_seo_planet_mars_arc/code-ci.json)를 연결한다.

같은 쪽의 raw PNG·한컴 PDF PNG·review·overlay를 본문에서 보이게 첨부한다.

- Native 21쪽 raw 99.49% · [raw](../assets/integration_20261208_seo_planet_mars_arc/claims/10053/rda-2025-work-plan/native/png/p021/raw.png) · [한컴 PDF PNG](../assets/integration_20261208_seo_planet_mars_arc/claims/10053/rda-2025-work-plan/native/png/p021/pdf.png) · [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10053/rda-2025-work-plan/native/png/p021/review.png) · [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10053/rda-2025-work-plan/native/png/p021/overlay.png)
- fresh WASM 21쪽 raw 99.46% · [raw](../assets/integration_20261208_seo_planet_mars_arc/claims/10053/rda-2025-work-plan/wasm/png/p021/raw.png) · [한컴 PDF PNG](../assets/integration_20261208_seo_planet_mars_arc/claims/10053/rda-2025-work-plan/wasm/png/p021/pdf.png) · [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10053/rda-2025-work-plan/wasm/png/p021/review.png) · [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10053/rda-2025-work-plan/wasm/png/p021/overlay.png)
