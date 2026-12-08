# PR #10028 검토 — 왼쪽 탭 줄 압축과 KoPub 대체 공백

## 최종 판정

**승인 — 원 PR의 변경 동작을 통합 후보에서 확인했다.**

## 변경과 검토 범위

[#10028](https://github.com/edwardkim/rhwp/pull/10028)은 양쪽 정렬에서 넘치는 왼쪽 탭 줄을 압축하고,
KoPub 원본이 없는 경우에만 대체 글꼴의 자연 전진과 한컴 Print의 반각 공백을 구분한다.
오른쪽·가운데·소수점 탭과 넘치지 않는 줄의 관계를 기존 회귀로 확인했다.
관련 결함은 #9756·#9752다.

## 입력과 검증 결과

고정 `devel`은 `65f4039b159d20d40ea30e9302c62b0fb2fc2d4e`, 통합 후보는
`572317d6c8fe7f6816b0f8efccec7e3e7a90c35b`다. 발췌 4건은 PDF에서 실제로 쓰인
`Haansoft Batang`으로 통제하고 원본 60쪽은 로컬 설치 프로그램을 공급했다.
비교 조건은 한컴 2020 Hancom PDF, 2022 호환 Print, PDFium 96 DPI다.

| 입력 | devel Native / WASM 최저 | 후보 Native / WASM 최저 |
| --- | ---: | ---: |
| 설치된 글꼴 제목 | 99.99% / 100.00% | 100.00% / 100.00% |
| KoPub 제목 | 99.99% / 100.00% | 100.00% / 100.00% |
| KoPub 외 결측 글꼴 제목 | 99.99% / 100.00% | 100.00% / 100.00% |
| 넘치는 왼쪽 탭 줄 | 94.40% / 94.50% | 100.00% / 100.00% |
| 정치자금 회계실무 별지서식 | 98.38% / 98.37% | 98.79% / 98.79% |

원 PR 제출 TSV 대비 하락은 0쪽이다. Native에서는 원본 60쪽 중 6쪽, WASM에서는 5쪽의
표시값이 달라졌다. 기준 devel 대비 2%p를 초과해 하락한 쪽은 0쪽이다.
탭 줄 끝과 단 끝, 원본·대체 글꼴 공백 전진의 관계 회귀 6건도 통과했다.

## 최종 공통 검증

비교 기준은 `65f4039b159d20d40ea30e9302c62b0fb2fc2d4e`, Native·fresh WASM 생산 소스는 `fd8dc5b89eddc1ad7eaafa24db6b3b297d4ad2c0`다. 최소 글꼴 환경에서 코드 검증 HEAD `bc9ed7d4471546b01753548d95acfe36259f8c8a`의 전체 회귀 14,806건과 Native Skia 검사를 통과했다. 두 SHA 사이 변경은 테스트 전용 초기값이다. [통합 검증 기록](../assets/integration_20261208_seo_planet_mars_arc/README.md)

## 최종 전쪽 Visual Sweep

Windows 데스크톱 한컴 2020·2024의 Hancom PDF 인쇄본을 사용했다. 아래 표에는 페이지별 보정 전 raw 실루엣의 두 자리 표시값을 기록했다. [원본·기준 PDF·조건·모든 증적](../assets/integration_20261208_seo_planet_mars_arc/claims/index.json)

| 입력 | 검증 경로 | 쪽수 | 최저 raw | 전쪽 TSV | 같은 쪽 review·overlay |
| --- | --- | ---: | ---: | --- | --- |
| `installed_title_font_space` | Native | 1 | 100.00% | [devel](../assets/integration_20261208_seo_planet_mars_arc/claims/10028/installed_title_font_space/native/png/devel.tsv) · [후보](../assets/integration_20261208_seo_planet_mars_arc/claims/10028/installed_title_font_space/native/png/candidate.tsv) | 1쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10028/installed_title_font_space/native/png/p001/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10028/installed_title_font_space/native/png/p001/overlay.png) |
| `kopub_title_font_space` | Native | 1 | 100.00% | [devel](../assets/integration_20261208_seo_planet_mars_arc/claims/10028/kopub_title_font_space/native/png/devel.tsv) · [후보](../assets/integration_20261208_seo_planet_mars_arc/claims/10028/kopub_title_font_space/native/png/candidate.tsv) | 1쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10028/kopub_title_font_space/native/png/p001/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10028/kopub_title_font_space/native/png/p001/overlay.png) |
| `missing_non_kopub_title_font_space` | Native | 1 | 100.00% | [devel](../assets/integration_20261208_seo_planet_mars_arc/claims/10028/missing_non_kopub_title_font_space/native/png/devel.tsv) · [후보](../assets/integration_20261208_seo_planet_mars_arc/claims/10028/missing_non_kopub_title_font_space/native/png/candidate.tsv) | 1쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10028/missing_non_kopub_title_font_space/native/png/p001/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10028/missing_non_kopub_title_font_space/native/png/p001/overlay.png) |
| `tab_line_overflow_compress` | Native | 1 | 100.00% | [devel](../assets/integration_20261208_seo_planet_mars_arc/claims/10028/tab_line_overflow_compress/native/png/devel.tsv) · [후보](../assets/integration_20261208_seo_planet_mars_arc/claims/10028/tab_line_overflow_compress/native/png/candidate.tsv) | 1쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10028/tab_line_overflow_compress/native/png/p001/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10028/tab_line_overflow_compress/native/png/p001/overlay.png) |
| `election-finance-0465` | Native | 60 | 98.79% | [devel](../assets/integration_20261208_seo_planet_mars_arc/claims/10028/election-finance-0465/native/png/devel.tsv) · [후보](../assets/integration_20261208_seo_planet_mars_arc/claims/10028/election-finance-0465/native/png/candidate.tsv) | 22쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10028/election-finance-0465/native/png/p022/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10028/election-finance-0465/native/png/p022/overlay.png) · 43쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10028/election-finance-0465/native/png/p043/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10028/election-finance-0465/native/png/p043/overlay.png) |
| `installed_title_font_space` | fresh WASM | 1 | 100.00% | [devel](../assets/integration_20261208_seo_planet_mars_arc/claims/10028/installed_title_font_space/wasm/png/devel.tsv) · [후보](../assets/integration_20261208_seo_planet_mars_arc/claims/10028/installed_title_font_space/wasm/png/candidate.tsv) | 1쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10028/installed_title_font_space/wasm/png/p001/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10028/installed_title_font_space/wasm/png/p001/overlay.png) |
| `kopub_title_font_space` | fresh WASM | 1 | 100.00% | [devel](../assets/integration_20261208_seo_planet_mars_arc/claims/10028/kopub_title_font_space/wasm/png/devel.tsv) · [후보](../assets/integration_20261208_seo_planet_mars_arc/claims/10028/kopub_title_font_space/wasm/png/candidate.tsv) | 1쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10028/kopub_title_font_space/wasm/png/p001/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10028/kopub_title_font_space/wasm/png/p001/overlay.png) |
| `missing_non_kopub_title_font_space` | fresh WASM | 1 | 100.00% | [devel](../assets/integration_20261208_seo_planet_mars_arc/claims/10028/missing_non_kopub_title_font_space/wasm/png/devel.tsv) · [후보](../assets/integration_20261208_seo_planet_mars_arc/claims/10028/missing_non_kopub_title_font_space/wasm/png/candidate.tsv) | 1쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10028/missing_non_kopub_title_font_space/wasm/png/p001/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10028/missing_non_kopub_title_font_space/wasm/png/p001/overlay.png) |
| `tab_line_overflow_compress` | fresh WASM | 1 | 100.00% | [devel](../assets/integration_20261208_seo_planet_mars_arc/claims/10028/tab_line_overflow_compress/wasm/png/devel.tsv) · [후보](../assets/integration_20261208_seo_planet_mars_arc/claims/10028/tab_line_overflow_compress/wasm/png/candidate.tsv) | 1쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10028/tab_line_overflow_compress/wasm/png/p001/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10028/tab_line_overflow_compress/wasm/png/p001/overlay.png) |
| `election-finance-0465` | fresh WASM | 60 | 98.79% | [devel](../assets/integration_20261208_seo_planet_mars_arc/claims/10028/election-finance-0465/wasm/png/devel.tsv) · [후보](../assets/integration_20261208_seo_planet_mars_arc/claims/10028/election-finance-0465/wasm/png/candidate.tsv) | 22쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10028/election-finance-0465/wasm/png/p022/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10028/election-finance-0465/wasm/png/p022/overlay.png) · 43쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10028/election-finance-0465/wasm/png/p043/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10028/election-finance-0465/wasm/png/p043/overlay.png) |

## Merge 후 contributor PR comment 계획

원 head 8b99a7648655b6b7d49c15170c3fa8558753fef9의 변경을 확인하고 통합 PR #10082의 병합 SHA와 [정확한 코드 후보의 CI](../assets/integration_20261208_seo_planet_mars_arc/code-ci.json)를 연결한다.

같은 쪽의 raw PNG·한컴 PDF PNG·review·overlay를 본문에서 보이게 첨부한다.

- Native 43쪽 raw 100.00% · [raw](../assets/integration_20261208_seo_planet_mars_arc/claims/10028/election-finance-0465/native/png/p043/raw.png) · [한컴 PDF PNG](../assets/integration_20261208_seo_planet_mars_arc/claims/10028/election-finance-0465/native/png/p043/pdf.png) · [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10028/election-finance-0465/native/png/p043/review.png) · [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10028/election-finance-0465/native/png/p043/overlay.png)
- fresh WASM 43쪽 raw 100.00% · [raw](../assets/integration_20261208_seo_planet_mars_arc/claims/10028/election-finance-0465/wasm/png/p043/raw.png) · [한컴 PDF PNG](../assets/integration_20261208_seo_planet_mars_arc/claims/10028/election-finance-0465/wasm/png/p043/pdf.png) · [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10028/election-finance-0465/wasm/png/p043/review.png) · [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10028/election-finance-0465/wasm/png/p043/overlay.png)
