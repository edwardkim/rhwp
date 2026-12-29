# PR #11120 검토 — 워드 대상 문서의 빈 앵커 줄과 줄 높이

## 로컬 검토 결과

5건 통합 후보에 포함했다. 원격 승인·병합 판정은 통합 CI 이후에 기록한다.

[turbobit의 원 PR](https://github.com/edwardkim/rhwp/pull/11120) · 체리픽한 head 7cb32967320be85f897b5504bc14b445661d9566 · 대상 devel · 검토자 postmelee

최종 확인 head 7cb32967320be85f897b5504bc14b445661d9566 · MERGEABLE · devel 대상 · 원 PR 검사 성공. 갱신이 없었다.

관련 이슈 #11105

기준 1914278813bc537346613f2c2c9fbb404cea3c73 · 검증 코드 30482525559af96f5529079423567bfe898011f5 · [전체 적용 순서](../assets/layout5-20261229/picks.tsv)

| 순서 | 원본 커밋 | 통합 커밋 |
|---:|---|---|
| 10 | 264af8fc0a93e0ca565d64ae4ef6e0f35f8ab7d8 | dd0c2c6945f43009f758179dc2c125cc390068d8 |
| 11 | 7cb32967320be85f897b5504bc14b445661d9566 | c43d3de348f0e3700878e49ffbaad6174073df7f |

## 조판 원칙과 검증

호환 대상만 워드이고 레이아웃 플래그가 없는 HWP에서 한글 2024는 표 아래에 빈 줄을 추가하지 않는다. reflow_float_host_line의 세 분기를 #8582의 word_line_factors가 보는 두 번째 워드 줄 높이 플래그 0x10과 일치시킨다.

편집 경로에서 표 두 개를 삽입한 뒤 HWP와 HWPX로 각각 두 번 저장하고 다시 연다. 편집 화면과 재열기 네 번의 쪽수, 줄·표의 렌더 트리를 비교한다. 명시적 워드와 한글의 band 및 table_anchor_line 네 대조군은 기존 규칙을 유지해야 한다. 붙여넣기에서 임시 줄을 보존하는 변경은 포함하지 않는다.

메인테이너 검토 및 보정 — 검증 기록과 두 대조군의 독립 인쇄본 7991a2a824e3

[issue_11105_word_target_without_layout_flags](../../../tests/cases/issue_11105_word_target_without_layout_flags.rs) 3건 통과. [검사 목록](../assets/layout5-20261229/focus.tsv)에서 관련 대조군과 #11142의 12개 모듈을 포함한 실행 수를 확인할 수 있다.

| 인쇄 대조 문서 | 쪽수 | Native 최저 | fresh WASM 최저 |
|---|---:|---:|---:|
| 워드 대상 HWP에 표 두 개 삽입 | 1 | 99.65% (1쪽) | 99.72% (1쪽) |

[입력과 독립 인쇄본](../assets/layout5-20261229/inputs.tsv) · [대표 대조 이미지](../assets/layout5-20261229/panels/word/native-review_001.png) · [전쪽 TSV 목록](../assets/layout5-20261229/runs.tsv) · [공통 검토 및 재현 조건](../assets/layout5-20261229/README.md)

기여자의 제출값보다 낮은 쪽은 두 출력 경로를 합쳐 0건이다. 원 PR 제출값 99.53 / 99.61% 이상이다. 기준판은 2쪽으로 늘어나 공통 1쪽만 수치화했다. 후보는 1쪽 인쇄본과 쪽수가 같다. [쪽별 대조](../assets/layout5-20261229/pages.tsv)와 [삽입과 반복 저장](../assets/layout5-20261229/word-round.tsv)에 근거를 남겼다.

## 병합 후 기여자 안내 계획

원 PR에서 워드 대상 문서의 빈 앵커 줄과 줄 높이에 관한 검증 결과와 보정 내역을 병합 SHA에 고정한 증적 링크로 안내한다. 통합 병합을 확인한 뒤 원 PR 종료 상태를 점검한다.
