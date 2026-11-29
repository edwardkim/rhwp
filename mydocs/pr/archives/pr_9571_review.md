# PR #9571 리뷰 · 행/열 바꿈 복사 버퍼를 둘째 자리와 맞바꾸는 API

## 최종 판정

**승인.** Native와 최적화된 WASM의 공개 API에서 사용자와 자동화의 두 버퍼가 각자 붙는 것을 확인했다. 새 문서를 만들면 두 버퍼가 초기화된다. 원 커밋의 필수 검사와 최신 devel 병합 시뮬레이션을 확인한 뒤 일반 병합했다.

## 변경 및 증거

- [원 PR #9571](https://github.com/edwardkim/rhwp/pull/9571) · 작성자 semanticist21 · 원 head 627438d4088f0adf88cdb7ea7814ac3130c53891.
- Native 집중 회귀 21건을 실행한 누적 검토 후보는 c497ded431d21c6ecaa269ce7f9907e65599c51e이다. 편집과 저장의 메모 경로도 새 WASM을 연결한 Studio에서 HWP·HWPX 두 차례 왕복으로 확인했다.
- 이 PR의 검토 범위는 파일 열기·저장 계약 또는 편집 세션 API다. 공통 조판 규칙 변경은 비해당이다.
- 병합 직전 devel 0f05df6db5b0a1a42f04373cd5e9ee19cbb951d7과 원 head의 병합 트리 6c3b6bc492d06eaf69ccf701e8b771cb2fb04e5c가 실제 병합 결과와 같았다.
- 같은 원 head에서 승인 리뷰와 CI 성공을 확인했다. [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/46182335075/job/141102743071) · [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/46185005098) · [승인 리뷰](https://github.com/edwardkim/rhwp/pull/9571#pullrequestreview-6100900313).

## 병합과 후속 처리

[병합 커밋 2b6710f2cf82](https://github.com/edwardkim/rhwp/commit/2b6710f2cf8291e0989c1abe12cab5887ba5c3bc)을 devel에서 확인했다. 편집 API 변경으로 독립 이슈는 없다.
