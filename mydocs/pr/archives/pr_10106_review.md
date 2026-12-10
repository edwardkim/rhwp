# PR #10106 검토 — SVG 래스터 재사용

## 최종 판정

**승인 및 일반 병합 완료.** 원 커밋의 필수 CI와 최신 `devel` 병합 트리를 다시 확인했다. 병합 커밋은 [`a5053d0e7b`](https://github.com/edwardkim/rhwp/commit/a5053d0e7b7e1d2aa536eeb67186a1ba86701eb3)이다.

작성자 `seo-rii`, 검토자 `edwardkim`, 원 커밋 `b51f213d0c0e311e42a6d3ad7698c3e8610f5c18`. [원 PR](https://github.com/edwardkim/rhwp/pull/10106) · [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/48190769494/job/147943250894).

기준 `0ac0b3c978095dc6fa810ed9755940f5b1bf8174`, 누적 검증 소스 `f5009de016caf580562569b07a649267b9f518bc`, 최종 트리 `919bc0c499ce187e081a6646bdcbb8eeef946fc3`.

## 로컬 검증

공개 SVG 배너를 정수 픽셀로 이동한 24프레임에서 배너 상대 RGBA가 전부 같았다. 처음 그린 뒤 23회 캐시를 사용했고, 소수 위상이 바뀐 대조에서는 새 래스터를 만들었다. 배너의 그라데이션 차이는 기존 출력에도 있다. 표지 포함 3쪽의 PNG가 Native·fresh WASM 각각 기준과 같다.

원 커밋의 Full CI와 필수 검사를 재사용했다. 누적 후보에서 Native 집중 검사, 최적화 WASM과 영향 문서 검증을 실시했다. [공통 검증 기록](../assets/seo-rii-20261209/README.md).

관련 이슈 #4599.

## Merge 후 contributor PR comment 계획

대상 문서의 비교·overlay PNG는 공통 검증 기록의 문서별 증적을 사용한다. 확인한 기존 차이와 자동 수치의 범위를 함께 기록한다. [Visual Sweep의 GitHub merge comment](../../manual/verification/visual_sweep_guide.md#github-merge-comment).

증적이 반영된 커밋에 고정한 raw URL로 PNG 응답과 원본 해시를 대조한 뒤 게시하고, API에서 본문을 확인한다.
