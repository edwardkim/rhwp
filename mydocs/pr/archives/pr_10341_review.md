# PR #10341 리뷰 — 마포구 위촉장 서명과 인장 표의 겹침

## 최종 판정

**메인터너 보정 후 수용 가능 — #10325 해결 범위의 로컬 검증 완료.** 같은 행의 서명·인장 관계와 실제 원본 글꼴의 굵은 글자 전진을 확인했다.

병합 전 통합 PR의 최종 GitHub CI와 병합 가능 상태를 확인한다.

## 접수와 체리픽

| 항목 | 확인 |
| --- | --- |
| 작성자·대상 | `planet6897` · `devel` |
| 원 PR 변경 | 12파일, +154 / -6 |
| 접수 시 병합 가능 | 가능 |
| 관련 이슈 | 해결 [#10325](https://github.com/edwardkim/rhwp/issues/10325) |

- [원 PR #10341](https://github.com/edwardkim/rhwp/pull/10341) head `eda2b956a3e4df3f487ee6846c089b057182874f`, 적용 후 `cb11c80c065f7bd00c71d1e34d691f51ac2910e6`.
- devel 기준 `11c085913a0ea4bfbc80569028cd3b232a95c071`, 후보 `8e4413fe7a65cbbde2b19b1a55d1f066d404d2f4`, 리뷰어 `jangster77`.

## 변경과 판독

서명 줄 끝의 강제 배분을 없앴다. Mac의 실제 신명 태명조 OTF를 공급한 후보에서 굵은 음절당 전진이 약 0.05em 좁았다. 2024 인쇄의 제목과 서명 간격을 실측한 뒤 같은 원본 프로그램의 굵기 전진을 보완했다. Native와 WASM에서 99.92%이며 서명은 인장 안으로 들어가지 않는다.

## 검증 입력과 결과

데스크톱 한컴 2024의 Hancom PDF Print, 96dpi, 두 자리 raw 실루엣을 비교했다.

| 문서 | 경로 | 전체 쪽수 | 후보 최저 | 같은 Mac 기준 하락 |
| --- | --- | ---: | ---: | ---: |
| mapo | native | 1 | 99.92% | 0 |
| mapo | wasm | 1 | 99.92% | 0 |

## 검토 범위와 동일 조건 비교

원 PR은 서명이 인장을 넘던 문제를 해결했다. 통합 보정 `8e4413fe7a`는 실제 신명 태명조로 그릴 때만 기존 0.05em 굵기 전진을 적용한다. 한컴 인쇄의 글자 원점으로 근거를 확인했다. [보정 원인과 범위](../assets/integration_20261215_unassigned/10341-bold-advance.md)

최소 글꼴 환경의 집중 128건·전체 15,229건·Native Skia 314건을 통과했다. 일반 글꼴 환경의 보호 5,264개 쪽·출력 경로 조합에 하락·누락이 없다.
[로컬 검사 기록](../assets/integration_20261215_unassigned/local-verification.json) · [보호 전쪽 TSV](../assets/integration_20261215_unassigned/protected-pages.tsv) · [원 PR 제출표 대조](../assets/integration_20261215_unassigned/claims-final-comparison.json)

검토 커밋에서 파일 바이트와 SHA-256이 일치한 입력과 독립 기준을 다음 경로에서 확인했다.
[공개 입력 SHA-256 및 출력 출처](../assets/integration_20261215_unassigned/committed-inputs.json)

- `samples/issue10325/mapo_appointment_cell_empty_lane.hwp` · `pdf/issue10325/mapo_appointment_cell_empty_lane-2024.pdf` · Hwp 2024 13.0.0.564, Hancom PDF 1.3.0.404 Print, 1쪽

## 대표 증적

- mapo 1쪽 [Native 비교](../assets/integration_20261215_unassigned/10341/mapo/native/review_001.png) · [Native overlay](../assets/integration_20261215_unassigned/10341/mapo/native/overlay_001.png) · [WASM 비교](../assets/integration_20261215_unassigned/10341/mapo/wasm/review_001.png) · [WASM overlay](../assets/integration_20261215_unassigned/10341/mapo/wasm/overlay_001.png)

## Merge 후 contributor PR comment 계획

원 PR에 한국어 존댓말로 검토 결과와 통합 PR을 안내한다. 병합된 증적 커밋으로 고정한 raw PNG, review 및 overlay를 본문에 표시한다. 게시 전에 이미지 URL을 확인하고 `--body-file`로 게시한 뒤 API로 결과를 확인한다. [시각 검증과 게시 절차](../../manual/verification/visual_sweep_guide.md#github-merge-comment)

## 통합 병합과 CI

[통합 PR #10364](https://github.com/edwardkim/rhwp/pull/10364)의 최종 head `ac1d493eb94e41a93eb54ae49fe3eb9b9e15b008`에서 [Full CI](https://github.com/edwardkim/rhwp/actions/runs/49519745869)를 확인했다.
병합 커밋은 [`39e7ec4f1ec7d7fc591b7f1cd3bc10ffb152b0db`](https://github.com/edwardkim/rhwp/commit/39e7ec4f1ec7d7fc591b7f1cd3bc10ffb152b0db)다. 캐시 CI 변경이 포함되어 병합 후 기록은 옵션 2로 반영한다.
