# PR #10107 검토 — 표 히트 테스트

## 최종 판정

**승인 및 일반 병합 완료.** 원 커밋의 필수 CI와 최신 `devel` 병합 트리를 다시 확인했다. 병합 커밋은 [`928e466bbe`](https://github.com/edwardkim/rhwp/commit/928e466bbe4167f98fbcb867528ba541aafa60fc)이다.

작성자 `seo-rii`, 검토자 `edwardkim`, 원 커밋 `ac613da88183afa63a5e718e11e53aab3c87bb9b`. [원 PR](https://github.com/edwardkim/rhwp/pull/10107) · [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/48161254321/job/147836957976).

기준 `0ac0b3c978095dc6fa810ed9755940f5b1bf8174`, 누적 검증 소스 `f5009de016caf580562569b07a649267b9f518bc`, 최종 트리 `919bc0c499ce187e081a6646bdcbb8eeef946fc3`.

## 로컬 검증

페이지 트리를 빌려 읽고 각 표와 셀에서 처음 발견한 텍스트 실행의 소속을 인덱싱한다. 최적화 WASM에서 합성 표 288곳과 실제 중첩 표 306곳의 히트 테스트 JSON이 기준과 같다. 중첩 셀과 분할 행의 Native 집중 검사도 통과했다.

원 커밋의 Full CI와 필수 검사를 재사용했다. 누적 후보에서 Native 집중 검사, 최적화 WASM과 영향 문서 검증을 실시했다. [공통 검증 기록](../assets/seo-rii-20261209/README.md).
