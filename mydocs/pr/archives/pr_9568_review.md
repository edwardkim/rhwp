# PR #9568 리뷰 · fix(hwp3): 연결 그림의 빈 BinData 자리 항목을 저장하지 않음 (#9565)

## 최종 판정

**승인.** Native 집중 검사 네 건을 통과했다. HWP3 연결 그림의 순번과 경로를 보존하고 HWP 및 HWPX 저장본의 빈 BinData 생성을 제거했다. 재열기와 패키지 검사에서 확인했다. 원 커밋의 필수 검사와 최신 devel 병합 시뮬레이션을 확인한 뒤 일반 병합했다.

## 변경 및 증거

- [원 PR #9568](https://github.com/edwardkim/rhwp/pull/9568) · 작성자 Rero0124 · 원 head 296ae944695e200fc5bf85b3a6b1609a99aa20eb.
- Native 집중 회귀 21건을 실행한 누적 검토 후보는 c497ded431d21c6ecaa269ce7f9907e65599c51e이다. 편집과 저장의 메모 경로도 새 WASM을 연결한 Studio에서 HWP·HWPX 두 차례 왕복으로 확인했다.
- 이 PR의 검토 범위는 파일 열기·저장 계약 또는 편집 세션 API다. 공통 조판 규칙 변경은 비해당이다.
- 병합 직전 devel 96c83347eb5e2be414622034bc8e1c708562cef1과 원 head의 병합 트리 1a024194c53ee887fbfa36b8b410236d40ff290c가 실제 병합 결과와 같았다.
- 같은 원 head에서 승인 리뷰와 CI 성공을 확인했다. [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/46165451861/job/141178348007) · [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/46209062999) · [승인 리뷰](https://github.com/edwardkim/rhwp/pull/9568#pullrequestreview-6100899259).

## 병합과 후속 처리

[병합 커밋 f83998b9a0b5](https://github.com/edwardkim/rhwp/commit/f83998b9a0b55366b932b956f1fafe2a5d3ad24a)을 devel에서 확인했다. 연결 이슈는 [#9565](https://github.com/edwardkim/rhwp/issues/9565)이다. 병합 후 완료 상태를 확인했다.
