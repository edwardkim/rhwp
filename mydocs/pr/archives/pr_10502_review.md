# PR #10502 원 PR 11건 통합 검토

## 최종 판정

**메인터너 보정 후 수용 가능 — 로컬 및 GitHub 코드 head 검증 완료.**

원 PR 11건을 최신 devel `86920b7ac43a241b458f7e28ed1918a5f7d51b8d` 위에 번호 순으로 체리픽했다. 수용 판정과 개별 검토 자료를 병합에 앞서 보존했다.

| 원 PR | 판정 | 검토 문서 |
| --- | --- | --- |
| [#10475](https://github.com/edwardkim/rhwp/pull/10475) | 승인 | [검토](pr_10475_review.md) |
| [#10476](https://github.com/edwardkim/rhwp/pull/10476) | 승인 | [검토](pr_10476_review.md) |
| [#10477](https://github.com/edwardkim/rhwp/pull/10477) | 승인 | [검토](pr_10477_review.md) |
| [#10478](https://github.com/edwardkim/rhwp/pull/10478) | 승인 | [검토](pr_10478_review.md) |
| [#10482](https://github.com/edwardkim/rhwp/pull/10482) | 승인 | [검토](pr_10482_review.md) |
| [#10484](https://github.com/edwardkim/rhwp/pull/10484) | 메인터너 보정 후 수용 가능 | [검토](pr_10484_review.md) |
| [#10488](https://github.com/edwardkim/rhwp/pull/10488) | 승인 | [검토](pr_10488_review.md) |
| [#10489](https://github.com/edwardkim/rhwp/pull/10489) | 승인 | [검토](pr_10489_review.md) |
| [#10490](https://github.com/edwardkim/rhwp/pull/10490) | 승인 | [검토](pr_10490_review.md) |
| [#10492](https://github.com/edwardkim/rhwp/pull/10492) | 승인 | [검토](pr_10492_review.md) |
| [#10494](https://github.com/edwardkim/rhwp/pull/10494) | 메인터너 보정 후 수용 가능 | [검토](pr_10494_review.md) |

## 메인터너 보정

- #10484와 #10482 누적 적용 시 충돌한 표와 문단의 두 독립 상태 필드를 보존했다. 사용자 제공 전체 천안시 원본 252쪽을 정식 입력에 포함했다. [충돌 분석](../assets/integration-9685-open-prs/conflict-analysis.md) · [전체 원본 검토](../assets/integration-9685-open-prs/cheonan-full-reference.md).
- #10494의 공개 Rust 메서드 `Table::equalize_cell_block` 기존 튜플 반환형을 복원하고 변경 여부는 내부의 `Option`으로 처리했다. 높이만 제외하도록 s13·s14 너비 41,954HU 저장·재열기 검사를 보완했다. 보정 후 집중 회귀 17건 및 전체 회귀 15,500건 통과. [원인 및 검증](../assets/integration-9685-open-prs/equalize-rust-api-compatibility.md).

## 로컬 검증

- 최소 글꼴 Mac 회귀 15,500건 성공, 실패 0, 43 skip (486.893초). Native Skia, Rust fmt/Clippy, workspace build, suite manifest, unit tiers까지 30단계 성공. 신규 샘플 보안 16종 통과.
- 보호 24종씩 Native·fresh WASM 총 5,264쪽 모두 정본 공식값 동일, 하락 및 오류 0. 기여자 보호 8/8 성공.
- 주장 문서 21종 1,310쪽씩 Native·fresh WASM 전쪽 비교 완료. 원 head를 직접 비교한 네 PR의 2,606쪽은 동일 조건의 PNG가 전부 동일했다. 기존 #10484의 PDF 인쇄 겹침·그림 및 희소 발췌 꼬리말, #10488 대학 진로 38쪽의 BMP/JPEG 인쇄 차이는 raw 값대로 기록했다. [원 head 비교](../assets/integration-9685-open-prs/original-head-comparison.json).
- #10494 추가 보정은 공개 편집 API와 호출 경계를 바꾼 것으로, 실제 편집 전후 검사를 강화하고 렌더링 소스 및 글꼴 설정이 동일한 증적을 재사용했다. [최종 로컬 검사](../assets/integration-9685-open-prs/final-local-validation.json).

## GitHub 검증

- 코드 head `3230d3fbcf77aa764c162b33826d1c483d5bf0e4`의 상태 40개 중 성공 34개, 정책상 생략 6개. [CI](https://github.com/edwardkim/rhwp/actions/runs/50252960011) · [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/50252959842) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/50252959897) · [Adapter](https://github.com/edwardkim/rhwp/actions/runs/50252959869) · [Proptest](https://github.com/edwardkim/rhwp/actions/runs/50252959911) · [Print 영수증](https://github.com/edwardkim/rhwp/actions/runs/50252959754) · [최종 CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/50256873424). [정확한 head 검사 상태](../assets/integration-9685-open-prs/code-ci-final.json).
- 이 기록의 문서-only trailing commit 검사 후 병합하고 원 PR 11건 및 완전 해결된 관련 이슈에 증적과 종료 근거를 게시한다.
