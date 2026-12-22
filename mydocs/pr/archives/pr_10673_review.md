# PR #10673 리뷰 — 오래된 이슈 21차 개선 및 기여 PR 5건 통합 검토

## 최종 판정

**승인.** 개별 검토와 #8179 메인터너 개선, 최신 원 PR head·로컬 전체 검증 및 코드 CI를 완료했다.

[PR #10673](https://github.com/edwardkim/rhwp/pull/10673), 통합 담당 jangster77, 제출 head `d62322c27ec2fcadf04c5670141f810611fa8523`, 최신 로컬 검증 head `f420386783b0f2c1ff1b5f5e7059f9764cd09521`, base `05615001a3d4bd24b3fab6f28410cd028850627c`. 원 PR 5건의 개별·누적 시뮬레이션 10건과 실제 순서대로의 체리픽 검증 완료. #10667·#10668의 검토 중 갱신 커밋을 해당 원 PR 뒤에 추가하고 #8179 보정·검토 기록은 이후 배치했다.

| 원 PR | 판정 | 개별 기록 |
|---|---|---|
| #10666 | 승인 | [리뷰](pr_10666_review.md) |
| #10667 | 승인 | [리뷰](pr_10667_review.md) |
| #10668 | 승인 | [리뷰](pr_10668_review.md) |
| #10669 | 승인 | [리뷰](pr_10669_review.md) |
| #10670 | 승인 | [리뷰](pr_10670_review.md) |

## 오래된 이슈와 검증

- #8179 공개 원본 15쪽 Native 최저 98.96% → 99.88%, fresh WASM 98.97% → 99.87%. 제보 14쪽 양쪽 100.00%, 다른 14쪽 유지. [분석 및 TSV](../assets/issues-oldest-batch21-20261223/8179/analysis.md).
- #9663 실제 23쪽 HWP/HWPX의 약 0.3초 입력 지연 유지, #10522는 대규모 조판 차이 남아 있음. [이슈 선별](../assets/issues-oldest-batch21-20261223/issue-intake.md).
- #10672 기존 PDF 가져오기에서 전각 공백의 문단 소유 오류를 기준판·후보에 동일하게 확인하여 추적.

[기존 제품의 로컬 검증](../assets/issues-oldest-batch21-20261223/local-validation.json): Mac full nextest 15,899 PASS 및 #8179 기대값 보정 후 집중 PASS, Native Skia 라이브러리와 CI 21개 모듈 4,259 PASS, 11 IGNORE, 최소 글꼴 Native FFI 계약 통과. [최신 head 검증](../assets/issues-oldest-batch21-20261223/source-head-update-validation.json): Ubuntu 전체 15,910 PASS/43 SKIP/0 FAIL, Mac native/WASM/workspace Clippy·workspace build·fmt·suite policy·doc test 통과. Studio 3,036 PASS/2 SKIP, TypeScript 통과. 실제 HWP/HWPX 일반 조합 재조회 0회, 예약 크기 20pt로 빈 셀과 기존 글 뒤 조합 12단계 통과. Native 머리말·꼬리말·각주·미주·회전 글상자 크기 0 캐럿 집중 회귀 통과.

[보호 문서](../assets/issues-oldest-batch21-20261223/protected-validation.json) Native/fresh WASM 각각 24종 2,632쪽, 합계 5,264쪽 공식 하락 0. 갱신 head의 제품 변경은 편집 상태와 캐럿 조회에 한정되며 #8179 14쪽 fresh WASM PNG 해시도 이전 증적과 동일했다. 기존 전체 시각 자료를 재사용했다.

코드 head `d62322c27ec2fcadf04c5670141f810611fa8523`의 [CI](https://github.com/edwardkim/rhwp/actions/runs/51156102014) · [Canvas](https://github.com/edwardkim/rhwp/actions/runs/51156101806) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/51156101944) · [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/51156101992) · [Proptest](https://github.com/edwardkim/rhwp/actions/runs/51156101886) · [Print receipts](https://github.com/edwardkim/rhwp/actions/runs/51156102018) · [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/51162894170) 성공. 성공 34개·생략 7개·실패 0개. trailing 검사 뒤 병합·원 PR/이슈 증적 게시 및 종료·브랜치 정리를 진행한다. [CI 전체 목록](../assets/issues-oldest-batch21-20261223/code-ci.json).
