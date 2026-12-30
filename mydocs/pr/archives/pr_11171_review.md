# PR #11171 검토 — 문서 #249: 같은 저장 위치에 겹친 그림 줄을 칸 높이에 한 번만 계산

## 최종 판정

**승인 — #11167 해결 범위 검증 완료.**

원 PR의 CI는 성공했다. GitHub가 보고한 병합 상태는 `MERGEABLE`이다. [통합 검증](../assets/integration_11148_11193_20261230/README.md)의 코드 `c28c1d7b6e39602f3fee9d26159624b674c04126`를 기준으로 검토했다. 통합 PR의 원격 CI와 병합은 별도 절차다.

## 접수 정보

- [원 PR #11171](https://github.com/edwardkim/rhwp/pull/11171) · @planet6897 · `devel` · 검토자 jangster77
- 원본 `ca4168bb06e1881a4e5b8521755564b0d4ec003e` · 기준 `b0540a9e58e4acf35e74bce091184591ba80a75b`
- 적용 커밋 `1efd482657cd` · 직접 인쇄 대조 빌드 `bfdf013f1f71a48d81718813d0cf9177e6183cec`
- 종료 요청 [#11167](https://github.com/edwardkim/rhwp/issues/11167)

## 변경과 검토 범위

같은 위치에 겹친 그림 줄을 한 번만 높이에 더하고 서로 다른 위치에 놓인 그림 줄의 높이는 유지하는지 확인한다.

## 검증 입력과 결과

검사 파일

- [issue_11167_overlapped_picture_lines.rs](../../../tests/cases/issue_11167_overlapped_picture_lines.rs)

| 입력 | 한컴 인쇄본 | 쪽수 |
|---|---|---:|
| [coast_guard_press_release.hwp](../../../samples/issue11167/coast_guard_press_release.hwp) | [coast_guard_press_release-2024.pdf](../../../pdf/issue11167/coast_guard_press_release-2024.pdf) | 2 |

[입력·PDF 해시](../assets/integration_11148_11193_20261230/inputs.tsv) · [전쪽 수치](../assets/integration_11148_11193_20261230/scores.tsv) · [원 PR 대조](../assets/integration_11148_11193_20261230/recheck.tsv) · [검증 글꼴](../assets/integration_11148_11193_20261230/fonts.tsv)

| 문서 | 대표 쪽 | Native 최저 | fresh WASM 최저 |
|---|---:|---:|---:|
| coast_guard_press_release-2024 | 2 | [99.99% (2쪽)](../assets/integration_11148_11193_20261230/cases/11171-coast_guard_press_release-2024/native/review_002.png) | [99.99% (2쪽)](../assets/integration_11148_11193_20261230/cases/11171-coast_guard_press_release-2024/wasm/review_002.png) |

인쇄 대조 빌드는 `bfdf013f1f71a48d81718813d0cf9177e6183cec`, Studio의 CanvasKit 준비 보정 빌드는 `e9bbb0bdfd0dbb625f9ddd84dd444385779edd3e`이다.

## 시각 증적과 남은 차이

- Native 2쪽 중 최저 99.99%는 `11171-coast_guard_press_release-2024` 2쪽이다. 동일 기준판 대비 하락 0쪽, 2%p 초과 하락 0쪽.
- fresh WASM 2쪽 중 최저 99.99%는 `11171-coast_guard_press_release-2024` 2쪽이다. 동일 기준판 대비 하락 0쪽, 2%p 초과 하락 0쪽.

## Merge 후 contributor PR comment 계획

[전쪽 판정](../assets/integration_11148_11193_20261230/scores.tsv)과 위 표의 문서별 대표 쪽을 원 PR 주장과 연결한다. 두 출력 경로의 비교·겹침 그림을 `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/integration_11148_11193_20261230/cases/<문서>/<경로>/overlay_NNN.png` 형식으로 고정한다. 병합 뒤 파일 접근을 확인하고 직접 판독한 결과를 `--body-file`로 게시한 뒤 API로 다시 읽어 확인한다.
