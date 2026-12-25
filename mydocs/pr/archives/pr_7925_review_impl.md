# PR #7925 통합 검토 구현 계획

- 원 head `c90789077afe74e595abaa672db0afd591e28c1b`, 기준 devel `fe5725dc384689b45d60ef8ea4c83138bc2701d8`.
- [공통 실행 계획](../../plans/archives/pr_review_seo_rii_20261017.md)의 순차 gate를 따른다.
- 고유 적용 대상 5개. 아래 SHA는 원 author를 보존해 오래된 순서로 적용한다.
- merge commit과 다른 PR에 이미 속한 commit은 중복 적용하지 않는다.
- 충돌·보정·검증 결과는 [개별 review](pr_7925_review.md)에 연결하며 검증 전 완료를 단정하지 않는다.
- rollback은 통합 PR 제출 전 이 작업 branch에서만 판단한다. 사용자 source/fork/history를 재작성하지 않는다.

## 원 commit 순서

- `b771805e13a2e6fac700ee72deab2ee3373a3f87`
- `82507bf82d3a295d3963a81ee248755798224817`
- `b84122bdad0bf6d00ec1fbefbc61871699ac732a`
- `6ccd160af7911238993457af9f12557b03917389`
- `a3c8dc36693e816561787f85f2a92596a035b810`

## 실제 적용 결과

- 원 `b771805e13a2e6fac700ee72deab2ee3373a3f87` → 통합 `5c675f121467fea05f1199da4d97518094b466a5` (applied).
- 원 `82507bf82d3a295d3963a81ee248755798224817` → 통합 `5ac4f0f51a088fb67f240a74de25716a60a131af` (applied).
- 원 `b84122bdad0bf6d00ec1fbefbc61871699ac732a` → 통합 `337924329f7cbb652b9c98873a974b73c72d5684` (applied).
- 원 `6ccd160af7911238993457af9f12557b03917389` → 통합 `b344430556ff6bd0d3d50d345304dc331a1d95e4` (applied).
- 원 `a3c8dc36693e816561787f85f2a92596a035b810` → 통합 `5b021e07488471c505847134265714ad0f646ac3` (applied).

[충돌·원 merge 해소 대조](../../working/archives/task_m100_536_integration_review_stage1.md). 로컬 필수 검증을 완료했다. 원격 CI는 실제 통합 PR 생성 뒤 확인한다.

## 통합 후보 검증 연결

- 원 commit 적용과 merge 해소는 위 실제 SHA mapping 및 [1단계](../../working/archives/task_m100_536_integration_review_stage1.md)를 따른다. 누적 source diff를 같은 PR의 고유 변경으로 반복 적용하지 않았다.
- 런타임/검사 분리는 `456ac3585`, 독립 Print 근거의 공통 극한 이름은 `d9a0b1c79`, 정식 원본 회귀는 `1ed02ebff`, font-request 반례·Print 보존은 `068769e9d`에 연결한다. 이 보정들을 원 contributor가 작성한 것으로 표시하지 않는다.
- 실제 실행 결과·source/binary/font/PDF hash와 직접 판독은 [5단계](../../working/archives/task_m100_536_integration_review_stage5.md)·[6단계](../../working/archives/task_m100_536_integration_review_stage6.md)에 있다. 기본 전체 nextest는 10,643 PASS / 0 FAIL / 45 skipped로 끝났다. Native 집중 277 PASS, 공식 Skia lib 4,043 PASS와 focused 2+4 PASS, format·Native/WASM/workspace lint·workspace build·doc test·실제 feature-off ABI·기존 HFT Native 검사도 완료했다. 원격 exact-head CI는 미실행이며 이후 실제 결과로 trailing 기록을 갱신한다.
- 최종 판정과 merge 후 원 PR comment 계획은 같은 번호의 개별 review에 유지한다. 통합 PR 번호의 별도 review를 만들거나 contributor branch를 rewrite하지 않는다.

## 최신 base 리베이스

새 base `b7a5388034ee66f58a7e1d5363974e83b6374f57`, 직후 head `a7aac1a9ce5b2b902471ecd8f234f7d72834812d`. [7단계](../../working/archives/task_m100_536_integration_review_stage7.md)의 새 head 검증은 진행 중이다. 위 실제 적용 SHA는 리베이스 전 기록이며 아래는 현재 대응이다.

- 이전 통합 `5c675f121467fea05f1199da4d97518094b466a5` → 현재 `b3b778d39be7215835fd2b639a0f5dc9d72c4fe6`.
- 이전 통합 `5ac4f0f51a088fb67f240a74de25716a60a131af` → 현재 `2a1e456f5905a157ba3d5f3654ba04496e63813a`.
- 이전 통합 `337924329f7cbb652b9c98873a974b73c72d5684` → 현재 `e69e364255bfdfb25c89f030ea2035c24f72f09e`.
- 이전 통합 `b344430556ff6bd0d3d50d345304dc331a1d95e4` → 현재 `d4b9ece1b7436d4c121a0fe536438078a137a978`.
- 이전 통합 `5b021e07488471c505847134265714ad0f646ac3` → 현재 `6d7db14221d1563636db959dd789643ee8177855`.

## 최종 source의 원 commit 연결

- 원 `b771805e13a2e6fac700ee72deab2ee3373a3f87` → 현재 `3c7a1405980fb2a5c6501d01cc0c56be5d84c49d`.
- 원 `82507bf82d3a295d3963a81ee248755798224817` → 현재 `9c22ba30224537fd4f22a9bf6e8358017efe17ae`.
- 원 `b84122bdad0bf6d00ec1fbefbc61871699ac732a` → 현재 `5c3eb9cb727e12f1b54439dbd349026a764bc47e`.
- 원 `6ccd160af7911238993457af9f12557b03917389` → 현재 `e2fce36d2a36f8fae5337d902ef42640cbd8fccc`.
- 원 `a3c8dc36693e816561787f85f2a92596a035b810` → 현재 `4588b53c58cdd0c226b89a0a0983ed4c55ee28e2`.

## 최신 devel 통합 검증

현재 producer `3535106051394672e93ca8401ff9eae8b449ec20` /base `9415b920c8dec299e8ada69b01dbd1c3c044f1f1`의 전체 회귀10779PASS와 실제 소비 경로 검증은 [8단계](../../working/archives/task_m100_536_integration_review_stage8.md)를 따른다.원 contributor author와164개 리베이스 commit의 순서·제목을 보존했다.원격 CI·merge 결과는 실제 확인 뒤 같은 PR trailing 기록에 추가한다.

## 통합 PR #7969 code head CI 완료

검증한 통합 code head `c5b99e2c2825f1c56e9750134fc5722f916a8a8b`의 [CI](https://github.com/edwardkim/rhwp/actions/runs/39007700375) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/39007700497) · [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/39007700494) · [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/39007700528) · [Proptest roundtrip](https://github.com/edwardkim/rhwp/actions/runs/39007700524) · [CI Impact Policy Controller](https://github.com/edwardkim/rhwp/actions/runs/39008935219)가 실제 성공했다. CodeQL의 JavaScript/TypeScript·Python·Rust·Actions Analyze와 GHAS CodeQL check도 성공했다. Full CI의 Native·lint·frontend, archive A/B/C/D builder·worker가 실제 성공했으며, 별도 WASM Build job의 skip과 frontend fresh WASM 성공을 구분한다.

같은 PR의 review·오늘할일 trailing head CI와 normal merge는 다음 단계다.
