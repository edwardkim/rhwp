# PR #11164 검토 — 문서 #562·#598·#531·#94: 이어받은 표의 끝 행, 올린 묶음 개체, 결재 표지, 쪽 첫 표 뒤 배치를 한글 인쇄본에 맞춘다

## 최종 판정

**메인터너 보정 후 수용 가능 — 아래 검토 범위 검증 완료.** CanvasKit에서 WMF 차트 안의 제한된 PNG를 재생할 수 있도록 검사했다.

보정 담당은 jangster77이다. 보정 커밋 [`6a98b8638d`](https://github.com/edwardkim/rhwp/commit/6a98b8638d7acea64ece6bc136d79acc150a9104)을 포함한 통합판에 한해 판정했다.

원 PR의 CI는 성공했다. GitHub가 보고한 병합 상태는 `MERGEABLE`이다. [통합 검증](../assets/integration_11148_11193_20261230/README.md)의 코드 `c28c1d7b6e39602f3fee9d26159624b674c04126`를 기준으로 검토했다. 통합 PR의 원격 CI와 병합은 별도 절차다.

## 접수 정보

- [원 PR #11164](https://github.com/edwardkim/rhwp/pull/11164) · @planet6897 · `devel` · 검토자 jangster77
- 원본 `f2d5fa6e16ec3289d72bb30973f35431916ec52c` · 기준 `b0540a9e58e4acf35e74bce091184591ba80a75b`
- 적용 커밋 `607b238ea867`, `78f68576fecf` · 직접 인쇄 대조 빌드 `bfdf013f1f71a48d81718813d0cf9177e6183cec`
- 외부 참조 [planet6897/rhwp-issue-docs#562](https://github.com/planet6897/rhwp-issue-docs/issues/562), 외부 참조 [planet6897/rhwp-issue-docs#598](https://github.com/planet6897/rhwp-issue-docs/issues/598), 외부 참조 [planet6897/rhwp-issue-docs#531](https://github.com/planet6897/rhwp-issue-docs/issues/531), 외부 참조 [planet6897/rhwp-issue-docs#94](https://github.com/planet6897/rhwp-issue-docs/issues/94)

## 변경과 검토 범위

이어지는 표의 끝 행, 묶음 개체를 올린 양, 결재 표지와 쪽 첫 표 뒤 문단의 시작 위치를 각각 검사한다.

## 검증 입력과 결과

검사 파일

- [docs_562_closing_line_group_top_and_cover.rs](../../../tests/cases/docs_562_closing_line_group_top_and_cover.rs)

| 입력 | 한컴 인쇄본 | 쪽수 |
|---|---|---:|
| [ansan-health-plan-report.hwp](../../../samples/docs562/ansan-health-plan-report.hwp) | [ansan-health-plan-report-2020.pdf](../../../pdf/docs562/ansan-health-plan-report-2020.pdf) | 7 |
| [graduate-employment-press-release.hwp](../../../samples/docs562/graduate-employment-press-release.hwp) | [graduate-employment-press-release-2020.pdf](../../../pdf/docs562/graduate-employment-press-release-2020.pdf) | 11 |
| [postal-elderly-care-review.hwp](../../../samples/docs562/postal-elderly-care-review.hwp) | [postal-elderly-care-review-2020.pdf](../../../pdf/docs562/postal-elderly-care-review-2020.pdf) | 86 |
| [training-survey-proposal.hwp](../../../samples/docs562/training-survey-proposal.hwp) | [training-survey-proposal-2020.pdf](../../../pdf/docs562/training-survey-proposal-2020.pdf) | 28 |

[입력·PDF 해시](../assets/integration_11148_11193_20261230/inputs.tsv) · [전쪽 수치](../assets/integration_11148_11193_20261230/scores.tsv) · [원 PR 대조](../assets/integration_11148_11193_20261230/recheck.tsv) · [검증 글꼴](../assets/integration_11148_11193_20261230/fonts.tsv)

| 문서 | 대표 쪽 | Native 최저 | fresh WASM 최저 |
|---|---:|---:|---:|
| ansan-health-plan-report-2020 | 1 | [99.48% (4쪽)](../assets/integration_11148_11193_20261230/cases/11164-ansan-health-plan-report-2020/native/review_004.png) | [99.47% (4쪽)](../assets/integration_11148_11193_20261230/cases/11164-ansan-health-plan-report-2020/wasm/review_004.png) |
| graduate-employment-press-release-2020 | 9 | [99.18% (2쪽)](../assets/integration_11148_11193_20261230/cases/11164-graduate-employment-press-release-2020/native/review_002.png) | [99.22% (2쪽)](../assets/integration_11148_11193_20261230/cases/11164-graduate-employment-press-release-2020/wasm/review_002.png) |
| postal-elderly-care-review-2020 | 65 | [98.45% (62쪽)](../assets/integration_11148_11193_20261230/cases/11164-postal-elderly-care-review-2020/native/review_062.png) | [98.45% (62쪽)](../assets/integration_11148_11193_20261230/cases/11164-postal-elderly-care-review-2020/wasm/review_062.png) |
| training-survey-proposal-2020 | 10 | [99.69% (28쪽)](../assets/integration_11148_11193_20261230/cases/11164-training-survey-proposal-2020/native/review_028.png) | [99.74% (28쪽)](../assets/integration_11148_11193_20261230/cases/11164-training-survey-proposal-2020/wasm/review_028.png) |

인쇄 대조 빌드는 `bfdf013f1f71a48d81718813d0cf9177e6183cec`, Studio의 CanvasKit 준비 보정 빌드는 `e9bbb0bdfd0dbb625f9ddd84dd444385779edd3e`이다.

## 시각 증적과 남은 차이

차트의 WMF에 클립을 적용한 내부 PNG가 들어 있다. 임의의 외부 그림을 허용하지 않도록 크기와 형식을 제한했다. [재생 조건](../../tech/investigations/integration_11148_11193_20261230/canvaskit.md)

- Native 132쪽 중 최저 98.45%는 `11164-postal-elderly-care-review-2020` 62쪽이다. 동일 기준판 대비 하락 0쪽, 2%p 초과 하락 0쪽.
- fresh WASM 132쪽 중 최저 98.45%는 `11164-postal-elderly-care-review-2020` 62쪽이다. 동일 기준판 대비 하락 0쪽, 2%p 초과 하락 0쪽.

## Merge 후 contributor PR comment 계획

[전쪽 판정](../assets/integration_11148_11193_20261230/scores.tsv)과 위 표의 문서별 대표 쪽을 원 PR 주장과 연결한다. 두 출력 경로의 비교·겹침 그림을 `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/integration_11148_11193_20261230/cases/<문서>/<경로>/overlay_NNN.png` 형식으로 고정한다. 병합 뒤 파일 접근을 확인하고 직접 판독한 결과를 `--body-file`로 게시한 뒤 API로 다시 읽어 확인한다.
