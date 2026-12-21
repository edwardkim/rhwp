# 누적 체리픽 충돌 분석

기준 devel 86920b7ac43a241b458f7e28ed1918a5f7d51b8d에서 개별 11건의 merge-tree는 통과했다. 누적 시뮬레이션 중 #10484 첫 커밋 1e4c4c096b1c와 #10482 첫 커밋 687c4badb0의 `src/renderer/layout/column_resume.rs`가 충돌했다. 두 PR은 LayoutEngine 복제 상태에 서로 다른 필드를 추가한다. #10482의 `para_float_host_spacing_before_hu`는 저장 빈 앵커 표의 문단 앞 간격을 보존하고, #10484의 `cell_object_size_frame`은 칸 안 개체의 상대 크기 기준을 보존한다. 구조체 분해 및 `copy_cells!`에 두 필드를 모두 유지해야 한다. 이전 분기 상태의 복제 규칙은 그대로 유지한다.

실제 체리픽과 검증 결과를 후속 기록에 추가한다.
