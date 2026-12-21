# 원인과 대조

`collect_section_master_pages`는 명시적인 순서 그룹을 찾지 못할 때 전체 masterpage 목록을 사전순으로 정렬하고 구역 수에 따라 균등 배정한다. 이미 명시 참조가 있는 뒤 구역의 바탕쪽을 참조 없는 앞 구역에도 배정해 `MASTER BAND`가 1쪽에 나타난다. 원 PR #7393과 #7426은 직렬화 순서를 고쳤으며 이 폴백은 남아 있었다.

`master-page-section-carry.hwpx`의 manifest에서 masterpage0을 마지막에 두고, 참조를 첫 구역에서 둘째 구역으로 이동하였다. 실제 한컴 2024 13.0.0.4225 / Hancom PDF 1.3.0.550 인쇄 2쪽에서 1쪽은 본문만 있고 2쪽에 MASTER BAND가 있다. 참조 없는 grouped 사례는 두 쪽 모두 본문만 있다. 기준 CLI dump에는 grouped-later-master에서 구역마다 바탕쪽 1개가 확인된다. 이 상태에서 재저장하면 잘못 생긴 소속도 명시 참조로 확정된다.

OWPML ParaList XML schema의 masterPage 요소에는 필수 idRef가 있다. 기존 명시 참조의 해석과 구역 앞 manifest의 위치 그룹은 보존하며, 연결 근거가 없는 균등 분배만 제거한다.
