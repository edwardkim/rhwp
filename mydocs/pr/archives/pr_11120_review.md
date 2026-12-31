# PR #11120 검토 — 워드 대상 문서의 빈 앵커 줄과 줄 높이

## 최종 판정

**메인터너 보정 후 수용 가능**. [#11120](https://github.com/edwardkim/rhwp/pull/11120)의 최종 확인 head는 [7cb32967320b](https://github.com/edwardkim/rhwp/commit/7cb32967320be85f897b5504bc14b445661d9566)이다. [통합 검토](pr_11163_review.md) 및 [구현 계획](pr_11163_review_impl.md)에 따라 [#11163](https://github.com/edwardkim/rhwp/pull/11163)에서 반영한다. 검토 당시 GitHub에서 병합 가능했다. 기록 커밋의 필수 검사와 병합 가능 여부를 병합 직전에 다시 확인한다.

워드 호환 대상과 줄 높이 플래그를 구분해 표 뒤에 생기던 빈 줄을 없앴습니다. 두 표를 넣은 직후와 HWP·HWPX 두 차례씩 저장 후 재열기에서 인쇄본과 같은 1쪽을 유지했습니다. 네 대조군은 그대로입니다. 다른 붙여넣기와 쪽 나눔은 별도 검토 대상입니다. 레이아웃 플래그 판정과 새 기준판의 독립된 글줄 높이 판정을 함께 유지했습니다. [7991a2a824e3](https://github.com/edwardkim/rhwp/commit/7991a2a824e37493b5dcf8176ffe33f8e20a5d05)

[e040ff4f0e07](https://github.com/edwardkim/rhwp/commit/e040ff4f0e0785b202c2e361adaa1d9c24764d2f)에서 성공 34건, 건너뜀 8건, 실패 0건. [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/52889693395/job/163751069237) · [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/52889693408) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/52889693389) · [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/52894467101)

[전쪽 결과](../assets/layout5-20261229/recheck/pages.tsv) · [원 PR 재대조](../assets/layout5-20261229/recheck/source-pages.tsv) · [판정 근거](../assets/layout5-20261229/recheck/README.md) · [두 형식의 반복 저장](../assets/layout5-20261229/recheck/word-round.tsv)

## 최초 검토 이력

아래 수치는 최초 검토 당시의 결과다. 최종 판정에는 위 재검증 결과를 적용했다.

[turbobit의 원 PR](https://github.com/edwardkim/rhwp/pull/11120) · 체리픽한 head 7cb32967320be85f897b5504bc14b445661d9566 · 대상 devel · 검토자 postmelee

당시 확인 head 7cb32967320be85f897b5504bc14b445661d9566 · MERGEABLE · devel 대상 · 원 PR 검사 성공. 갱신이 없었다.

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

## Merge 후 contributor PR comment 계획

통합 병합을 확인한 뒤 [#11120](https://github.com/edwardkim/rhwp/pull/11120)의 [7cb32967320b](https://github.com/edwardkim/rhwp/commit/7cb32967320be85f897b5504bc14b445661d9566)에 감사와 위의 결과, 보정 이유를 남긴다. 병합 SHA로 고정한 아래 각 쪽의 대조·겹침 그림과 실측값을 함께 게시한다. 자동 진단은 0/2건이다. 실루엣은 색상 경계 보정 전 2px 일치율입니다. 픽셀 일치율과 내용 잉크 일치율은 잉크 위치와 획 차이를 찾는 자동 보조값입니다. 값이 낮은 곳은 인쇄본과 확대 대조했습니다.

| 문서와 쪽 | 경로 | 실루엣 / 픽셀 / 내용 잉크 (%) | 자동 후보 | 대조 | 겹침 |
|---|---|---|---|---|---|
| 워드 호환 문서 1쪽 | native | 99.65 / 96.96655 / 20.12532 | - | [review](../assets/layout5-20261229/panels/word/native-review_001.png) | [overlay](../assets/layout5-20261229/panels/word/native-overlay_001.png) |
| 워드 호환 문서 1쪽 | wasm | 99.72 / 97.15962 / 22.56327 | - | [review](../assets/layout5-20261229/panels/word/wasm-review_001.png) | [overlay](../assets/layout5-20261229/panels/word/wasm-overlay_001.png) |
