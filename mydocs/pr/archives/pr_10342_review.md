# PR #10342 리뷰 — 민원처리기준표의 행 묶음 분할과 세모 기호

## 최종 판정

**메인터너 보정 후 수용 가능 — #10286 해결 범위의 로컬 검증 완료.** 체리픽 충돌을 해소하고 민원처리기준표와 최신 devel의 저장 행 동작을 대조했다.

병합 전 통합 PR의 최종 GitHub CI와 병합 가능 상태를 확인한다.

## 접수와 체리픽

| 항목 | 확인 |
| --- | --- |
| 작성자·대상 | `planet6897` · `devel` |
| 원 PR 변경 | 31파일, +459 / -7 |
| 접수 시 병합 가능 | 충돌 |
| 관련 이슈 | 해결 [#10286](https://github.com/edwardkim/rhwp/issues/10286) |

- [원 PR #10342](https://github.com/edwardkim/rhwp/pull/10342) head `82ac2fe696f4e23b4e55d45c7829105a15179d53`, 적용 후 `b9e02df553bd68959a5620f7725a6b469ea14cf8`.
- devel 기준 `11c085913a0ea4bfbc80569028cd3b232a95c071`, 후보 `8e4413fe7a65cbbde2b19b1a55d1f066d404d2f4`, 리뷰어 `jangster77`.

## 변경과 판독

style_resolver.rs 충돌에서 한컴 2018 저장 문서의 기호 전진과 최신 devel의 저장 행 보정을 함께 보존했다. 신구조문 대비표는 같은 Mac 조건에서 39쪽, Native 98.22%, WASM 98.23%를 유지했다. 제출표보다 낮은 24쪽은 고정한 원 head를 같은 조건으로 재출력해 표를 대조했다.

## 검증 입력과 결과

데스크톱 한컴 2020의 Hancom PDF Print, 96dpi, 두 자리 raw 실루엣을 비교했다.

| 문서 | 경로 | 전체 쪽수 | 후보 최저 | 같은 Mac 기준 하락 |
| --- | --- | ---: | ---: | ---: |
| civil-petition | native | 24 | 99.78% | 0 |
| civil-petition | wasm | 24 | 99.54% | 0 |

## 검토 범위와 동일 조건 비교

원 커밋 `43f19456ae`가 `style_resolver.rs`의 저장 버전 조건에서 충돌했다. 보정 `b9ef76a0a6`에 한컴 2018 저장본 글머리표와 2024 이전 저장 행의 독립 조건을 보존했다. [충돌 분석](../assets/integration_20261215_unassigned/10342-conflict-resolution.md)

최소 글꼴 환경의 집중 128건·전체 15,229건·Native Skia 314건을 통과했다. 일반 글꼴 환경의 보호 5,264개 쪽·출력 경로 조합에 하락·누락이 없다.
[로컬 검사 기록](../assets/integration_20261215_unassigned/local-verification.json) · [보호 전쪽 TSV](../assets/integration_20261215_unassigned/protected-pages.tsv) · [원 PR 제출표 대조](../assets/integration_20261215_unassigned/claims-final-comparison.json)

검토 커밋에서 파일 바이트와 SHA-256이 일치한 입력과 독립 기준을 다음 경로에서 확인했다.
[공개 입력 SHA-256 및 출력 출처](../assets/integration_20261215_unassigned/committed-inputs.json)

- `samples/issue10286/civil_petition_standard_table.hwp` · `pdf/issue10286/civil_petition_standard_table-2020.pdf` · Hwp 2020 11.0.0.9172, Hancom PDF 1.3.0.550 Print, 24쪽
- `samples/issue10187/pps_design_eval_guideline_comparison.hwp` · `pdf/issue10187/pps_design_eval_guideline_comparison-2024.pdf` · Hwp 2024 13.0.0.564, Hancom PDF 1.3.0.404 Print, 39쪽
- civil-petition native 원 head 재출력 24쪽 중 픽셀 동일 24쪽, 점수 하락 0쪽.

[원 head의 동일 조건 전쪽 재검증](../assets/integration_20261215_unassigned/source-pr-same-environment.json)

## 대표 증적

- civil-petition 1쪽 [Native 비교](../assets/integration_20261215_unassigned/10342/civil-petition/native/review_001.png) · [Native overlay](../assets/integration_20261215_unassigned/10342/civil-petition/native/overlay_001.png) · [WASM 비교](../assets/integration_20261215_unassigned/10342/civil-petition/wasm/review_001.png) · [WASM overlay](../assets/integration_20261215_unassigned/10342/civil-petition/wasm/overlay_001.png)
- civil-petition 2쪽 [Native 비교](../assets/integration_20261215_unassigned/10342/civil-petition/native/review_002.png) · [Native overlay](../assets/integration_20261215_unassigned/10342/civil-petition/native/overlay_002.png) · [WASM 비교](../assets/integration_20261215_unassigned/10342/civil-petition/wasm/review_002.png) · [WASM overlay](../assets/integration_20261215_unassigned/10342/civil-petition/wasm/overlay_002.png)
- civil-petition 3쪽 [Native 비교](../assets/integration_20261215_unassigned/10342/civil-petition/native/review_003.png) · [Native overlay](../assets/integration_20261215_unassigned/10342/civil-petition/native/overlay_003.png) · [WASM 비교](../assets/integration_20261215_unassigned/10342/civil-petition/wasm/review_003.png) · [WASM overlay](../assets/integration_20261215_unassigned/10342/civil-petition/wasm/overlay_003.png)
- civil-petition 8쪽 [Native 비교](../assets/integration_20261215_unassigned/10342/civil-petition/native/review_008.png) · [Native overlay](../assets/integration_20261215_unassigned/10342/civil-petition/native/overlay_008.png) · [WASM 비교](../assets/integration_20261215_unassigned/10342/civil-petition/wasm/review_008.png) · [WASM overlay](../assets/integration_20261215_unassigned/10342/civil-petition/wasm/overlay_008.png)
- civil-petition 9쪽 [Native 비교](../assets/integration_20261215_unassigned/10342/civil-petition/native/review_009.png) · [Native overlay](../assets/integration_20261215_unassigned/10342/civil-petition/native/overlay_009.png) · [WASM 비교](../assets/integration_20261215_unassigned/10342/civil-petition/wasm/review_009.png) · [WASM overlay](../assets/integration_20261215_unassigned/10342/civil-petition/wasm/overlay_009.png)
- civil-petition 10쪽 [Native 비교](../assets/integration_20261215_unassigned/10342/civil-petition/native/review_010.png) · [Native overlay](../assets/integration_20261215_unassigned/10342/civil-petition/native/overlay_010.png) · [WASM 비교](../assets/integration_20261215_unassigned/10342/civil-petition/wasm/review_010.png) · [WASM overlay](../assets/integration_20261215_unassigned/10342/civil-petition/wasm/overlay_010.png)
- civil-petition 11쪽 [Native 비교](../assets/integration_20261215_unassigned/10342/civil-petition/native/review_011.png) · [Native overlay](../assets/integration_20261215_unassigned/10342/civil-petition/native/overlay_011.png) · [WASM 비교](../assets/integration_20261215_unassigned/10342/civil-petition/wasm/review_011.png) · [WASM overlay](../assets/integration_20261215_unassigned/10342/civil-petition/wasm/overlay_011.png)
- civil-petition 19쪽 [Native 비교](../assets/integration_20261215_unassigned/10342/civil-petition/native/review_019.png) · [Native overlay](../assets/integration_20261215_unassigned/10342/civil-petition/native/overlay_019.png) · [WASM 비교](../assets/integration_20261215_unassigned/10342/civil-petition/wasm/review_019.png) · [WASM overlay](../assets/integration_20261215_unassigned/10342/civil-petition/wasm/overlay_019.png)
- civil-petition 20쪽 [Native 비교](../assets/integration_20261215_unassigned/10342/civil-petition/native/review_020.png) · [Native overlay](../assets/integration_20261215_unassigned/10342/civil-petition/native/overlay_020.png) · [WASM 비교](../assets/integration_20261215_unassigned/10342/civil-petition/wasm/review_020.png) · [WASM overlay](../assets/integration_20261215_unassigned/10342/civil-petition/wasm/overlay_020.png)
- civil-petition 23쪽 [Native 비교](../assets/integration_20261215_unassigned/10342/civil-petition/native/review_023.png) · [Native overlay](../assets/integration_20261215_unassigned/10342/civil-petition/native/overlay_023.png) · [WASM 비교](../assets/integration_20261215_unassigned/10342/civil-petition/wasm/review_023.png) · [WASM overlay](../assets/integration_20261215_unassigned/10342/civil-petition/wasm/overlay_023.png)
- civil-petition 24쪽 [Native 비교](../assets/integration_20261215_unassigned/10342/civil-petition/native/review_024.png) · [Native overlay](../assets/integration_20261215_unassigned/10342/civil-petition/native/overlay_024.png) · [WASM 비교](../assets/integration_20261215_unassigned/10342/civil-petition/wasm/review_024.png) · [WASM overlay](../assets/integration_20261215_unassigned/10342/civil-petition/wasm/overlay_024.png)

## Merge 후 contributor PR comment 계획

원 PR에 한국어 존댓말로 검토 결과와 통합 PR을 안내한다. 병합된 증적 커밋으로 고정한 raw PNG, review 및 overlay를 본문에 표시한다. 게시 전에 이미지 URL을 확인하고 `--body-file`로 게시한 뒤 API로 결과를 확인한다. [시각 검증과 게시 절차](../../manual/verification/visual_sweep_guide.md#github-merge-comment)

## 통합 병합과 CI

[통합 PR #10364](https://github.com/edwardkim/rhwp/pull/10364)의 최종 head `ac1d493eb94e41a93eb54ae49fe3eb9b9e15b008`에서 [Full CI](https://github.com/edwardkim/rhwp/actions/runs/49519745869)를 확인했다.
병합 커밋은 [`39e7ec4f1ec7d7fc591b7f1cd3bc10ffb152b0db`](https://github.com/edwardkim/rhwp/commit/39e7ec4f1ec7d7fc591b7f1cd3bc10ffb152b0db)다. 캐시 CI 변경이 포함되어 병합 후 기록은 옵션 2로 반영한다.
