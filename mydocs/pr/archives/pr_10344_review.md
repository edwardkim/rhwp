# PR #10344 리뷰 — 쪽 경계에서 나뉜 표의 그림과 두 번째 셀 조각

## 최종 판정

**승인.** 공개 발췌와 391쪽 원본에서 나뉜 표의 자리차지 그림·둘째 조각·뒤 본문의 순서를 확인했다.

병합 전 통합 PR의 최종 GitHub CI와 병합 가능 상태를 확인한다.

## 접수와 체리픽

| 항목 | 확인 |
| --- | --- |
| 작성자·대상 | `planet6897` · `devel` |
| 원 PR 변경 | 14파일, +1006 / -4 |
| 접수 시 병합 가능 | 가능 |
| 관련 이슈 | 해결 [#10335](https://github.com/edwardkim/rhwp/issues/10335) |

- [원 PR #10344](https://github.com/edwardkim/rhwp/pull/10344) head `0c27221e6f6c739bfa891c07ffd9952ff7ec0c6a`, 적용 후 `f5fd7a92bfc11b90f8b134e306003a0122e988c3`.
- devel 기준 `11c085913a0ea4bfbc80569028cd3b232a95c071`, 후보 `8e4413fe7a65cbbde2b19b1a55d1f066d404d2f4`, 리뷰어 `jangster77`.

## 변경과 판독

공개 발췌 4쪽에 그림·캡션, 5쪽에 둘째 셀 조각과 뒤 본문이 있다. 391쪽 원본의 307쪽은 Native 20.32%에서 99.95%, WASM 21.15%에서 99.97%로 올랐다. 같은 Mac 기준보다 낮아진 원본 쪽은 없다. 원본 122쪽의 80.66%·81.26%는 기존 차이이며, 제출표와 달랐던 쪽은 같은 기준 PDF, 글꼴, 백엔드의 원 head 출력과 대조했다.

## 검증 입력과 결과

데스크톱 한컴 2020의 Hancom PDF Print, 96dpi, 두 자리 raw 실루엣을 비교했다.

| 문서 | 경로 | 전체 쪽수 | 후보 최저 | 같은 Mac 기준 하락 |
| --- | --- | ---: | ---: | ---: |
| rowbreak | native | 8 | 99.95% | 0 |
| rowbreak | wasm | 8 | 99.92% | 0 |
| science-policy | native | 391 | 80.66% | 0 |
| science-policy | wasm | 391 | 81.26% | 0 |

## 검토 범위와 동일 조건 비교

기여 변경은 그림 높이와 조각의 시작·끝 소유를 보정한다. 원본에 남아 있던 98% 미만 7쪽씩은 같은 환경의 devel과 점수가 같고 수정 경계 밖이다. 공개 회귀 입력은 두 출력 모두 전쪽 99.92% 이상이다.

최소 글꼴 환경의 집중 128건·전체 15,229건·Native Skia 314건을 통과했다. 일반 글꼴 환경의 보호 5,264개 쪽·출력 경로 조합에 하락·누락이 없다.
[로컬 검사 기록](../assets/integration_20261215_unassigned/local-verification.json) · [보호 전쪽 TSV](../assets/integration_20261215_unassigned/protected-pages.tsv) · [원 PR 제출표 대조](../assets/integration_20261215_unassigned/claims-final-comparison.json)

검토 커밋에서 파일 바이트와 SHA-256이 일치한 입력과 독립 기준을 다음 경로에서 확인했다.
[공개 입력 SHA-256 및 출력 출처](../assets/integration_20261215_unassigned/committed-inputs.json)

- `samples/issue10335/rowbreak_reset_cell_picture.hwp` · `pdf/issue10335/rowbreak_reset_cell_picture-hancom2020.pdf` · Hwp 2020 11.0.0.9172, Hancom PDF 1.3.0.550 Print, 8쪽
- rowbreak native 원 head 재출력 8쪽 중 픽셀 동일 8쪽, 점수 하락 0쪽.
- science-policy native 원 head 재출력 391쪽 중 픽셀 동일 389쪽, 점수 하락 0쪽.
- rowbreak wasm 원 head 재출력 8쪽 중 픽셀 동일 8쪽, 점수 하락 0쪽.
- science-policy wasm 원 head 재출력 391쪽 중 픽셀 동일 389쪽, 점수 하락 0쪽.

[원 head의 동일 조건 전쪽 재검증](../assets/integration_20261215_unassigned/source-pr-same-environment.json)

## 대표 증적

- rowbreak 4쪽 [Native 비교](../assets/integration_20261215_unassigned/10344/rowbreak/native/review_004.png) · [Native overlay](../assets/integration_20261215_unassigned/10344/rowbreak/native/overlay_004.png) · [WASM 비교](../assets/integration_20261215_unassigned/10344/rowbreak/wasm/review_004.png) · [WASM overlay](../assets/integration_20261215_unassigned/10344/rowbreak/wasm/overlay_004.png)
- rowbreak 5쪽 [Native 비교](../assets/integration_20261215_unassigned/10344/rowbreak/native/review_005.png) · [Native overlay](../assets/integration_20261215_unassigned/10344/rowbreak/native/overlay_005.png) · [WASM 비교](../assets/integration_20261215_unassigned/10344/rowbreak/wasm/review_005.png) · [WASM overlay](../assets/integration_20261215_unassigned/10344/rowbreak/wasm/overlay_005.png)

## Merge 후 contributor PR comment 계획

원 PR에 한국어 존댓말로 검토 결과와 통합 PR을 안내한다. 병합된 증적 커밋으로 고정한 raw PNG, review 및 overlay를 본문에 표시한다. 게시 전에 이미지 URL을 확인하고 `--body-file`로 게시한 뒤 API로 결과를 확인한다. [시각 검증과 게시 절차](../../manual/verification/visual_sweep_guide.md#github-merge-comment)

## 통합 병합과 CI

[통합 PR #10364](https://github.com/edwardkim/rhwp/pull/10364)의 최종 head `ac1d493eb94e41a93eb54ae49fe3eb9b9e15b008`에서 [Full CI](https://github.com/edwardkim/rhwp/actions/runs/49519745869)를 확인했다.
병합 커밋은 [`39e7ec4f1ec7d7fc591b7f1cd3bc10ffb152b0db`](https://github.com/edwardkim/rhwp/commit/39e7ec4f1ec7d7fc591b7f1cd3bc10ffb152b0db)다. 캐시 CI 변경이 포함되어 병합 후 기록은 옵션 2로 반영한다.
