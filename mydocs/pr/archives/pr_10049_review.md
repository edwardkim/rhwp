# PR #10049 검토 — 그림 자르기의 기준 범위와 저장 끝점

## 최종 판정

**승인 — 원 PR의 변경 동작을 통합 후보에서 확인했다.**

| 항목 | 값 |
| --- | --- |
| 원 PR | [#10049](https://github.com/edwardkim/rhwp/pull/10049) · ArcSolver |
| 원 head | `ba815fd561585c190d072d65446b5d360acacc0a` |
| 비교 기준 | `65f4039b159d20d40ea30e9302c62b0fb2fc2d4e` |
| 체리픽 | `b00361077ea622d3a71fa0c1b55d8fc529266adf`, `a1199af250e10cc20a3a6d344284b9992910debd`, `a5f43eb43ba1ac51555fdd344997f81d8945968b` |
| 초기 전체 회귀 | `5d04e17e991756d2cd894ba034879583f3006570` |
| 초기 Native·WASM 산출 | `572317d6c8fe7f6816b0f8efccec7e3e7a90c35b` |

## 변경과 검증

그림을 그릴 때 쓰는 `imgDim`을 자르기 속성에도 적용한다. 이미지 범위가 비어 있으면 기존 개체 범위를 사용한다.
차를 64비트로 계산해 이미지 범위가 큰 경우에도 표현 가능한 크기를 보존한다.

`issue_10047_picture_crop_extent` 8건을 통과했다. 한 변만 변경할 때 나머지 변,
원래 사각형 읽기·쓰기, 큰 이미지 크기, 숨겨진 그림과 범위가 없는 구형 그림을 확인했다.
독립 WASM 편집에서도 HWP·HWPX 저장과 다시 열기를 반복해 자르기 네 변을 대조했다.
미편집 `pic2.hwp`를 서로 다른 한컴 2024 기준 PDF 두 개와 대조한다. 파일명이 `pic2-2022.pdf`인 기준의
실제 Creator는 Hwp 2024 13.0.0.3457이며 Producer는 Hancom PDF다.

## 최종 공통 검증

비교 기준은 `65f4039b159d20d40ea30e9302c62b0fb2fc2d4e`, Native·fresh WASM 생산 소스는 `fd8dc5b89eddc1ad7eaafa24db6b3b297d4ad2c0`다. 최소 글꼴 환경에서 코드 검증 HEAD `bc9ed7d4471546b01753548d95acfe36259f8c8a`의 전체 회귀 14,806건과 Native Skia 검사를 통과했다. 두 SHA 사이 변경은 테스트 전용 초기값이다. [통합 검증 기록](../assets/integration_20261208_seo_planet_mars_arc/README.md)

## 최종 전쪽 Visual Sweep

Windows 데스크톱 한컴 2020·2024의 Hancom PDF 인쇄본을 사용했다. 아래 표에는 페이지별 보정 전 raw 실루엣의 두 자리 표시값을 기록했다. [원본·기준 PDF·조건·모든 증적](../assets/integration_20261208_seo_planet_mars_arc/claims/index.json)

| 입력 | 검증 경로 | 쪽수 | 최저 raw | 전쪽 TSV | 같은 쪽 review·overlay |
| --- | --- | ---: | ---: | --- | --- |
| `pic2-2022` | Native | 2 | 100.00% | [devel](../assets/integration_20261208_seo_planet_mars_arc/claims/10049/pic2-2022/native/png/devel.tsv) · [후보](../assets/integration_20261208_seo_planet_mars_arc/claims/10049/pic2-2022/native/png/candidate.tsv) | 1쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10049/pic2-2022/native/png/p001/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10049/pic2-2022/native/png/p001/overlay.png) · 2쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10049/pic2-2022/native/png/p002/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10049/pic2-2022/native/png/p002/overlay.png) |
| `pic2-hwp-2024` | Native | 2 | 100.00% | [devel](../assets/integration_20261208_seo_planet_mars_arc/claims/10049/pic2-hwp-2024/native/png/devel.tsv) · [후보](../assets/integration_20261208_seo_planet_mars_arc/claims/10049/pic2-hwp-2024/native/png/candidate.tsv) | 1쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10049/pic2-hwp-2024/native/png/p001/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10049/pic2-hwp-2024/native/png/p001/overlay.png) · 2쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10049/pic2-hwp-2024/native/png/p002/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10049/pic2-hwp-2024/native/png/p002/overlay.png) |
| `pic2-2022` | fresh WASM | 2 | 100.00% | [devel](../assets/integration_20261208_seo_planet_mars_arc/claims/10049/pic2-2022/wasm/png/devel.tsv) · [후보](../assets/integration_20261208_seo_planet_mars_arc/claims/10049/pic2-2022/wasm/png/candidate.tsv) | 1쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10049/pic2-2022/wasm/png/p001/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10049/pic2-2022/wasm/png/p001/overlay.png) · 2쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10049/pic2-2022/wasm/png/p002/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10049/pic2-2022/wasm/png/p002/overlay.png) |
| `pic2-hwp-2024` | fresh WASM | 2 | 100.00% | [devel](../assets/integration_20261208_seo_planet_mars_arc/claims/10049/pic2-hwp-2024/wasm/png/devel.tsv) · [후보](../assets/integration_20261208_seo_planet_mars_arc/claims/10049/pic2-hwp-2024/wasm/png/candidate.tsv) | 1쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10049/pic2-hwp-2024/wasm/png/p001/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10049/pic2-hwp-2024/wasm/png/p001/overlay.png) · 2쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10049/pic2-hwp-2024/wasm/png/p002/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10049/pic2-hwp-2024/wasm/png/p002/overlay.png) |

## Merge 후 contributor PR comment 계획

원 head ba815fd561585c190d072d65446b5d360acacc0a의 변경을 확인하고 통합 PR #10082의 병합 SHA와 [정확한 코드 후보의 CI](../assets/integration_20261208_seo_planet_mars_arc/code-ci.json)를 연결한다.

같은 쪽의 raw PNG·한컴 PDF PNG·review·overlay를 본문에서 보이게 첨부한다.

- Native 1쪽 raw 100.00% · [raw](../assets/integration_20261208_seo_planet_mars_arc/claims/10049/pic2-hwp-2024/native/png/p001/raw.png) · [한컴 PDF PNG](../assets/integration_20261208_seo_planet_mars_arc/claims/10049/pic2-hwp-2024/native/png/p001/pdf.png) · [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10049/pic2-hwp-2024/native/png/p001/review.png) · [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10049/pic2-hwp-2024/native/png/p001/overlay.png)
- fresh WASM 1쪽 raw 100.00% · [raw](../assets/integration_20261208_seo_planet_mars_arc/claims/10049/pic2-hwp-2024/wasm/png/p001/raw.png) · [한컴 PDF PNG](../assets/integration_20261208_seo_planet_mars_arc/claims/10049/pic2-hwp-2024/wasm/png/p001/pdf.png) · [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10049/pic2-hwp-2024/wasm/png/p001/review.png) · [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10049/pic2-hwp-2024/wasm/png/p001/overlay.png)
