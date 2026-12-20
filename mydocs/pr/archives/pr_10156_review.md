# PR #10156 검토 — 대형 CellBreak 표 성능과 이어받기 행 배치

## 판정

**메인테이너 보정 후 수용.** [통합 PR #10156](https://github.com/edwardkim/rhwp/pull/10156)은 turbobit 님의 두 원 PR을 merge commit으로 적용했다. 검토자와 통합 브랜치 작성자는 `edwardkim`이다. 기준 `devel`은 `1bba20e990bd61033342b83a9357049de132aec4`다.

| 원 PR | 확인한 제출 커밋 | 확인한 변경 |
| --- | --- | --- |
| [#10134](https://github.com/edwardkim/rhwp/pull/10134) | `fd0d692f127351b0e2cd2335d0518e89955db57d` | 저장 줄이 없는 표에서 재조판 호스트를 먼저 판정해 반복 측정을 줄였다. 성능 회귀 검사의 상한은 CI 실측을 근거로 60초로 조정했다. [원 PR CI](https://github.com/edwardkim/rhwp/actions/runs/48314944180) |
| [#10135](https://github.com/edwardkim/rhwp/pull/10135) | `169f37404943259367bc2cabcd1cbcd34f1a0eb7` | 셀 간격이 없는 CellBreak 표의 이어지는 조각에 100 HU를 예약하고 103·93 HU 경계를 검사하는 HWPX 및 독립 Print를 추가했다. [원 PR CI](https://github.com/edwardkim/rhwp/actions/runs/48403741068) |

두 적용 순서에서 제품 트리 `ca528d37dc774c58c8d7d4d0d869e7bc0aa54c8a`가 같았다. Native와 최적화 WASM은 병합 소스 `bbd7bf55303caf1ee8f5383e8f36f05e0693e1fa`로 출력했다. 메인테이너 커밋 `2b1c0978b1163f6259fbbfbe0412feb4cace37c0`은 회귀 검사 첫머리에 측정 시각·쪽별 결과·원본 근거를 추가했다. 제품 코드와 assertion은 이 보정 전후가 같다.

## 성능과 행 배치

- 52,694셀·5,277행 원본의 Native `dump-pages`는 기준 180.6~249.2초에서 #10134 적용 후 8.9~10.1초로 줄었다. 이 비교의 161쪽 출력은 바이트 단위로 같았다. 기준 두 번째 실행에는 다른 검증 부하가 있었다.
- 같은 호스트에서 최적화 WASM 공개 API의 문서 생성과 쪽수 조회를 한 번씩 측정했다. 기준 322.54초·161쪽에서 통합 후보 21.01초·162쪽으로 바뀌었다. 다른 검증도 병행된 계측이며, 브라우저 UI 응답 시간은 별도로 측정하지 않았다.
- `reflow_block_frames.rs`에서 호스트 여부를 먼저 선별해 호스트가 아닌 셀의 전체 표 측정을 건너뛴다. `continuation/fragment/budget.rs`에서 이어받기 조각의 100 HU를 물리 예산에 반영한다. 저장 줄을 사용하는 표에서 측정한 103 HU 대조군은 2쪽 27행·3쪽 10행, 93 HU 대조군은 5쪽 26행·6쪽 8행으로 독립 Print와 같다.
- 대형 원본은 두 렌더러가 한컴 2020 Print와 같은 162쪽을 만들었고 5,277행의 순서를 보존했다. 실제 40~41쪽과 경계 2·5쪽을 확대해 마지막 행·이어지는 행·표 테두리를 확인했다. 본문까지 둔 12쪽 대조군은 종료 행과 뒤 본문이 같은 순서로 놓였다. [원본·Print·전체 TSV·확대 비교](../assets/issue_2063_continuation_reserve/review-100hu/submission-evidence.md)

## 로컬·GitHub 검증

- 전체 Rust 회귀 14,868건, Native Skia 공식 검사 4,255건, 집중 회귀 6건이 통과했다. 포맷, Native·WASM32·워크스페이스 Clippy, 워크스페이스 빌드, suite policy도 통과했다.
- 독립 Print 96 dpi와 대조한 모든 대상에서 하락한 쪽을 판정할 수 있도록 전쪽 TSV를 보존했다. 대형 원본 최저는 Native 99.58%·fresh WASM 99.64%, 새 6쪽 대조군 최저는 Native 99.88%·fresh WASM 99.95%다. 대상 전쪽에서 98% 미만·누락·측정 불가가 0건이었다.
- 보호 Native·WASM 각 2,632쪽의 점수와 PNG가 기준 `devel`과 같다. 기존 정본 미달 Native 420쪽·WASM 201쪽과 농업직업교육 보고서의 대체 글꼴 진단은 이번 통합에서만 수용했다. 농업직업교육 보고서는 기준과 후보 모두 같은 문체부 계열 대체 글꼴을 공급했다. [공급 조건과 해시](../assets/issue_2063_continuation_reserve/review-100hu/submission-evidence.md) · [5,264행 비교표](../assets/issue_2063_continuation_reserve/review-100hu/protected-comparison.tsv)
- 코드 커밋 `4217868cbcdf9558be5d262aec4be10a67b83a39`에서 CI A~E·Native Skia·Lint와 최종 집계, Canvas Render Diff, Rust CodeQL, Adapter, Proptest, Print 영수증이 통과했다. GHAS CodeQL은 선택 검사에 따른 `neutral`이며 Rust 분석은 성공했다. 별도의 정책 감사가 같은 커밋에 성공을 게시했다. [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/48453604500/job/148851555747) · [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/48453604520) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/48453604411) · [정책 감사](https://github.com/edwardkim/rhwp/actions/runs/48458216685)
- 검토 기록 커밋의 필수 검사 결과와 최신 `devel` 병합 트리를 확인한 뒤 승인된 일반 병합을 진행한다.

## 병합 후 원 PR과 이슈의 완료 기록

- [#10134](https://github.com/edwardkim/rhwp/pull/10134)와 [#10092](https://github.com/edwardkim/rhwp/issues/10092)에 52,694셀 원본의 Native 전후 계측과 [40쪽 비교](../assets/issue_2063_continuation_reserve/review-100hu/visual/huge-p040-native-review.png)를 게시한다. 162쪽은 행 배치 수정까지 적용한 결과로 밝힌다.
- [#10135](https://github.com/edwardkim/rhwp/pull/10135)와 [#10133](https://github.com/edwardkim/rhwp/issues/10133)에 행 배치 검증과 [103 HU 경계 2쪽](../assets/issue_2063_continuation_reserve/review-100hu/visual/reserve-boundary-p002-wasm-review.png)·[93 HU 경계 5쪽](../assets/issue_2063_continuation_reserve/review-100hu/visual/reserve-boundary-p005-wasm-review.png)을 게시한다. #10135 리뷰에는 측정 근거 보완 SHA도 남긴다.
- `devel`의 병합 SHA에서 원 커밋과 증적을 확인한다. 이슈 두 건의 종료와 원 PR 두 건의 완료·리뷰 요청 해소를 확인한다.
