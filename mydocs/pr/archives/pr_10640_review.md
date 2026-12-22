# PR #10640 리뷰 — 구역별 셀 캐럿·IME 및 그림 드래그

## 최종 판정

**승인.** 로컬 공통 검증 및 최종 리베이스 증적을 확인했다.

## 접수 정보

| 항목 | 값 |
|---|---|
| 원 PR·작성자 | [#10640](https://github.com/edwardkim/rhwp/pull/10640) / seo-rii |
| 원 head | `216a7df238953d3b80c11065f90416bf21bce56e` |
| 최신 기준 | `962a25fa1499cf9fce808042050c692f27bca713` |
| 검토 브랜치 | `review/integration-20261222-batch17` |
| 리뷰어 | jangster77 |

| 원 커밋 | 체리픽 커밋 |
|---|---|
| `a8c889de5e5a6a5dbe11e45038adcf3a42466139` | `935f1c2406111d4b6b87b458299d9bcc86a351ad` |
| `e99429d5c2532def44135d2d37ffc72858655e13` | `7d59c298840d87cbe4d21c8d164ae83cd5ab5e1f` |
| `89cd1bff0dedbcb101d22d2a8687290d7892c914` | `5991cc0339961138ce9a4e9a445b2d4a29e202f0` |
| `a826599052eccdbe258606e41bdd8e38756bca3a` | `b9753a0c53e2e6d5bf6fd4bae96853090a90b7e4` |
| `216a7df238953d3b80c11065f90416bf21bce56e` | `a7daa9bc83457c689af9afea14ee942e12c17095` |

## 변경 검토와 증적

구역을 먼저 비교하는 캐럿 소유권, 중복 IME 물리 키를 한 번 처리하는 경계, 그림 드래그 미리보기와 실제 커밋을 검토했다. 실제 브라우저 E2E 네 건에서 교차 구역 편집 보존, 셀 글꼴 및 HWP/HWPX 두 회차 저장, 그림 미리보기 중 저장 상태 불변과 취소, drop 단일 커밋·undo/redo 및 IME 단일 처리 모두 통과했다.

[교차 구역](../assets/issues-oldest-batch17-20261222/10640/final-headless-10640-cross-section-selection.txt) · [셀 글꼴](../assets/issues-oldest-batch17-20261222/10640/final-headless-10640-cell-block-font-editing-issues8137-8146.txt) · [그림 드래그](../assets/issues-oldest-batch17-20261222/10640/final-headless-10640-issue-8263-picture-move-preview.txt) · [IME](../assets/issues-oldest-batch17-20261222/10640/final-headless-10640-ime-navigation.txt)

## 최종 공통 검증

최종 기준 `02f7c52404c486d5f1e96bf14dac6257ca424ff4`에서 29개 커밋의 patch가 전부 동일하고 제품·회귀 소스의 변경이 없음을 확인했다. [리베이스 및 검증 내역](../assets/issues-oldest-batch17-20261222/final-rebase-validation.json).

[통합 검증](../assets/issues-oldest-batch17-20261222/README.md)에 검증 head·결과 및 CI 상태를 기록한다.

## Merge 후 contributor PR comment 계획

원 head `216a7df238953d3b80c11065f90416bf21bce56e`의 반영 범위와 개별 검증 결과, 실제 메인터너 보정의 원인 및 대조 자료를 최종 병합 SHA에 고정하여 연결한다. 통합 PR의 CI 및 후속처리 기록을 연결하고 원 PR의 리뷰·종료를 확인한다.
