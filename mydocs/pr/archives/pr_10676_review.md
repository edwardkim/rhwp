# PR #10676 검토

- PR [#10676](https://github.com/edwardkim/rhwp/pull/10676)
- 판정 승인
- 기준 `cb4337d763f659aed1d6640db4c4916eab525c8d`
- 코드·검증 head `e40c614962630b26f5d88b1507881fbee62e5a08`

## 검토 범위

22차 접수 시 reviewer 미지정 외부 PR은 0건이었다. 기존 PDF 가져오기 계약의 #10672 재현과 보정, 독립 시각 검증 및 회귀를 검토했다. [개별 분석](../../tech/investigations/issue10672/analysis.md), [접수·미해결 범위](../assets/issues-oldest-batch22-20261223/issue-intake.md).

- `src/parser/pdf/structured_lowering.rs`에서 Type3 빈 비공백 문자의 페인트 보호 조건을 유지하고 일반 공백의 구조 복원을 허용했다. 실제 빈 Type3 사용 문자는 원본 43쪽의 U+3000 182회였다.
- `tests/cases/issue_7998_pdf_ideographic_space.rs`에 표 셀 편집 문단의 소유, 원본 글자폭 및 HWP/HWPX 재열기 쪽 수 검사를 추가했다. 기존 #10154 실제 빈 글자 B/C 페인트 보호도 통과했다.
- 동일 원본 및 독립 한컴 2020 Print 대조 결과 양쪽 Native/fresh WASM 각각 100.00%와 99.42%. [실제 Visual Sweep TSV 및 PNG](../assets/issues-oldest-batch22-20261223/10672/comparison.tsv). Native CLI 및 fresh WASM 직접 가져오기 결과의 HWPX 핵심 XML 동일.
- [로컬 검증](../assets/issues-oldest-batch22-20261223/local-validation.json) 최소 글꼴 환경, 집중 회귀 3건, 전체 15,902 PASS/0 FAIL/43 SKIP, fmt·Clippy 3종·workspace·suite manifest·doc test 통과. 공개 브라우저 WASM PDF 계약 271 assertion 및 17 Worker 경로 확인.
- 조판·렌더러 및 기존 HWP/HWPX 가져오기 변경이 없으므로 이전 #10673 보호 전쪽 5,264쪽 검증을 재사용했다. 기준 파일·메니페스트에 수정이 없다.

## Merge 후 contributor PR comment 계획

외부 원 PR은 없다. #10672에 merge SHA, 실제 전후 시각 증적 및 전체 검증 결과를 게시하고 종료 상태를 확인한다. #10522·#9663의 미완료 범위를 유지한다.

코드 head `e40c614962630b26f5d88b1507881fbee62e5a08`의 [CI](https://github.com/edwardkim/rhwp/actions/runs/51175654957), [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/51175654878), [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/51175655091), [Proptest](https://github.com/edwardkim/rhwp/actions/runs/51175655126), [Print receipts](https://github.com/edwardkim/rhwp/actions/runs/51175654394), [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/51181534886)가 성공했다. 최신 head 성공 29개, 생략/neutral 10개, 실패 0개와 required Build & Test 성공을 확인했다. 초기 Controller run은 job 생성 전 startup_failure였으며 최신 head 정책 상태는 SUCCESS다. [CI 근거](../assets/issues-oldest-batch22-20261223/code-ci.json).
