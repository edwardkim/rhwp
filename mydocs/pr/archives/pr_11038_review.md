# PR #11038 검토 — @noble/hashes 2.5.0 → 2.5.1

## 최종 판정

**메인터너 보정 후 수용 가능** — 통합 후보의 해당 의존성·소비 경로 로컬 검증을 완료했다. 원격 통합 PR의 최신 head 검사, mergeability 및 별도 병합 승인이 남았다.

- [원 PR #11038](https://github.com/edwardkim/rhwp/pull/11038), Dependabot, reviewer edwardkim, 원 head `01a73c34a82f9e4b35b76ee8ae3b8ffc84c2e8a1`, 원 base `9e96b23e110c27bf0a0144466a42d674bc3a4d63`.
- 원 head [CI](https://github.com/edwardkim/rhwp/actions/runs/52212845569) 성공, [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/52212845492) 성공. 개별 CI를 통합 head CI와 혼동하지 않는다.
- 통합 base `a5827de6ade06c0c6f88cb958e67c718347b73db`, code head `d94eb90f9d1bd32cc2a8da7d91ed09e9e1960de6`. 원 head를 해당 통합 커밋의 parent로 보존.

## 변경·검증 범위

새 VS Code lockfile에서 noble/hashes 버전·무결성만 반영했다. BLAKE3 빈 입력/abc 알려진 벡터 및 1 MiB+73-byte single/incremental digest 동일, VS Code Webview 빌드 및 VSIX license 자산 통과. 실제 VS Code GUI 표시는 미검증.

[통합 구현 및 검증 근거](pr_11036_review_impl.md). 제품 Rust/source, fixture, test, baseline 변경 없음. 보호 문서 조판 비교를 새로 주장하지 않으며 통합 head의 필요한 hosted 검증이 남았다.
