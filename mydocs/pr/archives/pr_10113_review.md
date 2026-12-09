# PR #10113 검토 — 쪽 크기와 전체 쪽 정보 조회

## 최종 판정

**승인 및 일반 병합 완료.** 원 커밋의 필수 CI와 최신 `devel` 병합 트리를 다시 확인했다. 병합 커밋은 [`8ad4e3964c`](https://github.com/edwardkim/rhwp/commit/8ad4e3964c5a7b618a97b29222759b82f123f287)이다.

작성자 `seo-rii`, 검토자 `edwardkim`, 원 커밋 `9e69e95aec14c5e37e85d08f39db28ff055521df`. [원 PR](https://github.com/edwardkim/rhwp/pull/10113) · [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/48193284417/job/147942799971).

기준 `0ac0b3c978095dc6fa810ed9755940f5b1bf8174`, 누적 검증 소스 `f5009de016caf580562569b07a649267b9f518bc`, 최종 트리 `919bc0c499ce187e081a6646bdcbb8eeef946fc3`.

## 로컬 검증

Native 쪽 크기가 실제 화면과 같고 페이지 트리를 만들지 않음을 확인했다. WASM에서 편람 383쪽을 포함한 394쪽의 모든 필드가 개별 조회 및 기준과 같았다. Studio 집중 257건과 CI 단위 검사용 TypeScript가 통과했다.

원 커밋의 Full CI와 필수 검사를 재사용했다. 누적 후보에서 Native 집중 검사, 최적화 WASM과 영향 문서 검증을 실시했다. [공통 검증 기록](../assets/seo-rii-20261209/README.md).

관련 이슈 #8701.
