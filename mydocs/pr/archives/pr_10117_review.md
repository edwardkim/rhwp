# PR #10117 검토 — 중첩 표 캐럿 조회

## 최종 판정

**승인 및 일반 병합 완료.** 원 커밋의 필수 CI와 최신 `devel` 병합 트리를 다시 확인했다. 병합 커밋은 [`23f3bbbab6`](https://github.com/edwardkim/rhwp/commit/23f3bbbab650588bd6e6f21ec9db431eecd74c8a)이다.

작성자 `seo-rii`, 검토자 `edwardkim`, 원 커밋 `a0549be7e0483bd749cec4f2da61f4ae022998f3`. [원 PR](https://github.com/edwardkim/rhwp/pull/10117) · [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/48204000706/job/147977946934).

기준 `0ac0b3c978095dc6fa810ed9755940f5b1bf8174`, 누적 검증 소스 `f5009de016caf580562569b07a649267b9f518bc`, 최종 트리 `919bc0c499ce187e081a6646bdcbb8eeef946fc3`.

## 로컬 검증

본문 캐럿 조회가 페이지 영역 노드를 제외하고 기존 트리를 읽는 경로를 확인했다. 브라우저에서 중첩 표의 네 글자 경계를 확인했다. 편집 직후와 저장·재열기 뒤의 좌표가 각각 기준과 같고, 같은 코드의 실문서 306곳에서 히트 테스트도 일치했다.

원 커밋의 Full CI와 필수 검사를 재사용했다. 누적 후보에서 Native 집중 검사, 최적화 WASM과 영향 문서 검증을 실시했다. [공통 검증 기록](../assets/seo-rii-20261209/README.md).

관련 이슈 #8701 · #4128.
