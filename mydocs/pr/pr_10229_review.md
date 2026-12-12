# PR #10229 리뷰 — 합성 줄의 표 앵커와 이월

## 최종 판정

**머지 보류.** 첫 행을 앞 쪽에 남길 수 있는 입력에서 표 전체가 다음 쪽으로 이동한다.

## 접수 정보

2026-12-12 · [planet6897의 #10229](https://github.com/edwardkim/rhwp/pull/10229) · [관련 이슈 #10183](https://github.com/edwardkim/rhwp/issues/10183) · 메인테이너 edwardkim 검토. 원 PR은 Open 상태이며 Draft가 아니다. 이슈는 열어 둔다.

- 원 브랜치 `task/10183-para-float-anchor-line`와 제출 커밋 `5274c115a546bd4e1d450cb66de0afc147dbe590`
- 기준 `devel` `79a41d31a336e2778406da6705b73ba9027b641f`와 네 건의 병합 시뮬레이션 `c30c9b0cc6a47d340097ef3d43c8c0fbbd572b26`
- 원 커밋의 [CI](https://github.com/edwardkim/rhwp/actions/runs/48921625644) 및 정책 검사 성공. 접수 시 병합 가능 상태였고 개별·순차 병합 시뮬레이션 모두 충돌이 없었다.

## 변경과 검토 범위

기여자가 보고한 로컬 21건 실패는 제출 커밋의 원격 CI에서 재현되지 않았다. 로컬에서도 이름을 식별한 기존 검사 10건과 신규 2건을 확인했다. 21건 전체의 개별 이름은 제출 기록만으로 확정하지 않았다. #1853의 52쪽도 별도 대조했다.

공개 문서를 발췌하거나 서식을 변경한 대조본은 진단에만 사용했다. 원본과 파생본의 결과를 구분하며, 각 PR의 단독 빌드 결과로 해석하지 않는다.

## 검증 입력과 결과

기준과 후보의 Native Skia는 release-test, 브라우저는 새 release WASM이다. 96 DPI에서 색상 경계 보정 전 2px 내용 실루엣 일치율을 비교했다. [입력·인쇄본 해시](assets/planet6897-20261212/sources.tsv)와 [쪽별 수치·PNG 해시](assets/planet6897-20261212/page-values.tsv)에 실제 결과를 기록했다. 빈 기준값은 기준 쪽수가 달라 전쪽 수치를 대조할 수 없는 경우다.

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

![왼쪽 한컴 인쇄, 오른쪽 Native 후보](assets/planet6897-20261212/10229-page2.png)

![왼쪽 한컴 인쇄, 오른쪽 Native 후보](assets/planet6897-20261212/inline-001.png)

![10229-page2-wasm 왼쪽 한컴, 오른쪽 브라우저 WASM](assets/planet6897-20261212/10229-page2-wasm.png)

[대조본과 한컴 2020 Print 확인 기록](assets/planet6897-20261212/diagnostics.tsv) · 원 PR에는 이 검토에서 만든 파생본이 포함되지 않는다. 실제 비교에 사용한 진단 입력과 PDF는 로컬 검토 폴더에 보존한다.

원래 증상이 좋아져도 위 경계의 이월·소유 관계를 확인하기 전에는 판정을 바꾸지 않는다. 보호 문서 24종의 공급본을 점검했으며 농업직업교육 보고서의 지정 MG.TTF가 없다. 보호 전쪽 검증, 예외 수용, 원격 승인·병합은 진행하지 않았다.

## Merge 후 contributor PR comment 계획

보완된 커밋에서 위 대조본과 원본, 대조군 및 정본 보호 문서를 다시 확인한 뒤 병합 여부를 정한다. 병합 후에는 원 PR과 관련 이슈에 검증 근거와 실제 반영 내역을 연결한다.
