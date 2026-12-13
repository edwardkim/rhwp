# PR #10271 Archive B 빌드 작업에서 통합 테스트 실행

[PR #10271](https://github.com/edwardkim/rhwp/pull/10271)의 검증 head `90d77afaf57a46350d48e31b30785ac9368fbb05`를 작업지시자 승인으로 [작성자가 직접 검토](https://github.com/edwardkim/rhwp/pull/10271#pullrequestreview-6322552919)했다. 최신 devel `d7767f694049`와의 병합 시뮬레이션 트리 `6a73dd655115`가 2026년 12월 14일 07:19 KST [병합 커밋](https://github.com/edwardkim/rhwp/commit/64f51a38445bd43c2ea70be2a56beb3e0c3db868) `64f51a38445bd43c2ea70be2a56beb3e0c3db868`의 트리와 일치한다. 보류 의견이 없었고 일반 권한으로 devel에 병합했다.

## 입력과 실행 계약

두 번째 checkout과 archive 전달을 없애고 첫 checkout에서 검토용 PNG만 제외했다. 선택한 Cargo 인자를 NUL로 구분해 같은 작업에서 재사용한다. 새 표본 목록과 읽기 권한, 필터와 분할, 실패 전파를 유지했다. 예상·실행 건수가 양수로 일치할 때만 기존 이름의 집계 작업에서 shard-count-b-1을 올린다. 조판·렌더링·제품 코드에는 변경이 없다.

[고정 소스 비교](https://github.com/edwardkim/rhwp/issues/10251#issuecomment-7658038216)에서 추적 입력 8,208개의 경로와 해시, 테스트별 1,926건 통과와 1건 생략이 일치했다. B 경과 시간은 26분 26초에서 18분 41초로 줄었다. 단독 재시도는 재빌드로 약 10분이 더 들 수 있다. 재시도 49건에서 워커만 재실행한 사례는 없었다.

## 실제 검증

- actionlint와 diff 검사를 통과했다. Python 계약 359건, Node 계약 229건, 시간 자료 및 재사용 검증 380건이 통과했다.
- [Full CI](https://github.com/edwardkim/rhwp/actions/runs/49100279814)와 CI Impact Policy가 통과했다. [B](https://github.com/edwardkim/rhwp/actions/runs/49100279814/job/151036729735)는 checkout 176초, 작업 20분 3초였다. 예상 2,789건과 고유 통과 ID 2,789건이 일치하고 5건을 생략했다. 시간 자료의 17개 대상과 692개 사례를 확인했다. 나머지 두 대상은 native-skia 전용이며 [Native 검사](https://github.com/edwardkim/rhwp/actions/runs/49100279814/job/151036706703)에서 실행했다.
- [전체 집계](https://github.com/edwardkim/rhwp/actions/runs/49100279814/job/151046408183)는 예상과 실행 모두 14,866건이다. PR 생성부터 집계까지 33분 50초이며 마지막 선행 작업은 E였다. B 경과 시간의 개선 폭을 전체 단축량으로 환산하지 않았다.
- [후속 게시](https://github.com/edwardkim/rhwp/actions/runs/49171669943/job/151263678074)에서 원 PR 실행 49100279814의 첫 시도와 병합 SHA를 확인했다. 게시 결과는 `published=true`, [자료 커밋](https://github.com/edwardkim/rhwp/commit/a484714ae99096caac427b1fbb524bb0602c37a0)은 `a484714ae99096caac427b1fbb524bb0602c37a0`이다.
