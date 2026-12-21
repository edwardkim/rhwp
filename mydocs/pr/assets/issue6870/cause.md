# #6870 부동 표와 같은 문단의 후속 글줄

공개 익명화 HWPX 원본 및 독립 한컴 2020 Print는 3쪽이다. devel의 4쪽은 첫 작은 표 뒤에 있는 어울림 큰 표의 첫 조각 전체가 다음 쪽으로 밀린 결과다. `prepare.rs`의 #1831/#1853 조항은 선행 자리차지 표만 검사하며 현재 표가 자리차지인지 검사하지 않아, 같은 host의 SQUARE 표도 자리차지 스택에 포함한다.

`fix1.patch`는 현재 표가 실제 자리차지 flow 멤버일 때만 위 이월을 적용하도록 했다. 이 실험으로 3쪽이 복원됐다. 다만 1쪽 51.72%, 2쪽 53.88%, 3쪽 46.13%여서 미완료다. 한컴과 다른 첫 표의 host 글줄 중복, 큰 표의 시작 위치, 후속 줄 및 다음 쪽의 행 배분이 남는다. `fix1-native`의 review/overlay와 dump에서 확인한다.

큰 표는 세로 오프셋 4937HU를 문단 원점으로부터 계산한다. 작은 표 뒤 흐름 커서는 이미 진행했고, 큰 표의 anchor 뒤 본문은 실제 3쪽 마지막 조각 뒤부터 이어진다. `first_fragment_flow_origin` 및 fragment budget은 현재 빈 host에서만 원래 문단 기준을 사용한다. 이번 host는 앞 가시 텍스트 없이 두 표 뒤에 글줄이 있다. 저장 제어 슬롯의 소속으로 실제 prefix/suffix를 분리하고, 앞 표가 뒤 host 텍스트를 방출하지 않도록 조판과 paint를 동일하게 맞춰야 한다. 첫 조각과 종료 조각의 실제 공간 예약을 확인하며 `#1831/#1853`의 자리차지 스택 동작은 보존한다.

MCP로 실제 HWP 재저장본 및 독립 Print도 확보했다. 이를 보조 반례로 사용하며 원래 공개 HWPX 원본과 기준 PDF를 변경하지 않는다.

2026-12-18 02:59 KST 추가 판독: 실험 1쪽의 render tree에는 pi2의 동일 가나다라 host 2줄이 (y201.6,231.6) 및 (y254.7,284.7)에 두 번 그려진다. 작은 표 본체 y203.5~252.8 뒤 실제 큰 표는 y320.5에 시작한다. 독립 Print에서는 작은 표 이후 큰 표 y267.2부터 시작하고 host 글줄은 3쪽 마지막 조각 뒤에만 있다. `layout.rs`의 통표 host 선후 paint와 `typeset/table.rs::first_fragment_flow_origin`, `table/continuation/fragment/budget.rs`가 같은 선행 제어의 원점과 host 소유 줄을 사용하는지 정밀 확인해야 한다. 기존 `same_host_rowbreak_suffix_start`는 단일 비중첩 TopAndBottom RowBreak 표에 한정되어 이번 혼합 Square 46행 모델에 바로 적용할 수 없다. 새 경로는 텍스트 앞에 연속된 부동 표의 제어 슬롯, 실제 마지막 조각에 저장 host 글줄이 속한다는 원본 증거, 같은 현재 단의 선행 표 앵커를 확인해야 한다.

2026-12-18 05:25 KST: 실제 분할 예산이 para anchor를 공유하도록 fix3에서 수정했다. p1 22행, p2 22..44(마지막 행 부분 컷), p3 43..46(이전 컷 이월)로 총3쪽이며 p1 100.00%, p2 96.23%, p3 33.91%. p2 큰 행43의 끝이 정본 1008.0px보다 약 11px 이르다. 한컴이 다시 저장한 HWP에서 행43 문단1의 체크 양식 6개가 든 한 줄은 실제로 2줄로 나뉘며 두 번째 줄은 다음 물리 쪽에 위치한다. HWPX 원본의 단일 저장 줄에는 그 폭이 반영되지 않았다. 행43 마지막 문단13도 HWP 재저장본에서 2줄(원본1줄)이며, 다음 문단들과 누적 좌표가 달라진다. 원본 양식 및 텍스트는 유지하고 현재 프레임에서 복수 인라인 양식의 실제 폭을 검증하는 fix4를 실험한다. 현재 PartialParagraph 발행은 정상인데 paint의 기존 Square host 생략 분기가 마지막 조각의 본문도 누락하므로 같은 coanchor 증거를 그 분기에도 소비한다.

2026-12-18 05:31 KST fix4: 원본 Native 100.00/97.16/99.97%. HWPX 체크 양식 단일 저장 줄 재구성과 마지막 호스트 paint 수정으로 p3의 모든 주요 위치 일치. p2 행38·41에서 HWP 재저장본의 저장 두 번째 줄 시작은 각각 43·48이며 HWPX 원본은 44·49로 한 글자가 이전 줄로 잘못 넘어가 있다. 같은 실제 양식 폭 프레임으로 새 줄 시작을 결정하고 물리 높이와 원점은 원래 두 줄에 맡긴다. p2 행43은 같은 양식 문단에서 선택한 내용 컷과 실제 쪽 바닥까지의 물리 상자를 구분한다. fix5 실험 중. HWP 보조 대조 fix3의 100.00/98.17/80.65%는 p3 host 생략 전 결과다.

2026-12-18 05:36 KST fix5: Native original 100.00/99.94/99.97% (raw 100/99.94485/99.97355). Actual HWP Hancom 2020 resave versus its independent Print has exactly the same displayed scores. Main table fragments now y267.4..996.0, y132.3..1009.5, y132.3..715.9 (Hancom border centers y267.2..994.8, y132.2..1008.0, y132.2..714.7); actual first and last host text appear only after the last fragment. The page-2 retained physical band reaches the body edge, without changing the consumed content cut. No reference PDF, scorer, font program or criterion changed. Fresh WASM and full protected comparison remain.
