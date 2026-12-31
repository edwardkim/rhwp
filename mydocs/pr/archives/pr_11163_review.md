# [#11163](https://github.com/edwardkim/rhwp/pull/11163) 검토 — 표 쪽 나눔, 그림·글상자 배치, 가로 막대 차트와 워드 호환

## 최종 판정

**승인**. 원 PR 5건에 메인터너 보정과 [#11216](https://github.com/edwardkim/rhwp/pull/11216)의 글상자 폭 판정을 반영한 통합 후보를 승인한다. 검토 당시 GitHub에서 병합 가능했다. 기록 커밋의 필수 검사와 병합 가능 여부를 병합 직전에 다시 확인한다.

- 검토자 postmelee. 대상 devel. [e040ff4f0e07](https://github.com/edwardkim/rhwp/commit/e040ff4f0e0785b202c2e361adaa1d9c24764d2f)에서 성공 34건, 건너뜀 8건, 실패 0건. [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/52889693395/job/163751069237) · [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/52889693408) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/52889693389) · [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/52894467101)
- [커밋별 구현 및 병합 계획](pr_11163_review_impl.md) · [재현 조건과 전체 증적](../assets/layout5-20261229/recheck/README.md) · [이전 통합 검토](../assets/layout5-20261229/README.md)
- 기본 절차는 collaborator_self_merge, 보조 절차는 intake_and_review, multi_pr_update_branch, local_validation, visual_fixture_evidence, review_only_fast_pass, post_merge다. 같은 브랜치의 문서 커밋으로 검토와 오늘할일을 반영한다.

## 원 PR별 결론

| 검토 | 최종 확인 head | 반영 범위 |
|---|---|---|
| [#11096](pr_11096_review.md) | [ae7eaae20958](https://github.com/edwardkim/rhwp/commit/ae7eaae20958ce20462ad5a86a2975268bdb5d6c) | 빈 각주와 그림 아래 빈 줄의 자리를 보존하고, 42쪽의 그림 뒤로 넘어가는 글이 43쪽 첫 줄에서 시작함을 확인했습니다. 139쪽의 가로 막대와 160쪽의 걸침 칸도 인쇄본과 같은 방향과 경계를 유지합니다. 자동 검사가 표시한 76쪽 U+F06C 11개는 두 출력에서 모두 보입니다. 기호 가장자리의 차이는 있으나 누락이나 글자 겹침은 없습니다. 117쪽의 확대된 글상자에서도 기본교육 본문 세 줄과 교육 기간 안내가 인쇄본과 일치합니다. |
| [#11097](pr_11097_review.md) | [90410024cd1b](https://github.com/edwardkim/rhwp/commit/90410024cd1ba178e263cc4de5581b3fc806362a) | 조례 보고서 107~112쪽에서 반복 제목행 높이를 한 번만 예약해 안쪽 표 다음 문장이 바깥 칸 안에 남습니다. 45·53·113쪽의 줄 끝과 기호 폭도 확인했습니다. 보조 자료인 각주 보고서 40·48·72쪽에는 인쇄본과 글꼴 및 획 차이가 남지만 원 PR과 통합본의 SVG가 같습니다. |
| [#11106](pr_11106_review.md) | [8f7586c0c49d](https://github.com/edwardkim/rhwp/commit/8f7586c0c49df4c51cd701105a37fbeb13ac24cd) | 저장 줄의 세로 위치가 쪽 경계에서 되감기는 한 행 표를 첫 조각 높이로 줄이지 않게 됐습니다. 계약서 HWPX와 한글 2020 재저장 HWP가 모두 16쪽이며, 1쪽 끝의 계약 문구와 2쪽 맨 위 서명 표가 잘리거나 중복되지 않습니다. |
| [#11115](pr_11115_review.md) | [70e3ebacda7b](https://github.com/edwardkim/rhwp/commit/70e3ebacda7b036284e7729fafbb24652784b4bc) | 창조경제 보고서 47·64쪽에서 겹치던 그림이 순서대로 보이고, 제안서 5·6쪽에서 표의 첫 조각과 뒤 빈 줄이 자리를 유지합니다. 평가 편람의 표지 색상과 42쪽 수식의 줄 소속도 대조했습니다. 리베이스한 원 PR과 세 문서의 Native·WASM 336개 출력이 모두 일치합니다. |
| [#11120](pr_11120_review.md) | [7cb32967320b](https://github.com/edwardkim/rhwp/commit/7cb32967320be85f897b5504bc14b445661d9566) | 워드 호환 대상과 줄 높이 플래그를 구분해 표 뒤에 생기던 빈 줄을 없앴습니다. 두 표를 넣은 직후와 HWP·HWPX 두 차례씩 저장 후 재열기에서 인쇄본과 같은 1쪽을 유지했습니다. 네 대조군은 그대로입니다. 다른 붙여넣기와 쪽 나눔은 별도 검토 대상입니다. |

## 검증 결과와 남은 조건

- [117쪽 비교](../assets/layout5-20261229/recheck/camb117.png)에서 4줄로 눌린 글을 원래 3줄로 복구했다. Native 90.75 → 99.84%, fresh WASM 90.75 → 99.79%다. 두 출력 모두 원 PR과 PNG가 일치한다. 폭이 실제로 넓어진 문단은 다시 나눈다.
- [원본 8개](../assets/layout5-20261229/recheck/pages.tsv) 988쪽에 새 하락이나 누락이 없다. 98% 미만 8건의 글꼴 차이와 [정본 보호](../assets/layout5-20261229/recheck/protected.tsv) 5264쪽의 환경별 대조는 [검증 기록](../assets/layout5-20261229/recheck/README.md)에 남겼다. [편람](../assets/layout5-20261229/recheck/handbook.tsv) 전쪽 최저 99.97%다.
- 최소 글꼴 사전 검사와 fmt, Clippy, WASM, workspace 빌드, 테스트 목록 검사에 통과했다. Visual Sweep 테스트 294건, 실물 글상자와 확대 대조군 집중 검사 14건, 문서 테스트 8건이 통과했다. 문서 테스트 3건은 제외됐다.
- 전체 검사의 첫 실행에서 다른 빌드가 공용 CLI를 Skia 버전으로 바꿔 7건이 실패했다. 바이너리 해시를 확인하고 후보 기본 CLI 세 개를 고정했다. 기대값 변경 없이 전체 nextest 16763건 통과, 43건 건너뜀. [Native Skia](../assets/layout5-20261229/recheck/skia.tsv)는 주 라이브러리 3856건과 통합 모듈 21개 222건이 통과했다.
- 원 PR별 종료 계획의 [대표 62건](../assets/layout5-20261229/recheck/closing.tsv)과 [부가 11건](../assets/layout5-20261229/recheck/closing-side.tsv)에서 자동 진단은 연수 보고서 76쪽 두 경로뿐이다. [글머리표 11개](../assets/layout5-20261229/recheck/bullets.png)를 모두 확인했다.
- [#11109](https://github.com/edwardkim/rhwp/pull/11109)와 [#11114](https://github.com/edwardkim/rhwp/pull/11114)는 별도 검토다. [#11062](https://github.com/edwardkim/rhwp/issues/11062)와 [#11105](https://github.com/edwardkim/rhwp/issues/11105)의 해결 근거 게시와 원 PR 종료는 병합 후에 진행한다.
