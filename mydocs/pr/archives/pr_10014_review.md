# PR #10014 검토 — perf(skia): 화면 밖의 단순 이미지를 고정 타일 재생에서 생략

## 최종 판정

**승인 — 원 PR의 변경 동작을 통합 후보에서 확인했다.**

| 항목 | 값 |
| --- | --- |
| 원 PR | [#10014](https://github.com/edwardkim/rhwp/pull/10014) · seo-rii |
| 원 head | `83ac8c57ea28a7a4b7a581c781f76510a8b02122` |
| 비교 기준 | `65f4039b159d20d40ea30e9302c62b0fb2fc2d4e` |
| 체리픽 | `15ad7780168377dc01704d9eb70a7f75ba728682` |
| 1차 Native·WASM | `572317d6c8fe7f6816b0f8efccec7e3e7a90c35b` |

## 변경과 검증

화면 밖 단순 이미지 건너뛰기의 영역을 고정 타일에 적용한다. 구형·신형 한컴 인쇄 대조군에서 같은 페이지의 이미지 경계를 확인했다. Native Skia의 타일 적중·경계 검사는 보정 후 공통 검증에 포함한다.

## 최종 공통 검증

비교 기준은 `65f4039b159d20d40ea30e9302c62b0fb2fc2d4e`, Native·fresh WASM 생산 소스는 `fd8dc5b89eddc1ad7eaafa24db6b3b297d4ad2c0`다. 최소 글꼴 환경에서 코드 검증 HEAD `bc9ed7d4471546b01753548d95acfe36259f8c8a`의 전체 회귀 14,806건과 Native Skia 검사를 통과했다. 두 SHA 사이 변경은 테스트 전용 초기값이다. [통합 검증 기록](../assets/integration_20261208_seo_planet_mars_arc/README.md)

## 최종 전쪽 Visual Sweep

Windows 데스크톱 한컴 2020·2024의 Hancom PDF 인쇄본을 사용했다. 아래 표에는 페이지별 보정 전 raw 실루엣의 두 자리 표시값을 기록했다. [원본·기준 PDF·조건·모든 증적](../assets/integration_20261208_seo_planet_mars_arc/claims/index.json)

| 입력 | 검증 경로 | 쪽수 | 최저 raw | 전쪽 TSV | 같은 쪽 review·overlay |
| --- | --- | ---: | ---: | --- | --- |
| `raster-controls` | Native | 1 | 100.00% | [devel](../assets/integration_20261208_seo_planet_mars_arc/claims/10014/raster-controls/native/png/devel.tsv) · [후보](../assets/integration_20261208_seo_planet_mars_arc/claims/10014/raster-controls/native/png/candidate.tsv) | 1쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10014/raster-controls/native/png/p001/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10014/raster-controls/native/png/p001/overlay.png) |
| `raster-controls-2020` | Native | 1 | 100.00% | [devel](../assets/integration_20261208_seo_planet_mars_arc/claims/10014/raster-controls-2020/native/png/devel.tsv) · [후보](../assets/integration_20261208_seo_planet_mars_arc/claims/10014/raster-controls-2020/native/png/candidate.tsv) | 1쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10014/raster-controls-2020/native/png/p001/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10014/raster-controls-2020/native/png/p001/overlay.png) |
| `raster-controls` | fresh WASM | 1 | 100.00% | [devel](../assets/integration_20261208_seo_planet_mars_arc/claims/10014/raster-controls/wasm/png/devel.tsv) · [후보](../assets/integration_20261208_seo_planet_mars_arc/claims/10014/raster-controls/wasm/png/candidate.tsv) | 1쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10014/raster-controls/wasm/png/p001/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10014/raster-controls/wasm/png/p001/overlay.png) |
| `raster-controls-2020` | fresh WASM | 1 | 100.00% | [devel](../assets/integration_20261208_seo_planet_mars_arc/claims/10014/raster-controls-2020/wasm/png/devel.tsv) · [후보](../assets/integration_20261208_seo_planet_mars_arc/claims/10014/raster-controls-2020/wasm/png/candidate.tsv) | 1쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10014/raster-controls-2020/wasm/png/p001/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10014/raster-controls-2020/wasm/png/p001/overlay.png) |

## Merge 후 contributor PR comment 계획

원 head 83ac8c57ea28a7a4b7a581c781f76510a8b02122의 변경을 확인하고 통합 PR #10082의 병합 SHA와 [정확한 코드 후보의 CI](../assets/integration_20261208_seo_planet_mars_arc/code-ci.json)를 연결한다.

같은 쪽의 raw PNG·한컴 PDF PNG·review·overlay를 본문에서 보이게 첨부한다.

- Native 1쪽 raw 100.00% · [raw](../assets/integration_20261208_seo_planet_mars_arc/claims/10014/raster-controls-2020/native/png/p001/raw.png) · [한컴 PDF PNG](../assets/integration_20261208_seo_planet_mars_arc/claims/10014/raster-controls-2020/native/png/p001/pdf.png) · [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10014/raster-controls-2020/native/png/p001/review.png) · [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10014/raster-controls-2020/native/png/p001/overlay.png)
- fresh WASM 1쪽 raw 100.00% · [raw](../assets/integration_20261208_seo_planet_mars_arc/claims/10014/raster-controls-2020/wasm/png/p001/raw.png) · [한컴 PDF PNG](../assets/integration_20261208_seo_planet_mars_arc/claims/10014/raster-controls-2020/wasm/png/p001/pdf.png) · [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10014/raster-controls-2020/wasm/png/p001/review.png) · [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10014/raster-controls-2020/wasm/png/p001/overlay.png)
