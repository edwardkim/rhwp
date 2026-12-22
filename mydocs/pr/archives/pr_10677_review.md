# PR #10677 통합 검토

- 원 PR #10675, `planet6897`, **승인**. [개별 검토](pr_10675_review.md)
- 원 PR head `447e93ec2799599cb0adae4f5917ec33140860c1`, 기준 `d62f4a30a45eb3a36263fe81c2942aa5f441260a`. 네 원 커밋을 순서대로 체리픽했다. 메인터너 제품 보정 없음.
- 핵심 법령 17560425의 Native/fresh WASM 4쪽 양쪽 100.00%, 17443009 대조군 반올림 100.00%. 원 PR 대비 페이지 하락 0쪽. [쪽별 비교](../assets/issues-oldest-batch23-20261223/pr10675/page-comparison.tsv). Native 및 WASM 실제 반복 편집·저장 20건씩 통과.
- 전체 nextest 15,904 PASS/43 SKIP/0 FAIL, 집중 29건, 최소 글꼴 사전 검사, fmt·Clippy 3종·workspace build·suite manifest·doc test 통과. [로컬 검증](../assets/issues-oldest-batch23-20261223/pr10675/local-validation.json). 정본 24종의 변경 경로에 해당하는 일반 ViewText 문서 0종, 기존 보호 문서 5,264쪽 증적 재사용.
- #10522 기존 16쪽 중 전체판 글꼴 공급으로 11쪽의 이전 미달이 회복됨. 다른 표·본문·차트의 실제 조판 차이는 추가 처리 대상이다. [접수 기록](../assets/issues-oldest-batch23-20261223/issue-intake.md).

코드 head `9db6d8f3dae68752e1b5ba3b48ad29542abff9a7`의 [CI](https://github.com/edwardkim/rhwp/actions/runs/51190184366), [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/51190184265), [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/51190184313), [Proptest roundtrip](https://github.com/edwardkim/rhwp/actions/runs/51190184394), [Print receipts](https://github.com/edwardkim/rhwp/actions/runs/51190184132), [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/51195053326) 성공. 최신 head 성공 32개·생략 7개·실패 0개. 초기 Controller startup_failure 이후 최신 정책 SUCCESS 확인. [코드 CI 기록](../assets/issues-oldest-batch23-20261223/code-ci.json).

## Merge 후 contributor PR comment 계획

#10675에 최종 merge SHA, 전쪽 TSV 및 1·4쪽 Native/fresh WASM overlay, 실제 반복 저장 및 CI 링크를 게시하고 reviewer 지정 정리·원 PR 종료를 확인한다. #10522의 전체판 글꼴 확인 자료는 해당 열린 이슈에 경과로 연결하며 남은 실제 조판 범위를 유지한다.
