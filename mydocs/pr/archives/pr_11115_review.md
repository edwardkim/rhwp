# PR #11115 검토 — 여러 그림의 배치, 쪽 기준 표와 수식, JPEG 인쇄 색상

## 최종 판정

**메인터너 보정 후 수용 가능**. [#11115](https://github.com/edwardkim/rhwp/pull/11115)의 최종 확인 head는 [70e3ebacda7b](https://github.com/edwardkim/rhwp/commit/70e3ebacda7b036284e7729fafbb24652784b4bc)이다. [통합 검토](pr_11163_review.md) 및 [구현 계획](pr_11163_review_impl.md)에 따라 [#11163](https://github.com/edwardkim/rhwp/pull/11163)에서 반영한다. 검토 당시 GitHub에서 병합 가능했다. 기록 커밋의 필수 검사와 병합 가능 여부를 병합 직전에 다시 확인한다.

창조경제 보고서 47·64쪽에서 겹치던 그림이 순서대로 보이고, 제안서 5·6쪽에서 표의 첫 조각과 뒤 빈 줄이 자리를 유지합니다. 평가 편람의 표지 색상과 42쪽 수식의 줄 소속도 대조했습니다. 리베이스한 원 PR과 세 문서의 Native·WASM 336개 출력이 모두 일치합니다. 세 번째 그림이 앞 그림 사이의 빈자리를 지나치던 반례를 보정해 독립 대조 문서 47쪽의 실루엣 일치율이 두 경로 모두 21.78%에서 99.98%로 개선됐습니다. [2cf1119d0722](https://github.com/edwardkim/rhwp/commit/2cf1119d072258aab2b4c3ce95088ff1484cf634)

[e040ff4f0e07](https://github.com/edwardkim/rhwp/commit/e040ff4f0e0785b202c2e361adaa1d9c24764d2f)에서 성공 34건, 건너뜀 8건, 실패 0건. [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/52889693395/job/163751069237) · [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/52889693408) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/52889693389) · [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/52894467101)

[전쪽 결과](../assets/layout5-20261229/recheck/pages.tsv) · [원 PR 재대조](../assets/layout5-20261229/recheck/source-pages.tsv) · [판정 근거](../assets/layout5-20261229/recheck/README.md) · [리베이스 패치 대조](../assets/layout5-20261229/recheck/11115-patches.tsv)

## 최초 검토 이력

아래 수치는 최초 검토 당시의 결과다. 최종 판정에는 위 재검증 결과를 적용했다.

[planet6897의 원 PR](https://github.com/edwardkim/rhwp/pull/11115) · 체리픽한 head fb25422e6690f0d84777971cfc45fdca32d5a8fb · 대상 devel · 검토자 postmelee

당시 확인 head fb25422e6690f0d84777971cfc45fdca32d5a8fb · MERGEABLE · devel 대상 · 원 PR 검사 성공. 갱신이 없었다.

관련 이슈 planet6897/rhwp-issue-docs#806 · planet6897/rhwp-issue-docs#850 · planet6897/rhwp-issue-docs#1230

기준 1914278813bc537346613f2c2c9fbb404cea3c73 · 검증 코드 30482525559af96f5529079423567bfe898011f5 · [전체 적용 순서](../assets/layout5-20261229/picks.tsv)

| 순서 | 원본 커밋 | 통합 커밋 |
|---:|---|---|
| 4 | 6b5810559a6a9c3072e4aeb38be6c7d7d7afdfab | 3df77a52c26d6a7648843653ce22d39fd5839103 |
| 5 | 872c1a7dd72d414c141a7180d4a448a0a656fb00 | 3f02efd4f27a842879e8f985af7322770b29ce84 |
| 6 | f7755edc7d5244645316474257f307fc3a6d23d3 | d06954bd5607c344a029291ee1e72bb8432e4c41 |
| 7 | fb25422e6690f0d84777971cfc45fdca32d5a8fb | 742f267ba342dad71d81ffdeea23048fc1796aa5 |

## 조판 원칙과 검증

창조경제 보고서의 겹침 금지 그림은 가로 범위가 겹치는 앞 그림의 세로 점유 구간을 정렬한 뒤 실제로 충돌하는 구간만 통과한다. 기존 순회에서는 사이에 들어갈 그림까지 맨 아래로 밀렸다. 높이가 7500 HWPUNIT인 세 그림을 0, 26000, 13000 순서에 둔 반례에서 47쪽 세 번째 그림의 y가 578.9px에서 305.6px로 바뀌었다. 해당 쪽은 한글 2024 대비 양 경로 21.78%에서 99.98%로 개선됐다. 겹침 허용과 실제 세 그림 충돌을 구분한다.

제안서 5~7쪽은 쪽 기준 어울림 표의 첫 조각에만 저장 오프셋을 반영한다. page_anchored_square_first_fragment_advance_px를 예산과 실제 배치가 함께 사용한다. 이어지는 조각과 마지막 조각 뒤 빈 줄의 소유를 대조한다. 평가 편람은 앞 글과 수식의 줄 소속을 확인한다. JPEG 전체 색상은 명시적인 인쇄 옵션이며 기본값을 유지한다. 기준판에는 이 옵션이 없어 1쪽 색상 변화가 포함된다. 60쪽 본문 넘침과 #866의 저장 필드 기준은 새 입력에 대한 기록이다. 기존 기준을 낮추지 않는다.

메인테이너 검토 및 보정 — 그림 점유 구간 정렬 2cf1119d0722, 세 그림 반례 7991a2a824e3

[docs_1230_equation_line](../../../tests/cases/docs_1230_equation_line.rs) 2건, [docs_806_stacked_page_pictures](../../../tests/cases/docs_806_stacked_page_pictures.rs) 4건 통과. [검사 목록](../assets/layout5-20261229/focus.tsv)에서 관련 대조군과 #11142의 12개 모듈을 포함한 실행 수를 확인할 수 있다.

| 인쇄 대조 문서 | 쪽수 | Native 최저 | fresh WASM 최저 |
|---|---:|---:|---:|
| 경영실적 평가 편람 | 78 | 94.23% (78쪽) | 95.94% (1쪽) |
| 창조경제 보고서 | 65 | 95.96% (1쪽) | 96.36% (1쪽) |
| 감염병 소식지 제안서 | 25 | 97.21% (21쪽) | 98.06% (21쪽) |

[입력과 독립 인쇄본](../assets/layout5-20261229/inputs.tsv) · [대표 대조 이미지](../assets/layout5-20261229/panels/art/native-review_042.png) · [전쪽 TSV 목록](../assets/layout5-20261229/runs.tsv) · [공통 검토 및 재현 조건](../assets/layout5-20261229/README.md)

기여자의 제출값보다 낮은 쪽은 두 출력 경로를 합쳐 251건이다. 평가 편람 51쪽의 Native 차이는 통합 전후 기준판 차이와 일치한다. 표지 제목과 영문 끝말, 창조경제 보고서 제목, 제안서 21쪽 숫자의 글꼴 차이는 공통 검토에 정리했다. [쪽별 대조](../assets/layout5-20261229/pages.tsv)와 [같은 환경의 원 PR 재측정](../assets/layout5-20261229/source-pages.tsv)에 근거를 남겼다.

## Merge 후 contributor PR comment 계획

통합 병합을 확인한 뒤 [#11115](https://github.com/edwardkim/rhwp/pull/11115)의 [70e3ebacda7b](https://github.com/edwardkim/rhwp/commit/70e3ebacda7b036284e7729fafbb24652784b4bc)에 감사와 위의 결과, 보정 이유를 남긴다. 병합 SHA로 고정한 아래 각 쪽의 대조·겹침 그림과 실측값을 함께 게시한다. 자동 진단은 0/14건이다. 실루엣은 색상 경계 보정 전 2px 일치율입니다. 픽셀 일치율과 내용 잉크 일치율은 잉크 위치와 획 차이를 찾는 자동 보조값입니다. 값이 낮은 곳은 인쇄본과 확대 대조했습니다.

| 문서와 쪽 | 경로 | 실루엣 / 픽셀 / 내용 잉크 (%) | 자동 후보 | 대조 | 겹침 |
|---|---|---|---|---|---|
| 경영실적 평가 편람 1쪽 | native | 97.70 / 96.55089 / 87.00299 | - | [review](../assets/layout5-20261229/recheck/panels/art/native-review_001.png) | [overlay](../assets/layout5-20261229/recheck/panels/art/native-overlay_001.png) |
| 경영실적 평가 편람 42쪽 | native | 99.93 / 94.2858 / 22.31057 | - | [review](../assets/layout5-20261229/panels/art/native-review_042.png) | [overlay](../assets/layout5-20261229/panels/art/native-overlay_042.png) |
| 경영실적 평가 편람 60쪽 | native | 99.99 / 94.46012 / 29.2085 | - | [review](../assets/layout5-20261229/recheck/panels/art/native-review_060.png) | [overlay](../assets/layout5-20261229/recheck/panels/art/native-overlay_060.png) |
| 경영실적 평가 편람 1쪽 | wasm | 95.94 / 95.61809 / 83.52973 | - | [review](../assets/layout5-20261229/recheck/panels/art/wasm-review_001.png) | [overlay](../assets/layout5-20261229/recheck/panels/art/wasm-overlay_001.png) |
| 경영실적 평가 편람 42쪽 | wasm | 99.91 / 94.57406 / 22.40842 | - | [review](../assets/layout5-20261229/panels/art/wasm-review_042.png) | [overlay](../assets/layout5-20261229/panels/art/wasm-overlay_042.png) |
| 경영실적 평가 편람 60쪽 | wasm | 99.98 / 94.70213 / 29.10596 | - | [review](../assets/layout5-20261229/recheck/panels/art/wasm-review_060.png) | [overlay](../assets/layout5-20261229/recheck/panels/art/wasm-overlay_060.png) |
| 감염병 소식지 제안서 5쪽 | native | 100.00 / 95.35285 / 70.33789 | - | [review](../assets/layout5-20261229/panels/prop/native-review_005.png) | [overlay](../assets/layout5-20261229/panels/prop/native-overlay_005.png) |
| 감염병 소식지 제안서 6쪽 | native | 99.93 / 90.12929 / 22.2234 | - | [review](../assets/layout5-20261229/recheck/panels/prop/native-review_006.png) | [overlay](../assets/layout5-20261229/recheck/panels/prop/native-overlay_006.png) |
| 감염병 소식지 제안서 5쪽 | wasm | 100.00 / 95.35386 / 70.29965 | - | [review](../assets/layout5-20261229/panels/prop/wasm-review_005.png) | [overlay](../assets/layout5-20261229/panels/prop/wasm-overlay_005.png) |
| 감염병 소식지 제안서 6쪽 | wasm | 100.00 / 90.51824 / 24.4522 | - | [review](../assets/layout5-20261229/recheck/panels/prop/wasm-review_006.png) | [overlay](../assets/layout5-20261229/recheck/panels/prop/wasm-overlay_006.png) |
| 창조경제 보고서 47쪽 | native | 100.00 / 99.98911 / 99.82966 | - | [review](../assets/layout5-20261229/panels/pic/native-review_047.png) | [overlay](../assets/layout5-20261229/panels/pic/native-overlay_047.png) |
| 창조경제 보고서 64쪽 | native | 100.00 / 99.99214 / 99.94125 | - | [review](../assets/layout5-20261229/recheck/panels/pic/native-review_064.png) | [overlay](../assets/layout5-20261229/recheck/panels/pic/native-overlay_064.png) |
| 창조경제 보고서 47쪽 | wasm | 100.00 / 99.98889 / 99.82616 | - | [review](../assets/layout5-20261229/panels/pic/wasm-review_047.png) | [overlay](../assets/layout5-20261229/panels/pic/wasm-overlay_047.png) |
| 창조경제 보고서 64쪽 | wasm | 100.00 / 99.99192 / 99.93958 | - | [review](../assets/layout5-20261229/recheck/panels/pic/wasm-review_064.png) | [overlay](../assets/layout5-20261229/recheck/panels/pic/wasm-overlay_064.png) |
