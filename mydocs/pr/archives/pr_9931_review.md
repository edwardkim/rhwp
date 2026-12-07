# PR #9931 검토 — 구역 시작 정의의 문단 이관

## 최종 판정

**승인.** 원 PR의 변경 범위를 최종 통합 후보에서 확인했다.

## 접수 정보

- 원 PR [#9931](https://github.com/edwardkim/rhwp/pull/9931), ArcSolver, `devel`, 원 head `7fa8d46f7a6ce6007f65fed0531d01c20b7275cb`
- 검토 후보 `a30f253552a672f3636ba2175fa358de1ae96658`, 적용 기준 `dba57115b5b7254568ffc24204db9a90e586e28d`, 지정 리뷰어 `jangster77`
- [#9930](https://github.com/edwardkim/rhwp/issues/9930) 완료 범위

## 변경과 검토 범위

빈 문단 삽입, 문단 블록 가져오기, 문단 블록 반복에서 구역의 첫 문단이 달라지면 구역·단 정의와 나누기 표식이 새 첫 문단을 따라간다. 밀려난 첫 문단의 글자 오프셋과 컨트롤 데이터도 갱신하는 경로를 확인했다.

## 검증 입력과 결과

실제 CLI에서 HWP·HWPX를 편집한 뒤 저장하고 다시 열었다. 다시 편집·저장하고 `--verify`로 반대 형식에 저장해 다시 열었다. 기준 HWPX는 1쪽에서 2쪽으로 늘었고 HWP 교차 저장에서 구역 수와 문단 수가 달랐다. 후보 HWP·HWPX는 모두 1구역·1쪽·2문단을 유지했고 두 교차 저장이 각각 IR 차이 0건이었다. 문단 블록 가져오기·반복과 기존 셀 서식도 집중 회귀에서 확인했다. [편집 결과](../assets/integration_9930_editing_render_20261206/9931-section-start/edit-verification.json)

fresh WASM의 공개 편집 API에서도 원 PR과 같은 저장·거부 경로를 실행했다. [WASM 검증](../assets/integration_9930_editing_render_20261206/editing-wasm/fresh.json)

## 시각 증적과 남은 차이

두 문단을 넣은 독립 합성 대조군은 한컴 2020 11.0.0.9172의 Hancom PDF 인쇄본으로 1쪽이다. Native에서는 두 저장 형식 모두 100.00%이며, 한컴 PDF와 결과에서 새 문단과 원 문단이 같은 순서의 두 줄로 보인다. fresh WASM에서도 HWP·HWPX 각각 100.00%였다. 두 재저장본을 한컴에서 각각 인쇄한 96 DPI PNG는 독립 대조군과 바이트가 같았다.
[인쇄 정보](../assets/integration_9930_editing_render_20261206/9931-section-start/print-provenance.json) · [HWPX Native review](../assets/integration_9930_editing_render_20261206/9931-section-start/hwpx/native/review-001.png) · [같은 쪽 overlay](../assets/integration_9930_editing_render_20261206/9931-section-start/hwpx/native/overlay-001.png)

[통합 검증·보호문서 집계](../assets/integration_9930_editing_render_20261206/README.md)

## Merge 후 contributor PR comment 계획

원 head와 병합된 통합 PR을 연결하고, 반복 저장과 교차 저장 결과를 안내한다. HWP·HWPX의 대응 쪽 원본 PNG, review와 overlay를 병합 SHA로 고정해 첨부한다. 실제 검토 결과와 인쇄 버전을 한국어 존댓말로 알린다.
