# PR #10044 검토 — 여백을 바꾸기 전 본문 폭으로 저장된 문단 줄을 현재 상자로 다시 나눈다 (#10032)

## 최종 판정

**승인 — 원 PR의 변경 동작을 통합 후보에서 확인했다.**

| 항목 | 값 |
| --- | --- |
| 원 PR | [#10044](https://github.com/edwardkim/rhwp/pull/10044) · planet6897 |
| 원 head | `9647b9ce56503903053ce9b3882a260e8516b5ab` |
| 비교 기준 | `65f4039b159d20d40ea30e9302c62b0fb2fc2d4e` |
| 체리픽 | `5206486010f45ea27ba053f333e512e2a47b04ec`, `994d4bfff222d4891de8909539bc8e07507b43d8`, `ffd11fcb70b63ff5cb55361d1c00548cc4e5b08d` |
| 1차 Native·WASM | `572317d6c8fe7f6816b0f8efccec7e3e7a90c35b` |

## 변경과 검증

본문 폭을 바꾼 문서에서 이전 폭으로 저장된 문단 줄을 다시 나누는 조건을 검사했다. 1차 후보의 페이지 수는 한컴 Print와 같은 14쪽이었다. 제출표보다 낮은 Native 4·5쪽, WASM 8·9쪽은 동일 조건으로 재측정했다.

1차 최소 글꼴 전체 회귀에서 이 PR의 명시 회귀 4건이 통과했다.

## 최종 공통 검증

비교 기준은 `65f4039b159d20d40ea30e9302c62b0fb2fc2d4e`, Native·fresh WASM 생산 소스는 `fd8dc5b89eddc1ad7eaafa24db6b3b297d4ad2c0`다. 최소 글꼴 환경에서 코드 검증 HEAD `bc9ed7d4471546b01753548d95acfe36259f8c8a`의 전체 회귀 14,806건과 Native Skia 검사를 통과했다. 두 SHA 사이 변경은 테스트 전용 초기값이다. [통합 검증 기록](../assets/integration_20261208_seo_planet_mars_arc/README.md)

## 최종 전쪽 Visual Sweep

Windows 데스크톱 한컴 2020·2024의 Hancom PDF 인쇄본을 사용했다. 아래 표에는 페이지별 보정 전 raw 실루엣의 두 자리 표시값을 기록했다. [원본·기준 PDF·조건·모든 증적](../assets/integration_20261208_seo_planet_mars_arc/claims/index.json)

| 입력 | 검증 경로 | 쪽수 | 최저 raw | 전쪽 TSV | 같은 쪽 review·overlay |
| --- | --- | ---: | ---: | --- | --- |
| `stale_body_width_lines` | Native | 14 | 99.10% | [devel](../assets/integration_20261208_seo_planet_mars_arc/claims/10044/stale_body_width_lines/native/png/devel.tsv) · [후보](../assets/integration_20261208_seo_planet_mars_arc/claims/10044/stale_body_width_lines/native/png/candidate.tsv) | 4쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10044/stale_body_width_lines/native/png/p004/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10044/stale_body_width_lines/native/png/p004/overlay.png) · 5쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10044/stale_body_width_lines/native/png/p005/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10044/stale_body_width_lines/native/png/p005/overlay.png) · 6쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10044/stale_body_width_lines/native/png/p006/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10044/stale_body_width_lines/native/png/p006/overlay.png) · 8쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10044/stale_body_width_lines/native/png/p008/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10044/stale_body_width_lines/native/png/p008/overlay.png) · 9쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10044/stale_body_width_lines/native/png/p009/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10044/stale_body_width_lines/native/png/p009/overlay.png) |
| `stale_body_width_lines` | fresh WASM | 14 | 99.22% | [devel](../assets/integration_20261208_seo_planet_mars_arc/claims/10044/stale_body_width_lines/wasm/png/devel.tsv) · [후보](../assets/integration_20261208_seo_planet_mars_arc/claims/10044/stale_body_width_lines/wasm/png/candidate.tsv) | 4쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10044/stale_body_width_lines/wasm/png/p004/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10044/stale_body_width_lines/wasm/png/p004/overlay.png) · 5쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10044/stale_body_width_lines/wasm/png/p005/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10044/stale_body_width_lines/wasm/png/p005/overlay.png) · 6쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10044/stale_body_width_lines/wasm/png/p006/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10044/stale_body_width_lines/wasm/png/p006/overlay.png) · 8쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10044/stale_body_width_lines/wasm/png/p008/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10044/stale_body_width_lines/wasm/png/p008/overlay.png) · 9쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10044/stale_body_width_lines/wasm/png/p009/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10044/stale_body_width_lines/wasm/png/p009/overlay.png) |

### 원 PR head 동일 조건 비교

| 입력·출력 | 쪽수 | 원 제출표 대비 후보 하락 | 같은 Mac의 원 head 대비 후보 하락 |
| --- | ---: | ---: | ---: |
| `stale_body_width_lines · native · png` | 14 | 2 | 0 |
| `stale_body_width_lines · wasm · png` | 14 | 2 | 0 |

[원 head·전쪽 비교·조건](../assets/integration_20261208_seo_planet_mars_arc/claims/original-source-comparison.json)

## Merge 후 contributor PR comment 계획

원 head 9647b9ce56503903053ce9b3882a260e8516b5ab의 변경을 확인하고 통합 PR #10082의 병합 SHA와 [정확한 코드 후보의 CI](../assets/integration_20261208_seo_planet_mars_arc/code-ci.json)를 연결한다.

같은 쪽의 raw PNG·한컴 PDF PNG·review·overlay를 본문에서 보이게 첨부한다.

- Native 6쪽 raw 100.00% · [raw](../assets/integration_20261208_seo_planet_mars_arc/claims/10044/stale_body_width_lines/native/png/p006/raw.png) · [한컴 PDF PNG](../assets/integration_20261208_seo_planet_mars_arc/claims/10044/stale_body_width_lines/native/png/p006/pdf.png) · [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10044/stale_body_width_lines/native/png/p006/review.png) · [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10044/stale_body_width_lines/native/png/p006/overlay.png)
- fresh WASM 6쪽 raw 100.00% · [raw](../assets/integration_20261208_seo_planet_mars_arc/claims/10044/stale_body_width_lines/wasm/png/p006/raw.png) · [한컴 PDF PNG](../assets/integration_20261208_seo_planet_mars_arc/claims/10044/stale_body_width_lines/wasm/png/p006/pdf.png) · [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10044/stale_body_width_lines/wasm/png/p006/review.png) · [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10044/stale_body_width_lines/wasm/png/p006/overlay.png)
