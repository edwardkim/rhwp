# #7205 거대 셀 지연 쪽 나눔과 공개 표 경계 재검증

기존 3개 테스트는 `866ebc6d571`, `2b11af96d27`에서 제거·이관됐고, #7813의 지연 쪽 나눔 계약은 #9552에서 복원됐다. [기존 HWP/HWPX 115쪽 독립 인쇄 및 이관 근거](../issues7813_8100/stage3/README.md).

최신 `devel` 7f3e46a7a5의 원본 HWP는 115쪽이고 2.0px 허용의 `layout-anomaly`에서 overflow·off-canvas·overlap·text-overlap이 모두 0이다. 실제 WASM의 공개 API를 HWP/HWPX 양쪽에 호출하여 기본 fragment의 pageIndex 0, 지정 fragment의 pageIndex 113, 범위 밖 page 115의 오류를 확인했다. 두 입력 모두 첫 조각의 하단 1057.1px, 지정 조각 하단 1072.0px으로 올바른 쪽의 경계가 반환된다.

최소 글꼴 전체 회귀 15,452 PASS 중 `issue_7813_deferred_pagination` 3건은 실제 실행됐다. 기존의 cache coherence, 중간 cut 공개 금지, 최종 flush 일치가 HWP/HWPX 각각 검증됐다. 이전 고정 클릭점의 px 값은 원본 조각 좌표가 바뀐 이후 그대로 적용할 수 없으므로 공개 API가 반환하는 쪽 소속과 각각의 실제 경계를 직접 대조했다. [현재 검사 기록](validation.json).
