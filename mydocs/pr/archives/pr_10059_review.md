# PR #10059 검토 — HWPX 음수 단 간격의 편집·저장 보존

## 최종 판정

**승인 — 원 PR의 변경 동작을 통합 후보에서 확인했다.**

| 항목 | 값 |
| --- | --- |
| 원 PR | [#10059](https://github.com/edwardkim/rhwp/pull/10059) · ArcSolver |
| 원 head | `8c5d9d7ae620fad40cf814ad8b87210e310caf0e` |
| 비교 기준 | `65f4039b159d20d40ea30e9302c62b0fb2fc2d4e` |
| 체리픽 | `6b47d0c82fd50de5a5fece60e9c50b5af127ea27`, `1331ee4cc043e0440896a90d3a85b4b24af79ccf`, `fc1269034523e7535d12d2feeb110cb00adf867f` |
| 초기 전체 회귀 | `5d04e17e991756d2cd894ba034879583f3006570` |
| 초기 Native·WASM 산출 | `572317d6c8fe7f6816b0f8efccec7e3e7a90c35b` |

## 변경과 검증

`secPr@spaceColumns`의 음수를 읽을 때 HWPUNIT16의 부호를 보존한다.
부호 없는 재인코딩과 비정상 입력의 기존 처리를 검증했다.

`issue_10057_hwpx_negative_column_spacing` 4건에서 HWPX·Native HWP·HWP 어댑터의 저장과
재열기를 반복했다. 독립 fresh WASM 편집에서 1134를 −125로 바꾼 뒤 다시 열어 값을 확인했다.
한컴 인쇄본의 시각 비교와 편집 값 직렬화는 각각 기록한다.

## 최종 공통 검증

비교 기준은 `65f4039b159d20d40ea30e9302c62b0fb2fc2d4e`, Native·fresh WASM 생산 소스는 `fd8dc5b89eddc1ad7eaafa24db6b3b297d4ad2c0`다. 최소 글꼴 환경에서 코드 검증 HEAD `bc9ed7d4471546b01753548d95acfe36259f8c8a`의 전체 회귀 14,806건과 Native Skia 검사를 통과했다. 두 SHA 사이 변경은 테스트 전용 초기값이다. [통합 검증 기록](../assets/integration_20261208_seo_planet_mars_arc/README.md)

## 최종 전쪽 Visual Sweep

Windows 데스크톱 한컴 2020·2024의 Hancom PDF 인쇄본을 사용했다. 아래 표에는 페이지별 보정 전 raw 실루엣의 두 자리 표시값을 기록했다. [원본·기준 PDF·조건·모든 증적](../assets/integration_20261208_seo_planet_mars_arc/claims/index.json)

| 입력 | 검증 경로 | 쪽수 | 최저 raw | 전쪽 TSV | 같은 쪽 review·overlay |
| --- | --- | ---: | ---: | --- | --- |
| `multicol-heading-behind-2024` | Native | 1 | 100.00% | [devel](../assets/integration_20261208_seo_planet_mars_arc/claims/10059/multicol-heading-behind-2024/native/png/devel.tsv) · [후보](../assets/integration_20261208_seo_planet_mars_arc/claims/10059/multicol-heading-behind-2024/native/png/candidate.tsv) | 1쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10059/multicol-heading-behind-2024/native/png/p001/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10059/multicol-heading-behind-2024/native/png/p001/overlay.png) |
| `multicol-heading-behind-2024` | fresh WASM | 1 | 100.00% | [devel](../assets/integration_20261208_seo_planet_mars_arc/claims/10059/multicol-heading-behind-2024/wasm/png/devel.tsv) · [후보](../assets/integration_20261208_seo_planet_mars_arc/claims/10059/multicol-heading-behind-2024/wasm/png/candidate.tsv) | 1쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10059/multicol-heading-behind-2024/wasm/png/p001/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10059/multicol-heading-behind-2024/wasm/png/p001/overlay.png) |

## Merge 후 contributor PR comment 계획

원 head 8c5d9d7ae620fad40cf814ad8b87210e310caf0e의 변경을 확인하고 통합 PR #10082의 병합 SHA와 [정확한 코드 후보의 CI](../assets/integration_20261208_seo_planet_mars_arc/code-ci.json)를 연결한다.

같은 쪽의 raw PNG·한컴 PDF PNG·review·overlay를 본문에서 보이게 첨부한다.

- Native 1쪽 raw 100.00% · [raw](../assets/integration_20261208_seo_planet_mars_arc/claims/10059/multicol-heading-behind-2024/native/png/p001/raw.png) · [한컴 PDF PNG](../assets/integration_20261208_seo_planet_mars_arc/claims/10059/multicol-heading-behind-2024/native/png/p001/pdf.png) · [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10059/multicol-heading-behind-2024/native/png/p001/review.png) · [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10059/multicol-heading-behind-2024/native/png/p001/overlay.png)
- fresh WASM 1쪽 raw 100.00% · [raw](../assets/integration_20261208_seo_planet_mars_arc/claims/10059/multicol-heading-behind-2024/wasm/png/p001/raw.png) · [한컴 PDF PNG](../assets/integration_20261208_seo_planet_mars_arc/claims/10059/multicol-heading-behind-2024/wasm/png/p001/pdf.png) · [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10059/multicol-heading-behind-2024/wasm/png/p001/review.png) · [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10059/multicol-heading-behind-2024/wasm/png/p001/overlay.png)
