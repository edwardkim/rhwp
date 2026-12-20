# PR #9935 검토 — 앞 표 뒤에 내용이 있는 경우 붙이기 거부

## 최종 판정

**승인.** 원 PR의 변경 범위를 최종 통합 후보에서 확인했다.

## 접수 정보

- 원 PR [#9935](https://github.com/edwardkim/rhwp/pull/9935), ArcSolver, `devel`, 원 head `b2dcb8bba59dbcc8036b10f162ff8af0ca9b2c88`
- 검토 후보 `a30f253552a672f3636ba2175fa358de1ae96658`, 적용 기준 `dba57115b5b7254568ffc24204db9a90e586e28d`, 지정 리뷰어 `jangster77`
- [#9933](https://github.com/edwardkim/rhwp/issues/9933) 완료 범위

## 변경과 검토 범위

앞 표와 같은 문단에서 표 뒤에 글자나 개체가 있으면 하위 표 병합을 실행하기 전에 거부한다. 글자가 표 앞에만 있는 입력에서는 기존 병합을 허용한다.

## 검증 입력과 결과

HWP·HWPX의 글자처럼 배치한 2×2 앞 표와 다음 2×2 표를 실제 `rhwp edit merge-table`로 검사했다. 표 뒤에 글이 있던 입력은 기준에서 병합에 성공했다. 후보는 두 형식 모두 오류를 반환하고 입력 바이트가 같았으며 출력 파일을 만들지 않았다. 글이 앞에만 있는 입력은 후보에서 4행 2열로 붙었다. HWP→HWPX·HWPX→HWP 교차 재저장에서도 4행 2열을 유지했다. 표 뒤에 컨트롤만 있는 사례는 집중 회귀에 포함했다. [입력과 결과](../assets/integration_9930_editing_render_20261206/9935-table-merge/edit-verification.json)

fresh WASM의 공개 편집 API에서도 원 PR과 같은 저장·거부 경로를 실행했다. [WASM 검증](../assets/integration_9930_editing_render_20261206/editing-wasm/fresh.json)

## 시각 증적과 남은 차이

변경된 분기는 저장 전에 병합을 거부한다. 허용한 입력의 표 모양과 저장 경로는 기존 병합 함수를 따른다. 종료 근거는 입력 해시, 거부 코드, 재저장한 데이터와 표의 관계 검사다.

[통합 검증·보호문서 집계](../assets/integration_9930_editing_render_20261206/README.md)

## Merge 후 contributor PR comment 계획

표 뒤 글·컨트롤의 거부, 앞쪽 글을 허용한 대조군, 두 저장 형식을 검토한 결과를 원 head와 함께 설명한다. 병합 SHA에 고정한 합성 입력·검사 결과를 연결한다.
