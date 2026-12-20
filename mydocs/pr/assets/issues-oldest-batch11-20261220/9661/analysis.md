# #9661 여러 구역 정의의 편집 상태 보존

기준 `25036b860d62d9ab1fa9a55805fe1931296e90f5`, 실제 `samples/issue-505-equations.hwp`의 구역 0에 저장된 SectionDef 네 개를 확인했다. 최신판의 페이지 정의 API로 가로 방향과 왼쪽 여백 7087HU를 설정하면 즉시 조회는 맞지만 HWP/HWPX 재열기에서는 세로 방향과 8504HU로 복원됐다.

구역의 유효 페이지 설정 및 모든 원본 SectionDef 제어의 지정된 필드에 같은 편집을 적용한다. 각 구역 정의에서 API가 지정하지 않은 필드는 보존한다. 최소 글꼴 환경의 실제 HWP/HWPX 두 차례 저장·재열기 테스트가 통과했다. 최종 통합 후보의 Native 전체 회귀와 fresh WASM의 HWP/HWPX 저장·재열기 단계 재검증에 통과했다. [검증 기록](../pr10568-fresh-wasm-edit-studio.json).

최종 fresh WASM의 HWP/HWPX 재저장 2회에서 가로 방향 및 왼쪽 여백 7087HU를 포함한 편집 설정 전체가 동일했다. [실제 API 재생](fresh-wasm-replay.json).
