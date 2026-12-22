# 자동 저장 유휴 회귀의 시계 결정성 보완

첫 기여 PR #10655의 [Frontend package gates](https://github.com/edwardkim/rhwp/actions/runs/51005261622/job/157488791685)에서 `autosave-manager.test.ts:202`의 마지막 draft 수 기대값만 0 대 1로 실패했다. 해당 PR은 자동 저장 관리자와 이 테스트 파일을 수정하지 않았다. 오래 걸리는 동기 입력, IME와 비동기 조판에서 자동 저장을 막는 앞선 기대값은 통과했다. 실제 타이머와 45ms의 짧은 대기에서 예약 실행 지연이 발생하면 마지막 저장의 유무가 달라지는 테스트다.

기존 제품 코드와 검증 계약을 유지하면서 Node test의 mock clock과 setTimeout을 같은 시간축으로 제어한다. 동기 명령 내부에서는 시계만 50ms 전진시켜 타이머가 실행될 수 없는 시간을 모델링하고, 명령 종료 후 IME·조판 busy 경계를 각각 전진시킨다. 마지막 입력 이후 29ms 시점까지 저장 0건, 30ms 시점에 저장 1건을 직접 검사한다. 로컬 `autosave-manager.test.ts` 17건 전체 통과.
