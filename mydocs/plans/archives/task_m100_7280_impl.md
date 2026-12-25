# Task #7280 — 조판 코드 책임 분리 및 변경 관리 구현계획

- Issue: [#7280](https://github.com/edwardkim/rhwp/issues/7280)
- 상태: 2026-09-20 작업지시자 승인. [R1 완료](../../working/archives/task_m100_7280_stage2.md), [R2 구조 분리·책임 묶음 통합 검증 완료](../../working/archives/task_m100_7280_stage41.md), [R3 책임 묶음 구현·검증 완료](../../working/archives/task_m100_7280_stage53.md), [R4 각주·미주 책임 묶음 구현·검증 완료](../../working/archives/task_m100_7280_stage54.md), [R5 상태 소유·구역 조정 책임 묶음 구현·검증 완료](../../working/archives/task_m100_7280_stage55.md), [R6 구조 정본·변경 관리·재계측 완료](../../working/archives/task_m100_7280_stage56.md). 최종 제출 통합 게이트는 남아 있다. 아래 절편별 잔여 목록은 각 단계 당시의 기록이다.
- 수행계획: [task_m100_7280.md](task_m100_7280.md)
- 기준 조사: [stage1](../../working/archives/task_m100_7280_stage1.md), 커밋 `816f57818`.
- 제품 baseline: `722fb38af361ed3508aef7ca0ac3a8fdc5d3c0db`.
- 기준 회귀: 10,096건 통과 / 실패 0건 / 제외 50건. 기본 feature 로컬 nextest 결과이며 전체 CI·시각 정확성 판정은 아니다.
- 진행 단위 변경(2026-09-22): 작업지시자 지시에 따라 Stage52 이후에는 **R3 잔여 전체 → R4 전체 → R5 전체**를 구현·검증·완료 보고 단위로 삼는다. 작은 helper 이동마다 승인 대기·새 단계 문서·동일 누적 회귀를 반복하지 않는다. 상세 운영은 §4.1과 §7을 따른다.
- 책임 묶음 구현 기록: [Stage53 R3 완료](../../working/archives/task_m100_7280_stage53.md), [Stage54 R4 완료](../../working/archives/task_m100_7280_stage54.md), [Stage55 R5 완료](../../working/archives/task_m100_7280_stage55.md). R5 제품 `7947ee45f`에서 집중 395건 및 전체 10,096건 통과/0실패/기존 제외50, Native 353쪽·fresh Docker WASM 329쪽 데이터와 선택19쪽 출력 보존을 확인했다. [Stage56](../../working/archives/task_m100_7280_stage56.md)에서 제품 변경 없이 R6 구조 정본과 재계측을 완료했다. 다음은 최종 제출 통합 게이트다.
- 후속 진행: [R2e 분할 경계 보정 분리·집중 검증 완료](../../working/archives/task_m100_7280_stage7.md).
  R2 줄 스캔·배치 및 표 문단 흐름 조정 분리는 계속 진행한다.
- 현재 절편: [R2f 줄 후보 스캔 분리·집중 검증 완료](../../working/archives/task_m100_7280_stage8.md).
  페이지 관측값과 읽기 전용 후보 계산을 분리하며 실제 배치·이월 조정은 후속에 남긴다.
- 후속 절편: [R2g 문단 분할 배치·이월 조정 분리·집중 검증 완료](../../working/archives/task_m100_7280_stage9.md).
  줄 분할 반복의 조정과 배치 계획/상태 적용을 구분한다. 진입 fit와 표 문단 흐름은 남아 있다.
- 후속 절편: [R2h 전체 문단 배치 책임 분리·집중 검증 완료](../../working/archives/task_m100_7280_stage10.md).
  일반 전체 배치의 순서 판단, 메트릭 조정, 상태 반영을 분리했다. 진입 fit·특수 배치와
  표 문단 흐름, 최종 통합 검증은 아직 남아 있다.
- 후속 절편: [R2i 문단 넘침 허용 경로 분리·집중 검증 완료](../../working/archives/task_m100_7280_stage11.md).
  atomic/tail의 읽기 전용 판단과 서로 다른 상태 적용을 분리했다. 문단 진입 fit·빈 구성 결과와
  표 문단 흐름, 최종 통합 검증은 후속에 남아 있다.
- 후속 절편: [R2j 빈 구성 결과·줄 분할 진입 분리·집중 검증 완료](../../working/archives/task_m100_7280_stage12.md).
  일반 fit 실패 뒤의 조정과 첫 줄/저장 경계 판단을 분리했다. 앞단 fit/예산·저장 경계 조정과
  표 문단/컨트롤 흐름, 최종 통합 검증은 아직 남아 있다.
- 후속 절편: [R2k 문단 진입·fit 예산 준비 분리·집중 검증 완료](../../working/archives/task_m100_7280_stage13.md).
  저장 꼬리/편집 그림 판단과 예산 준비 순서를 분리했다. 빈 문단 조기 반환·강제 저장 경계와
  최종 fit 선택, 표 문단/컨트롤 흐름, 최종 통합 검증은 아직 남아 있다.
- 후속 절편: [R2l 빈 문단 조기 반환 분리·집중 검증 완료](../../working/archives/task_m100_7280_stage14.md).
  guide/옵션 숨김/구역 끝 빈 문단의 서로 다른 판단과 상태 효과를 분리했다.
  강제 저장 경계·최종 fit 선택, 표 문단/컨트롤 흐름과 최종 통합 검증은 아직 남아 있다.
- 후속 절편: [R2m 전체 문단 fit 선택 분리·집중 검증 완료](../../working/archives/task_m100_7280_stage15.md).
  저장 fit 근거·되감김 판단의 조회와 진단/spill 기록/배치 선택 조정을 분리했다.
  강제 저장 경계와 문단 조정의 잔여 책임, 표 문단/컨트롤 흐름과 최종 통합 검증은 남아 있다.
- 후속 절편: [R2n 강제 쪽 경계 조회·선택 분리·집중 검증 완료](../../working/archives/task_m100_7280_stage16.md).
  저장 경계 helper와 후보 선택 순서를 분리하고 기존 각주 경계의 선행 계산을 보존했다.
  다단·trim 등 남은 문단 조정과 표 문단/컨트롤 흐름, 각주 의존 및 최종 통합 검증은 남아 있다.
- 후속 절편: [R2o 다단 문단·흐름 관측값 분리·집중 검증 완료](../../working/archives/task_m100_7280_stage17.md).
  다단의 경계 조회·조각 계산·단 전환과 trim 관측값을 분리하고 기존 상태 효과를 보존했다.
  표 문단/컨트롤 흐름, 각주 의존·최종 상태 캡슐화 및 전체 통합 검증은 남아 있다.
- 후속 절편: [R2p 저장 TAC 표 문단 경로 분리·집중 검증 완료](../../working/archives/task_m100_7280_stage18.md).
  저장 줄 수용·원점/끝점 계산과 확정 metadata/항목/흐름 반영을 분리했다.
  일반 TAC·float/지연 배치, 표 컷/continuation과 최종 통합 검증은 남아 있다.
- 후속 절편: [R2q 일반 TAC 문단 배치 전 판단 분리·집중 검증 완료](../../working/archives/task_m100_7280_stage19.md).
  TAC 공통 판별과 배치 전 fit 조회를 분리하고 기존 페이지 전이 및 성장 높이의 후속 사용을 보존했다.
  컨트롤 순서·float/지연 배치, 표 컷/continuation 및 최종 통합 검증은 남아 있다.
- 후속 절편: [R2r 컨트롤 배치 순서 조회 분리·집중 검증 완료](../../working/archives/task_m100_7280_stage20.md).
  정렬 조건·두 키와 첫/마지막 표 선택을 분리하고 실제 배치·지연 큐의 소비 순서를 보존했다.
  실제 표 배치·float/지연 이월 조정, 표 컷/continuation 및 최종 통합 검증은 남아 있다.
- 후속 절편: [R2s 형제 표 지연 후보 조회 분리·집중 검증 완료](../../working/archives/task_m100_7280_stage21.md).
  트리거/후행 후보의 조건 차이와 최초 문단 높이를 보존했다. 큐 반영·flush·실제 배치는
  부모에 남아 있으며, 전체 회귀·WASM·시각 통합 게이트는 아직 미완료다.
- 후속 절편: [R2t 지연 표 큐 처리·상태 반영 분리·집중 검증 완료](../../working/archives/task_m100_7280_stage22.md).
  flush 시점 조회·큐 순회·상태 명령을 분리하고 개별 표 측정/배치·각주 순서를 보존했다.
  일반 표 문단/float 배치, 최종 상태 캡슐화 및 전체 통합 검증은 남아 있다.
- 후속 절편: [R2u 빈 호스트 float 표 조회·예약 분리·집중 검증 완료](../../working/archives/task_m100_7280_stage23.md).
  수용·좌표 조회와 항목/lane/흐름 반영을 분리하고 예산의 지연 평가와 기존 예약 순서를 보존했다.
  다른 컨트롤 배치·문단 흐름 조정, 최종 상태 캡슐화 및 전체 통합 검증은 남아 있다.
- 후속 절편: [R2v 표 문단 동반 개체 흐름 분리·집중 검증 완료](../../working/archives/task_m100_7280_stage24.md).
  그림·도형·수식의 기존 높이 조회·이월 판단과 항목/흐름 확정을 분리하고 어울림 등록 순서를 보존했다.
  표 문단 배치 후 높이 보정·흐름 정산, 최종 상태 캡슐화 및 전체 통합 검증은 남아 있다.
- 후속 절편: [R2w TAC 문단 배치 후 높이 정산 분리·집중 검증 완료](../../working/archives/task_m100_7280_stage25.md).
  상한/저장 줄간격 누락/앵커/어울림 여유 조회와 상태 확정을 분리하고 진단 사이의 상태 변경 순서를 보존했다.
  decoration-only host 등 잔여 표 문단 흐름, 최종 상태 캡슐화 및 전체 통합 검증은 남아 있다.
- 후속 절편: [R2x 데코레이션 표 host 텍스트 배치 분리·집중 검증 완료](../../working/archives/task_m100_7280_stage26.md).
  텍스트 소유·줄 범위·저장 전진량 조회와 항목/높이 확정을 분리하고 모든 컨트롤 앵커 확정 뒤의 배치를 보존했다.
  장식 표 및 일반/TAC 표 배치의 잔여 조정, 최종 상태 캡슐화 및 전체 통합 검증은 남아 있다.
- 후속 절편: [R2y 표 컨트롤 진입 판단 분리·집중 검증 완료](../../working/archives/task_m100_7280_stage27.md).
  저장 줄 이월 판단과 데코레이션 경로 조회를 분리하고 기존 전환 뒤의 상태 조회·지연 평가를 보존했다.
  장식 표의 실제 배치/continuation과 일반/TAC 조정, 최종 상태 캡슐화 및 전체 통합 검증은 남아 있다.
- 후속 절편: [R2z 장식 표 배치·이어받기 준비 분리·집중 검증 완료](../../working/archives/task_m100_7280_stage28.md).
  현재 쪽 컷/다음 쪽 예약량 조회와 항목·대기열·앵커 확정을 분리하고 발행/포맷/진단 순서를 보존했다.
  일반/TAC 배치 조정, 이어받기 본체와 최종 상태 캡슐화 및 전체 통합 검증은 남아 있다.
- 후속 절편: [R2aa 일반/TAC 표 배치 경로 조정 분리·집중 검증 완료](../../working/archives/task_m100_7280_stage29.md).
  포맷/strict 앵커 준비·배치 선택·후행 큐 등록을 분리하고 원래/보정 앵커의 구분과 각주-before-break를 보존했다.
  표 문단 루프의 잔여 조정, 분할/각주 본체와 최종 상태 캡슐화 및 전체 통합 검증은 남아 있다.
- 후속 절편: [R2ab 표 배치 뒤 각주 연결 분리·집중 검증 완료](../../working/archives/task_m100_7280_stage30.md).
  일반/지연 표의 직접 셀 각주 연결을 notes 경계로 공유하고 진입 guard·즉시 등록 순서를 유지했다.
  기존 집중 검사 313건 통과. 각주 등록 알고리즘·표 문단 전체 조정과 통합 게이트는 남아 있다.
- 후속 절편: [R2ac 표 소유 문단 흐름 조정 분리·집중 검증 완료](../../working/archives/task_m100_7280_stage31.md).
  진입 진단·너비/흐름 관측을 state 경계로, 컨트롤 순회·각주·host/TAC 후처리 연결을
  paragraph_flow 조정자로 옮겼다. 기존 집중 검사 313건 통과.
  개별 지연 표 조정·표/각주 본체와 최종 상태 캡슐화 및 통합 게이트는 남아 있다.
- 후속 절편: [R2ad 개별 지연 표 배치 조정 분리·집중 검증 완료](../../working/archives/task_m100_7280_stage32.md).
  후보 재검증·포맷·블록 배치·각주·앵커 확정을 deferred_placement로 연결하고
  현재 렌더 앵커와 원 배치 시점 예산 앵커를 보존했다. 기존 집중 검사 313건 통과.
  일반 문단 최상위 조정·R2 책임 묶음 검증, 표/각주 본체와 최종 상태 캡슐화는 남아 있다.
- 후속 절편: [R2ae 일반 문단 최상위 흐름 분리·집중 검증 완료](../../working/archives/task_m100_7280_stage33.md).
  예산·조기 반환·fit/배치 담당자를 paragraph/flow로 연결하고 최초 예산과 두 profile의 조회 시점을 보존했다.
  import 오류 수정 후 고정 head의 집중 검사 313건 통과. R2 잔여 어울림/구역 경계 점검과
  책임 묶음 통합 검증, 표/각주 본체 및 최종 상태 캡슐화는 남아 있다.
- 후속 점검: [R2 잔여 어울림/구역 경계·추가 계약 검증](../../working/archives/task_m100_7280_stage34.md).
  같은 제품 SHA에서 기존 집중 선택 밖의 어울림 계약 10건을 추가 실행해 모두 통과했다.
  R2af는 표 없는 host 밴드 준비의 Query/Command 분리부터 진행한다. 구역 순회·페이지 전이는
  R5, 미주 연결은 R4로 유지하며 이번 점검은 제품 변경이나 R2 통합 검증 완료가 아니다.
- 후속 절편: [R2af 표 없는 host 어울림 준비 분리·집중 검증 완료](../../working/archives/task_m100_7280_stage35.md).
  저장 후보/전폭/host anchor 조회를 host_wrap으로, 상태 적용을 state로 분리했다.
  기존 상태 보존과 저장 적용 후 유도 lane 판단 순서를 유지했으며 집중 검사 323건 통과.
  후속 문단 매칭·흡수·prefix/tail 조정과 책임 묶음 통합 검증은 남아 있다.
- 후속 절편: [R2ag 후속 어울림 매칭·그림 anchor 조회 분리·집중 검증 완료](../../working/archives/task_m100_7280_stage36.md).
  저장 줄 매칭과 그림 anchor 조회를 wrap_match로, snapshot/등록 명령을 state로 분리했다.
  guard·조건·반환·조회 순서를 보존했고 고정 head 집중 검사 323건 통과.
  표 anchor 흡수·소급 기록·prefix/tail 조정과 책임 묶음 통합 검증은 남아 있다.
- 후속 절편: [R2ah 표 옆 문단 흡수 조회·소급 기록 분리·집중 검증 완료](../../working/archives/task_m100_7280_stage37.md).
  전체/접두 줄의 흡수 기록과 저장 끝점 계산을 wrap_absorption으로, 밴드 확장과 첫 조각 단의
  소급 기록을 state로 분리했다. 적용 순서와 반환을 보존했고 고정 head 집중 검사 324건 통과.
  prefix/tail 조정·밴드 종료/쪽 전환과 책임 묶음 통합 검증은 남아 있다.
- 후속 절편: [R2ai 어울림 꼬리 조회·종료/배치 명령 분리·집중 검증 완료](../../working/archives/task_m100_7280_stage38.md).
  접두부·꼬리 높이·매칭 실패의 저장 쪽 경계 판정을 wrap_tail로, 종료/꼬리 기록을 state로 분리했다.
  포맷과 밴드 종료 전후 가용 높이 조회 순서를 보존했고 고정 head 집중 검사 325건 통과.
  후속 어울림 조정자 연결·잔여 상태 읽기와 책임 묶음 통합 검증은 남아 있다.
- 후속 절편: [R2aj 후속 어울림 흐름 조정자 연결·집중 검증 완료](../../working/archives/task_m100_7280_stage39.md).
  매칭·흡수·꼬리 배치 순서를 wrap_flow로 연결하고 직접 상태 읽기를 좁은 관측 메서드로 분리했다.
  밴드 종료 전후 fit/진단 순서를 보존했고 고정 head 집중 검사 325건 통과.
  지연 그림 후보 조회와 R2 책임 묶음 통합 검증은 남아 있다. 페이지 전이 본체는 R5에 유지한다.
- 후속 절편: [R2ak 지연 그림 소유 후보 조회 분리·집중 검증 완료](../../working/archives/task_m100_7280_stage40.md).
  다음 쪽 Square 그림 후보·연속 밴드 문단 조회를 deferred_picture로, 불변 관측을 state로 분리했다.
  가용 높이의 지연 조회·캡션 측정 순서와 큐/쪽 전이는 유지했다. 신규 cfg support 검출을
  기준선 완화 없이 해소한 고정 head에서 집중 검사 327건 통과. R2 책임 묶음 통합 검증은 남아 있다.

- 최신 검증: [Stage41 R2 책임 묶음 통합 검증 완료](../../working/archives/task_m100_7280_stage41.md).
  고정 제품 `99d144e3f`에서 전체 회귀 10,096건 통과 / 실패 0건 / 기존 제외 50건.
  Native 262쪽·fresh Docker WASM 238쪽의 출력 데이터와 선택 12쪽 PNG가 baseline 대비 동일하다.
  대표 시각 경계를 직접 확인했고 기존 PDF 차이는 유지했다. 제품·테스트·기준값·ignore 변경 없음.
  다음은 R3 표 분할/이어받기 책임 분리이며 전체 리팩토링·최종 PR 게이트 완료는 아니다.

- 최신 절편: [Stage42 R3a 표 측정 결과 수용 판단 분리·집중 검증 완료](../../working/archives/task_m100_7280_stage42.md).
  `table::fit_measured_for_host`에 읽기 전용 판단을 분리하고 profile 지연 조회·원본 fallback을 보존했다.
  고정 제품 `17a378136f`에서 정책·fmt·native Clippy와 기존 집중 계약 352건 통과.
  host 간격/결과 조립·행 스캔/분할·continuation 본체와 R3 통합 검증은 후속에 남아 있다.

- 최신 절편: [Stage43 R3b 표 호스트 간격 Query·포맷 조립 분리·집중 검증 완료](../../working/archives/task_m100_7280_stage43.md).
  `table::format`과 `table/host_spacing.rs`로 읽기 전용 준비를 분리하고 흐름/fit 간격 및
  측정 clone·각주 수집 순서를 보존했다. 고정 제품 `1f3a8c1e4`에서 정책·fmt·native Clippy와
  기존 집중 계약 353건 통과. 행 스캔/분할·continuation 본체와 R3 통합 검증은 남아 있다.

- 최신 절편: [Stage44 R3c rowspan 블록 분류·요구 높이 Query 분리·집중 검증 완료](../../working/archives/task_m100_7280_stage44.md).
  `table/scan.rs`로 분류·오프셋·조각/요구 높이를 분리하고 일반/각주-refit 호출과 부모의
  컷·예산·누적·재개 순서를 보존했다. 고정 제품 `8a32f7c34`에서 정책·fmt·native Clippy 및
  기존 집중 계약 364건 통과. 블록 컷 수용/이월·일반 행·continuation과 R3 통합 검증은 남아 있다.

- 최신 절편: [Stage45 R3d 블록 컷 수용·밴드 재시도 Query 분리·집중 검증 완료](../../working/archives/task_m100_7280_stage45.md).
  `table/scan/block_fit.rs`로 저장 줄 완결 밴드·분할 허용·재시도 조건을 분리하고
  컷 실행·진단·누적 예약·커서 전진 순서를 보존했다. 고정 제품 `2cfa3c13b`에서
  정책·fmt·native Clippy 및 기존 집중 계약 368건 통과. 컷 채택/상태 반영·일반 행·
  continuation 본체와 R3 통합 검증은 남아 있다.

- 최신 절편: [Stage46 R3e 채택한 블록 조각의 범위·점유 높이 Query 분리·집중 검증 완료](../../working/archives/task_m100_7280_stage46.md).
  `table/scan/block_fragment.rs`에 컷 선택·끝 행·점유 높이 조회를 분리하고 부모의
  컷 복사·측정·누적 순서를 보존했다. 고정 제품 `cfbff473f`에서 정책·fmt·native Clippy와
  기존 집중 계약 368건 통과. 일반 행/rowspan 끝행·스캔 상태/continuation과 R3 통합 검증은 남아 있다.

- 최신 절편: [Stage47 R3f 행 요구 높이·rowspan 잔여 밴드 Query 분리·집중 검증 완료](../../working/archives/task_m100_7280_stage47.md).
  `table/scan/row.rs`로 두 행 경로의 공통 요구 높이와 밴드 조회를 분리하고 실제 컷·예약·
  진단 순서를 보존했다. 고정 제품 `c8436d6b5`에서 정책·fmt·native Clippy와 기존 집중 계약
  380건 통과. 일반 행의 저장 프레임/fit·가로 용지/행 내부 컷·continuation 및 R3 통합 검증은 남아 있다.

- 최신 절편: [Stage48 R3g 일반 행 저장 프레임·통째 수용 Query 분리·집중 검증 완료](../../working/archives/task_m100_7280_stage48.md).
  `table/scan/source_frame.rs`에 저장 프레임/후속 컷 조건과 통째 수용 판단을 분리했다.
  profile·reflow 조회의 단락 평가 순서, 컷 소유권, 부모의 예약·이월은 보존했다.
  고정 제품 `4a9804d05`에서 정책·fmt·native Clippy와 기존 집중 계약 387건 통과.
  가로 용지/행 내부 컷·스캔 상태/continuation 본체 및 R3 통합 검증은 남아 있다.

- 최신 절편: [Stage49 R3h 가로 용지 행 수용·분할 조건 Query 분리·집중 검증 완료](../../working/archives/task_m100_7280_stage49.md).
  `table/scan/landscape.rs`에 whole/short-row 조건과 경계 행 분할 가능성 조회를 분리했다.
  조건 평가·반복 조회·부모의 수용/예약/이월 순서를 보존했다. 고정 제품 `a9a8d49bc`에서
  정책·fmt·native Clippy와 기존 집중 계약 389건 통과. 행 내부 컷·스캔 상태/continuation
  본체 및 R3 통합 검증은 남아 있다.

- [Stage50 R3i 일반 행 분할 진입·마지막 주석 행 Query 분리·집중 검증 완료](../../working/archives/task_m100_7280_stage50.md).
  `table/scan/row_entry.rs`에 주석 행 형상/컷, 분할 가능성, 패딩/native reset 조회를 분리했다.
  컷 조회·gate·패딩 차감 순서와 부모의 예약/이월·높이 override는 보존했다.
  고정 제품 `a63d366a9`에서 정책·fmt·native Clippy와 기존 집중 계약 390건 통과.
  후속 저장 프레임 확장·예산 재판정·스캔 상태/continuation 및 R3 통합 검증은 남아 있다.

- [Stage51 R3j 저장 프레임 꼬리 진입·후보 컷 Query 분리·집중 검증 완료](../../working/archives/task_m100_7280_stage51.md).
  `table/scan/source_tail.rs`에 reset/프레임 진입 조건과 지연 후보 컷 선택을 분리했다.
  후속 rewind 보정·확장 예산 수용·컷 대입과 스캔 상태 쓰기는 보존했다.
  고정 제품 `f7a5179c8`에서 정책·fmt·native Clippy 및 기존 집중 계약 394건 통과.
  후보 보정/예산 조회·스캔 상태/continuation 본체와 R3 통합 검증은 남아 있다.

- 최신 절편: [Stage52 R3k 저장 프레임 후보 보정·확장 적합성 Query 분리·집중 검증 완료](../../working/archives/task_m100_7280_stage52.md).
  `table/scan/source_tail/extension.rs`에 mirrored rewind 보정안과 확장 적합성 조회를 분리했다.
  부모의 후보 반영·수용·예산/컷 대입 순서와 후속 스캔 상태 쓰기를 보존했다.
  고정 제품 `904829bdc`에서 정책·fmt·native Clippy 및 기존 집중 계약 395건 통과.
  후속 wrapper prefix/점유 높이 재판정·스캔 상태/continuation 및 R3 통합 검증은 남아 있다.

## 1. 구현 목표와 비범위

여러 기여자가 조판 코드를 추가·수정·삭제할 때 **어디를 바꾸고, 무엇에 영향을 주며,
무엇을 검증해야 하는지** 코드 경계와 문서에서 찾을 수 있도록 한다.
SOLID와 CQRS를 적용하되 문단 중심의 HWP/HWPX 공통 IR을 출발점으로 삼는다.

이번 변경은 기존 동작을 보존한다. 페이지 수, 빈 줄·표 높이, 분할 위치, 한컴 피델리티,
성능 문제를 개선하지 않는다. 기존 예외·상수도 근거가 불명확하다는 이유로 제거하지 않는다.
의심되는 규칙은 구현 위치와 소비자를 기록해 후속 대상으로 분리한다.
반면 구조 이동 때문에 새로 생긴 회귀는 이번 작업에서 해결한다.

공통 IR 스키마, HWP/HWPX 파서·저장, public API, PageItem 직렬화 의미, CI workflow와
test policy는 변경하지 않는다. trait·범용 rule engine·동적 등록·이벤트 버스를 신설하지 않는다.

## 2. 구조와 의존 방향

다음은 설계 당시 목표 모듈 배치다. R1–R5 이후 실제 위치·잔여 의존은
[조판 구조 정본](../../tech/typesetting_architecture.md)에서 확인한다. 기존 `typeset/inline_flow.rs`는 유지한다.
모듈은 해당 절편에서 실제 책임을 옮길 때 만들며 빈 디렉터리를 먼저 대량 생성하지 않는다.

```text
renderer/typeset.rs                  공개 진입점·호환 경로
renderer/typeset/
  section.rs                         구역의 문단 순회와 실행 순서 조정
  state.rs                           페이지/단 상태와 확정 결과 적용
  paragraph.rs                       문단 구성·fit/분할의 조정
  paragraph/line_queries.rs           구성된 줄의 범위·텍스트/컨트롤 참여 조회
  paragraph/metrics.rs                문단 구성 결과와 기존 높이/전진량 조회
  paragraph/context.rs                문단 구성에 허용된 엔진 관측 인터페이스
  paragraph/entry.rs                  진입 저장 꼬리·편집 그림의 공간 요구 판단
  paragraph/empty.rs                  빈 guide·옵션 숨김·구역 끝 빈 문단의 조기 반환 판단
  paragraph/format.rs                 재구성 선택·줄 메트릭·구성 결과 조립
  paragraph/flow.rs                   일반 문단의 예산·조기 반환·fit/배치 담당자 연결
  paragraph/fit.rs                    문단 fit 보정의 읽기 전용 계산
  paragraph/scan.rs                   페이지 관측값으로 줄 수용 후보·저장 꼬리 증거 계산
  paragraph/split.rs                  줄 스캔 후보의 분할 경계 보정
  paragraph/split_entry.rs            첫 줄 요구 높이·저장 경계와 분할 전 이월 판단
  paragraph/placement.rs              보정된 컷의 항목/높이 계획과 전체 fit 재확인
  paragraph/overflow.rs               일반 fit 실패 뒤 atomic/tail 넘침 허용의 읽기 전용 판정
  paragraph/stored_lines.rs           기존 저장 줄 정보 선택·해석 정책
  controls.rs                        소유 문단 내 TAC/float 경로 선택·지연 배치 조정
  controls/host_wrap.rs               표 없는 host의 저장 어울림 밴드·자기 anchor 준비 조회
  controls/wrap_match.rs              후속 본문 문단의 저장 어울림 매칭·그림 anchor 조회
  controls/wrap_absorption.rs         표 옆 문단/접두 줄의 흡수 기록과 저장 끝점 조회
  controls/wrap_tail.rs               전폭 꼬리의 안정 형상/높이·매칭 실패의 저장 쪽 경계 조회
  controls/wrap_flow.rs               후속 어울림의 매칭·흡수·꼬리 배치 Query/Command 연결
  controls/deferred_picture.rs        다음 쪽 Square 그림 소유 후보·연속 저장 밴드 문단 조회
  table.rs                           표 진입·준비와 기존 결과 타입
  table/host_spacing.rs              표 소유 문단의 흐름/fit 간격과 strict 후속 fit 조회
  table/scan.rs                      가용 영역에서 행/셀 분할 후보 계산
  table/scan/block_fit.rs            블록 컷의 저장 완결 밴드·분할 허용·재시도 조회
  table/scan/block_fragment.rs       채택한 컷의 끝 행·점유 높이 조회, 부모 상태 반영과 분리
  table/scan/row.rs                  일반/rowspan 행 요구 높이·잔여 밴드 컷/표시 높이 조회
  table/scan/source_frame.rs         일반 행 저장 프레임·후속 컷 조건·통째 수용 조회
  table/scan/landscape.rs            가로 용지 whole/short-row 수용 형상·경계 행 분할 가능성 조회
  table/scan/row_entry.rs            일반 행 분할 진입·주석 행 형상/컷·패딩/native reset 조회
  table/scan/source_tail.rs          저장 프레임 꼬리 진입 조건·지연 후보 컷 선택
  table/scan/source_tail/extension.rs 후보 경계 보정안·확장 적합성 조회
  table/continuation.rs              표 조각 적용·재개 커서와 종료
  notes.rs                           각주 예약·표 각주 큐 조정
  notes/endnotes.rs                  미주 내용 준비·구성·배치 조정
  inline_flow.rs                     기존 공통 InlineFlowPlan의 흐름 적용
```

### 책임과 비책임

| 책임 소유자 | 소유할 판단/상태 | 여기서 하지 않을 일 |
| --- | --- | --- |
| section | 원본 문단 순서, 영역/컨트롤 담당자 호출 순서 | 셀 컷 계산·미주 줄 구성의 세부 구현 |
| paragraph | 문단의 구성 결과와 줄 범위, 기존 stored/reflow 선택 | 문서 IR 수정, 표 셀 내부의 별도 문단 규칙 창설 |
| controls | 소유 문단·컨트롤의 순서와 배치 경로 조정 | TAC를 같은 줄로 간주하거나 float를 무조건 문단 아래에 쌓기 |
| table | 표의 준비 결과·행 도메인·컷과 continuation | 출력 backend가 원본 표 소유권을 재추정하도록 새 정보 누락 |
| notes | 각주/미주 내용과 예약·이어받기 수명 | 본문 높이 규칙을 자체 재정의 |
| state | 확정 항목·흐름 위치·페이지/단 전이 | 원본 문서 해석과 fit 조건의 재계산 |

의존은 `IR/서식/기존 구성·측정 결과 → 조회·계산 → 흐름 조정 → 상태 적용`으로 정리한다.
paragraph와 table의 조정 계층이 필요한 다른 담당자를 호출할 수는 있지만,
조회·계산 함수가 다른 도메인의 가변 상태를 직접 수정하지 않도록 한다.

현재 typeset→LayoutEngine 컷 측정, typeset→document_core helper와 같은 역방향 의존은
별도 목록으로 남긴다. 이미 공용 renderer 모듈이 적합한 소유자이면 동작 보존 이동을 검토하되,
이번에 composer/height_measurer/layout/document_core 전체를 다시 설계하지 않는다.
불가피하게 남는 의존에는 호출 위치·이유·소유자를 명시한다. 완전한 단방향화를 달성했다고 주장하지 않는다.

## 3. 입력·결과와 CQRS 계약

### 문단과 IR 경계

- 문단 식별과 컨트롤 순서에는 기존 Paragraph와 위치 접근자를 사용한다.
  `controls` 배열 순서만으로 텍스트 삽입 위치를 다시 만들지 않는다.
- UTF-16/control 슬롯, 구성 결과의 문자 인덱스, 저장 줄의 정규화 축을 구별한다.
  HWPX `line_seg_text_start`, 저장 vpos/보강 줄/dirty 정보의 현재 의미를 유지한다.
- 하위 표·셀·각주도 문단을 소유한다. 논리 소속과 실제 쪽·단·문단 좌표 기준을 분리한다.
- 새로운 범용 문단 트리나 IR 복사본을 만들지 않는다. 필요한 함수에 기존 참조와 관련 필드만 전달한다.

### 조회·계산(Query)

- `ComposedParagraph/Line`, `FormattedParagraph/Table`, `MeasuredTable`, `BlockTableRowScan`,
  `InlineFlowPlan`을 우선 재사용한다. 모든 도메인을 담는 새 거대 Result는 만들지 않는다.
- 가용 영역은 현재 페이지/단의 읽기 전용 관측값으로 전달한다. `&mut TypesetState`를 받지 않는다.
- 계산의 반환에는 기존 fit 높이·컷·물리 잔여 높이의 구별을 보존한다. 서로 다른 높이를 하나로 합치지 않는다.
- 내부 캐시는 별도 의존으로 식별한다. 호출 순서에 영향을 주는 엔진 flag는 순수 캐시로 위장하지 않는다.
  부수효과가 있는 경로는 조정 함수로 남기고 그 안에서 독립 계산 부분만 분리한다.

### 확정 적용(Command)과 조정

- 확정 결과로 PageItem 추가, 흐름 전진, 각주 예약, 커서 갱신을 수행한다.
  상태 소유 모듈의 의미 있는 메서드로 접근하고 범용 `set(field, value)`를 노출하지 않는다.
- 페이지 전환·예약·컷 전진의 **기존 실행 순서**를 보존한다. 이를 새로운 원자적 트랜잭션으로 바꾸지 않는다.
- 상태 변경 뒤 다시 측정하는 기존 경로는 조정 단계의 별도 호출로 드러낸다.
  “Command는 재판정하지 않는다”를 맞추려고 계산 시점이나 조건을 바꾸지 않는다.
- `ResumableTablePaginationJob`과 continuation context의 소유권·완료·재개 계약을 그대로 유지한다.
  native 일괄 경로와 WASM 재개 경로가 별도 표 분할 정책을 갖도록 만들지 않는다.

### 접근 제어

- 기존 `TypesetEngine`와 crate-visible 재개 API의 경로는 facade에서 유지한다.
  내부 모듈은 private, 필요한 연결만 `pub(super)` 또는 typeset 범위로 제한한다.
- state 필드는 최종적으로 state 소유 모듈 안에서 변경한다. Query에는 필요한 값/읽기 전용 관점만 준다.
- 이전 중 호환 import는 허용하지만 모든 하위 모듈에 `use super::*`와 전체 상태 변경 권한을
  배포한 것을 완료 상태로 삼지 않는다. 기존 규칙별 소유 모듈과 명시적 import로 수렴시킨다.
- shared 결과 타입의 필드와 가변 진행 상태의 필드는 같은 공개 정책을 적용하지 않는다.
  테스트 편의를 위한 public API 확장은 하지 않는다.

## 4. 구현 절편과 승인 경계

| 절편 | 실제 이동/분리 대상 | 종료 증거 |
| --- | --- | --- |
| R1 줄 조회 | `composed_line_char_end`, `line_has_strict_tac_control`, `line_has_visible_text`, `line_has_text_span`을 `paragraph/line_queries.rs`로 이동 | 함수 본문·호출 순서 불변, 모든 호출/테스트 접근 확인, focused·정책 검사 |
| R2 문단/컨트롤 | 저장 줄 helper, `format_paragraph_for_flow`, `typeset_paragraph`, `typeset_table_paragraph`, 기존 inline flow의 담당 경계 분리 | 계산과 조정 구별, 원본 순서·TAC/float·빈 줄·stored/reflow 계약 보존 |
| R3 표 계산/재개 | `format_table`, `scan_block_table_split_rows`, `typeset_block_table_inner`, continuation 타입·step | 원본/유효 표 도메인·시작/끝 컷·물리 밴드·각주 큐·재개/종료 동일 |
| R4 각주/미주 | footnote 예약 helper 및 endnote 준비·측정·emit·문단 흐름 | 본문/각주 예산·번호·예약 순서·상태 변화 없는 측정 계약 보존 |
| R5 상태/구역 | TypesetState 전이와 `typeset_section_with_variant`의 조정 역할 확정 | 도메인별 직접 쓰기 제거, 명시적인 호출 순서, facade 호환, 잔여 의존 목록 |
| R6 변경 관리/통합 | 실제 모듈 지도·규칙 연결·기여 절차 정리, 전체 검증·재계측 | 추가·수정·삭제 경로를 코드/테스트로 추적 가능, 무회귀·최종 gate 증거 |

R1은 조사에서 입력과 부수효과 범위를 확인한 네 함수만 대상으로 한다.
기존 조건의 의미·이름·비교 연산·상수·반환값을 함께 고치지 않는다.
먼저 작은 절편에서 private 테스트 접근과 CI 정책을 검증한 뒤 더 큰 책임을 분리한다.

R2–R5의 실제 호출자·쓰기 위치·기존 테스트 목록을 작업 기록에 고정하고 계산 → 조정 → 상태
적용 순으로 분리한다. Stage52까지의 작은 절편별 진행은 아래 §4.1의 책임 묶음 방식으로 전환한다.
최종 상태 캡슐화 전까지 남는 직접 쓰기는 이행 항목으로 기록하며 완료로 표시하지 않는다.
줄 수를 줄이려고 거대 함수를 다른 파일에 그대로 옮긴 상태에서 종료하지 않는다.

이 구현계획 승인 후 위 절편을 순서대로 진행한다. 기존 동작 보존이 불가능하거나
IR/API/정책 변경·조판 규칙 수정이 필요해지면 그 부분을 멈추고 별도 판단을 요청한다.
기존 예외를 제거하거나 새로운 공통 알고리즘을 도입하는 승인으로 해석하지 않는다.

### 4.1 R3–R5 책임 묶음 진행으로 전환

2026-09-22 작업지시자는 작은 절편 반복의 비효율을 지적하고 R3·R4·R5 단위로 범위를
확대하도록 지시했다. 이는 **진행·검증·보고 단위 확대**이며 조판 동작 변경 허가는 아니다.
R3–R5를 한꺼번에 뒤섞는 단일 변경으로 만들지 않고 아래 순서로 연속 진행한다.

| 진행 단위 | 이번부터의 완료 범위 | 다음 묶음으로 넘어가는 조건 |
| --- | --- | --- |
| R3 잔여 전체 | 행 스캔의 남은 판단/상태 적용, 표 본체 조정, continuation의 소유·재개·종료 경계까지 완성 | 표 계산·컷·예약·실제 배치·재개 계약 및 책임 묶음 검증 통과 |
| R4 전체 | 각주 예약과 미주 준비·측정·배치의 책임 분리, 표/본문과의 예약 의존 정리 | 번호·예약 순서·본문 예산·측정 무부수효과 보존 및 책임 묶음 검증 통과 |
| R5 전체 | 상태 소유·전이와 구역 조정 확정, 도메인 외부 직접 쓰기 정리, facade 유지 | 명시적인 상태 소유·전이 경계, 호출 순서·API 호환 및 책임 묶음 검증 통과 |

- 묶음 내부는 의미 있는 경계별로 검토·되돌리기 가능한 커밋을 만든다. 커밋마다 작업을
  종료하거나 새 승인·새 보고서를 요구하지 않는다. 묶음당 하나의 작업 기록에 누적한다.
- 작은 Query 하나씩이 아니라 연결된 계산·조정·상태 소유를 함께 정리한다. 계산을 옮기고
  모든 쓰기를 거대 부모에 남긴 상태는 해당 책임 묶음의 완료로 보지 않는다.
- 진행 중에는 호출/쓰기/단락 평가/소유권 대조와 필요한 컴파일·focused 검사를 수행한다.
  컷 소유·상태 수명·예약 순서처럼 위험한 경계는 중간 검증하되, 기계적인 이동마다 동일한
  누적 집중 suite·Clippy를 모두 반복하지 않는다. 검증한 SHA와 이후 변경은 구분한다.
- 묶음 끝에서 누적 코드에 fmt·정책·native Clippy·관련 집중 계약·전체 회귀와 §7.2의
  Native/fresh Docker WASM 대조를 수행한다. 앞 절편의 통과를 새 묶음의 결과로 대신하지 않는다.
- 기존 고정 baseline은 보존하고 각 묶음의 시작/종료 SHA를 기록한다. 검증 worktree는
  clean 상태와 증적 보존을 확인해 재사용하며, 내부 커밋마다 새 worktree를 만들지 않는다.
  기존 worktree·target·사용자 변경을 임의로 삭제하지 않는다.
- 정상적인 R3→R4→R5 진행에는 작은 절편별 재승인을 요구하지 않는다. 실제 회귀나
  의미 보존 불가능·IR/API/조판 정책 변경 필요가 발견되면 해당 경계를 멈추고 보고한다.
  원격 push·PR·댓글 및 제출 전 PR CI 전체 검증의 별도 승인 절차는 변경하지 않는다.

R6 변경 관리 정본·전체 통합·재계측과 최종 제출 게이트는 별도 완료 항목으로 유지한다.

## 5. 테스트의 위치와 보존

- 기존 `typeset.rs`의 네 `#[cfg(test)]` 모듈은 우선 같은 파일과 모듈 ID에 유지한다.
  helper 이동은 parent의 좁은 import로 연결하여 기존 assertion을 보존한다.
- source-side 테스트를 새 파일/모듈로 옮기거나 복제하지 않는다. `include!`로 숨겨
  테스트 inventory를 우회하는 것도 하지 않는다.
- 상태 캡슐화 시 기존 테스트의 직접 필드 접근은 실제 제품에서도 사용하는 생성/조회/전이
  API로 바꾼다. 관측하던 내용·컷·전이 의미를 유지하고 기존 검사 삭제로 정책을 맞추지 않는다.
  유지 가능한 접근 경계를 찾지 못하면 캡슐화 방식을 재검토한다.
- 새 외부 계약은 `tests/cases/` 원본에 추가한다. private 함수를 검사하려고 공개 API를 늘리지 않는다.
- `rust-unit-test-tiers.mjs --check --base-ref <고정 실제 base>`로 테스트·모듈·support item을
  확인한다. 신규 모듈·기준 상향 금지와 Git rename 인식 제약을 따른다.
- generated suite/manifest는 review worktree에서만 준비하고 stage하지 않는다.

우선 연결할 기존 계약은 줄 범위/문단 분할, saved-vpos/빈 문단, `issue_6935` 컷 공간,
`issue2424` continuation 수명·재개, `test_measure_endnote_advance_side_effect_free`다.
suite 번호를 고정하지 않고 실제 원본과 테스트 이름으로 찾는다. 매 절편의 정확한 실행 목록은
변경된 소비 경로와 대조한다. 페이지/항목 수만 비교하는 검사를 동작 전체의 증거로 격상하지 않는다.

## 6. 기여자 변경 절차와 규칙 관리

장기 구조 정본은 [typesetting_architecture.md](../../tech/typesetting_architecture.md)다.
2026-09-23 Stage56에서 아래 관리 범위를 실제 코드 경로와 연결했다.
문단→컨트롤→하위 문단 흐름, 실제 모듈 지도, 의존 방향, 책임/비책임과 변경 절차를 담는다.
표의 의미 규칙은 기존 `table_layout_rules.md`를 참조하고 내용을 중복 정의하지 않는다.
기존 기술 지도와 기여 안내에는 필요한 링크만 추가한다.

규칙별로 의미 기반 식별자, 근거, 적용/비적용 조건, 담당 구현, 입력/결과·상태 소유자,
소비자와 관련 테스트를 연결한다. 이슈 번호는 변경 이력이며 규칙 이름의 대체물이 아니다.
기존 예외의 근거가 불명확하면 “근거 확인 필요”로 표시하며 타당한 규칙으로 새로 승인하지 않는다.
우선 이번에 이동한 규칙을 대상으로 작성하고 전체 엔진의 규칙 목록이 완성됐다고 주장하지 않는다.

| 작업 | 기여자가 확인할 것 | 리뷰 기준 |
| --- | --- | --- |
| 추가 | 기존 규칙 재사용 가능성, 담당 모듈, 입력/결과, 적용·비적용 사례 | 새 규칙이 다른 모듈의 가변 상태를 직접 소유하지 않는가 |
| 수정 | 규칙 소비자·좌표/단위·분기 경로, 변경 전후 계약과 증거 | 계산만 바꾸고 실제 소비자를 누락하지 않았는가 |
| 삭제/대체 | 모든 호출부·fallback·공유 타입·테스트·문서, 대체 책임 | 다른 규칙의 보호 계약까지 삭제하지 않았는가 |
| 구조 이동 | 원래 함수와 새 위치, 가시성, 실행 순서, 상태 수명 | 동작 변경이 섞이거나 중복 소유가 생기지 않았는가 |

별도 양식·새 CI 서비스를 강제하지 않고 기존 PR 설명과 코드 문서에 이 연결을 남긴다.
모듈별 문서만 만드는 대신 Rust 접근 제어와 명시적 입출력으로 가능한 경계를 강제한다.

## 7. 검증 및 중단 기준

테스트 분리 지침: 새 회귀 테스트는 제품 `src/**`에 추가하지 않고 `tests/cases/` 원본으로
작성해 별도 integration suite에서 실행한다. 기존 private white-box 계약의 crate 이전은
제품 내부 경계와 함께 검토하며, 테스트를 위해 public API나 cfg support 기준선을 늘리지 않는다.

1. 묶음 내부: 원본/변경 함수·호출자와 상태 쓰기를 대조하고, 연결된 변경 경계에 필요한
   컴파일·focused test를 수행한다. 기계적 이동마다 동일 누적 suite를 반복하지 않으며,
   위험한 소유권/상태 전이 경계의 검증은 묶음 종료까지 무조건 미루지 않는다.
2. 책임 묶음 완료(R3/R4/R5 각각): 정확한 종료 head에서 fmt·적용되는 테스트 정책·native
   Clippy·누적 집중 계약·전체 회귀를 실행한다. 동일 입력·설정의 baseline과 변경본에서 내용 소유권, 컷, 기하 및
   실제 영향 페이지의 native/fresh Docker WASM 출력을 대조한다. 기존 잘못된 출력을 보존한 것은
   구조 이동의 무회귀 증거이지 올바른 조판이라는 승인이 아니다.
3. 제출 전: [local_validation §4.3](../../manual/pr_review/local_validation.md#43-변경-범위별-기본-검증)의
   fmt·native/WASM/workspace Clippy·workspace build·전체 회귀·Native Skia·WASM 및
   [시각 검증](../../manual/verification/visual_verification_governance.md)의 적용 gate를 정확한 head에서 수행한다.
   현재 baseline 실행을 변경 head 결과로 재사용하지 않는다.
4. Cargo는 고정 review target에서 순차 실행한다. 실제 제출 base가 갱신되면 base/head를 다시
   고정하여 정책·회귀를 확인한다. 기존 baseline과 통합 후 baseline은 구분한다.
5. 복잡도는 같은 계측 조건으로 재측정하되 총 줄 수·CC 감소율을 단독 통과 기준으로 쓰지 않는다.
   책임별 변경 위치·쓰기 권한·남은 역방향 의존이 명확해졌는지가 주된 구조 검토 항목이다.

새 출력 차이 또는 실제 회귀는 해당 절편에서 추적하고 해소한 뒤 진행한다. 기준값·ignore·golden을
완화하지 않는다. 원인이 기존 조판 결함이면 증거를 보존해 별도 작업으로 분리하며,
리팩토링에 섞어 고치거나 한컴 정답에 맞추기 위한 범위 확대를 하지 않는다.

## 8. 승인과 착수

1단계 결과를 `816f57818`로 커밋한 후 이 구현계획을 작성했다.
이번 절차에서는 제품·테스트·CI 코드와 원격 저장소를 변경하지 않았다.
2026-09-20 작업지시자의 “승인합니다”에 따라 **R1 줄 조회 책임 분리**부터 진행한다.
2026-09-22 작업지시자 지시에 따라 Stage52 이후 **R3 잔여 전체 → R4 전체 → R5 전체**로
진행 단위를 확대했다. 이번 계획 변경 자체는 제품 수정이나 해당 묶음의 검증 완료를 뜻하지 않는다.

2026-09-23 PR 전 devel 통합 승인에 따라 `1966af77fa8046c844d654b157b5168baad8a30e`를
`6003fe35689ee9be02d2b05737430e648b07361e`로 merge했다. 원격 typeset 변경은 분리 모듈에
반영했으며 집중 403건을 통과했다. [Stage57](../../working/archives/task_m100_7280_stage57.md)에 기록한다.
최초 구조 비교 baseline은 보존하고, 이후 제출 검증은 이 최신 base와 실제 통합 head로 수행한다.
기존 R5/R6 결과를 새 head의 전체 회귀·시각 검증 결과로 대신하지 않는다.
