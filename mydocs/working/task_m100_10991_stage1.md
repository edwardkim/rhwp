# #10991 1단계 — 검사 경로와 실행 파일 전달

2026-12-28 · [계획](../plans/task_m100_10991_impl.md) · 기준 `dd9e1410c2`

## 검사 선택

- 기존 실행 파일을 그대로 둔 상태에서 경로 변경만 모의했다. 새 경로를 알지 못하던 판정기에서 Native Skia 6개, Render Diff 3개 파일이 누락됐다.
- `b86aac6029`를 적용한 뒤 [이전 경로와 새 경로](../report/assets/issue10883/paths.md) 240쌍의 생성·수정·삭제에 대해 기존 판정과 CI·CodeQL·Render Diff 실행 여부를 대조했다. 모든 결과가 같았다. 양방향 이름 변경은 모두 전체 검사를 선택했다.
- 28개 자동 suite와 독립 대상 20개의 합집합 48개를 유지한다. 현재 기본 실행 시간 정책에서 B·C·D·E는 10·13·12·13개다. 실행할 때는 해당 회차의 대상 선택 결과와 nextest 실행 수를 비교한다.

## 실행 경로

[실행기](../../scripts/with-test-cli.mjs)는 Cargo의 패키지 ID·소스·프로필과 실행 파일을 대조하고
[공통 조회 함수](../../tests/support/test_cli.rs)에 세 경로를 전달한다. 다음 명령은 저장소의 최소 글꼴 환경에서 실행했다.

| 확인 내용 | 결과 |
| --- | --- |
| `node scripts/with-test-cli.mjs cargo nextest run`에서 `release-test`와 세 suite 지정 | 문맥 비용 8건, 조회와 bin 목록 5건, 출처 검증 1건 통과 |
| 출처 검증에서 `RHWP_TEST_CLI` 누락 | 이전에 검사 없이 성공하던 경우가 경로 누락으로 실패 |
| 같은 실행기로 `cargo nextest archive` 후 묶음을 이동하고 원래 빌드 디렉터리를 가린 환경에서 재실행 | 14건 통과 |
| `node scripts/run-rust-test.mjs --cargo-test rhwp_q_dispatch_contract -- --profile release-test` | 5건 통과 |
| Node·Python workflow 계약, suite·실행 정책 검사 | 각 240건·379건·45건 통과 |
| 형식·suite 구성·단위 검사 상한·변경 workflow 구문 | 통과 |

변경한 Rust 검사 파일 440개의 기존 `#[test]` 함수 2,297개를 정적으로 대조했다. 경로 부재 시 건너뛰던
`live_export_provenance_map_matches_fixture_when_binary_available`의 이름에서 마지막 조건만 제거했다.
플랫폼·기능별 실제 실행 결과와 패키지 경계는 이관 뒤 확인한다. 되돌릴 때는 제품 이관과 테스트 경로 전환을 먼저 복구하고 CI 판정을 마지막에 되돌린다.
