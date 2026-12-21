# #10557의 검토 중 원 head 갱신 확인

기존 검토 원 head `07d73d7a118b54e170ef6ebdb4b688edf287510e`에서 작성자가 최신 devel `4c2b23ac86c12319856a49f3b2d947d5c48c139b`로 리베이스하여 `bbd8585196acb3ba659f308b2b431356fc27f628`이 됐다. 원 입력·독립 Print·기존 증적 파일은 모두 동일하다. 기존 devel과 충돌했던 `rows_define_width` 조건을 작성자도 직접 반영했다.

최신 원 head의 수정 파일 3개와 회귀 파일을 통합 후보에 대조했다. `float_placement.rs`, `computed_host_frame.rs`, 회귀 모듈의 소스 바이트는 동일하다. `contradictory_grid.rs`는 `solve_lower` 실행 결과를 `overflows` 논리값에 저장하는 최신 원 PR과 `lower_end` 정수에 저장하는 통합 후보의 표현만 다르다. 양쪽은 무조건 한 번 `solve_lower`를 실행하고 동일 조건 `!rows_define_width && lower_end > target_end + BOUNDARY_TOLERANCE_HU`에서만 재풀이한다. 제출 대상 입력/PDF 증거와 결과를 재사용한다. 이전 원 head의 같은 Mac fresh WASM 두 쪽과 최종 후보가 픽셀까지 동일했던 [비교](same-mac-original-comparison.json), [원 head 리베이스 범위](latest-source-range-diff.txt), [현재 후보 소스 차이](latest-source-integration-diff.txt)를 기록한다.
