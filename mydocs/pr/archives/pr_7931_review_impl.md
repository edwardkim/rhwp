# PR #7931 통합 검토 구현 계획

- 원 head `b4003f89fceb8df6e64652dfdf9ec1cfcd642cf1`, 기준 devel `fe5725dc384689b45d60ef8ea4c83138bc2701d8`.
- [공통 실행 계획](../../plans/archives/pr_review_seo_rii_20261017.md)의 순차 gate를 따른다.
- 고유 적용 대상 5개. 아래 SHA는 원 author를 보존해 오래된 순서로 적용한다.
- merge commit과 다른 PR에 이미 속한 commit은 중복 적용하지 않는다.
- 충돌·보정·검증 결과는 [개별 review](pr_7931_review.md)에 연결하며 검증 전 완료를 단정하지 않는다.
- rollback은 통합 PR 제출 전 이 작업 branch에서만 판단한다. 사용자 source/fork/history를 재작성하지 않는다.

## 원 commit 순서

- `2522f686c8d157a74fb1cb45bc07d0e02eea4b4d`
- `d9687ef02f7b6e147a422ae5c997632042363cda`
- `bfa642725592d3eb672ae8202bad1b149e57f90d`
- `56e05b8c0146722756930579adc1b00d05a83324`
- `a619b9cc8e5fe42c3d6c662c436a9ff761588350`

## draft 제외

다음 commit은 draft #7930의 Qt 창 기능이므로 적용하지 않는다.

- `a3aabfecb0d9b398f6d5c5acd800296dd4cb2842`
- `3880a3345d029f96f69c80d518ac1ba9c3d0a4d3`
- `f5fd95c51e5e7a13bb8fec1568940a4e6dbca306`
- `862957ec2ad738a3f3446e7e7fbee63eaab98a3f`
- `1b40b1ce1b1ad1e6064d6d3e478a009ae8aa0912`

## 실제 적용 결과

- 원 `2522f686c8d157a74fb1cb45bc07d0e02eea4b4d` → 통합 `eb2b92e8059c304498df18a14c1e497a5d927f82` (applied).
- 원 `d9687ef02f7b6e147a422ae5c997632042363cda` → 통합 `695fbbdbe196a0e6ffc3097102751d6398d4637b` (applied).
- 원 `bfa642725592d3eb672ae8202bad1b149e57f90d` → 통합 `baf3efb6428c62d38db07c15838eb3b0b8bbd38d` (applied).
- 원 `56e05b8c0146722756930579adc1b00d05a83324` → 통합 `52ee9a9ff1aac16a58857da9bc558a79eb6b128b` (applied).
- 원 `a619b9cc8e5fe42c3d6c662c436a9ff761588350` → 통합 `52ee9a9ff1aac16a58857da9bc558a79eb6b128b` (empty-preserved-by-current-tree).

[충돌·원 merge 해소 대조](../../working/archives/task_m100_536_integration_review_stage1.md). 로컬 필수 검증을 완료했다. 원격 CI는 실제 통합 PR 생성 뒤 확인한다.

## 통합 후보 검증 연결

- 원 commit 적용과 merge 해소는 위 실제 SHA mapping 및 [1단계](../../working/archives/task_m100_536_integration_review_stage1.md)를 따른다. 누적 source diff를 같은 PR의 고유 변경으로 반복 적용하지 않았다.
- 런타임/검사 분리는 `456ac3585`, 독립 Print 근거의 공통 극한 이름은 `d9a0b1c79`, 정식 원본 회귀는 `1ed02ebff`, font-request 반례·Print 보존은 `068769e9d`에 연결한다. 이 보정들을 원 contributor가 작성한 것으로 표시하지 않는다.
- 실제 실행 결과·source/binary/font/PDF hash와 직접 판독은 [5단계](../../working/archives/task_m100_536_integration_review_stage5.md)·[6단계](../../working/archives/task_m100_536_integration_review_stage6.md)에 있다. 기본 전체 nextest는 10,643 PASS / 0 FAIL / 45 skipped로 끝났다. Native 집중 277 PASS, 공식 Skia lib 4,043 PASS와 focused 2+4 PASS, format·Native/WASM/workspace lint·workspace build·doc test·실제 feature-off ABI·기존 HFT Native 검사도 완료했다. 원격 exact-head CI는 미실행이며 이후 실제 결과로 trailing 기록을 갱신한다.
- 최종 판정과 merge 후 원 PR comment 계획은 같은 번호의 개별 review에 유지한다. 통합 PR 번호의 별도 review를 만들거나 contributor branch를 rewrite하지 않는다.

## 최신 base 리베이스

새 base `b7a5388034ee66f58a7e1d5363974e83b6374f57`, 직후 head `a7aac1a9ce5b2b902471ecd8f234f7d72834812d`. [7단계](../../working/archives/task_m100_536_integration_review_stage7.md)의 새 head 검증은 진행 중이다. 위 실제 적용 SHA는 리베이스 전 기록이며 아래는 현재 대응이다.

- 이전 통합 `eb2b92e8059c304498df18a14c1e497a5d927f82` → 현재 `83ae7eae8d2ee58c0efce464c89e8967240c7cb8`.
- 이전 통합 `695fbbdbe196a0e6ffc3097102751d6398d4637b` → 현재 `c9bc8d570af04ba7bd8844219c3c49cceb1d9ab5`.
- 이전 통합 `baf3efb6428c62d38db07c15838eb3b0b8bbd38d` → 현재 `a2abd0de085d69b85d79643d453bfc5143362a31`.
- 이전 통합 `52ee9a9ff1aac16a58857da9bc558a79eb6b128b` → 현재 `6a94f40c68f68898e9baff5ac46dd1c37760ac61`.

## 최종 source의 원 commit 연결

- 원 `2522f686c8d157a74fb1cb45bc07d0e02eea4b4d` → 현재 `27d0e65b1620a0b3c200e0281a34f5813bd650a2`.
- 원 `d9687ef02f7b6e147a422ae5c997632042363cda` → 현재 `930985df58f3f87daadad74ebfe09427e469d9d5`.
- 원 `bfa642725592d3eb672ae8202bad1b149e57f90d` → 현재 `c89a6c34283b091ce7c660297003270b34a64e10`.
- 원 `56e05b8c0146722756930579adc1b00d05a83324` → 현재 `1b0e7d0f6b4b4fc9ea9654bcdd3b309cc8eecaac`.

## 최신 devel 통합 검증

현재 producer `3535106051394672e93ca8401ff9eae8b449ec20` /base `9415b920c8dec299e8ada69b01dbd1c3c044f1f1`의 전체 회귀10779PASS와 실제 소비 경로 검증은 [8단계](../../working/archives/task_m100_536_integration_review_stage8.md)를 따른다.원 contributor author와164개 리베이스 commit의 순서·제목을 보존했다.원격 CI·merge 결과는 실제 확인 뒤 같은 PR trailing 기록에 추가한다.

## 통합 PR #7969 code head CI 완료

검증한 통합 code head `c5b99e2c2825f1c56e9750134fc5722f916a8a8b`의 [CI](https://github.com/edwardkim/rhwp/actions/runs/39007700375) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/39007700497) · [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/39007700494) · [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/39007700528) · [Proptest roundtrip](https://github.com/edwardkim/rhwp/actions/runs/39007700524) · [CI Impact Policy Controller](https://github.com/edwardkim/rhwp/actions/runs/39008935219)가 실제 성공했다. CodeQL의 JavaScript/TypeScript·Python·Rust·Actions Analyze와 GHAS CodeQL check도 성공했다. Full CI의 Native·lint·frontend, archive A/B/C/D builder·worker가 실제 성공했으며, 별도 WASM Build job의 skip과 frontend fresh WASM 성공을 구분한다.

같은 PR의 review·오늘할일 trailing head CI와 normal merge는 다음 단계다.
