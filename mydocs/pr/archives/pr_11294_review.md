# PR #11294 셀프 리뷰 — #11291 input-handler 분할 1라운드

- 검토 head: `838b3198d20c5cea7844544594b0f0f8c2d64a9c` (base devel `7f46aab81a`), 작성자 겸 검토 기록: edwardkim 세션.
- 기록 정본: [수행계획·1차 결과·②안 결과](../../working/task_m100_11291_stage1.md) §1~§5.

## 범위 요약

input-handler.ts **7,396→5,995줄(-1,401, -19%)** — 신설 모듈 5개(placement·
drop·format·form-overlay·overlay-svg)로 기능군 순수 이동(본문 바이트 불변·
호출부 무변경·위임 래퍼). 핵심 산출 N1: 화이트박스 추출 계약 내성화
(engineMemberSource 계열, 테스트 10+파일 전환) — S3 재도전의 테스트 갱신이
2곳으로 감소(1차 시도 7파일·25단언 대비)한 것으로 효과 실증. 1차 시도의
S3 전량 리셋·S4 보류 경위는 §4에 보존.

## 코드 리뷰(/code-review high, 전체 diff)와 보정

발견 1건(important) — engineMemberSource의 종전 '줄 끝 {' 본문 탐색이
한 줄 본문 멤버에서 다음 멤버의 본문을 조용히 반환할 수 있는 결함(가드가
엉뚱한 코드를 검증). 보정: 코드 인지 깊이 걷기 + "depth 0 복귀 '}' 가 줄
끝일 때만 종료" 규칙으로 교체 — 객체 리터럴 반환 타입·매개변수 기본값
'= {…}'·한 줄 본문 3경계 모두 실측 검증(isFormMode 60B 자기 자신만 등).

## 검증

- 커밋마다 tsc 0 · npm test 3,153/3,153(뮤테이션 원장·추출 가드 포함, 보정
  후 2연속 전량 통과 — 간헐 1건은 vite deps 레이스 기존 플레이크).
- 최종 head: edit-pipeline e2e **49/49** · studio build OK. 뮤테이션 표면
  원장 합계 보존(input-handler 40→24, 신설 4파일 합 15).
- 조판·렌더링 비접촉(Visual Sweep 비해당) · i18n 비접촉 · npm 배포 표면 무영향.

## head CI

[code head `838b3198d20c5cea7844544594b0f0f8c2d64a9c`](https://github.com/edwardkim/rhwp/commit/838b3198d20c5cea7844544594b0f0f8c2d64a9c):
**성공 17건, 건너뜀 24건, 중립 1건, 실패 0건**(총 42, 안정화 가드 2연속).

## 판정

충족 — 병합 진행(작업지시자 "셀프 리뷰 후 머지까지" 승인, 2027-01-01).
2라운드 후보(셀블록/복사·잘라내기 군집)는 이슈 #11291에 기록, 이슈는 유지.
