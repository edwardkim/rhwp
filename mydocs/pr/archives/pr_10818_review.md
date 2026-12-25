# PR #10818 검토 — 수정: 호환 PDF의 글자층에 낱말 사이 공백 보존

## 최종 판정

**승인** 원 head `792f7a760f262aa756ffd5aa939ed47aa952392f`와 통합 검증 코드 `0ea7474847f139aba9ab5eb4295aedbf98a7e65b`를 구분했다. 병합 전 조건은 통합 CI 통과와 원 PR head 일치다.

## 접수와 적용

| 원 PR | 작성자 | 원 기준 | 변경 규모 | 접수 시 병합 상태 |
| --- | --- | --- | --- | --- |
| [#10818](https://github.com/edwardkim/rhwp/pull/10818) | jwgo | `1426961dae8170a432b3dfe3b4db5450a903c392` | 4파일 +154 −4 | MERGEABLE |

통합 기준 `dd02c9d02b92115294c81d1a57dc735cced24d2e`에서 검토자 jangster77 배정을 확인한 뒤 적용했다. 작성자와 원 커밋을 대조했다.

- `792f7a760f26` → `2cc4206c57e7`

## 수정 내용과 검증

기본 PDF 출력에서 공백을 독립 글자로 만들면 usvg가 잉크 없는 요소를 제거한다. 같은 기준선에서 앞 문자에 공백을 붙이고 폭이 지정된 글자는 안쪽 tspan으로 묶는다. 가운데·오른쪽 기준 문자에는 적용하지 않는다. 호환 PDF 출력에만 적용한다.

[검증 문서](../../../samples/issue9213/labor-survey-2022h1-caption-ladder.hwpx)의 첫 3쪽에서 PyMuPDF가 읽은 실제 공백 수는 0 → 272개였다. 공백을 제외한 문자는 1,176개로 같다. 한컴 2020 PDF는 공백 279개와 기타 문자 1,166개다. 원 PR의 pdf_oxide와 집계 도구가 달라 같은 집계 안에서만 비교한다. 32쪽의 기본 PDF 래스터와 공백을 제외한 글자열, Screen·Print SVG를 각각 확인했다. [쪽별 해시](../assets/oldest-batch36-20261225/10818/compare.json) · [문자층 회귀](../../../tests/cases/pdf_word_spaces.rs)

[도형 저장본](../../../tests/fixtures/issue_10790/row-probe-after.hwpx)을 입력한 글꼴 관측은 기준판에서 조판 83자와 글리프 70개가 맞지 않았고 후보에서는 성공했다. 노동통계 첫 쪽은 기준 197/169, 후보 197/192로 관측 결합을 거부했다. 이 경로는 조판 글자와 PDF 글리프가 일대일일 때만 관측값을 내보낸다. 일반 PDF 출력은 양쪽에서 성공했다. 자간과 페이지가 변하지 않는 문자층 검사로, 인쇄본과의 실루엣 대상은 아니다.

[적용 커밋](../assets/oldest-batch36-20261225/cherry-pick.json) · [실행 요약](../assets/oldest-batch36-20261225/local-validation.json) · [빌드 해시](../assets/oldest-batch36-20261225/builds.json) · [검증 입력](../assets/oldest-batch36-20261225/inputs.json)

## 검증 입력과 판정 범위

SVG 호환 PDF에서 글자층과 화면을 각각 확인했다. 해당 변경의 기준은 문자 보존과 인쇄 배치의 일관성이다.  통합 후보의 별도 도형 줄 보정은 [#10790 분석](../../working/task_m100_10790_stage2.md)에서 다룬다.

**검증 입력 커밋 확인 — 충족**. 검증에 사용한 문서의 경로·출처·SHA-256을 [입력 대조표](../assets/oldest-batch36-20261225/inputs.json)에 기록했다. 실제 파일과 `git show 1f5eab5dee0e177b134220b25730a0a861625bc0:<path>`의 바이트를 대조했다. 동일 바이트의 저장본은 한 경로를 공유한다. Mac에서 빌드한 Native·fresh WASM과 최소 글꼴 격리 회귀를 구분했다. [검증 명령과 결과](../assets/oldest-batch36-20261225/local-validation.json)에 집중 236건 및 전체 16127건 통과와 제외 43건을 기록했다.



## Merge 후 contributor PR comment 계획

원 head와 병합 SHA, 검증한 범위와 한계를 `gh pr review 10818 --comment --body-file`로 전달하고 요청 정리와 종료를 확인한다.

호환 PDF의 첫 3쪽에서 공백 0 → 272개, 공백 외 1,176자 유지와 32쪽 대조 범위를 전한다. 한컴 인쇄본과의 문자 수 차이도 구분한다. 병합 커밋과 CI를 연결하고 게시 뒤 API로 본문·원 head 및 리뷰 요청 해소를 확인한다.
