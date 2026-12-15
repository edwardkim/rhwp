# PR #10347 리뷰 — 폭이 다른 단에서 왼쪽 여백을 준 문단의 줄 시작

## 최종 판정

**승인.** 좁은 단과 넓은 단에서 왼쪽과 오른쪽 여백이 있는 문단이 자체 단에 온전히 남는다.

병합 전 통합 PR의 최종 GitHub CI와 병합 가능 상태를 확인한다.

## 접수와 체리픽

| 항목 | 확인 |
| --- | --- |
| 작성자·대상 | `planet6897` · `devel` |
| 원 PR 변경 | 23파일, +170 / -56 |
| 접수 시 병합 가능 | 가능 |
| 관련 이슈 | 해결 [#10320](https://github.com/edwardkim/rhwp/issues/10320) |

- [원 PR #10347](https://github.com/edwardkim/rhwp/pull/10347) head `d66e4730e770cc54e44becdd8f7382c81eb38463`, 적용 후 `da9688dcd0851f9d5d0ba43b63f4c28986f7758d`.
- devel 기준 `11c085913a0ea4bfbc80569028cd3b232a95c071`, 후보 `8e4413fe7a65cbbde2b19b1a55d1f066d404d2f4`, 리뷰어 `jangster77`.

## 변경과 판독

다단의 좁은 단에서도 여백이 지정된 문단 줄을 유지한다. 같은 단의 대조 문단보다 2,320 HWPUNIT 오른쪽에서 시작한다는 원 PR의 검사와 한컴 2024 인쇄의 1쪽을 대조했다.

## 검증 입력과 결과

데스크톱 한컴 2024의 Hancom PDF Print, 96dpi, 두 자리 raw 실루엣을 비교했다.

| 문서 | 경로 | 전체 쪽수 | 후보 최저 | 같은 Mac 기준 하락 |
| --- | --- | ---: | ---: | ---: |
| unequal-columns | native | 1 | 100.00% | 0 |
| unequal-columns | wasm | 1 | 100.00% | 0 |

## 검토 범위와 동일 조건 비교

기존 줄 너비 필터가 문단 여백이 반영된 줄을 다른 단의 줄로 분류했다. 원 변경은 저장 조판의 단 소유를 따르고 네 대조 문단의 보존·단 경계·2,320 HWPUNIT 여백을 확인한다.

최소 글꼴 환경의 집중 128건·전체 15,229건·Native Skia 314건을 통과했다. 일반 글꼴 환경의 보호 5,264개 쪽·출력 경로 조합에 하락·누락이 없다.
[로컬 검사 기록](../assets/integration_20261215_unassigned/local-verification.json) · [보호 전쪽 TSV](../assets/integration_20261215_unassigned/protected-pages.tsv) · [원 PR 제출표 대조](../assets/integration_20261215_unassigned/claims-final-comparison.json)

검토 커밋에서 파일 바이트와 SHA-256이 일치한 입력과 독립 기준을 다음 경로에서 확인했다.
[공개 입력 SHA-256 및 출력 출처](../assets/integration_20261215_unassigned/committed-inputs.json)

- `tests/fixtures/issue10320/unequal_columns_indented.hwpx` · `pdf/issue10320/unequal_columns_indented-2024.pdf` · Hwp 2024 13.0.0.4225, Hancom PDF 1.3.0.550 Print, 1쪽

## 대표 증적

- unequal-columns 1쪽 [Native 비교](../assets/integration_20261215_unassigned/10347/unequal-columns/native/review_001.png) · [Native overlay](../assets/integration_20261215_unassigned/10347/unequal-columns/native/overlay_001.png) · [WASM 비교](../assets/integration_20261215_unassigned/10347/unequal-columns/wasm/review_001.png) · [WASM overlay](../assets/integration_20261215_unassigned/10347/unequal-columns/wasm/overlay_001.png)

## Merge 후 contributor PR comment 계획

원 PR에 한국어 존댓말로 검토 결과와 통합 PR을 안내한다. 병합된 증적 커밋으로 고정한 raw PNG, review 및 overlay를 본문에 표시한다. 게시 전에 이미지 URL을 확인하고 `--body-file`로 게시한 뒤 API로 결과를 확인한다. [시각 검증과 게시 절차](../../manual/verification/visual_sweep_guide.md#github-merge-comment)

## 통합 병합과 CI

[통합 PR #10364](https://github.com/edwardkim/rhwp/pull/10364)의 최종 head `ac1d493eb94e41a93eb54ae49fe3eb9b9e15b008`에서 [Full CI](https://github.com/edwardkim/rhwp/actions/runs/49519745869)를 확인했다.
병합 커밋은 [`39e7ec4f1ec7d7fc591b7f1cd3bc10ffb152b0db`](https://github.com/edwardkim/rhwp/commit/39e7ec4f1ec7d7fc591b7f1cd3bc10ffb152b0db)다. 캐시 CI 변경이 포함되어 병합 후 기록은 옵션 2로 반영한다.
