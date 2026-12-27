# PR #10884 검토 — 호환 PDF의 반복 그림 검증·압축 재사용

## 최종 판정

**승인**. 같은 이미지와 마스크를 다시 압축할 때만 결과를 재사용한다. 반복 그림 출력의 바이트 동일성과 용량 제한을 확인했다.

원 head `64b05db043904a9924d7d4bb417351d04d9f65a2`를 고정했다. 기준 `ca070aaf74`에서 통합했고 제품 코드는 `6096e6082f93aadc783a1d126e02be64b4176329`로 검증했다. [통합 검증과 재사용 범위](../assets/integration_10879_10902_20261227/README.md)에서 1차 후보 `522adfc95f`의 측정과 구분했다. 원격 통합 CI와 병합은 이 문서 작성 이후에 확인한다.

## 접수 정보

| 항목 | 확인 내용 |
| --- | --- |
| 원 PR | [#10884](https://github.com/edwardkim/rhwp/pull/10884) · dicebattle · `task/10409-pdf-repeated-images` → `devel` |
| 접수 상태 | OPEN · MERGEABLE · 리뷰어 jangster77 · 작성 2026-12-27 04:04 KST |
| 규모 | 2커밋, 23파일, +437/−49 |
| 원 기준 → 원 head | `55b98d26fb3a56e394f838d21b570ae1662c2e66` → `64b05db043904a9924d7d4bb417351d04d9f65a2` |
| 통합 기준 → 검토 후보 | `ca070aaf74a2d591e860f52517308f9d2e35627d` → `522adfc95ff05c14b349e5016c218e225236168a` |
| 접수 [원 CI](https://github.com/edwardkim/rhwp/actions/runs/51930013353) | SKIPPED 7 · SUCCESS 34. 통합 후보 CI는 별도 확인한다. |
| 관련 이슈 | [Refs #10409](https://github.com/edwardkim/rhwp/issues/10409) |

## 변경과 검토 범위

다중 쪽 `SvgPdfPages`가 그림 페이지를 만나면 앞선 텍스트 작업을 비운 뒤 같은 내보내기에서 `RasterImageCache`를 공유한다. 첫 등장은 식별 해시를 최대 4,096개까지 남긴다. 두 번째부터 보관하고 세 번째부터 형식과 원본 바이트 전체가 일치할 때만 재사용한다. 버퍼의 할당 용량 합계 2 MiB와 256항목 한도는 캐시에 보관하는 원본·압축 표본·투명도 버퍼에 적용한다. 임시 디코딩, 해시 테이블, 문서 전체의 메모리 상한으로 해석하지 않는다. 한도 초과·락 실패 시 통상 경로로 변환하고 PDF 조립 전에 캐시를 해제한다. 각 쪽 객체·참조 번호는 새로 만든다.

[#10841](https://github.com/edwardkim/rhwp/pull/10841) `87049403ba`의 스트리밍, [#10848 검토](pr_10848_review.md)와 [#10881](https://github.com/edwardkim/rhwp/pull/10881) `f603b991e0`의 글꼴 공유·병렬 처리 제한을 보존한다. #10409는 Windows 한글의 검증 절차를 묻는 참조 이슈로 접수 시 이미 닫혀 있었다. `rhwp-svg2pdf`는 0.13.0-rhwp.2에서 .3으로 바뀐다. #10897은 PDF 가져오기, #10879·#10885·#10888·#10900·#10902는 출력에 쓰이는 조판에 영향이 있을 수 있다. 조판 차이가 있으면 캐시 동등성을 같은 조판에서 분리한다.

원 기준 뒤 #10887(패키지 테스트 제외), #10894(PDF 가져오기 API), #10901(선택·표 편집 및 인쇄)이 들어왔다. `Cargo.toml`·`Cargo.lock`·`packaging/crates-io/source-policy.json`에서 선행 PDF 가져오기 패키지와 신규 내보내기 패키지 버전을 각각 보존해야 한다.

## 검증 입력과 결과

| 사용 목적 | 원 PR에 포함된 Git 경로 | SHA-256 |
| --- | --- | --- |
| repeat | `samples/pdf-export/synthetic-repeated-images.hwpx` | `d34db324ae91e08ec41734abf41b370bb08f49d3852fddfa6874aa324cc5bac6` |
| hwp | `samples/pdf-export/synthetic-repeated-images.hwp` | `9bef6a8f33e4328ca1a2db1547aafa9932a76eed8fa40d0afb3bf432e3ecdaa9` |
| handbook | `samples/2025 행정업무운영 편람(최종).hwpx` | `c6dd7e847a99f219681afc5a29c80a9665c04df9cda4d820a3350d739664fdf6` |
| text | `tests/fixtures/issue_10409_pdf_export/issue10409-long-text-reference.hwpx` | `0397a3d2e2ff6ff12304f4cf649b4876e1aa3ec048584710d5279fa77193794d` |
| print | `pdf/synthetic-repeated-images-2020.pdf` | `70b22a6b643343779b2f6c889a38461fe103778542d17a9eb51ba801781aa076` |

신규 반복 그림 HWPX·HWP5와 기준 PDF는 `5ef1fe37336980b4fc3606157cda5bf9514738d7`에 포함됐다. 기존 편람과 장문은 같은 트리에 있다. 네 입력과 인쇄본의 원 head 바이트를 각각 확인했다. [Print 영수증](../assets/issue_10409_raster/receipts.json)의 한컴 2020 11.0.0.9172 · Hancom PDF 1.3.0.550 · 24쪽 · 459,893바이트 · 전처리 없음 · 작업 `4e43bb3d-5eb5-456c-a8d8-57b909f7eac6`이 기준이다. HWP5는 변환한 추가 대조군이다. 별도 인쇄 시 스크립트가 비활성화돼 HWPX 인쇄본만 독립 기준으로 쓴다.

제출자는 [실행별 측정표](../assets/issue_10409_raster/timings.tsv)에서 반복 그림 HWPX(각 6회) 0.310→0.245초, 편람(각 2회) 20.430→18.435초, 글 위주(각 1회) 9.63→9.94초를 보고했다. 편람의 최대 상주 메모리 중앙값은 690.13→691.06 MiB였다. 글 위주의 속도 개선을 주장할 근거는 부족하다. 원 제출 전체 회귀에서 기본 CLI·Skia CLI가 섞여 7건이 실패했고 제출자는 기본 CLI로 해당 7건을 재실행해 16,136건 통과·43건 제외로 집계했다. 이는 단일 실행 결과가 아니다.

통합 비교는 `RHWP_WEBFONT_OFFLINE=1 rhwp export-pdf <입력> --backend svg --profile print --compat <세대> --output <PDF>`로 양쪽을 교대로 실행한다. 편람만 2024, 나머지는 2022다. 24쪽 제목과 순서, 3·9·15·21쪽의 무그림 대조, JPEG 20개와 투명 그림 20개, 마스크 20개 및 문서별 기준·후보 SHA-256을 검사한다. 편람 383쪽 내보내기는 PDF 성능 대조로, 기존 보호문서 검사를 중복 실행하는 절차와 구분한다.

| 문서 | 쪽 | 실행 수/판 | 기준→후보 중앙값(초) | 상주 메모리 중앙값(MiB) | 전 회차 PDF 바이트 일치 |
|---|---|---|---|---|---|
| repeat | 24 | 6 | 9.72527→10.03755 | 105.438→101.82 | 예 |
| hwp | 24 | 1 | 10.07385→10.90834 | 105.109→100.984 | 예 |
| handbook | 383 | 1 | 593.28911→169.75169 | 413.281→594.891 | 예 |
| text | 384 | 1 | 132.25397→160.25743 | 139.656→141.078 | 예 |

[실행 기록](../assets/integration_10879_10902_20261227/mixed/10884/runs.tsv) · [PDF 구조와 해시](../assets/integration_10879_10902_20261227/mixed/10884/results.json) · 별도 빌드와 병행한 참고값이다. 반복 그림의 두 입력에서 모든 쪽 제목, 그림 수, 마스크, 순서 대조가 일치했다.

[대상 Rust 회귀 2건](../assets/integration_10879_10902_20261227/mixed/10884/regression.tsv)이 통과했다. 통합판의 반복 그림 PDF 바이트 회귀와 분리 실행한 vendor 마스크 포함 용량 회귀다. Cargo.toml·Cargo.lock·vendor 매니페스트와 배포 소스 정책의 패키지 버전은 모두 `0.13.0-rhwp.3`이다.

[macOS의 실행별 CPU 기록](../assets/integration_10879_10902_20261227/mixed/10884/cpu.tsv)에서 HWPX 6쌍의 사용자 모드 중앙값은 0.495→0.380초, 사용자·시스템 모드 합계의 중앙값은 1.610→1.475초다. 다른 검사와 병행한 이 장비에서는 경과 시간 중앙값이 늘어 제출자의 시간 단축 비율까지 재현했다고 판정하지 않았다. 첫 편람 실행은 1,200초 제한으로 제외하고, 별도 실행한 편람과 장문은 각 1쌍만 기록했다. 웹폰트 준비와 영역 넘침 경고는 [자원 사용 설명](../assets/integration_10879_10902_20261227/mixed/10884/README.md)에 구분했다.

### 3차 후보 확인

위 표의 통합 후보는 1차 `522adfc95ff05c14b349e5016c218e225236168a`이다. [3차 확인](../assets/integration_10879_10902_20261227/mixed/10884/r3.json)에 사용한 코드는 `6096e6082f93aadc783a1d126e02be64b4176329`이다. 반복 그림 HWPX를 SVG 호환 Print로 한 번 더 내보냈다. 24쪽 PDF의 전체 바이트와 각 쪽의 제목·미디어 상자·이미지·마스크 순서가 1차와 같다. 성능 측정과 다른 대조 입력은 1차 실측값이다.

### 공통 검토 13항목

| 항목 | 판정 | 근거와 남은 확인 |
| --- | --- | --- |
| 제출 전 로컬 검증과 PR 상태 | 충족 | 원 PR 접수 상태·CI와 해당 변경의 통합 후보 실측을 구분했다. 통합판 전체 검사는 공통 기록을 따른다. |
| 기존 이슈·해결 PR의 선행 분석 | 충족 | #10841·#10848·#10881 경로와 종료된 #10409를 확인했다. |
| 구현 근거와 일반성 | 충족 | 콘텐츠와 형식으로 대조하며 임계 초과 시 기존 경로를 사용한다. |
| 측정·배치 일관성 | 비해당 | 형상 측정·조판 좌표를 만드는 코드에는 변경이 없다. |
| 리베이스 반영 PR의 기능 보존 | 충족 | 선행 경로의 PDF 내보내기와 패키지 버전 정책을 확인했다. |
| 최종 출력 소비 계약 | 충족 | SVG 호환 PDF 실물과 Native·WASM·PDF 전쪽을 대조했다. |
| 분할·이어받기 계약 | 비해당 | 조판이 끝난 페이지를 받아 PDF에 넣는다. |
| 줄 소속과 점유 높이 | 비해당 | 저장 줄과 점유 높이를 바꾸지 않는다. |
| 사례와 증거의 독립성 | 충족 | 실제 한컴 HWPX 인쇄본과 합성 HWP5 관계 대조를 구분했다. |
| 기준값 변경 | 비해당 | 허용 오차 및 정본 변경이 없다. |
| 회귀 추가·변경의 선행 조건 | 충족 | 합성 반복 그림·마스크 추가 시 용량 경계와 24쪽 실물 출력을 대조했다. |
| 90% 통과 후 확대 판독 | 충족 | 1쪽과 24쪽의 왼쪽 세로 무늬와 오른쪽 파란 원이 맞고 3쪽에는 제목만 있다. 한컴 인쇄본의 오른쪽 원에는 가로 띠가 있고 내보낸 PDF의 원은 매끄럽다. |
| 주장과 검증 범위 | 충족 | 반복 그림·편람·장문 실행을 구분했다. 시간과 메모리는 다른 작업과 병행한 참고값이다. |

## 시각 증적과 남은 차이

원 제출 전쪽 raw는 [Native](../assets/issue_10409_raster/candidate/native-silhouette.tsv)·[fresh WASM](../assets/issue_10409_raster/candidate/wasm-silhouette.tsv) 최저 99.77%, [SVG 호환 PDF](../assets/issue_10409_raster/svg-export-silhouette.tsv) 99.84%다. 무그림 4쪽은 세 경로 모두 100.00%다. 현재 기준의 기본 CLI SVG 내보내기도 한컴 인쇄본과 24쪽 비교 시 99.84% 이상이었다.

[원 head·devel·통합 후보 전쪽 비교](../assets/integration_10879_10902_20261227/mixed/10884/comparison.tsv) · Print 96 dpi, PDFium 153.0.7999.0, raw 2px. native 기준·후보 최저 99.77→99.77%, 98% 미만 0쪽, 원 제출 대비 하락 0쪽, 기준 대비 하락 0쪽, 기준과 픽셀 차이가 있는 쪽 0쪽. wasm 기준·후보 최저 99.77→99.77%, 98% 미만 0쪽, 원 제출 대비 하락 0쪽, 기준 대비 하락 0쪽, 기준과 픽셀 차이가 있는 쪽 0쪽. svg 기준·후보 최저 99.84→99.84%, 98% 미만 0쪽, 원 제출 대비 하락 0쪽, 기준 대비 하락 0쪽, 기준과 픽셀 차이가 있는 쪽 0쪽.

[native review](../assets/integration_10879_10902_20261227/mixed/10884/native/review-001.png) · [native overlay](../assets/integration_10879_10902_20261227/mixed/10884/native/overlay-001.png) · [wasm review](../assets/integration_10879_10902_20261227/mixed/10884/wasm/review-001.png) · [wasm overlay](../assets/integration_10879_10902_20261227/mixed/10884/wasm/overlay-001.png) · [svg review](../assets/integration_10879_10902_20261227/mixed/10884/svg/review-001.png) · [svg overlay](../assets/integration_10879_10902_20261227/mixed/10884/svg/overlay-001.png)

[같은 배율의 1·3·24쪽 위치 분석](../assets/integration_10879_10902_20261227/mixed/10884/details.json)에서 한컴 2020 Print의 오른쪽 투명 그림은 폭 625인 가로 조각 13개, 직접 내보낸 SVG 호환 PDF는 폭 512인 단일 그림과 마스크로 저장됐다. 첫 쪽 native의 raw 불일치 161픽셀 중 오른쪽 그림 161픽셀, 색상 경계 보정 진단 134픽셀이다. 첫 쪽 wasm의 raw 불일치 161픽셀 중 오른쪽 그림 161픽셀, 색상 경계 보정 진단 134픽셀이다. 첫 쪽 svg의 raw 불일치 112픽셀 중 오른쪽 그림 112픽셀, 색상 경계 보정 진단 112픽셀이다. 공식 판정에는 보정 전 raw를 썼다.

공식 정본은 `mydocs/pr/assets/visual-protected-baseline/final.tsv`(SHA-256 `ee6024fe67c8054d9e68d0156bb074f9e9d55ee2fa2c15cef32c2af77432172a`)의 24문서·48경로·5,264행이다. 통합판 조판 변경도 있어 정본 하락 여부는 공통 검증에서 별도로 확인한다.

## Merge 후 contributor PR comment 계획

> dicebattle님, 반복 그림의 검증과 압축 비용을 줄이면서 쪽별 이미지 영역과 순서를 보존하도록 개선해 주셔서 감사합니다. 병합된 코드와 통합 CI 결과, 개별 검토 기록을 함께 안내드립니다.

병합 후 실제 병합 SHA에 고정한 개별 검토 문서와 증적 링크, CI URL, 메인터너 보정이 있었다면 그 사유와 보정 SHA를 반영한다. 직접 판독한 review·overlay의 고정 raw URL과 남은 차이를 함께 게시한다. 원 head가 검토 시점과 같은지 다시 확인하고 `--body-file`로 게시한 뒤 API 응답에서 본문과 링크를 재확인한다. 확인한 범위의 원 PR만 통합 반영을 안내한 뒤 닫는다. 이미 종료된 참조 이슈 #10409를 재종료하지 않는다.

dicebattle님께 원 기여의 효과와 최종 검증 결과를 설명하고, 병합 SHA·통합 PR·실제 CI 결과와 이 검토 문서를 연결한다.
