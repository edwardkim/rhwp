# PR #10994 리뷰 — HWP에서 내보낸 HWPX의 마지막 출처 줄을 표와 같은 쪽에 유지

## 최종 판정

**승인**

HWP5에서 내보낸 HWPX의 쪽 나눔을 수정한 원 PR을 그대로 수용한다. 두 출력에서 마지막 표와 출처가 한 쪽에 유지되고 원 PR 대비 하락이 없어 이 변경에는 메인터너 보정이 필요하지 않았다.

## 접수 정보

| 항목 | 확인 결과 |
|---|---|
| 원 PR | [#10994](https://github.com/edwardkim/rhwp/pull/10994) · @seo-rii · `task/10212-public-hwpx-page-tail` → `devel` |
| 접수 | 일반 PR, `MERGEABLE`. 리뷰어 미지정을 확인하고 12월 28일 01:29 (KST) `jangster77`을 지정했다. 02:00에는 `postmelee`가 본인을 추가했다. |
| 원 head | `c9322731c9e5fa9e20af967cac2575a45fff642c` |
| 원 PR 본문의 기준 · 접수 시 base | `184c850965972c15de82a46ee42c17d6eea30fbf` · `dd9e1410c2fe4d47f6f7d981c2e01a0a9ec87570` |
| 재현 기준 · 검증 후보 | `6bd5ec7e85958a73eb64086b8624e3a4d6e680b6` · `f6c071c43d161d68b77876be982bd470f93eb013` |
| 체리픽 | `afcea20f17` → `bc728b701c`, `c9322731c9` → `04156bae49` |
| [원 CI](https://github.com/edwardkim/rhwp/actions/runs/52129854587) | Archive E 테스트 입력을 체크아웃하는 단계가 60분 안에 끝나지 않아 두 번째 시도에서 해당 작업을 다시 실행했다. 최신 원 head에서 성공 33건, 조건부 생략 7건. CI Impact Policy도 통과했다. |
| 선행 작업 | [#10212](https://github.com/edwardkim/rhwp/issues/10212)·[#10213](https://github.com/edwardkim/rhwp/pull/10213)은 원본 HWP의 출처 줄 문제를 다뤘다. 이번 변경은 그 HWP를 HWPX로 내보내 다시 열 때의 쪽 배치를 다룬다. |

## 변경과 검토 범위

쪽에 들어갈 높이를 계산할 때 머리말·꼬리말·감추기만 달린 문단의 줄 상자를 다시 합하면 저장된 줄 범위보다 커질 수 있었다. [본문 포맷 계산](../../../src/renderer/typeset/paragraph/format.rs)에서 [HWP5의 저장 줄을 계승한 문서](../../../src/model/provenance.rs)에도 저장 범위를 적용한다. 일반 HWPX, 편집한 문단, 줄 경계나 셀 위치가 바뀐 문단, 본문 높이를 차지하는 부호에는 이 조건을 확대하지 않는다. 줄 위치가 중간에 되감겼거나 합성한 줄인 경우의 검사도 유지했다.

[회귀 검사](../../../tests/cases/kli_stored_page_tail.rs)는 36행 8열 표 뒤에 출처 문단이 온전히 이어지고 첫 쪽에서 OECD 주소까지 추출되는지 HWP와 HWPX 재열기에서 각각 확인한다. 문서명이나 특정 쪽 좌표에 의존하지 않는다. 이번 수정은 읽은 문서를 다시 조판하는 분기를 변경했다. 저장 형식과 편집 명령은 바뀌지 않았다.

## 재현 및 검증

고용노동부·한국노동연구원, 조혁진 책임연구원의 [「2022년 전국노동조합 조직현황 분석」](https://www.nkis.re.kr/prism_api_info_view.do?otpSeq=0&popup=P&researchId=1490000-202300069)(공공누리 제1유형)에서 [마지막 표와 출처를 발췌한 HWP](../../../tests/fixtures/kli-tail-pagination/extracted.hwp)와 [내보낸 HWPX](../../../tests/fixtures/kli-tail-pagination/extracted-hwp5-origin.hwpx)를 사용했다. 두 입력 모두 원 PR과 후보의 추적 파일을 SHA-256으로 대조했다. [발췌 방법](../assets/kli-tail-pagination/README.md) · [입력·인쇄본·실행물 해시와 저장 결과](../assets/integration_10966_11004_20261228/kli/verification.json)

- `rhwp info --json`에서 HWP5의 저장 제품은 한컴 2018, HWPX는 한컴 2020이다. [HWP 인쇄본](../../../pdf/kli-tail-pagination/extracted-2020.pdf)과 [HWPX 인쇄본](../../../pdf/kli-tail-pagination/extracted-hwp5-origin-2020.pdf)은 모두 데스크톱 한컴 2020 `11.0.0.9172`, `Hancom PDF 1.3.0.550` 1-up, PDF 1.4, 612 × 858 pt, 1쪽이다. SHA-1은 각각 `793bbde370e1c73fa71c8835a8c02d198ea6f518`과 `fcd20e78d5c56d0a5cc7b424585838c4e3912ae7`이다. [HWP](../assets/kli-tail-pagination/print-receipt.json)·[HWPX](../assets/kli-tail-pagination/hwp5-origin-hwpx/print-receipt.json) 영수증과 대조하고 재사용했다.
- `rhwp export-hwpx extracted.hwp out.hwpx --verify-pages --json`과 Chrome의 `HwpDocument.exportHwpx()`를 실행했다. 두 경로에서 첫 저장본은 제출 HWPX와 바이트가 같았다. 기준은 1 → 2 → 2쪽으로 첫 변환 검사에서 종료 코드 4를 반환했다. 후보는 1 → 1 → 1쪽으로, 두 차례 저장과 재열기 후에도 표 아래 미국·영국·일본·대만·OECD 출처 다섯 줄을 유지했다.
- Chrome 메모리에서 HWPX 내부의 `META-INF/rhwp-hwp5-origin` 항목 이름만 바꾼 대조군은 두 빌드 모두 2쪽이었다. 이 분기가 표식 없는 HWPX까지 넓어지지 않았음을 확인했다.
- 통합 후보의 [집중 회귀 29건](../assets/integration_10966_11004_20261228/local.md)이 모두 통과했다. 이 PR의 `regression_suite_013`에서 `kli_stored_page_tail::saved_source_paragraph_stays_after_the_last_table_on_the_same_page` 검사가 통과했다.
- [Studio 일반 편집기](../assets/integration_10966_11004_20261228/consumers/README.md)에서도 Canvas2D·CanvasKit·SVG 모두 HWPX가 2쪽에서 1쪽으로 줄고 HWP는 1쪽을 유지했다. 두 입력의 1쪽 화면은 각각 99.89%·99.87%·99.98%였다. 편집 가이드를 포함한 화면 비교와 아래 인쇄 프로필의 결과는 별도로 기록했다.

## 시각 증적과 남은 차이

`scripts/visual_sweep.py`로 Native Skia와 fresh WASM Canvas2D를 각각 96 DPI, 인쇄 프로필, 2022 호환, 2px 이웃 조건에서 검사했다. 같은 PNG를 `--silhouette-only --png-pair`로 채점해 원본의 raw TSV와 대조했다. 인쇄본의 한컴바탕과 출처 문단의 한양중고딕에 맞춰 `HBATANG.TTF`와 `SPJGT.otf`를 양쪽 빌드에 동일하게 공급했다. 글꼴 파일은 첨부하지 않았다.

| 입력 · 출력 | devel | 원 PR | 통합 | 직접 판독 |
|---|---:|---:|---:|---|
| HWP · native | [100.00](../assets/integration_10966_11004_20261228/kli/base/native/hwp/silhouette.tsv) | [99.95](../assets/kli-tail-pagination/native.tsv) | [100.00](../assets/integration_10966_11004_20261228/kli/candidate/native/hwp/silhouette.tsv) | [기준](../assets/integration_10966_11004_20261228/kli/base/native/hwp/review_001.png) · [후보](../assets/integration_10966_11004_20261228/kli/candidate/native/hwp/review_001.png) · [겹침](../assets/integration_10966_11004_20261228/kli/candidate/native/hwp/overlay_001.png) |
| HWPX · native | [98.81](../assets/integration_10966_11004_20261228/kli/base/native/hwpx/silhouette.tsv) | [99.97](../assets/kli-tail-pagination/hwp5-origin-hwpx/candidate/native/extract-silhouette.tsv) | [100.00](../assets/integration_10966_11004_20261228/kli/candidate/native/hwpx/silhouette.tsv) | [기준](../assets/integration_10966_11004_20261228/kli/base/native/hwpx/review_001.png) · [후보](../assets/integration_10966_11004_20261228/kli/candidate/native/hwpx/review_001.png) · [겹침](../assets/integration_10966_11004_20261228/kli/candidate/native/hwpx/overlay_001.png) |
| HWP · wasm | [100.00](../assets/integration_10966_11004_20261228/kli/base/wasm/hwp/silhouette.tsv) | [99.89](../assets/kli-tail-pagination/wasm.tsv) | [100.00](../assets/integration_10966_11004_20261228/kli/candidate/wasm/hwp/silhouette.tsv) | [기준](../assets/integration_10966_11004_20261228/kli/base/wasm/hwp/review_001.png) · [후보](../assets/integration_10966_11004_20261228/kli/candidate/wasm/hwp/review_001.png) · [겹침](../assets/integration_10966_11004_20261228/kli/candidate/wasm/hwp/overlay_001.png) |
| HWPX · wasm | [98.80](../assets/integration_10966_11004_20261228/kli/base/wasm/hwpx/silhouette.tsv) | [99.94](../assets/kli-tail-pagination/hwp5-origin-hwpx/candidate/wasm/extract-silhouette.tsv) | [100.00](../assets/integration_10966_11004_20261228/kli/candidate/wasm/hwpx/silhouette.tsv) | [기준](../assets/integration_10966_11004_20261228/kli/base/wasm/hwpx/review_001.png) · [후보](../assets/integration_10966_11004_20261228/kli/candidate/wasm/hwpx/review_001.png) · [겹침](../assets/integration_10966_11004_20261228/kli/candidate/wasm/hwpx/overlay_001.png) |

HWP의 기여자 수치는 [선행 PR](../assets/kli-tail-pagination/README.md)의 원본 유지 비교값이다. HWPX의 기여자 수치는 [#10994의 제출 TSV](../assets/kli-tail-pagination/hwp5-origin-hwpx/README.md)에서 확인했다. 기준 HWPX는 한컴 인쇄본의 1쪽에 대응하는 부분만 채점했으며 2쪽으로 밀린 마지막 줄 때문에 쪽수 검사에 실패했다. 후보의 두 자료는 각각 전 1쪽을 비교했다. 후보의 픽셀 일치율은 93.01~93.15%, 시각 보조값은 71.36~71.85%다. 실루엣 수치와 픽셀 단위 일치 여부는 구별했다. 표의 마지막 행, 다섯 출처의 순서와 간격을 인쇄본과 대조했다. 기준 HWPX 1쪽에 보이던 뒤집힌 머리말이 사라지고 OECD 출처가 표 아래로 돌아왔다. 각 출력의 HWP와 HWPX는 같은 래스터를 냈다. 네 출력 모두 반올림 전 raw 실루엣은 99.99956%로 표 머리 대각선 주변의 색 경계에서 한 픽셀만 남았다.

[직접 입력 전쪽 대조](../assets/integration_10966_11004_20261228/kli/direct.tsv) · [기여자 보호 자료 391행 대조](../assets/integration_10966_11004_20261228/kli/protection.tsv) · [통합 보호 전쪽 결과](../assets/integration_10966_11004_20261228/protected.tsv)

원 PR에 동봉된 [편람 HWPX](../assets/kli-tail-pagination/hwp5-origin-hwpx/protection/handbook/native/silhouette.tsv) Native 383쪽과 [공통 보호 4종](../assets/kli-tail-pagination/hwp5-origin-hwpx/protection/common) Native·WASM 8행을 후보의 동일 입력·출력 경로별로 대조했다. 누락·하락 0건, 동일 391건, 상승 0건이다.

원 PR이 보조 관찰로 적은 전체 34쪽판은 제출 파일과 TSV에 포함되지 않았다. 이 검토의 독립 판정 범위는 제출된 발췌본 전쪽이다. 전체본의 짝수 쪽 머리말 반전과 4쪽 등 기존 저득점에 대해서는 개선 판정을 하지 않았다.

## Merge 후 contributor PR comment 계획

통합 병합 SHA와 CI, [Visual Sweep 지침](../../manual/verification/visual_sweep_guide.md), SHA에 고정한 HWPX 1쪽 review·overlay, 수치와 판독 범위를 원 PR에 한국어 존댓말로 전한다. `--body-file`로 게시하고 API에서 본문·그림과 리뷰 요청 정리 및 종료 상태를 확인한다.
