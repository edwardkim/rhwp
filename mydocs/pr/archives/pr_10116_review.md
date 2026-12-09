# PR #10116 검토 — 인쇄 단색 채움 조회 캐시

## 최종 판정

**승인 및 일반 병합 완료.** 원 커밋의 필수 CI와 최신 `devel` 병합 트리를 다시 확인했다. 병합 커밋은 [`ab80dcffbe`](https://github.com/edwardkim/rhwp/commit/ab80dcffbe419de280f18e50dd85fc338463796c)이다.

작성자 `seo-rii`, 검토자 `edwardkim`, 원 커밋 `9f59fdedc08958fc505fe8c6aa5021452197e814`. [원 PR](https://github.com/edwardkim/rhwp/pull/10116) · [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/48198581476/job/147962214925).

기준 `0ac0b3c978095dc6fa810ed9755940f5b1bf8174`, 누적 검증 소스 `f5009de016caf580562569b07a649267b9f518bc`, 최종 트리 `919bc0c499ce187e081a6646bdcbb8eeef946fc3`.

## 로컬 검증

앞쪽 단색 채움이 뒤 페이지의 인쇄 좌표에 반영되는 Native 집중 회귀가 통과했다. 브라우저에서 인쇄 요청 순서를 1→9쪽과 9→1쪽으로 바꾸어도 같은 쪽의 PNG가 같다. rowbreak 18쪽과 KTX-003 1쪽은 Native·fresh WASM 각각 기준과 픽셀 단위로 같다. 한컴 Print와 직접 비교해 도식, 이어받은 표, 본문과 운임표 위치를 확인했다. 글자 획과 제목 장식의 차이가 기존부터 남는다.

원 커밋의 Full CI와 필수 검사를 재사용했다. 누적 후보에서 Native 집중 검사, 최적화 WASM과 영향 문서 검증을 실시했다. [공통 검증 기록](../assets/seo-rii-20261209/README.md).

관련 이슈 #8701.

## Merge 후 contributor PR comment 계획

대상 문서의 비교·overlay PNG는 공통 검증 기록의 문서별 증적을 사용한다. 확인한 기존 차이와 자동 수치의 범위를 함께 기록한다. [Visual Sweep의 GitHub merge comment](../../manual/verification/visual_sweep_guide.md#github-merge-comment).

증적이 반영된 커밋에 고정한 raw URL로 PNG 응답과 원본 해시를 대조한 뒤 게시하고, API에서 본문을 확인한다.
