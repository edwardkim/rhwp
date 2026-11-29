# PR #9567 리뷰 · fix(hwpx): 암호로 연 HWPX의 header.encrypted 표시 (#9563)

## 최종 판정

**승인.** Native 집중 검사 네 건을 통과했다. 암호로 연 HWPX의 보호 표시, 평문 대조, HWP·HWPX 저장 바이트와 보호 저장 계약, CLI 출력을 확인했다. 원 커밋의 필수 검사와 최신 devel 병합 시뮬레이션을 확인한 뒤 일반 병합했다.

## 변경 및 증거

- [원 PR #9567](https://github.com/edwardkim/rhwp/pull/9567) · 작성자 Rero0124 · 원 head f0417f819941c877afc372f277e0bf70cc2ac4ed.
- Native 집중 회귀 21건을 실행한 누적 검토 후보는 c497ded431d21c6ecaa269ce7f9907e65599c51e이다. 편집과 저장의 메모 경로도 새 WASM을 연결한 Studio에서 HWP·HWPX 두 차례 왕복으로 확인했다.
- 이 PR의 검토 범위는 파일 열기·저장 계약 또는 편집 세션 API다. 공통 조판 규칙 변경은 비해당이다.
- 병합 직전 devel ded51d4da87ecbeb7b667fc1ae77ce825376b953과 원 head의 병합 트리 efc2aea0034fbc6c9b5ae4e388a63f537a56bd96가 실제 병합 결과와 같았다.
- 같은 원 head에서 승인 리뷰와 CI 성공을 확인했다. [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/46165445599/job/141179093604) · [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/46209300724) · [승인 리뷰](https://github.com/edwardkim/rhwp/pull/9567#pullrequestreview-6100898698).

## 병합과 후속 처리

[병합 커밋 96c83347eb5e](https://github.com/edwardkim/rhwp/commit/96c83347eb5e2be414622034bc8e1c708562cef1)을 devel에서 확인했다. 연결 이슈는 [#9563](https://github.com/edwardkim/rhwp/issues/9563)이다. 병합 후 완료 상태를 확인했다.
