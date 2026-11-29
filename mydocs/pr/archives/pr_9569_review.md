# PR #9569 리뷰 · fix(hwpx): HWP 그림 압축을 재사용할 때 gzip 꼬리를 제외

## 최종 판정

**승인.** Native 집중 검사 세 건을 통과했다. HWP 사진을 HWPX에 저장할 때 raw deflate 이후의 gzip 꼬리를 제거하고 실제 그림과 압축 바이트를 보존했다. 편집, 저장, 재열기, 재저장과 기존 그림 교체를 대조했다. 원 커밋의 필수 검사와 최신 devel 병합 시뮬레이션을 확인한 뒤 일반 병합했다.

## 변경 및 증거

- [원 PR #9569](https://github.com/edwardkim/rhwp/pull/9569) · 작성자 pblsketch · 원 head 08de6ebd0e1d79fc857267d5c98e4840023996d8.
- Native 집중 회귀 21건을 실행한 누적 검토 후보는 c497ded431d21c6ecaa269ce7f9907e65599c51e이다. 편집과 저장의 메모 경로도 새 WASM을 연결한 Studio에서 HWP·HWPX 두 차례 왕복으로 확인했다.
- 이 PR의 검토 범위는 파일 열기·저장 계약 또는 편집 세션 API다. 공통 조판 규칙 변경은 비해당이다.
- 병합 직전 devel f83998b9a0b55366b932b956f1fafe2a5d3ad24a과 원 head의 병합 트리 f9ff45ee38fe8427422a30615fde548426aaeeca가 실제 병합 결과와 같았다.
- 같은 원 head에서 승인 리뷰와 CI 성공을 확인했다. [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/46166103803/job/141051980874) · [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/46168733860) · [승인 리뷰](https://github.com/edwardkim/rhwp/pull/9569#pullrequestreview-6100899783).

## 병합과 후속 처리

[병합 커밋 0f05df6db5b0](https://github.com/edwardkim/rhwp/commit/0f05df6db5b0a1a42f04373cd5e9ee19cbb951d7)을 devel에서 확인했다. 연결 이슈는 [#8216](https://github.com/edwardkim/rhwp/issues/8216)이다. 기존 저장 성능 이슈는 앞서 종료됐으며 이번 PR의 참조로 기록했다.
