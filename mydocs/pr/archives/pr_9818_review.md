# PR #9818 리뷰 — 저장 문서의 쪽 머리와 본문 전진

## 판정

**승인.** 같은 저장 쪽의 개체 배치와 저장 줄의 본문 전진을 독립 한컴 인쇄본으로 확인했다.

| 항목 | 값 |
| --- | --- |
| 원 PR | [#9818](https://github.com/edwardkim/rhwp/pull/9818), planet6897 |
| 원 head | e26dd9388a6ee12174b9ad89f02b14a9934f74c3 |
| 검토자 | postmelee |
| 관련 이슈 | [#8481](https://github.com/edwardkim/rhwp/issues/8481) |
| 검증 기준 | e59cf86bd17b |
| 누적 적용 | 첫 번째. 원 기능·검사 커밋 9df38871c01c, 078896b38ed6 |
| 원 head CI | [Build & Test 및 Native Skia](https://github.com/edwardkim/rhwp/actions/runs/47184307154) |

## 저장 좌표와 실제 배치

- 9쪽의 앞 문단과 뒤 host는 되감기 전의 저장 LineSeg 순서로 같은 쪽임을 확인할 수 있다. 뒤 host의 종이 기준 밴드 끝은 7654 + 4801 + 2835 − 11625 = 3665 HU이고, 앞 문단의 저장 첫 줄은 3668 HU다. 조판의 쪽 머리 수용 단계가 밴드를 읽고 실제 배치는 조판에서 결정한 문단 시작점을 쓴다. 표·본문의 순서와 쪽 소속을 확인했다. [조판 진입](../../../src/renderer/typeset/paragraph.rs) · [밴드 등록과 소비](../../../src/renderer/typeset/state/transition.rs)
- 43쪽의 글앞 도형 host는 두 문단의 앞 간격 차이를 저장 줄 전진에서 환산해 문단 커서에 적용한다. 169쪽의 음수 줄간격 표는 실제 배치한 줄 위끝에서 저장 전진을 소비한다. 뒤 문단과 안내 상자의 소속 및 간격을 확인했다. [배치 소비 경로](../../../src/renderer/layout.rs) · [관계형 및 쪽수 검사](../../../tests/cases/issue_8481_page_top_later_host_paper_band.rs)

## 출력 검증

독립 한컴 2024 Print 173쪽과 같은 입력을 Native와 최적화한 fresh WASM에서 각각 인쇄했다. Print·compat 2022·96 DPI의 2px raw 실루엣을 비교했다. 전후는 같은 Mac과 동일 입력·PDF·글꼴 공급으로 측정했다. [독립 인쇄본](../../../pdf/issue8481/1490000-201900079_univ_career_infra_report-2024.pdf) · [전쪽 TSV와 확대 대조](../assets/issue_8481/integration/)

| 쪽 | Native | fresh WASM | 확대 판독 |
| --- | ---: | ---: | --- |
| 9 | 42.38 → 100.00% | 40.18 → 100.00% | 표 목차 첫 줄과 뒤 그림 목차의 순서 |
| 43 | 99.56 → 99.99% | 99.44 → 99.88% | 글앞 도형 host와 다음 절 제목 사이 간격 |
| 169 | 83.69 → 99.93% | 83.97 → 99.95% | 제목 표와 다음 안내 상자 사이 간격 |
| 전체 최저 | 99.18% | 98.99% | 173쪽 동일 |

같은 조건의 devel보다 점수가 내려간 쪽은 0쪽이다. 다른 170쪽의 출력 PNG도 두 backend 모두 각각 일치했다. 제출 환경보다 내려간 쪽의 최대 차이는 Native 0.11%p, WASM 0.15%p이며 해당 쪽은 같은 Mac의 기준 PNG와 일치했다. 원 PR에서 글꼴 차이가 기록된 15쪽도 실제 글꼴 공급 뒤 100.00%와 99.85%였고 기준 PNG가 유지됐다. [원 PR 제출 자료](../assets/issue_8481/)

기존 #1858 대조군은 한컴 PDF와 같은 1쪽이며 Native 51.26%, WASM 51.05%로 기준과 후보 값이 같다. 변경된 12글자의 원점은 77.7px에서 149.7px로 이동해 한컴의 150.29px에 가까워졌고 다른 본문 글자의 원점은 같았다. 기존 그래픽 차이를 별도로 확인했다. tac-img-02 HWP·HWPX와 #6269 총 189쪽도 Native·WASM 모두 기준 PNG와 점수가 일치했다. 이 중 HWPX와 #6269에는 기준부터 90% 미만인 쪽이 있다.

이번 PR은 #8481의 같은 저장 쪽 뒤 host 밴드 경로를 해결했다. 원 이슈의 다른 쪽 머리 배치와 표 vpos-reset 사례는 계속 추적한다. [#8481](https://github.com/edwardkim/rhwp/issues/8481)

같은 저장 밴드 경로를 타는 수소 정책 연구보고서도 독립 한컴 2022 Print와 같이 16쪽이다. 12쪽은 Native 78.47% → 99.92%, WASM 77.91% → 99.93%다. 두 backend에서 나머지 15쪽의 PNG와 점수가 기준과 일치했다. 12쪽의 표 제목과 네 항목이 독립 인쇄본의 위치에서 분리되어 보였다. [Native 전쪽 대조 및 확대](../assets/issue_8481/integration/hydrogen-native.tsv) · [Native 확대](../assets/issue_8481/integration/hydrogen-native.png) · [WASM 전쪽 대조 및 확대](../assets/issue_8481/integration/hydrogen-wasm.tsv) · [WASM 확대](../assets/issue_8481/integration/hydrogen-wasm.png)

## 검증 입력 커밋

**충족.** 제품 검증 커밋 `5ca497dbfe356a0236087791c8c072ca7a3de36f`의 저장소 파일과 실행 입력의 SHA-256이 같았다.

| 역할과 저장소 경로 | SHA-256 |
| --- | --- |
| [연구보고서 HWP](../../../samples/issue8481/1490000-201900079_univ_career_infra_report.hwp) | `4d926c8b535c37c56843b172d23affdc4daaefc8cddadaa82c7aa1d73137801d` |
| [연구보고서 한컴 Print](../../../pdf/issue8481/1490000-201900079_univ_career_infra_report-2024.pdf) | `63e0d0a97a5d637f4f4925dd1704484325c51c66872b9c34657d34de480b4ff7` |
| [#1858 HWPX](../../../samples/issue1858_paper_anchor_float_stack.hwpx) | `94a901bdafd291614d5bdc183a2cc93e834d0985a60691caf5b02f6a8283dbd8` |
| [#1858 한컴 Print](../assets/pr_1862_issue1858_baseline_2024.pdf) | `da40d9c5df1648a5045bc045644699629442067de92e5e727c526e106a3a9af5` |
| [TAC HWP](../../../samples/tac-img-02.hwp) | `f8d5b42367363de0bfde553c062e8a632c222e076a52c95b36efb490b743008e` |
| [TAC HWP 한컴 Print](../../../pdf/tac-img-02-hwp-2020.pdf) | `f5b56bc65f796acafe3075aadd714ec96d2e508f862dfd899ec5e5081d03e1cc` |
| [TAC HWPX](../../../samples/tac-img-02.hwpx) | `aefaf3913470056723e8e58e0fb8f8ae4054cb57b31bc764a6dba5d6c8df2975` |
| [TAC HWPX 한컴 Print](../../../pdf/tac-img-02-hwpx-2024.pdf) | `ac09959a062b0d71f41ddd51f30c190e55995f5c4af2edc13e8f55ea0904604c` |
| [#6269 HWPX](../../../samples/issue6269/156739836_public_sector_jobs_stats.hwpx) | `f93e0ecf7576dd32a35a5a7458f51feeb4d1d506518a4177d86feeaa779eabbd` |
| [#6269 한컴 Print](../../../pdf/pr_planet6897_open_ci_20260828/by_saved_version/pr6292_issue6269_public_sector_jobs_stats-2020.pdf) | `31f8721b23387b1ca3073d022597670348d35c7152094812c8e8dc6a70a5a690` |
| [수소 정책 연구 HWP](../../../samples/task2093/1192000_hydrogen_policy_research.hwp) | `34277a37bd81e69aa194ae246ef34c5f9d98d9353449089ad2fd33ceb8bfacd0` |
| [수소 정책 연구 한컴 Print](../../../pdf/task2093/1192000_hydrogen_policy_research-2022.pdf) | `50066922553271dbb2ea82c773b7c3e9d5309c706b23ca4c59d104bb954e2edf` |

기존 원 head의 Full CI 및 Native Skia가 성공했다. 최신 devel 위 누적 후보에서 #9818의 회귀 4건을 포함한 집중 검사 77건, 포맷·테스트 등록, Native·WASM·전체 대상 Clippy, workspace 빌드가 통과했다. 정본 Native 23개 문서 2,023쪽의 PNG가 최신 devel과 일치했다.

## 병합 시뮬레이션

최신 devel과 원 head를 3-way merge한 트리 0eb7db02aa99520b2158907cbb21803294bfa55a가 첫 번째 체리픽 후보와 일치했다. #9829는 두 번째로 검증했다.

오늘할일을 원 source에 바로 추가하는 시뮬레이션에서는 날짜 파일의 add/add 충돌이 발생했다. 최신 devel과 원 head를 결합한 정확한 자동 병합 트리 위에 검토 기록을 추가해 기존 날짜 기록을 보존했다. 원본 커밋을 유지했다. GitHub에서 새 기록 head의 필수 검사와 병합 가능 상태를 확인한다.

## Merge 후 contributor PR comment 계획

실제 병합 SHA, 최신 필수 검사, 리뷰 검증 결과를 기여자에게 알린다. 9·43·169쪽 Native·WASM 확대 대조와 정식 전쪽 TSV를 연결한다. 원 PR이 글꼴 차이를 기록한 15쪽의 원본 review 및 overlay, 추가 수소 정책 연구보고서 12쪽의 확대 대조를 함께 보여 준다.

공통 보호 문서 네 개의 Native·fresh WASM 8개 조합은 모두 통과했다. #8481의 다른 원인은 후속으로 추적한다. [현재 증적](../assets/issue_8481/integration/) · [15쪽 원 PR 자료](../assets/issue_8481/review/)
