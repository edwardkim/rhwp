# PR #9808 검토 — #9806 원 PR 시각 재대조와 저장 제목 공백 복원

## 판정 및 범위

[#9806](https://github.com/edwardkim/rhwp/pull/9806)에 포함된 네 원 PR의 제출 TSV 542행과
0465 원본 전쪽 120행을 대조했다. 662행 모두 98% 이상이며 최저값은 98.07%다.
원 PR과 동일한 조건에서 실제 하락하거나 빠진 대응 쪽은 없었다.
[전쪽 TSV](../assets/pr9806_original_fidelity_20261203/comparison.tsv) · [입력·PDF·글꼴·출력 증적](../assets/pr9806_original_fidelity_20261203/cases.json)

| 원 PR의 개별 기록 | 제출 행 | 과거 점수보다 낮은 행 | 동일 조건의 실제 하락 |
| --- | ---: | ---: | ---: |
| [#9687](pr_9687_review.md) | 16 | 0 | 0 |
| [#9708](pr_9708_review.md) | 516 | 18 | 0 |
| [#9730](pr_9730_review.md) | 6 | 0 | 0 |
| [#9751](pr_9751_review.md) | 4 | 0 | 0 |

#9708의 18행은 원 PR head와 후보에 같은 원본·기준 PDF·실제 글꼴·출력 경로를 적용해
재산출했을 때 각각의 RHWP PNG와 기준 PDF PNG가 일치했다. 과거 제출 수치와 재측정 수치를
TSV에 함께 보존했다. 기준은 데스크톱 한컴 2020·2024의 Hancom PDF Print다. 07612와 208156은
한컴 2020 Print로 다시 출력해 양쪽 head에 같은 PDF를 사용했다. [PDF 영수증](../assets/pr9806_original_fidelity_20261203/hancom-print.json)

## 메인터너 보정

- #9708의 05037 응시원서에서 글자취급 표가 다음 저장 줄을 단독으로 차지하면 앞 줄의 양쪽 정렬 여분을
  원문 공백에 배분한다. 수신처 원점은 약 280.2px에서 315.6px로 이동했고 한컴 Print는 약 315.0px다.
  1쪽 Native는 98.39%에서 99.52%, fresh WASM은 98.41%에서 99.53%로 올랐다.
  [Native review](../assets/pr9806_original_fidelity_20261203/direct/native/tac_table_after_decoration/review-001.png) · [Native overlay](../assets/pr9806_original_fidelity_20261203/direct/native/tac_table_after_decoration/overlay-001.png) · [WASM review](../assets/pr9806_original_fidelity_20261203/direct/wasm/tac_table_after_decoration/review-001.png) · [WASM overlay](../assets/pr9806_original_fidelity_20261203/direct/wasm/tac_table_after_decoration/overlay-001.png)
- #9730 발췌본에서 문서가 지정한 한컴바탕 대체 글꼴의 제목 반각 공백 폭을 복원했다. 1쪽은 두 출력 모두
  100.00%며 3쪽 전체 최저는 Native 99.61%, fresh WASM 99.62%다. 0465 원본 60쪽은 두 출력에서
  devel보다 낮은 쪽이 없다.
  [Native review](../assets/pr9806_original_fidelity_20261203/direct/native/9730/review-001.png) · [Native overlay](../assets/pr9806_original_fidelity_20261203/direct/native/9730/overlay-001.png) · [WASM review](../assets/pr9806_original_fidelity_20261203/direct/wasm/9730/review-001.png) · [WASM overlay](../assets/pr9806_original_fidelity_20261203/direct/wasm/9730/overlay-001.png)
- #9708의 두 표 발췌본에는 원본이 요청한 신명 계열 글꼴을 공급했다. 대상 WASM 2쪽과 3쪽은
  모두 100.00%였고, 원 PR·devel·후보의 각 발췌본 전쪽이 같은 조건에서 일치했다.
  [글꼴 공급 검증](../assets/pr9806_original_fidelity_20261203/qualified-fixture-programs.json)

응시원서 1쪽의 ㊞ 안내 점선 사각형은 한컴 인쇄본보다 길다. 해당 영역의 Native PNG와 렌더 트리 좌표는
기존 devel과 일치했고, 이번 보정 범위에서 제외했다. [해당 쪽 overlay](../assets/pr9806_original_fidelity_20261203/direct/native/tac_table_after_decoration/overlay-001.png)

## 검증 기록

- 검증 소스 `525656ca71e6460fe7453f737978b6511237c4c3`, 비교 기준 `4ea53b57472089287c0defbb5d28a0a87e54d2bb`, 증적을 포함한 코드 CI head `f6daa900d5540235822158a0b553214dab14dda3`.
  [코드 CI](https://github.com/edwardkim/rhwp/actions/runs/47122471533)에서 Build & Test, Native Skia, Lint가 통과했다. 완료 검사 32개가 성공했고 7개는 조건부 생략됐다.
- [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/47122471596), [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/47122471525),
  [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/47122471439),
  [Proptest roundtrip](https://github.com/edwardkim/rhwp/actions/runs/47122471550),
  [Print receipt index](https://github.com/edwardkim/rhwp/actions/runs/47122471558)도 동일 head에서 완료됐다.
- macOS 최소 글꼴의 전체 회귀 14,454건과 Native Skia 4,236건을 통과했다.
  기존 합성 fixture를 읽을 수 있도록 격리 범위를 교정한 뒤 전체를 실행했다.
  [글꼴 격리 조건](../assets/pr9806_original_fidelity_20261203/minimal-font-environment.json)
- 정본 보호문서 Native 2,023쪽과 fresh WASM 2,023쪽이 기존 점수를 유지했다. 기여자 공통 보호 8건도 통과했다.
  [정본 보호 결과](../assets/pr9806_original_fidelity_20261203/protected/summary.json) · [기여자 공통 결과](../assets/pr9806_original_fidelity_20261203/contributor/summary.json)
- 스튜디오에서 보정 문서 2종의 Canvas2D·CanvasKit과 화면·인쇄 경로 12개를 확인했다.
  대조군 #9687의 기존 CanvasKit 글꼴 준비 오류는 devel과 동일하게 재현됐다.
  [실제 Studio 출력 기록](../assets/pr9806_original_fidelity_20261203/studio.json)

## 최종 병합과 후속 기록

문서 기록이 포함된 최종 head의 CI와 병합 가능 상태를 확인한 뒤 병합한다. 원 PR 네 건의 기존
검토 댓글에 병합 SHA로 고정한 최신 review·overlay, TSV를 반영한다. 이미 닫힌 원 PR과 이슈의 상태를 확인한다.
