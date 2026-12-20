# PR #10229 리뷰 — 합성 줄의 표 앵커와 이월

## 최종 판정

**메인테이너 보정 후 수용 및 병합 완료 — #10183 해결 범위의 로컬 검증 완료.** 2026-12-13 KST. 표의 첫 행·병합 칸 끝 행·후속 글줄을 각자 수용 가능한 단에서 처리한다. 원본과 파생본 24건 54쪽이 Native와 WASM 모두 100.00%다. 별도 #1853 대조군은 각 52쪽 최저 98.39%다. 원 PR의 앵커 뒤 공백 분배가 농업직업교육 보고서 272쪽의 글자를 한컴 위치에 가깝게 옮겼다.

[네 건을 함께 검증한 결과](../assets/planet6897-20261212/maintainer/final/README.md)에서 제품 소스 `05762c0e07`과 검사 커밋 `3d7eb2baa0`을 구분했다. [정본 대조](../assets/planet6897-20261212/maintainer/final/protected-review.md)에서 처음 요구한 농업직업교육 보고서 전쪽 일치는 충족하지 못했다. 2026-12-13에 작업지시자가 차이를 확인한 뒤 이번 통합본에 한해 기존 미달 684행과 보고서 272·541쪽의 두 출력 4행을 수용했다. 이후 메인테이너 보정본의 통합 PR 제출을 승인했다. [제출 파일과 검증 내역](../assets/planet6897-20261212/submit/README.md)에 원본과 파생 입력, 한컴 인쇄본, 양쪽 출력의 전쪽 TSV를 기록했다.

2026-12-13 KST에 원 커밋 [`5274c115a5`](https://github.com/edwardkim/rhwp/commit/5274c115a546bd4e1d450cb66de0afc147dbe590)을 보존한 [PR #10250](https://github.com/edwardkim/rhwp/pull/10250)이 [검토 및 셀프 리뷰](pr_10250_review.md)를 거쳐 [`1a62728a8d`](https://github.com/edwardkim/rhwp/commit/1a62728a8da0848612b1c38f796487bebea1524f)으로 병합됐다.

## 최초 검토 당시 판정

**머지 보류.** 첫 행을 앞 쪽에 남길 수 있는 입력에서 표 전체가 다음 쪽으로 이동한다.

## 접수 당시 정보

2026-12-12 · [planet6897의 #10229](https://github.com/edwardkim/rhwp/pull/10229) · [관련 이슈 #10183](https://github.com/edwardkim/rhwp/issues/10183) · 메인테이너 edwardkim 검토. 접수 시 원 PR은 Open 상태였으며 Draft가 아니다. 이슈는 열어 둔다.

- 원 브랜치 `task/10183-para-float-anchor-line`와 제출 커밋 `5274c115a546bd4e1d450cb66de0afc147dbe590`
- 기준 `devel` `79a41d31a336e2778406da6705b73ba9027b641f`와 네 건의 병합 시뮬레이션 `c30c9b0cc6a47d340097ef3d43c8c0fbbd572b26`
- 원 커밋의 [CI](https://github.com/edwardkim/rhwp/actions/runs/48921625644) 및 정책 검사 성공. 접수 시 병합 가능 상태였고 개별·순차 병합 시뮬레이션 모두 충돌이 없었다.

## 변경과 검토 범위

기여자가 보고한 로컬 21건 실패는 제출 커밋의 원격 CI에서 재현되지 않았다. 로컬에서도 이름을 식별한 기존 검사 10건과 신규 2건을 확인했다. 21건 전체의 개별 이름은 제출 기록만으로 확정하지 않았다. #1853의 52쪽도 별도 대조했다.

공개 문서를 발췌하거나 서식을 변경한 대조본은 진단에만 사용했다. 원본과 파생본의 결과를 구분하며, 각 PR의 단독 빌드 결과로 해석하지 않는다.

## 검증 입력과 결과

기준과 후보의 Native Skia는 release-test, 브라우저는 새 release WASM이다. 96 DPI에서 색상 경계 보정 전 2px 내용 실루엣 일치율을 비교했다. [입력·인쇄본 해시](../assets/planet6897-20261212/sources.tsv)와 [쪽별 수치·PNG 해시](../assets/planet6897-20261212/page-values.tsv)에 실제 결과를 기록했다. 빈 기준값은 기준 쪽수가 달라 전쪽 수치를 대조할 수 없는 경우다.

| 문서 | 출력 | 기여자 제출 | 로컬 병합 후보 | 기준과 다른 PNG | 기준보다 하락 |
| --- | --- | --- | --- | --- | --- |
| anchor_line_split_host.hwpx | native | 1쪽, 최저 100.00% | 1쪽, 최저 99.76% | 1쪽 | 0쪽 |
| anchor_line_split_host.hwpx | wasm | 1쪽, 최저 100.00% | 1쪽, 최저 97.88% | 1쪽 | 0쪽 |
| anchor_line_inline_float.hwpx | native | 2쪽, 최저 100.00% | 2쪽, 최저 99.56% | 2쪽 | 0쪽 |
| anchor_line_inline_float.hwpx | wasm | 2쪽, 최저 100.00% | 2쪽, 최저 99.67% | 2쪽 | 0쪽 |
| issue1853_caption_precedes_body_split.hwpx | native | 52쪽, 최저 98.76% | 52쪽, 최저 97.35% | 0쪽 | 0쪽 |
| issue1853_caption_precedes_body_split.hwpx | wasm | 52쪽, 최저 98.57% | 52쪽, 최저 98.58% | 0쪽 | 0쪽 |

최초 후보에서 직접 빌드한 라이브러리로 최소 글꼴 5개 환경에서 실행한 집중 검사 26건은 모두 통과했다. Git 공백 검사와 Rust 서식·테스트 목록·단위 검사 정책 검사도 통과했다.
Cargo nextest 결과는 `Summary [  17.069s] 34 tests run: 34 passed, 7470 skipped`이다.

## 시각 증적과 남은 차이

공개 `anchor_line_split_host.hwpx`의 용지 높이만 조정했다. 기준은 2쪽이고 한컴과 후보는 3쪽이다. 한컴은 첫 행을 1쪽에 두고 나머지를 2쪽에서 잇지만, 후보는 표 전체를 2쪽에 놓는다. 2쪽 본문은 y=22.7px에서 시작하며 후보 표 상단은 y=13.7px이다. 이 진단 PDF의 실제 용지는 399×595pt로 원본의 595.28×400pt와 다르다. 2쪽 Native 26.23%에는 오른쪽 잘림이 포함돼 조판 단독 점수로 쓰지 않는다. 세로 배치와 행 소속은 A4를 유지하고 아래 여백만 바꾼 대조본에서 다시 확인한다. `float_placement/split_host.rs`에서 구한 이전 줄의 상대 간격이 이월한 표에 남는 경로와, `typeset/table/block/split_host.rs`에서 실제로 수용할 수 있는 첫 행을 확인한다. 쪽이 바뀔 때 측정과 배치가 같은 행 범위와 원점을 쓰도록 한다.

![왼쪽 한컴 인쇄, 오른쪽 Native 후보](../assets/planet6897-20261212/10229-page2.png)

![왼쪽 한컴 인쇄, 오른쪽 Native 후보](../assets/planet6897-20261212/inline-001.png)

![10229-page2-wasm 왼쪽 한컴, 오른쪽 브라우저 WASM](../assets/planet6897-20261212/10229-page2-wasm.png)

[대조본과 한컴 2020 Print 확인 기록](../assets/planet6897-20261212/diagnostics.tsv) · 원 PR에는 이 검토에서 만든 파생본이 포함되지 않는다. 최종 수용 근거로 쓴 파생본과 인쇄 PDF는 통합 브랜치의 검증 자료에 포함했다.

이 단계의 판정은 보완 전 통합본을 대상으로 했다. 최종 보호 검증 결과는 위의 재검토에 기록했다.

## 기여자 후속 확인 요청

2026-12-13 01:07:17 KST에 [원 PR 댓글](https://github.com/edwardkim/rhwp/pull/10229#issuecomment-7655233753)을 게시했다. 로컬 실패 중 파일 누락을 제외한 기존 검사 두 건이 다시 실패하면 비교한 커밋, 명령, 검사 이름과 실제값을 공유하도록 요청했다. 농업직업교육 보고서 272쪽의 앵커 뒤 공백과 일반 문단의 선두 공백을 구분하도록 안내했다. 원 브랜치에 추가 커밋을 요청하지 않았다.

## Merge 후 contributor PR comment 계획

[원 기여](https://github.com/edwardkim/rhwp/pull/10229)에 대한 종료 리뷰에서 [이슈 #10183](https://github.com/edwardkim/rhwp/issues/10183)의 해결 범위와 메인테이너 보정 [`05762c0e07`](https://github.com/edwardkim/rhwp/commit/05762c0e070734f4640d10342166d3786016dbca)의 근거를 구분한다. [보완본 확대 비교](../assets/planet6897-20261212/maintainer/final/compat29-45800-after500-001.png) · [게시 그림과 해시](../assets/planet6897-20261212/closure/panels.tsv)

저장된 줄 정보가 없는 문단에서 표 앞의 줄은 유지되고 표와 겹치는 뒤쪽 줄만 아래로 이동합니다. 글자처럼 취급한 표가 같은 문단에 있는 경우와 여러 줄 사이에 자리차지 표가 있는 경우를 공개 재현본으로 확인했습니다. 표가 단을 넘을 때 마지막 행과 문단 뒤 간격을 함께 계산하면 들어갈 행까지 이월됐습니다. 필요한 높이가 1,584 HWPUNIT인 네 칸은 1,578이 남으면 다음 쪽으로 넘어가고 1,588이 남으면 첫 쪽에 남습니다. 공개 표본과 대조본 24종 54쪽은 두 경로 모두 100.00%였습니다. 별도 52쪽 대조군의 최저값은 두 경로 모두 98.39%였습니다.

[Visual Sweep 비교 절차](https://github.com/edwardkim/rhwp/blob/devel/mydocs/manual/verification/visual_sweep_guide.md#github-merge-comment)에 따른 비교다. 한컴 2020 인쇄본을 96 DPI에서 비교했습니다. 수치는 Native Skia / 새로 빌드한 브라우저 WASM 순서이며 단위는 %입니다. 실루엣은 2px 허용 반경을 적용한 값입니다. 전체 픽셀과 내용 픽셀의 자동 일치율은 보조값이며 실제 배치는 확대한 그림으로 판독했습니다. 첫 열의 각 입력에 대해 90% 미만과 누락은 두 경로 모두 0쪽이다.

| 입력과 쪽 | 90% 미만 / 전체 쪽 | 실루엣 | pixel match | visual_accuracy_proxy_percent |
|---|---:|---:|---:|---:|
| 여러 줄 문단 1쪽 | 0 / 1 | 100.00 / 100.00 | 96.94 / 96.86 | 60.41 / 59.75 |
| 인라인 표가 있는 문단 1쪽 | 0 / 2 | 100.00 / 100.00 | 96.84 / 96.71 | 50.75 / 49.33 |
| 인라인 표가 있는 문단 2쪽 | 0 / 2 | 100.00 / 100.00 | 99.09 / 98.97 | 65.31 / 61.78 |
