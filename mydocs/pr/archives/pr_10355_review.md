# PR #10355 리뷰 — Native·Canvas 읽기에서 쪽 트리와 그리기 자원 재사용

## 최종 판정

**승인.** 반복 읽기의 쪽 트리 복사를 줄이면서 실제 Native·WASM·Qt 출력과 편집 경계를 보존했다.

병합 전 통합 PR의 최종 GitHub CI와 병합 가능 상태를 확인한다.

## 접수와 체리픽

| 항목 | 확인 |
| --- | --- |
| 작성자·대상 | `seo-rii` · `devel` |
| 원 PR 변경 | 61파일, +2283 / -538 |
| 접수 시 병합 가능 | 가능 |
| 관련 이슈 | 참조 [#10259](https://github.com/edwardkim/rhwp/issues/10259), [#536](https://github.com/edwardkim/rhwp/issues/536), [#8701](https://github.com/edwardkim/rhwp/issues/8701) |

- [원 PR #10355](https://github.com/edwardkim/rhwp/pull/10355) head `0e1f961c554465ab785f1496ccbde83bfe4b48cb`, 적용 후 `7cd3781ce57335d4fae4203db1b71a4e8c10d046`.
- devel 기준 `11c085913a0ea4bfbc80569028cd3b232a95c071`, 후보 `8e4413fe7a65cbbde2b19b1a55d1f066d404d2f4`, 리뷰어 `jangster77`.

## 변경과 판독

공개 4종에서 11회 폼 위치 조회의 쪽 트리 복사가 각각 11회에서 0회로 줄었다. Native·fresh WASM 각각 15쪽의 픽셀과 기준이 같고, Native 레이어 SVG 15쪽과 Direct PDF 추출 텍스트 4건도 같았다.

## 검증 입력과 결과

데스크톱 한컴 2020의 Hancom PDF Print, 96dpi, 두 자리 raw 실루엣을 비교했다.

| 문서 | 경로 | 전체 쪽수 | 후보 최저 | 같은 Mac 기준 하락 |
| --- | --- | ---: | ---: | ---: |
| kmcc | native | 2 | 99.96% | 0 |
| kmcc | wasm | 2 | 99.85% | 0 |
| nifs | native | 4 | 99.97% | 0 |
| nifs | wasm | 4 | 99.97% | 0 |
| south | native | 3 | 99.99% | 0 |
| south | wasm | 3 | 99.99% | 0 |
| west | native | 6 | 99.86% | 0 |
| west | wasm | 6 | 99.86% | 0 |

## 검토 범위와 동일 조건 비교

일반 화면과 인쇄의 캐시 키를 분리하고 문서 한정 글꼴·그림 자원을 재사용한다. 반복 조회와 편집 후 무효화, 실제 C ABI 작업자·Qt 세션 및 접근성 호출을 검사했다. 시간 보장은 측정 범위에 포함하지 않았다.

최소 글꼴 환경의 집중 128건·전체 15,229건·Native Skia 314건을 통과했다. 일반 글꼴 환경의 보호 5,264개 쪽·출력 경로 조합에 하락·누락이 없다.
[로컬 검사 기록](../assets/integration_20261215_unassigned/local-verification.json) · [보호 전쪽 TSV](../assets/integration_20261215_unassigned/protected-pages.tsv) · [원 PR 제출표 대조](../assets/integration_20261215_unassigned/claims-final-comparison.json)

검토 커밋에서 파일 바이트와 SHA-256이 일치한 입력과 독립 기준을 다음 경로에서 확인했다.
[공개 입력 SHA-256 및 출력 출처](../assets/integration_20261215_unassigned/committed-inputs.json)

- `samples/hwpx/korean-public-institutions/kmcc-meeting-results-2026.hwpx` · `pdf/hwpx/korean-public-institutions/kmcc-meeting-results-2026-hwpx-2020.pdf` · Hwp 2020 11.0.0.9172, Hancom PDF 1.3.0.550 Print, 2쪽
- `samples/hwp/korean-public-institutions/nifs-fisheries-climate-2024-script-free.hwp` · `pdf/hwp/korean-public-institutions/nifs-fisheries-climate-2024-script-free-hwp-2020.pdf` · Hwp 2020 11.0.0.9172, Hancom PDF 1.3.0.550 Print, 4쪽
- `samples/hwp/korean-public-institutions/seoul-south-program-form-2026-script-free.hwp` · `pdf/hwp/korean-public-institutions/seoul-south-program-form-2026-script-free-hwp-2020.pdf` · Hwp 2020 11.0.0.9172, Hancom PDF 1.3.0.550 Print, 3쪽
- `samples/hwp/korean-public-institutions/seoul-west-delegation-rules-2023-script-free.hwp` · `pdf/hwp/korean-public-institutions/seoul-west-delegation-rules-2023-script-free-hwp-2020.pdf` · Hwp 2020 11.0.0.9172, Hancom PDF 1.3.0.550 Print, 6쪽

## 대표 증적

- kmcc 2쪽 [Native 비교](../assets/integration_20261215_unassigned/10355/kmcc/native/review_002.png) · [Native overlay](../assets/integration_20261215_unassigned/10355/kmcc/native/overlay_002.png) · [WASM 비교](../assets/integration_20261215_unassigned/10355/kmcc/wasm/review_002.png) · [WASM overlay](../assets/integration_20261215_unassigned/10355/kmcc/wasm/overlay_002.png)
- nifs 4쪽 [Native 비교](../assets/integration_20261215_unassigned/10355/nifs/native/review_004.png) · [Native overlay](../assets/integration_20261215_unassigned/10355/nifs/native/overlay_004.png) · [WASM 비교](../assets/integration_20261215_unassigned/10355/nifs/wasm/review_004.png) · [WASM overlay](../assets/integration_20261215_unassigned/10355/nifs/wasm/overlay_004.png)
- south 3쪽 [Native 비교](../assets/integration_20261215_unassigned/10355/south/native/review_003.png) · [Native overlay](../assets/integration_20261215_unassigned/10355/south/native/overlay_003.png) · [WASM 비교](../assets/integration_20261215_unassigned/10355/south/wasm/review_003.png) · [WASM overlay](../assets/integration_20261215_unassigned/10355/south/wasm/overlay_003.png)
- west 2쪽 [Native 비교](../assets/integration_20261215_unassigned/10355/west/native/review_002.png) · [Native overlay](../assets/integration_20261215_unassigned/10355/west/native/overlay_002.png) · [WASM 비교](../assets/integration_20261215_unassigned/10355/west/wasm/review_002.png) · [WASM overlay](../assets/integration_20261215_unassigned/10355/west/wasm/overlay_002.png)

## Merge 후 contributor PR comment 계획

원 PR에 한국어 존댓말로 검토 결과와 통합 PR을 안내한다. 병합된 증적 커밋으로 고정한 raw PNG, review 및 overlay를 본문에 표시한다. 게시 전에 이미지 URL을 확인하고 `--body-file`로 게시한 뒤 API로 결과를 확인한다. [시각 검증과 게시 절차](../../manual/verification/visual_sweep_guide.md#github-merge-comment)

## 통합 병합과 CI

[통합 PR #10364](https://github.com/edwardkim/rhwp/pull/10364)의 최종 head `ac1d493eb94e41a93eb54ae49fe3eb9b9e15b008`에서 [Full CI](https://github.com/edwardkim/rhwp/actions/runs/49519745869)를 확인했다.
병합 커밋은 [`39e7ec4f1ec7d7fc591b7f1cd3bc10ffb152b0db`](https://github.com/edwardkim/rhwp/commit/39e7ec4f1ec7d7fc591b7f1cd3bc10ffb152b0db)다. 캐시 CI 변경이 포함되어 병합 후 기록은 옵션 2로 반영한다.
