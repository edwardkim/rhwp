# PR #9985 검토 — 인쇄 SVG의 수식 글리프 대체

## 최종 판정

**승인 — 원 PR의 변경 동작을 통합 후보에서 확인했다.**

| 항목 | 값 |
| --- | --- |
| 원 PR | [#9985](https://github.com/edwardkim/rhwp/pull/9985) · seo-rii |
| 원 head | `1b4cb340feef87ed4b8add2beb080d3260accae1` |
| 비교 기준 | `65f4039b159d20d40ea30e9302c62b0fb2fc2d4e` |
| 체리픽 | `04fdd5f138e8a188ffc61bfce88f32e22da43124`, `9d6b4e60c3ca75a1482f939aec76d60b6e4f0f47` |
| 1차 Native·WASM | `572317d6c8fe7f6816b0f8efccec7e3e7a90c35b` |

## 변경과 검증

원 수식 글꼴을 찾을 수 없는 경우 인쇄 SVG에 일반 수학 기호 대체 목록을 기록한다.
HWP와 HWPX에서 수식 기호 열 곳의 좌표를 확인했다. 같은 조건의 devel SVG는
`HyhwpEQ`만 지정했고 후보는 수학 기호 대체 글꼴을 지정했다.

| 입력 | devel SVG raw | 후보 Native SVG raw | 후보 fresh WASM SVG raw |
| --- | --- | --- | --- |
| HWP | 79.78% | 100.00% | 100.00% |
| HWPX | 80.14% | 100.00% | 100.00% |

설치 글꼴이 있는 일반 환경의 Canvas 대조군은 같은 입력에서 100.00%였다.
글꼴 누락 상태의 별도 Canvas 대체 동작은 [#9455](https://github.com/edwardkim/rhwp/issues/9455) 범위다.

## 최종 공통 검증

비교 기준은 `65f4039b159d20d40ea30e9302c62b0fb2fc2d4e`, Native·fresh WASM 생산 소스는 `fd8dc5b89eddc1ad7eaafa24db6b3b297d4ad2c0`다. 최소 글꼴 환경에서 코드 검증 HEAD `bc9ed7d4471546b01753548d95acfe36259f8c8a`의 전체 회귀 14,806건과 Native Skia 검사를 통과했다. 두 SHA 사이 변경은 테스트 전용 초기값이다. [통합 검증 기록](../assets/integration_20261208_seo_planet_mars_arc/README.md)

## 최종 전쪽 Visual Sweep

Windows 데스크톱 한컴 2020·2024의 Hancom PDF 인쇄본을 사용했다. 아래 표에는 페이지별 보정 전 raw 실루엣의 두 자리 표시값을 기록했다. [원본·기준 PDF·조건·모든 증적](../assets/integration_20261208_seo_planet_mars_arc/claims/index.json)

| 입력 | 검증 경로 | 쪽수 | 최저 raw | 전쪽 TSV | 같은 쪽 review·overlay |
| --- | --- | ---: | ---: | --- | --- |
| `equation-print-hwp` | Native svg | 1 | 100.00% | [devel](../assets/integration_20261208_seo_planet_mars_arc/claims/9985/equation-print-hwp/native/svg/devel.tsv) · [후보](../assets/integration_20261208_seo_planet_mars_arc/claims/9985/equation-print-hwp/native/svg/candidate.tsv) | 1쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/9985/equation-print-hwp/native/svg/p001/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/9985/equation-print-hwp/native/svg/p001/overlay.png) |
| `equation-print-hwpx` | Native svg | 1 | 100.00% | [devel](../assets/integration_20261208_seo_planet_mars_arc/claims/9985/equation-print-hwpx/native/svg/devel.tsv) · [후보](../assets/integration_20261208_seo_planet_mars_arc/claims/9985/equation-print-hwpx/native/svg/candidate.tsv) | 1쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/9985/equation-print-hwpx/native/svg/p001/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/9985/equation-print-hwpx/native/svg/p001/overlay.png) |
| `equation-print-hwp` | fresh WASM svg | 1 | 100.00% | [devel](../assets/integration_20261208_seo_planet_mars_arc/claims/9985/equation-print-hwp/wasm/svg/devel.tsv) · [후보](../assets/integration_20261208_seo_planet_mars_arc/claims/9985/equation-print-hwp/wasm/svg/candidate.tsv) | 1쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/9985/equation-print-hwp/wasm/svg/p001/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/9985/equation-print-hwp/wasm/svg/p001/overlay.png) |
| `equation-print-hwp` | fresh WASM canvas-control | 1 | 100.00% | [devel](../assets/integration_20261208_seo_planet_mars_arc/claims/9985/equation-print-hwp/wasm/canvas-control/devel.tsv) · [후보](../assets/integration_20261208_seo_planet_mars_arc/claims/9985/equation-print-hwp/wasm/canvas-control/candidate.tsv) | 1쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/9985/equation-print-hwp/wasm/canvas-control/p001/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/9985/equation-print-hwp/wasm/canvas-control/p001/overlay.png) |
| `equation-print-hwpx` | fresh WASM svg | 1 | 100.00% | [devel](../assets/integration_20261208_seo_planet_mars_arc/claims/9985/equation-print-hwpx/wasm/svg/devel.tsv) · [후보](../assets/integration_20261208_seo_planet_mars_arc/claims/9985/equation-print-hwpx/wasm/svg/candidate.tsv) | 1쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/9985/equation-print-hwpx/wasm/svg/p001/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/9985/equation-print-hwpx/wasm/svg/p001/overlay.png) |
| `equation-print-hwpx` | fresh WASM canvas-control | 1 | 100.00% | [devel](../assets/integration_20261208_seo_planet_mars_arc/claims/9985/equation-print-hwpx/wasm/canvas-control/devel.tsv) · [후보](../assets/integration_20261208_seo_planet_mars_arc/claims/9985/equation-print-hwpx/wasm/canvas-control/candidate.tsv) | 1쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/9985/equation-print-hwpx/wasm/canvas-control/p001/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/9985/equation-print-hwpx/wasm/canvas-control/p001/overlay.png) |

## Merge 후 contributor PR comment 계획

원 head 1b4cb340feef87ed4b8add2beb080d3260accae1의 변경을 확인하고 통합 PR #10082의 병합 SHA와 [정확한 코드 후보의 CI](../assets/integration_20261208_seo_planet_mars_arc/code-ci.json)를 연결한다.

같은 쪽의 raw PNG·한컴 PDF PNG·review·overlay를 본문에서 보이게 첨부한다.

- Native 1쪽 raw 100.00% · [raw](../assets/integration_20261208_seo_planet_mars_arc/claims/9985/equation-print-hwp/native/svg/p001/raw.png) · [한컴 PDF PNG](../assets/integration_20261208_seo_planet_mars_arc/claims/9985/equation-print-hwp/native/svg/p001/pdf.png) · [review](../assets/integration_20261208_seo_planet_mars_arc/claims/9985/equation-print-hwp/native/svg/p001/review.png) · [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/9985/equation-print-hwp/native/svg/p001/overlay.png)
- fresh WASM 1쪽 raw 100.00% · [raw](../assets/integration_20261208_seo_planet_mars_arc/claims/9985/equation-print-hwp/wasm/svg/p001/raw.png) · [한컴 PDF PNG](../assets/integration_20261208_seo_planet_mars_arc/claims/9985/equation-print-hwp/wasm/svg/p001/pdf.png) · [review](../assets/integration_20261208_seo_planet_mars_arc/claims/9985/equation-print-hwp/wasm/svg/p001/review.png) · [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/9985/equation-print-hwp/wasm/svg/p001/overlay.png)
