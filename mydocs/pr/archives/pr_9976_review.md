# PR #9976 검토 — Direct PDF의 사각형 그라데이션

## 최종 판정

**승인 — 원 PR의 변경 동작을 통합 후보에서 확인했다.**

## 접수와 변경 범위

[#9976](https://github.com/edwardkim/rhwp/pull/9976)의 사각형 그라데이션은 유효한
불투명 사각형·타원의 2–100단계 띠를 벡터 경로로 내보낸다. 같은 입력의 90° 원뿔형
채우기는 #10023의 회전 조건과 함께 검사한다.

## 실제 Direct PDF 검증

비교 기준 `65f4039b159d20d40ea30e9302c62b0fb2fc2d4e`의 Native CLI는
`samples/hwp3-sample11-hwpx.hwpx` 물리 140쪽에서 `unsupportedGradientType`으로
사전 검사를 거절했다. 통합 후보 `572317d6c8fe7f6816b0f8efccec7e3e7a90c35b`는
`export-pdf --backend direct --profile print -p 139`로 검사와 실제 출력에 성공했다.

같은 HWPX 바이트를 한컴 2020 `11.0.0.9172`의 `Hancom PDF`로 151쪽 인쇄했다.
새 기준 PDF의 해시는 `909ab04fd188f74af73744bb071a08bbb5671b0fe4aa2894b696ff7a5f3a4c0f`이다.
원 PR의 PDF와는 출력 파일 해시가 달라 새 인쇄 영수증을 보존한다.

PDFium 96 DPI raw 실루엣 결과는 140쪽 전체 96.94%, 서버 모니터 100.00%,
원통형 디스크 100.00%였다. 직접 판독에서 두 도형의 윤곽·위치가 겹쳤고,
전체 쪽에는 본문 글꼴과 꼬리말 위치 차이가 남았다. 원 PR의 140쪽 측정은 96.67%였다.

## Native·fresh WASM 대조

같은 글꼴 공급과 입력으로 각각 151쪽의 RHWP PNG 및 참조 PDF PNG를 대조했다.
`devel`과 후보 사이 출력 PNG SHA-256 차이는 Native 0쪽, fresh WASM 0쪽이다.
이 대조군의 낮은 페이지는 Direct PDF에서 지원한 도형 범위와 구분해 기록한다.

같은 Direct PDF 명령을 최종 제품 소스 `fd8dc5b89eddc1ad7eaafa24db6b3b297d4ad2c0`에서 재실행했다. 140쪽 출력 PNG가 최초 검증본과 픽셀까지 일치했다. [실제 출력과 review](../assets/integration_20261208_seo_planet_mars_arc/claims/9976/sample11-direct-pdf/p140/review.png) · [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/9976/sample11-direct-pdf/p140/overlay.png)

## 최종 공통 검증

비교 기준은 `65f4039b159d20d40ea30e9302c62b0fb2fc2d4e`, Native·fresh WASM 생산 소스는 `fd8dc5b89eddc1ad7eaafa24db6b3b297d4ad2c0`다. 최소 글꼴 환경에서 코드 검증 HEAD `bc9ed7d4471546b01753548d95acfe36259f8c8a`의 전체 회귀 14,806건과 Native Skia 검사를 통과했다. 두 SHA 사이 변경은 테스트 전용 초기값이다. [통합 검증 기록](../assets/integration_20261208_seo_planet_mars_arc/README.md)

## 최종 전쪽 Visual Sweep

Windows 데스크톱 한컴 2020·2024의 Hancom PDF 인쇄본을 사용했다. 아래 표에는 페이지별 보정 전 raw 실루엣의 두 자리 표시값을 기록했다. [원본·기준 PDF·조건·모든 증적](../assets/integration_20261208_seo_planet_mars_arc/claims/index.json)

| 입력 | 검증 경로 | 쪽수 | 최저 raw | 전쪽 TSV | 같은 쪽 review·overlay |
| --- | --- | ---: | ---: | --- | --- |
| `sample11-square` | Native | 151 | 59.51% | [devel](../assets/integration_20261208_seo_planet_mars_arc/claims/9976/sample11-square/native/png/devel.tsv) · [후보](../assets/integration_20261208_seo_planet_mars_arc/claims/9976/sample11-square/native/png/candidate.tsv) | 140쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/9976/sample11-square/native/png/p140/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/9976/sample11-square/native/png/p140/overlay.png) |
| `sample11-square` | fresh WASM | 151 | 52.29% | [devel](../assets/integration_20261208_seo_planet_mars_arc/claims/9976/sample11-square/wasm/png/devel.tsv) · [후보](../assets/integration_20261208_seo_planet_mars_arc/claims/9976/sample11-square/wasm/png/candidate.tsv) | 140쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/9976/sample11-square/wasm/png/p140/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/9976/sample11-square/wasm/png/p140/overlay.png) |

## Merge 후 contributor PR comment 계획

원 head d40c569d43469b874ee818f3a45ddf72618794be의 변경을 확인하고 통합 PR #10082의 병합 SHA와 [정확한 코드 후보의 CI](../assets/integration_20261208_seo_planet_mars_arc/code-ci.json)를 연결한다.

같은 쪽의 raw PNG·한컴 PDF PNG·review·overlay를 본문에서 보이게 첨부한다.

- Native 140쪽 raw 96.79% · [raw](../assets/integration_20261208_seo_planet_mars_arc/claims/9976/sample11-square/native/png/p140/raw.png) · [한컴 PDF PNG](../assets/integration_20261208_seo_planet_mars_arc/claims/9976/sample11-square/native/png/p140/pdf.png) · [review](../assets/integration_20261208_seo_planet_mars_arc/claims/9976/sample11-square/native/png/p140/review.png) · [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/9976/sample11-square/native/png/p140/overlay.png)
- fresh WASM 140쪽 raw 95.99% · [raw](../assets/integration_20261208_seo_planet_mars_arc/claims/9976/sample11-square/wasm/png/p140/raw.png) · [한컴 PDF PNG](../assets/integration_20261208_seo_planet_mars_arc/claims/9976/sample11-square/wasm/png/p140/pdf.png) · [review](../assets/integration_20261208_seo_planet_mars_arc/claims/9976/sample11-square/wasm/png/p140/review.png) · [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/9976/sample11-square/wasm/png/p140/overlay.png)
