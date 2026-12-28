# PR #11044 검토 — Firefox Vite 8.4.4 → 8.4.6

## 최종 판정

**승인** — 통합 후보의 해당 의존성·소비 경로 로컬 검증을 완료했다. 원격 통합 PR의 최신 head 검사, mergeability 및 별도 병합 승인이 남았다.

- [원 PR #11044](https://github.com/edwardkim/rhwp/pull/11044), Dependabot, reviewer edwardkim, 원 head `820c7bd57aa5b1c502d69ebc5bb62aba50b36d12`, 원 base `9e96b23e110c27bf0a0144466a42d674bc3a4d63`.
- 원 head [CI](https://github.com/edwardkim/rhwp/actions/runs/52213152080) 성공, [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/52213151894) 성공. 개별 CI를 통합 head CI와 혼동하지 않는다.
- 통합 base `a5827de6ade06c0c6f88cb958e67c718347b73db`, code head `d94eb90f9d1bd32cc2a8da7d91ed09e9e1960de6`. 원 head를 해당 통합 커밋의 parent로 보존.

## 변경·검증 범위

Firefox manifest와 lockfile은 원 PR exact bytes를 유지했다. Vite 8.4.6/rolldown 1.6.0, npm ci·배포 build 확인. Firefox 162.0.2 실제 download → edit → save/save-as 회귀 성공: 뷰어 1개, 다운로드 3개, 두 저장 결과 edit marker 보존. OS native file picker 범위는 미검증.

[통합 구현 및 검증 근거](pr_11036_review_impl.md). 제품 Rust/source, fixture, test, baseline 변경 없음. 보호 문서 조판 비교를 새로 주장하지 않으며 통합 head의 필요한 hosted 검증이 남았다.
