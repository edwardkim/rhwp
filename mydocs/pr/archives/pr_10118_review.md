# PR #10118 검토 — HWPX 비표시 쪽 번호 저장

## 최종 판정

**승인 및 일반 병합 완료.** 원 커밋의 필수 CI와 최신 `devel` 병합 트리를 다시 확인했다. 병합 커밋은 [`3e12aba998`](https://github.com/edwardkim/rhwp/commit/3e12aba9982c0931400617e8fb5f746b2509f5a5)이다.

작성자 `seo-rii`, 검토자 `edwardkim`, 원 커밋 `3368ecf12e8ccd5ed6f4b886b2e3f7291cc2d8db`. [원 PR](https://github.com/edwardkim/rhwp/pull/10118) · [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/48204006436/job/147977843577).

기준 `0ac0b3c978095dc6fa810ed9755940f5b1bf8174`, 누적 검증 소스 `f5009de016caf580562569b07a649267b9f518bc`, 최종 트리 `919bc0c499ce187e081a6646bdcbb8eeef946fc3`.

## 로컬 검증

용인시 원본의 표시되지 않는 쪽 번호 네 개를 확인했다. 기준은 첫 슬롯만 저장하고, 후보는 Native·fresh WASM 두 차례 저장 및 재열기에서 네 슬롯과 글자 모양 경계를 유지했다. 첫 셀에 글자 하나를 넣으면 네 슬롯의 UTF-16 위치가 한 칸 이동했다. 두 번째 저장본은 한컴 재인쇄 입력과 SHA-256이 같다. 원본·저장본의 표와 문단 소속이 독립 Print와 대응하며 4쪽의 글자 폭과 획 굵기에 기존 차이가 있다.

원 커밋의 Full CI와 필수 검사를 재사용했다. 누적 후보에서 Native 집중 검사, 최적화 WASM과 영향 문서 검증을 실시했다. [공통 검증 기록](../assets/seo-rii-20261209/README.md).

관련 이슈 #6869.

## Merge 후 contributor PR comment 계획

대상 문서의 비교·overlay PNG는 공통 검증 기록의 문서별 증적을 사용한다. 확인한 기존 차이와 자동 수치의 범위를 함께 기록한다. [Visual Sweep의 GitHub merge comment](../../manual/verification/visual_sweep_guide.md#github-merge-comment).

증적이 반영된 커밋에 고정한 raw URL로 PNG 응답과 원본 해시를 대조한 뒤 게시하고, API에서 본문을 확인한다.
