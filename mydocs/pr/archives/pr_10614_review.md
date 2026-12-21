# [PR #10614](https://github.com/edwardkim/rhwp/pull/10614) 새 표의 지정 높이 보존 셀프 리뷰

2026-12-21 · edwardkim · [이슈 #10605](https://github.com/edwardkim/rhwp/issues/10605) · [구현 계획](../../plans/task_m100_10605_impl.md) · [결과 보고서](../../report/task_m100_10605_report.md)

## 판정

검토한 코드와 검증 자료를 수용한다. 기준은 `f6b98eddf30265ef308cd05471065ca655442e9b`, 코드와 증적을 포함한 제출 커밋은 `43964597c032a323b217a5f23a15220eea8e1002`다. 이 리뷰와 오늘할일을 추가한 커밋의 필수 검사와 병합 가능 여부를 다시 확인한 뒤 일반 병합한다.

## 원인과 보정

- #9598 연동에서 찾은 문제다. 새 표의 안 여백만으로 계산한 초기 칸 높이에 글줄 높이가 빠져 있어, 그 차이를 표 바깥의 여유분으로 간주하면 저장 시 지정 높이가 줄었다. 초기 2,564에서 3,284로 늘린 경우 첫 칸에 ‘가’를 입력하면 2,564로 돌아갔다.
- `src/native_host/table_object.rs`에서 새 표의 전체 높이를 행 높이와 셀 간격으로 나눈다. `src/renderer/float_placement.rs`의 새 표 판정을 저장 경로와 공유한다. `table_ops.rs`에서 전체 크기 지정 시 이전 여유분을 더하지 않고, `grown_table_heights.rs`에서 누적 행 높이에 빠진 위아래 간격을 포함한다. 선언 높이와 실제 칸 높이를 모두 확인했다. 분할·이어받기나 구역별 소유 규칙은 바꾸지 않았다.
- 이전 #10448 보정을 제거하는 방식은 외곽 높이만 맞고 칸 높이가 남았다. 작은 글꼴의 기존 저장 규칙과 원래 Native 검사 기대값을 유지했다. 2행 3열 저장본의 각 열에서 칸 높이 합과 간격의 합을 추가로 확인했다. 기존 문서를 다시 연 뒤 조절한 경우에는 칸과 선언 높이가 다를 수 있다. 이번 범위는 최소 내용 높이를 충족하는 새 표다.

## 검증과 수용 범위

- [저장 대조](../../report/assets/issue10605/roundtrip.tsv)와 [독립 인쇄 자료](../../report/assets/issue10605/README.md)에서 Linux와 Mac의 22개 조합을 비교했다. 7가지 조건의 HWP와 HWPX 인쇄본은 각 쌍의 288dpi 회색조 화상이 같았다. 두 형식의 재열기와 반복 저장에서 3,284가 유지됐다. 스크립트를 끈 HWP 인쇄는 보조 자료로 구분했다.
- 빌드 소스 `de6aa6bcc48ad099a4c47be07ee6c4cb952bd561`. [전쪽 측정](../../report/assets/issue10605/visual.tsv)은 9개 입력, Native Skia와 최적화 WASM 각 10쪽, 96dpi·2px 실루엣 최저 100.00%였다. 첫 칸 글자와 행의 경계, 간격 240을 준 표의 안팎 괘선을 확대 판독했다. 가는 선의 농도와 가장자리 차이는 남는다. [대표 화면 지표](../assets/issue_10605_table_height/panels.tsv)에 픽셀 일치율과 실루엣 값을 구분했다.
- [보호 문서 5,264쌍](../../report/assets/issue10605/protected-compared.tsv)의 점수와 PNG는 모두 같았다. 최초 기준 WASM 빌드가 후보 캐시를 재사용해 폐기하고 기준 소스를 다시 컴파일했다. [측정 목록](../assets/issue_10605_table_height/protected.tsv)에는 다시 만든 두 빌드의 결과만 포함했다. 농업직업교육 보고서에 한해 양쪽 모두 `MunhwaGothicStd-Regular.otf`를 공급했다. 두 렌더러 각각 609쪽 일치를 확인했다. 기존 미달 Native 431쪽, WASM 210쪽에만 이번 승인을 적용했다. 공식 기준 변경이나 새 하락은 없다.
- 최소 글꼴 Rust 15,736건, 집중 56건, Native Skia 4,259건, fmt·Clippy·workspace 빌드, 검사 목록, 인쇄 영수증 검사를 통과했다. [실행 범위와 SHA-256](../../report/task_m100_10605_report.md#제출-검증)을 함께 확인했다.

## 원격 검증

제출 커밋의 검사 33개 성공, 6개 조건부 생략, 실패와 대기 0개를 확인했다. [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/50760854169/job/156652822412), [Canvas](https://github.com/edwardkim/rhwp/actions/runs/50760853796), [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/50760854018), [Adapter](https://github.com/edwardkim/rhwp/actions/runs/50760853994), [Proptest](https://github.com/edwardkim/rhwp/actions/runs/50760854437), [인쇄 영수증](https://github.com/edwardkim/rhwp/actions/runs/50760853666)이 통과했다. [초기 권고용 실행](https://github.com/edwardkim/rhwp/actions/runs/50760853247)은 작업 생성 전 `startup_failure`로 끝났다. 같은 코드 커밋의 [최종 CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/50765511280)는 위 기준의 Full 모드에서 성공했다.

## Merge 후 contributor PR comment 계획

#10614는 메인테이너가 직접 제출한 수정이다. 관련 #9598에는 앱 수용 결과와 이 수정의 관계를 구분한다. 별도 게시 시 [비교 절차](../../manual/verification/visual_sweep_guide.md#github-merge-comment)와 위 전쪽 결과, 한계, 첫 칸과 괘선 판독을 함께 안내한다. 로컬 `output/task-10605/submit/proof-{native,wasm}`에서 고른 [대표 화면](../assets/issue_10605_table_height/)은 `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/issue_10605_table_height/{native,wasm}/{text,gap}-hwpx-{review,overlay}.png`에 병합 SHA를 적용한다. 게시 승인이 있으면 UTF-8 본문 파일을 사용해 올리고 API로 글과 그림을 확인한다.
