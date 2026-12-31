# PR #11096 검토 — 쪽 끝 그림과 각주, 글상자 글머리표, 가로 막대 차트와 걸침 칸

## 최종 판정

**메인터너 보정 후 수용 가능**. [#11096](https://github.com/edwardkim/rhwp/pull/11096)의 최종 확인 head는 [ae7eaae20958](https://github.com/edwardkim/rhwp/commit/ae7eaae20958ce20462ad5a86a2975268bdb5d6c)이다. [통합 검토](pr_11163_review.md) 및 [구현 계획](pr_11163_review_impl.md)에 따라 [#11163](https://github.com/edwardkim/rhwp/pull/11163)에서 반영한다. 검토 당시 GitHub에서 병합 가능했다. 기록 커밋의 필수 검사와 병합 가능 여부를 병합 직전에 다시 확인한다.

빈 각주와 그림 아래 빈 줄의 자리를 보존하고, 42쪽의 그림 뒤로 넘어가는 글이 43쪽 첫 줄에서 시작함을 확인했습니다. 139쪽의 가로 막대와 160쪽의 걸침 칸도 인쇄본과 같은 방향과 경계를 유지합니다. 자동 검사가 표시한 76쪽 U+F06C 11개는 두 출력에서 모두 보입니다. 기호 가장자리의 차이는 있으나 누락이나 글자 겹침은 없습니다. 117쪽의 확대된 글상자에서도 기본교육 본문 세 줄과 교육 기간 안내가 인쇄본과 일치합니다. 다른 글꼴에 굴림 기준선이 적용되는 것을 막기 위해 저장값과 글꼴별 메트릭을 사용하도록 보정했습니다. [ddd67fa81ec6](https://github.com/edwardkim/rhwp/commit/ddd67fa81ec6d6749d5cefe627b9cb2471c93ea8) [#11180](https://github.com/edwardkim/rhwp/pull/11180)의 실제 문단 폭 판정을 유지하고, 저장 당시 이미 넓어진 글상자를 다시 나누는 회귀를 막도록 117쪽 검사를 추가했습니다. [e040ff4f0e07](https://github.com/edwardkim/rhwp/commit/e040ff4f0e0785b202c2e361adaa1d9c24764d2f)

[e040ff4f0e07](https://github.com/edwardkim/rhwp/commit/e040ff4f0e0785b202c2e361adaa1d9c24764d2f)에서 성공 34건, 건너뜀 8건, 실패 0건. [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/52889693395/job/163751069237) · [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/52889693408) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/52889693389) · [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/52894467101)

[전쪽 결과](../assets/layout5-20261229/recheck/pages.tsv) · [원 PR 재대조](../assets/layout5-20261229/recheck/source-pages.tsv) · [판정 근거](../assets/layout5-20261229/recheck/README.md) · [117쪽 회귀 복구](../assets/layout5-20261229/recheck/camb117.png) · [이전·최종 수치](../assets/layout5-20261229/recheck/recheck-117.tsv) · [76쪽 글머리표](../assets/layout5-20261229/recheck/bullets.png)

## 최초 검토 이력

아래 수치는 최초 검토 당시의 결과다. 최종 판정에는 위 재검증 결과를 적용했다.

[planet6897의 원 PR](https://github.com/edwardkim/rhwp/pull/11096) · 체리픽한 head 331878faf3c67618a761472c823f3de49855a0d7 · 대상 devel · 검토자 postmelee

당시 확인 head ae7eaae20958ce20462ad5a86a2975268bdb5d6c · MERGEABLE · devel 대상 · 원 PR 검사 성공. 검토 중 새 head로 바뀌었다. 기존 통합 결과와 비교하면 차트 방향의 주석만 다르다. 새 head의 원본과 독립 인쇄본으로 다시 측정했다. 기존 결과를 새 SHA의 실행 결과로 대체하지 않았다.

관련 이슈 planet6897/rhwp-issue-docs#884

기준 1914278813bc537346613f2c2c9fbb404cea3c73 · 검증 코드 30482525559af96f5529079423567bfe898011f5 · [전체 적용 순서](../assets/layout5-20261229/picks.tsv)

| 순서 | 원본 커밋 | 통합 커밋 |
|---:|---|---|
| 1 | 331878faf3c67618a761472c823f3de49855a0d7 | 7d42faac9bc141fe2035b03a5e9c1f82df244d96 |

## 조판 원칙과 검증

캄보디아 연수 보고서에서 캡션 밑 빈 호스트 줄(18쪽), 이미 열린 각주 영역의 빈 각주(30쪽), 양옆에 글을 놓을 수 없는 어울림 그림과 본문 이월(42·43쪽), 글상자 안의 글머리표(76쪽)를 구분한다. 그림을 남긴 쪽의 다음 글줄과 다음 쪽 첫 줄을 대조한다.

표 조각의 emit 단계는 시작·종료 컷과 남은 걸침 행을 확인해 쪽 끝까지의 공간과 남은 선언 높이 중 작은 몫만 예약한다. 160쪽에서 끝 행의 상자와 다음 행의 소유를 분리하고 table_partial에서 해당 경계까지 그린다. 139쪽의 저장 계열 수와 축 레이블 방향은 #11121의 꺾은선과 가로 막대가 stored_label_series_axis를 공유한다. 레이블 기준선에 굴림의 높이를 일괄 적용하던 코드를 보정해 다른 글꼴은 해당 글꼴의 메트릭과 저장값을 따른다. 17개 레이블은 굴림이다. 인쇄본의 BMP 색상에 맞춰 기준판·원 PR·통합본에 같은 전체 색상 옵션을 적용한다.

메인테이너 검토 및 보정 — 가로 막대 기준선 ddd67fa81ec6

[docs_884_page_tail_and_notes](../../../tests/cases/docs_884_page_tail_and_notes.rs) 6건 통과. [검사 목록](../assets/layout5-20261229/focus.tsv)에서 관련 대조군과 #11142의 12개 모듈을 포함한 실행 수를 확인할 수 있다.

| 인쇄 대조 문서 | 쪽수 | Native 최저 | fresh WASM 최저 |
|---|---:|---:|---:|
| 캄보디아 공무원 연수 보고서 | 165 | 99.41% (103쪽) | 98.68% (103쪽) |

[입력과 독립 인쇄본](../assets/layout5-20261229/inputs.tsv) · [대표 대조 이미지](../assets/layout5-20261229/panels/camb/native-review_139.png) · [전쪽 TSV 목록](../assets/layout5-20261229/runs.tsv) · [공통 검토 및 재현 조건](../assets/layout5-20261229/README.md)

기여자의 제출값보다 낮은 쪽은 두 출력 경로를 합쳐 135건이다. 119쪽은 #11142의 글줄 높이 및 상자 좌표 변경을 따른다. 글머리 y가 894.4에서 894.5로 바뀌고 새 원 PR과 두 경로 모두 픽셀이 같다. [쪽별 대조](../assets/layout5-20261229/pages.tsv)와 [같은 환경의 원 PR 재측정](../assets/layout5-20261229/source-pages.tsv)에 근거를 남겼다.

## Merge 후 contributor PR comment 계획

통합 병합을 확인한 뒤 [#11096](https://github.com/edwardkim/rhwp/pull/11096)의 [ae7eaae20958](https://github.com/edwardkim/rhwp/commit/ae7eaae20958ce20462ad5a86a2975268bdb5d6c)에 감사와 위의 결과, 보정 이유를 남긴다. 병합 SHA로 고정한 아래 각 쪽의 대조·겹침 그림과 실측값을 함께 게시한다. 자동 진단은 2/22건이다. 실루엣은 색상 경계 보정 전 2px 일치율입니다. 픽셀 일치율과 내용 잉크 일치율은 잉크 위치와 획 차이를 찾는 자동 보조값입니다. 값이 낮은 곳은 인쇄본과 확대 대조했습니다.

| 문서와 쪽 | 경로 | 실루엣 / 픽셀 / 내용 잉크 (%) | 자동 후보 | 대조 | 겹침 |
|---|---|---|---|---|---|
| 캄보디아 연수 보고서 18쪽 | native | 99.82 / 96.50498 / 63.74223 | - | [review](../assets/layout5-20261229/recheck/panels/camb/native-review_018.png) | [overlay](../assets/layout5-20261229/recheck/panels/camb/native-overlay_018.png) |
| 캄보디아 연수 보고서 30쪽 | native | 100.00 / 95.58734 / 37.01069 | - | [review](../assets/layout5-20261229/recheck/panels/camb/native-review_030.png) | [overlay](../assets/layout5-20261229/recheck/panels/camb/native-overlay_030.png) |
| 캄보디아 연수 보고서 42쪽 | native | 99.99 / 96.88484 / 59.43165 | - | [review](../assets/layout5-20261229/recheck/panels/camb/native-review_042.png) | [overlay](../assets/layout5-20261229/recheck/panels/camb/native-overlay_042.png) |
| 캄보디아 연수 보고서 43쪽 | native | 100.00 / 94.5204 / 36.093 | - | [review](../assets/layout5-20261229/recheck/panels/camb/native-review_043.png) | [overlay](../assets/layout5-20261229/recheck/panels/camb/native-overlay_043.png) |
| 캄보디아 연수 보고서 76쪽 | native | 99.99 / 96.17036 / 32.5471 | legacy_glyph_visual_mismatch | [review](../assets/layout5-20261229/recheck/panels/camb/native-review_076.png) | [overlay](../assets/layout5-20261229/recheck/panels/camb/native-overlay_076.png) |
| 캄보디아 연수 보고서 106쪽 | native | 99.79 / 98.53862 / 81.44252 | - | [review](../assets/layout5-20261229/recheck/panels/camb/native-review_106.png) | [overlay](../assets/layout5-20261229/recheck/panels/camb/native-overlay_106.png) |
| 캄보디아 연수 보고서 117쪽 | native | 99.84 / 96.60601 / 50.89885 | - | [review](../assets/layout5-20261229/recheck/panels/camb/native-review_117.png) | [overlay](../assets/layout5-20261229/recheck/panels/camb/native-overlay_117.png) |
| 캄보디아 연수 보고서 139쪽 | native | 100.00 / 94.73906 / 58.36657 | - | [review](../assets/layout5-20261229/panels/camb/native-review_139.png) | [overlay](../assets/layout5-20261229/panels/camb/native-overlay_139.png) |
| 캄보디아 연수 보고서 159쪽 | native | 100.00 / 99.87058 / 99.13644 | - | [review](../assets/layout5-20261229/recheck/panels/camb/native-review_159.png) | [overlay](../assets/layout5-20261229/recheck/panels/camb/native-overlay_159.png) |
| 캄보디아 연수 보고서 160쪽 | native | 100.00 / 95.44815 / 54.14909 | - | [review](../assets/layout5-20261229/recheck/panels/camb/native-review_160.png) | [overlay](../assets/layout5-20261229/recheck/panels/camb/native-overlay_160.png) |
| 캄보디아 연수 보고서 18쪽 | wasm | 99.82 / 96.40407 / 63.1972 | - | [review](../assets/layout5-20261229/recheck/panels/camb/wasm-review_018.png) | [overlay](../assets/layout5-20261229/recheck/panels/camb/wasm-overlay_018.png) |
| 캄보디아 연수 보고서 30쪽 | wasm | 100.00 / 95.25598 / 34.53991 | - | [review](../assets/layout5-20261229/recheck/panels/camb/wasm-review_030.png) | [overlay](../assets/layout5-20261229/recheck/panels/camb/wasm-overlay_030.png) |
| 캄보디아 연수 보고서 42쪽 | wasm | 99.99 / 96.63699 / 57.23055 | - | [review](../assets/layout5-20261229/recheck/panels/camb/wasm-review_042.png) | [overlay](../assets/layout5-20261229/recheck/panels/camb/wasm-overlay_042.png) |
| 캄보디아 연수 보고서 43쪽 | wasm | 100.00 / 94.14234 / 34.35645 | - | [review](../assets/layout5-20261229/recheck/panels/camb/wasm-review_043.png) | [overlay](../assets/layout5-20261229/recheck/panels/camb/wasm-overlay_043.png) |
| 캄보디아 연수 보고서 76쪽 | wasm | 99.99 / 96.07574 / 32.73689 | legacy_glyph_visual_mismatch | [review](../assets/layout5-20261229/recheck/panels/camb/wasm-review_076.png) | [overlay](../assets/layout5-20261229/recheck/panels/camb/wasm-overlay_076.png) |
| 캄보디아 연수 보고서 106쪽 | wasm | 99.69 / 98.37945 / 79.70935 | - | [review](../assets/layout5-20261229/recheck/panels/camb/wasm-review_106.png) | [overlay](../assets/layout5-20261229/recheck/panels/camb/wasm-overlay_106.png) |
| 캄보디아 연수 보고서 117쪽 | wasm | 99.79 / 96.57895 / 51.65144 | - | [review](../assets/layout5-20261229/recheck/panels/camb/wasm-review_117.png) | [overlay](../assets/layout5-20261229/recheck/panels/camb/wasm-overlay_117.png) |
| 캄보디아 연수 보고서 139쪽 | wasm | 100.00 / 94.66374 / 57.08973 | - | [review](../assets/layout5-20261229/panels/camb/wasm-review_139.png) | [overlay](../assets/layout5-20261229/panels/camb/wasm-overlay_139.png) |
| 캄보디아 연수 보고서 159쪽 | wasm | 100.00 / 99.87001 / 99.13286 | - | [review](../assets/layout5-20261229/recheck/panels/camb/wasm-review_159.png) | [overlay](../assets/layout5-20261229/recheck/panels/camb/wasm-overlay_159.png) |
| 캄보디아 연수 보고서 160쪽 | wasm | 100.00 / 95.34207 / 53.74429 | - | [review](../assets/layout5-20261229/recheck/panels/camb/wasm-review_160.png) | [overlay](../assets/layout5-20261229/recheck/panels/camb/wasm-overlay_160.png) |
| 구형 문서 HWPX 3쪽 | native | 99.68 / 96.58962 / 61.49352 | - | [review](../assets/layout5-20261229/recheck/panels/legacy/native-review_003.png) | [overlay](../assets/layout5-20261229/recheck/panels/legacy/native-overlay_003.png) |
| 고용 서비스 보고서 1쪽 | native | 99.02 / 98.15708 / 89.02437 | - | [review](../assets/layout5-20261229/recheck/panels/service/native-review_001.png) | [overlay](../assets/layout5-20261229/recheck/panels/service/native-overlay_001.png) |
