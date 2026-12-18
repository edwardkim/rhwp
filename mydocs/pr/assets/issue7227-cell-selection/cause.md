# #7227 현재 원인 재현 — 선택 음영 말단의 줄 소속

최신 devel `7f3e46a7a559e8cb905b667dbcd7a397cfc713a7`의 고정 fresh WASM으로 행정업무운영 편람 HWPX 물리 68쪽을 열었다. 동일 cellPath의 실제 `getPageTextLayout`과 `getLineInfoInCellByPath`, 선택 사각형을 대조했다. 8개 여러 줄 칸 문단 가운데 3개 문단의 첫 줄 음영이 짧다. section2 pi457 cell4 p3에서 131.6px, pi459 cell4 p0에서 353.3px, pi462의 특정 문단에서 229.7px의 실물 글줄 폭이 가려지지 않는다. 다른 5개 대조군은 0.1px 이내의 차이다.

pi459는 실제 first TextRun의 charStart=0, logical length=40 (x161.3~527.3), 다음 줄 첫 run charStart=41 (x174.1)이다. 저장 줄 경계 40과 비렌더링 줄바꿈 뒤 41의 차이를 관측했다. `get_selection_rects_for_target_native`가 셀 줄 시작과 말단을 따로 `find_cell_cursor`로 찾고 같은 페이지라는 조건만 적용한다. 앞 줄에서 탐색된 left와 뒤 줄 leading cursor가 right로 함께 수용될 경우 첫 줄 폭으로 뒤 줄의 x가 사용된다. 원인 후보를 코드·실행 경계로 확인하고, 같은 물리 TextLine의 마지막 실제 logical run 경계에서 말단을 찾도록 보정한다. 기존 `CursorBias`와 실제 렌더 트리 소유자 식별을 재활용한다. 단순 x 보정이나 문서 전용 clamp는 사용하지 않는다.

작업 계획: 이슈 원문 조건의 실제 독립 Print 및 현재 보호 편람을 유지한다. 현재 RenderTree 페이지·단·cellPath의 물리 줄 소속을 명확히 해 동일 줄의 있는 선택 경계만 소비하도록 고친다. 다중 페이지·빈 줄·줄바꿈·다른 글자 높이·TAC와 경계 부분 선택을 포함해 검증하고, 정상 대조군의 폭을 보존한다. 리뷰 시 실제 Studio 경로와 fresh WASM API, 최소 글꼴 회귀를 재검증한다.
