# PR #11097 검토 — 나뉜 칸의 제목행과 중첩 표 조각의 정렬

## 최종 판정

**메인터너 보정 후 수용 가능**. [#11097](https://github.com/edwardkim/rhwp/pull/11097)의 최종 확인 head는 [90410024cd1b](https://github.com/edwardkim/rhwp/commit/90410024cd1ba178e263cc4de5581b3fc806362a)이다. [통합 검토](pr_11163_review.md) 및 [구현 계획](pr_11163_review_impl.md)에 따라 [#11163](https://github.com/edwardkim/rhwp/pull/11163)에서 반영한다. 검토 당시 GitHub에서 병합 가능했다. 기록 커밋의 필수 검사와 병합 가능 여부를 병합 직전에 다시 확인한다.

조례 보고서 107~112쪽에서 반복 제목행 높이를 한 번만 예약해 안쪽 표 다음 문장이 바깥 칸 안에 남습니다. 45·53·113쪽의 줄 끝과 기호 폭도 확인했습니다. 보조 자료인 각주 보고서 40·48·72쪽에는 인쇄본과 글꼴 및 획 차이가 남지만 원 PR과 통합본의 SVG가 같습니다. 중첩 표 함수가 분리된 뒤 제목행 예약 판정을 새 호출 위치로 옮겼습니다. [30482525559a](https://github.com/edwardkim/rhwp/commit/30482525559af96f5529079423567bfe898011f5)

[e040ff4f0e07](https://github.com/edwardkim/rhwp/commit/e040ff4f0e0785b202c2e361adaa1d9c24764d2f)에서 성공 34건, 건너뜀 8건, 실패 0건. [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/52889693395/job/163751069237) · [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/52889693408) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/52889693389) · [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/52894467101)

[전쪽 결과](../assets/layout5-20261229/recheck/pages.tsv) · [원 PR 재대조](../assets/layout5-20261229/recheck/source-pages.tsv) · [판정 근거](../assets/layout5-20261229/recheck/README.md) · [주보 4쪽과 6쪽 대조](../assets/layout5-20261229/recheck/jubo.tsv)

## 최초 검토 이력

아래 수치는 최초 검토 당시의 결과다. 최종 판정에는 위 재검증 결과를 적용했다.

[planet6897의 원 PR](https://github.com/edwardkim/rhwp/pull/11097) · 체리픽한 head a876114dbf199fc9544ea0dbc795bd6812794021 · 대상 devel · 검토자 postmelee

당시 확인 head 90410024cd1ba178e263cc4de5581b3fc806362a · MERGEABLE · devel 대상 · 원 PR 검사 성공. 64921e7f0904와 #11154 충돌을 해소한 90410024cd1b를 같은 환경으로 각각 재측정했다. 128쪽 모두 두 경로에서 원본끼리 TSV가 같고, 통합 후보와 PNG도 같다. 제출 TSV와 인쇄본은 그대로이며 통합본의 제목행 예약과 일치한다. 한 칸 표 조건과 참·거짓 항을 함께 뒤집은 동치 분기와 #11115의 첫 조각 여백 처리를 공통 검토에 기록했다.

관련 이슈 planet6897/rhwp-issue-docs#866

기준 1914278813bc537346613f2c2c9fbb404cea3c73 · 검증 코드 30482525559af96f5529079423567bfe898011f5 · [전체 적용 순서](../assets/layout5-20261229/picks.tsv)

| 순서 | 원본 커밋 | 통합 커밋 |
|---:|---|---|
| 2 | a876114dbf199fc9544ea0dbc795bd6812794021 | f1f57c818b5bda8264ee901db9031e43391525f7 |

## 조판 원칙과 검증

조례 보고서 45쪽의 저장 줄 나눔과 53·113쪽의 기호 폭을 대조한다. #11124의 첫 하이픈 규칙을 유지해 참조 괄호까지 기호로 취급하지 않는다. 한점 리더는 #11125가 보존한 실제 글리프와 기호 슬롯을 따른다.

107~112쪽에서 cursor_split_owns_repeated_header가 첫 소유 유닛과 반복 높이를 확인한다. 내부 컷이 제목행을 이미 포함하면 with_nested_header_reservation에서 그 높이를 거듭 더하지 않는다. 일반 행 단위 진입은 기존 예약을 유지한다. emit은 앞 조각이 차지한 물리 높이를 저장 높이에서 빼고 table_partial은 그 잔여 한도 안에서 조각을 닫는다. 여러 열에서 한쪽 경계가 중첩 표를 자르는 #11142 경로를 보존했다. 독립 한 칸 표는 앞뒤 컷이 모두 중첩 표를 나누는 중간 조각에만 정렬을 적용한다. 다른 칸 안의 한 칸 표와 첫 조각·끝 조각은 제외한다.

메인테이너 검토 및 보정 — #11142와 중복된 글꼴·표 처리 통합 f1f57c818b5b

[docs_866_repeated_header_once](../../../tests/cases/docs_866_repeated_header_once.rs) 6건 통과. [검사 목록](../assets/layout5-20261229/focus.tsv)에서 관련 대조군과 #11142의 12개 모듈을 포함한 실행 수를 확인할 수 있다.

| 인쇄 대조 문서 | 쪽수 | Native 최저 | fresh WASM 최저 |
|---|---:|---:|---:|
| 조례 입법평가 연구보고서 | 128 | 95.02% (1쪽) | 96.74% (1쪽) |

[입력과 독립 인쇄본](../assets/layout5-20261229/inputs.tsv) · [대표 대조 이미지](../assets/layout5-20261229/panels/ord/native-review_107.png) · [전쪽 TSV 목록](../assets/layout5-20261229/runs.tsv) · [공통 검토 및 재현 조건](../assets/layout5-20261229/README.md)

기여자의 제출값보다 낮은 쪽은 두 출력 경로를 합쳐 121건이다. 1쪽은 HY견고딕 대신 Apple SD Gothic Neo가 선택돼 표지 획이 얇다. 동일 환경 원본과 모든 쪽의 출력이 일치했다. [쪽별 대조](../assets/layout5-20261229/pages.tsv)와 [같은 환경의 원 PR 재측정](../assets/layout5-20261229/source-pages.tsv)에 근거를 남겼다.

## Merge 후 contributor PR comment 계획

통합 병합을 확인한 뒤 [#11097](https://github.com/edwardkim/rhwp/pull/11097)의 [90410024cd1b](https://github.com/edwardkim/rhwp/commit/90410024cd1ba178e263cc4de5581b3fc806362a)에 감사와 위의 결과, 보정 이유를 남긴다. 병합 SHA로 고정한 아래 각 쪽의 대조·겹침 그림과 실측값을 함께 게시한다. 자동 진단은 0/27건이다. 실루엣은 색상 경계 보정 전 2px 일치율입니다. 픽셀 일치율과 내용 잉크 일치율은 잉크 위치와 획 차이를 찾는 자동 보조값입니다. 값이 낮은 곳은 인쇄본과 확대 대조했습니다.

| 문서와 쪽 | 경로 | 실루엣 / 픽셀 / 내용 잉크 (%) | 자동 후보 | 대조 | 겹침 |
|---|---|---|---|---|---|
| 조례 입법평가 보고서 45쪽 | native | 99.97 / 96.43359 / 24.12294 | - | [review](../assets/layout5-20261229/recheck/panels/ord/native-review_045.png) | [overlay](../assets/layout5-20261229/recheck/panels/ord/native-overlay_045.png) |
| 조례 입법평가 보고서 53쪽 | native | 100.00 / 94.79553 / 25.25632 | - | [review](../assets/layout5-20261229/recheck/panels/ord/native-review_053.png) | [overlay](../assets/layout5-20261229/recheck/panels/ord/native-overlay_053.png) |
| 조례 입법평가 보고서 107쪽 | native | 99.99 / 91.17961 / 23.09093 | - | [review](../assets/layout5-20261229/panels/ord/native-review_107.png) | [overlay](../assets/layout5-20261229/panels/ord/native-overlay_107.png) |
| 조례 입법평가 보고서 108쪽 | native | 99.99 / 91.07432 / 26.65388 | - | [review](../assets/layout5-20261229/recheck/panels/ord/native-review_108.png) | [overlay](../assets/layout5-20261229/recheck/panels/ord/native-overlay_108.png) |
| 조례 입법평가 보고서 109쪽 | native | 99.89 / 92.42985 / 25.32388 | - | [review](../assets/layout5-20261229/recheck/panels/ord/native-review_109.png) | [overlay](../assets/layout5-20261229/recheck/panels/ord/native-overlay_109.png) |
| 조례 입법평가 보고서 110쪽 | native | 100.00 / 95.48878 / 23.17001 | - | [review](../assets/layout5-20261229/recheck/panels/ord/native-review_110.png) | [overlay](../assets/layout5-20261229/recheck/panels/ord/native-overlay_110.png) |
| 조례 입법평가 보고서 111쪽 | native | 99.84 / 94.42151 / 31.49966 | - | [review](../assets/layout5-20261229/recheck/panels/ord/native-review_111.png) | [overlay](../assets/layout5-20261229/recheck/panels/ord/native-overlay_111.png) |
| 조례 입법평가 보고서 112쪽 | native | 99.16 / 95.16303 / 35.507 | - | [review](../assets/layout5-20261229/recheck/panels/ord/native-review_112.png) | [overlay](../assets/layout5-20261229/recheck/panels/ord/native-overlay_112.png) |
| 조례 입법평가 보고서 113쪽 | native | 99.98 / 95.49136 / 25.19323 | - | [review](../assets/layout5-20261229/recheck/panels/ord/native-review_113.png) | [overlay](../assets/layout5-20261229/recheck/panels/ord/native-overlay_113.png) |
| 조례 입법평가 보고서 45쪽 | wasm | 99.98 / 96.12748 / 22.51073 | - | [review](../assets/layout5-20261229/recheck/panels/ord/wasm-review_045.png) | [overlay](../assets/layout5-20261229/recheck/panels/ord/wasm-overlay_045.png) |
| 조례 입법평가 보고서 53쪽 | wasm | 99.98 / 94.19824 / 21.35184 | - | [review](../assets/layout5-20261229/recheck/panels/ord/wasm-review_053.png) | [overlay](../assets/layout5-20261229/recheck/panels/ord/wasm-overlay_053.png) |
| 조례 입법평가 보고서 107쪽 | wasm | 99.99 / 90.85207 / 22.50285 | - | [review](../assets/layout5-20261229/panels/ord/wasm-review_107.png) | [overlay](../assets/layout5-20261229/panels/ord/wasm-overlay_107.png) |
| 조례 입법평가 보고서 108쪽 | wasm | 100.00 / 90.64048 / 25.48681 | - | [review](../assets/layout5-20261229/recheck/panels/ord/wasm-review_108.png) | [overlay](../assets/layout5-20261229/recheck/panels/ord/wasm-overlay_108.png) |
| 조례 입법평가 보고서 109쪽 | wasm | 99.90 / 92.36542 / 26.04843 | - | [review](../assets/layout5-20261229/recheck/panels/ord/wasm-review_109.png) | [overlay](../assets/layout5-20261229/recheck/panels/ord/wasm-overlay_109.png) |
| 조례 입법평가 보고서 110쪽 | wasm | 100.00 / 95.47082 / 23.9387 | - | [review](../assets/layout5-20261229/recheck/panels/ord/wasm-review_110.png) | [overlay](../assets/layout5-20261229/recheck/panels/ord/wasm-overlay_110.png) |
| 조례 입법평가 보고서 111쪽 | wasm | 99.83 / 94.10743 / 30.229 | - | [review](../assets/layout5-20261229/recheck/panels/ord/wasm-review_111.png) | [overlay](../assets/layout5-20261229/recheck/panels/ord/wasm-overlay_111.png) |
| 조례 입법평가 보고서 112쪽 | wasm | 99.17 / 95.16943 / 36.19867 | - | [review](../assets/layout5-20261229/recheck/panels/ord/wasm-review_112.png) | [overlay](../assets/layout5-20261229/recheck/panels/ord/wasm-overlay_112.png) |
| 조례 입법평가 보고서 113쪽 | wasm | 99.98 / 95.09175 / 22.89271 | - | [review](../assets/layout5-20261229/recheck/panels/ord/wasm-review_113.png) | [overlay](../assets/layout5-20261229/recheck/panels/ord/wasm-overlay_113.png) |
| 주간 업무 계획 2쪽 | native | 98.74 / 95.52852 / 35.00253 | - | [review](../assets/layout5-20261229/recheck/panels/weekly/native-review_002.png) | [overlay](../assets/layout5-20261229/recheck/panels/weekly/native-overlay_002.png) |
| 입찰 공고 1쪽 | native | 98.04 / 89.07706 / 31.10623 | - | [review](../assets/layout5-20261229/recheck/panels/notice/native-review_001.png) | [overlay](../assets/layout5-20261229/recheck/panels/notice/native-overlay_001.png) |
| 글 뒤 로고 1쪽 | native | 98.05 / 89.08705 / 30.87954 | - | [review](../assets/layout5-20261229/recheck/panels/logo/native-review_001.png) | [overlay](../assets/layout5-20261229/recheck/panels/logo/native-overlay_001.png) |
| 화학 물질 표시 기준 23쪽 | native | 99.81 / 99.37791 / 72.6064 | - | [review](../assets/layout5-20261229/recheck/panels/chemical/native-review_023.png) | [overlay](../assets/layout5-20261229/recheck/panels/chemical/native-overlay_023.png) |
| 화학 물질 표시 기준 99쪽 | native | 99.86 / 99.35995 / 70.04308 | - | [review](../assets/layout5-20261229/recheck/panels/chemical/native-review_099.png) | [overlay](../assets/layout5-20261229/recheck/panels/chemical/native-overlay_099.png) |
| 주보 6쪽 | native | 99.89 / 88.76677 / 42.7116 | - | [review](../assets/layout5-20261229/recheck/panels/jubo/native-review_006.png) | [overlay](../assets/layout5-20261229/recheck/panels/jubo/native-overlay_006.png) |
| 연구 보고서 각주 40쪽 | native | 95.28 / 93.87586 / 17.06494 | - | [review](../assets/layout5-20261229/recheck/panels/footnotes/native-review_040.png) | [overlay](../assets/layout5-20261229/recheck/panels/footnotes/native-overlay_040.png) |
| 연구 보고서 각주 48쪽 | native | 94.78 / 94.26245 / 12.88624 | - | [review](../assets/layout5-20261229/recheck/panels/footnotes/native-review_048.png) | [overlay](../assets/layout5-20261229/recheck/panels/footnotes/native-overlay_048.png) |
| 연구 보고서 각주 72쪽 | native | 95.70 / 95.27427 / 14.29328 | - | [review](../assets/layout5-20261229/recheck/panels/footnotes/native-review_072.png) | [overlay](../assets/layout5-20261229/recheck/panels/footnotes/native-overlay_072.png) |
