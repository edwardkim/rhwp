# PR #10048 검토 — 그림 전용 표 셀의 세로 정렬 보정

## 최종 판정

**승인 — 원 PR의 변경 동작을 통합 후보에서 확인했다.**

| 항목 | 값 |
| --- | --- |
| 원 PR | [#10048](https://github.com/edwardkim/rhwp/pull/10048) · seo-rii |
| 원 head | `bdcbc77f55881f4bc66bb305ae2c8aa5cd1690da` |
| 비교 기준 | `65f4039b159d20d40ea30e9302c62b0fb2fc2d4e` |
| 체리픽 | `534ad81dd148fe494617c6f88a13a9712e75a149`, `abc848f1dedcb7db628127a8401569e1e05a59d8`, `a9650148c45940ebc08c3a5ed6895edf61e9d48c` |
| 1차 Native·WASM | `572317d6c8fe7f6816b0f8efccec7e3e7a90c35b` |

## 변경과 검증

행정안전부 업무계획의 그림 전용 셀에서 세로 정렬과 셀 높이 경계를 확인했다. 16쪽 전쪽을 비교했고 원 표보다 낮은 2쪽을 Native·WASM 모두 재측정한다.

1차 최소 글꼴 전체 회귀에서 이 PR의 명시 회귀 1건이 통과했다.

## 최종 공통 검증

비교 기준은 `65f4039b159d20d40ea30e9302c62b0fb2fc2d4e`, Native·fresh WASM 생산 소스는 `fd8dc5b89eddc1ad7eaafa24db6b3b297d4ad2c0`다. 최소 글꼴 환경에서 코드 검증 HEAD `bc9ed7d4471546b01753548d95acfe36259f8c8a`의 전체 회귀 14,806건과 Native Skia 검사를 통과했다. 두 SHA 사이 변경은 테스트 전용 초기값이다. [통합 검증 기록](../assets/integration_20261208_seo_planet_mars_arc/README.md)

## 최종 전쪽 Visual Sweep

Windows 데스크톱 한컴 2020·2024의 Hancom PDF 인쇄본을 사용했다. 아래 표에는 페이지별 보정 전 raw 실루엣의 두 자리 표시값을 기록했다. [원본·기준 PDF·조건·모든 증적](../assets/integration_20261208_seo_planet_mars_arc/claims/index.json)

| 입력 | 검증 경로 | 쪽수 | 최저 raw | 전쪽 TSV | 같은 쪽 review·overlay |
| --- | --- | ---: | ---: | --- | --- |
| `mois-2025-work-plan` | Native | 16 | 99.33% | [devel](../assets/integration_20261208_seo_planet_mars_arc/claims/10048/mois-2025-work-plan/native/png/devel.tsv) · [후보](../assets/integration_20261208_seo_planet_mars_arc/claims/10048/mois-2025-work-plan/native/png/candidate.tsv) | 2쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10048/mois-2025-work-plan/native/png/p002/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10048/mois-2025-work-plan/native/png/p002/overlay.png) |
| `mois-2025-work-plan` | fresh WASM | 16 | 99.36% | [devel](../assets/integration_20261208_seo_planet_mars_arc/claims/10048/mois-2025-work-plan/wasm/png/devel.tsv) · [후보](../assets/integration_20261208_seo_planet_mars_arc/claims/10048/mois-2025-work-plan/wasm/png/candidate.tsv) | 2쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10048/mois-2025-work-plan/wasm/png/p002/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10048/mois-2025-work-plan/wasm/png/p002/overlay.png) |

### 원 PR head 동일 조건 비교

| 입력·출력 | 쪽수 | 원 제출표 대비 후보 하락 | 같은 Mac의 원 head 대비 후보 하락 |
| --- | ---: | ---: | ---: |
| `mois-2025-work-plan · native · png` | 16 | 1 | 0 |
| `mois-2025-work-plan · wasm · png` | 16 | 1 | 0 |

[원 head·전쪽 비교·조건](../assets/integration_20261208_seo_planet_mars_arc/claims/original-source-comparison.json)

## Merge 후 contributor PR comment 계획

원 head bdcbc77f55881f4bc66bb305ae2c8aa5cd1690da의 변경을 확인하고 통합 PR #10082의 병합 SHA와 [정확한 코드 후보의 CI](../assets/integration_20261208_seo_planet_mars_arc/code-ci.json)를 연결한다.

같은 쪽의 raw PNG·한컴 PDF PNG·review·overlay를 본문에서 보이게 첨부한다.

- Native 2쪽 raw 99.96% · [raw](../assets/integration_20261208_seo_planet_mars_arc/claims/10048/mois-2025-work-plan/native/png/p002/raw.png) · [한컴 PDF PNG](../assets/integration_20261208_seo_planet_mars_arc/claims/10048/mois-2025-work-plan/native/png/p002/pdf.png) · [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10048/mois-2025-work-plan/native/png/p002/review.png) · [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10048/mois-2025-work-plan/native/png/p002/overlay.png)
- fresh WASM 2쪽 raw 99.96% · [raw](../assets/integration_20261208_seo_planet_mars_arc/claims/10048/mois-2025-work-plan/wasm/png/p002/raw.png) · [한컴 PDF PNG](../assets/integration_20261208_seo_planet_mars_arc/claims/10048/mois-2025-work-plan/wasm/png/p002/pdf.png) · [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10048/mois-2025-work-plan/wasm/png/p002/review.png) · [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10048/mois-2025-work-plan/wasm/png/p002/overlay.png)
