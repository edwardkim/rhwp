# PR #10175 프런트엔드 WASM 빌드 캐시 검토

검토 커밋은 `2cce01d803bf60c61b14edb6024fe01bac0f766f`다. CI 검사 31개가 성공했고 6개는 기존 조건에 따라 생략됐다. 작업지시자의 명시 승인으로 셀프 리뷰를 기록하고 2026년 12월 11일 02:42 KST에 devel에 병합했다. [셀프 리뷰](https://github.com/edwardkim/rhwp/pull/10175#pullrequestreview-6285084837) · [병합 커밋](https://github.com/edwardkim/rhwp/commit/530faafcfd68bfc338077618b37af784acad6ac0)

같은 트리의 포크 PR에서 최적화 빌드는 21분 32초에서 14분 56초로, PR 대기는 38분 02초에서 32분 37초로 줄었다. TAP 테스트 3,182건의 이름과 판정, WASM·JS 해시가 일치했다. upstream PR에서도 최적화 빌드와 프런트엔드 검사가 성공했고 캐시 저장은 생략됐다. [Cold](https://github.com/postmelee/rhwp/pull/15) · [Warm](https://github.com/postmelee/rhwp/pull/17) · [upstream CI](https://github.com/edwardkim/rhwp/actions/runs/48583139046)

기존 devel/main 수동 회귀 실행에서 최적화 빌드와 검사가 성공하고 정확한 키가 없을 때 저장한다. 실험 저장 비용은 9초와 약 402 MiB였다. 저장소 전체 한도에 따른 퇴출 가능성을 고려해 캐시 전용 실행은 추가하지 않았다. Frontend와 Render Diff의 산출물 공유는 별도 검증 대상으로 남는다. [하위 이슈 #9913](https://github.com/edwardkim/rhwp/issues/9913)
