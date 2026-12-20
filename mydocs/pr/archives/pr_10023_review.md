# PR #10023 검토 — feat(render): 90° 원뿔형 채우기를 한컴 인쇄와 맞춤

## 최종 판정

**승인 — 원 PR의 변경 동작을 통합 후보에서 확인했다.**

| 항목 | 값 |
| --- | --- |
| 원 PR | [#10023](https://github.com/edwardkim/rhwp/pull/10023) · seo-rii |
| 원 head | `ec0dd9424d7b3058813355258704345c3fd7c352` |
| 비교 기준 | `65f4039b159d20d40ea30e9302c62b0fb2fc2d4e` |
| 체리픽 | `1ef82993725b4af06f6d22c125f2bb7b9ea5584f` |
| 1차 Native·WASM | `572317d6c8fe7f6816b0f8efccec7e3e7a90c35b` |

## 변경과 검증

90° 원뿔형 채우기를 한컴 인쇄의 중심과 각도에서 확인했다. 0° 대조군과 90° 6쪽을 별도 비교했다. 실제 Chromium의 Studio Canvas2D와 CanvasKit에서 90°의 최저 raw 99.95%를 확인했다. 경계에서 떨어진 48개 색상 표본의 Direct PDF·Canvas2D·CanvasKit 채널 차이는 모두 0이었다.


실제 브라우저 Canvas2D·CanvasKit과 Native Direct PDF에서 두 회전 입력의 전 6쪽을
대조했다. 그림 내부의 고정 색 위치를 같은 배율에서 확인했다.
[세 출력 경로의 TSV·raw·색상 증거](../assets/integration_20261208_seo_planet_mars_arc/claims/10023/actual-backends.json)

## 최종 공통 검증

비교 기준은 `65f4039b159d20d40ea30e9302c62b0fb2fc2d4e`, Native·fresh WASM 생산 소스는 `fd8dc5b89eddc1ad7eaafa24db6b3b297d4ad2c0`다. 최소 글꼴 환경에서 코드 검증 HEAD `bc9ed7d4471546b01753548d95acfe36259f8c8a`의 전체 회귀 14,806건과 Native Skia 검사를 통과했다. 두 SHA 사이 변경은 테스트 전용 초기값이다. [통합 검증 기록](../assets/integration_20261208_seo_planet_mars_arc/README.md)

## 최종 전쪽 Visual Sweep

Windows 데스크톱 한컴 2020·2024의 Hancom PDF 인쇄본을 사용했다. 아래 표에는 페이지별 보정 전 raw 실루엣의 두 자리 표시값을 기록했다. [원본·기준 PDF·조건·모든 증적](../assets/integration_20261208_seo_planet_mars_arc/claims/index.json)

| 입력 | 검증 경로 | 쪽수 | 최저 raw | 전쪽 TSV | 같은 쪽 review·overlay |
| --- | --- | ---: | ---: | --- | --- |
| `conical-90` | Native | 6 | 99.95% | [devel](../assets/integration_20261208_seo_planet_mars_arc/claims/10023/conical-90/native/png/devel.tsv) · [후보](../assets/integration_20261208_seo_planet_mars_arc/claims/10023/conical-90/native/png/candidate.tsv) | 1쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10023/conical-90/native/png/p001/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10023/conical-90/native/png/p001/overlay.png) · 6쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10023/conical-90/native/png/p006/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10023/conical-90/native/png/p006/overlay.png) |
| `conical-0` | Native | 6 | 99.98% | [devel](../assets/integration_20261208_seo_planet_mars_arc/claims/10023/conical-0/native/png/devel.tsv) · [후보](../assets/integration_20261208_seo_planet_mars_arc/claims/10023/conical-0/native/png/candidate.tsv) | 1쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10023/conical-0/native/png/p001/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10023/conical-0/native/png/p001/overlay.png) · 6쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10023/conical-0/native/png/p006/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10023/conical-0/native/png/p006/overlay.png) |
| `conical-90` | fresh WASM | 6 | 99.95% | [devel](../assets/integration_20261208_seo_planet_mars_arc/claims/10023/conical-90/wasm/png/devel.tsv) · [후보](../assets/integration_20261208_seo_planet_mars_arc/claims/10023/conical-90/wasm/png/candidate.tsv) | 1쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10023/conical-90/wasm/png/p001/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10023/conical-90/wasm/png/p001/overlay.png) · 6쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10023/conical-90/wasm/png/p006/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10023/conical-90/wasm/png/p006/overlay.png) |
| `conical-0` | fresh WASM | 6 | 99.98% | [devel](../assets/integration_20261208_seo_planet_mars_arc/claims/10023/conical-0/wasm/png/devel.tsv) · [후보](../assets/integration_20261208_seo_planet_mars_arc/claims/10023/conical-0/wasm/png/candidate.tsv) | 1쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10023/conical-0/wasm/png/p001/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10023/conical-0/wasm/png/p001/overlay.png) · 6쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10023/conical-0/wasm/png/p006/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10023/conical-0/wasm/png/p006/overlay.png) |

## Merge 후 contributor PR comment 계획

원 head ec0dd9424d7b3058813355258704345c3fd7c352의 변경을 확인하고 통합 PR #10082의 병합 SHA와 [정확한 코드 후보의 CI](../assets/integration_20261208_seo_planet_mars_arc/code-ci.json)를 연결한다.

같은 쪽의 raw PNG·한컴 PDF PNG·review·overlay를 본문에서 보이게 첨부한다.

- Native 6쪽 raw 99.99% · [raw](../assets/integration_20261208_seo_planet_mars_arc/claims/10023/conical-90/native/png/p006/raw.png) · [한컴 PDF PNG](../assets/integration_20261208_seo_planet_mars_arc/claims/10023/conical-90/native/png/p006/pdf.png) · [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10023/conical-90/native/png/p006/review.png) · [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10023/conical-90/native/png/p006/overlay.png)
- fresh WASM 6쪽 raw 99.99% · [raw](../assets/integration_20261208_seo_planet_mars_arc/claims/10023/conical-90/wasm/png/p006/raw.png) · [한컴 PDF PNG](../assets/integration_20261208_seo_planet_mars_arc/claims/10023/conical-90/wasm/png/p006/pdf.png) · [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10023/conical-90/wasm/png/p006/review.png) · [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10023/conical-90/wasm/png/p006/overlay.png)
