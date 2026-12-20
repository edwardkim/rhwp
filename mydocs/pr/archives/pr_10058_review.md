# PR #10058 검토 — fix(numbering): 개체 캡션의 번호 문단도 본문 번호 문단과 한 계수기로 센다 (#10045)

## 최종 판정

**승인 — 원 PR의 변경 동작을 통합 후보에서 확인했다.**

| 항목 | 값 |
| --- | --- |
| 원 PR | [#10058](https://github.com/edwardkim/rhwp/pull/10058) · planet6897 |
| 원 head | `fe03226b32b59287cd15f96e63c2610991f8cf03` |
| 비교 기준 | `65f4039b159d20d40ea30e9302c62b0fb2fc2d4e` |
| 체리픽 | `3b823d75dcb0b7e2cf0d4500624cda5330295f09`, `c31d51211b5acfac161cd91e90d59d192277b773` |
| 1차 Native·WASM | `572317d6c8fe7f6816b0f8efccec7e3e7a90c35b` |

## 변경과 검증

본문 번호 문단과 개체 캡션에서 같은 계수기를 사용해 번호가 연속되는지 확인했다. 한컴 인쇄 기준 전 3쪽을 Native와 fresh WASM으로 대조했다.

1차 최소 글꼴 전체 회귀에서 이 PR의 명시 회귀 2건이 통과했다.

## 최종 공통 검증

비교 기준은 `65f4039b159d20d40ea30e9302c62b0fb2fc2d4e`, Native·fresh WASM 생산 소스는 `fd8dc5b89eddc1ad7eaafa24db6b3b297d4ad2c0`다. 최소 글꼴 환경에서 코드 검증 HEAD `bc9ed7d4471546b01753548d95acfe36259f8c8a`의 전체 회귀 14,806건과 Native Skia 검사를 통과했다. 두 SHA 사이 변경은 테스트 전용 초기값이다. [통합 검증 기록](../assets/integration_20261208_seo_planet_mars_arc/README.md)

## 최종 전쪽 Visual Sweep

Windows 데스크톱 한컴 2020·2024의 Hancom PDF 인쇄본을 사용했다. 아래 표에는 페이지별 보정 전 raw 실루엣의 두 자리 표시값을 기록했다. [원본·기준 PDF·조건·모든 증적](../assets/integration_20261208_seo_planet_mars_arc/claims/index.json)

| 입력 | 검증 경로 | 쪽수 | 최저 raw | 전쪽 TSV | 같은 쪽 review·overlay |
| --- | --- | ---: | ---: | --- | --- |
| `caption_numbering` | Native | 3 | 100.00% | [devel](../assets/integration_20261208_seo_planet_mars_arc/claims/10058/caption_numbering/native/png/devel.tsv) · [후보](../assets/integration_20261208_seo_planet_mars_arc/claims/10058/caption_numbering/native/png/candidate.tsv) | 1쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10058/caption_numbering/native/png/p001/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10058/caption_numbering/native/png/p001/overlay.png) · 2쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10058/caption_numbering/native/png/p002/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10058/caption_numbering/native/png/p002/overlay.png) |
| `caption_numbering` | fresh WASM | 3 | 100.00% | [devel](../assets/integration_20261208_seo_planet_mars_arc/claims/10058/caption_numbering/wasm/png/devel.tsv) · [후보](../assets/integration_20261208_seo_planet_mars_arc/claims/10058/caption_numbering/wasm/png/candidate.tsv) | 1쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10058/caption_numbering/wasm/png/p001/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10058/caption_numbering/wasm/png/p001/overlay.png) · 2쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10058/caption_numbering/wasm/png/p002/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10058/caption_numbering/wasm/png/p002/overlay.png) |

## Merge 후 contributor PR comment 계획

원 head fe03226b32b59287cd15f96e63c2610991f8cf03의 변경을 확인하고 통합 PR #10082의 병합 SHA와 [정확한 코드 후보의 CI](../assets/integration_20261208_seo_planet_mars_arc/code-ci.json)를 연결한다.

같은 쪽의 raw PNG·한컴 PDF PNG·review·overlay를 본문에서 보이게 첨부한다.

- Native 2쪽 raw 100.00% · [raw](../assets/integration_20261208_seo_planet_mars_arc/claims/10058/caption_numbering/native/png/p002/raw.png) · [한컴 PDF PNG](../assets/integration_20261208_seo_planet_mars_arc/claims/10058/caption_numbering/native/png/p002/pdf.png) · [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10058/caption_numbering/native/png/p002/review.png) · [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10058/caption_numbering/native/png/p002/overlay.png)
- fresh WASM 2쪽 raw 100.00% · [raw](../assets/integration_20261208_seo_planet_mars_arc/claims/10058/caption_numbering/wasm/png/p002/raw.png) · [한컴 PDF PNG](../assets/integration_20261208_seo_planet_mars_arc/claims/10058/caption_numbering/wasm/png/p002/pdf.png) · [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10058/caption_numbering/wasm/png/p002/review.png) · [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10058/caption_numbering/wasm/png/p002/overlay.png)
