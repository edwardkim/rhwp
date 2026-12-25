# [PR #8396](https://github.com/edwardkim/rhwp/pull/8396) 리뷰 — fix(typeset): HWP5 출신 HWPX 분할 측정기에 저장 조판 프로필 적용 ([이슈 #8382](https://github.com/edwardkim/rhwp/issues/8382) 부분)

## 최종 판정

**메인터너 보정 후 수용 가능** — 원 PR의 적용 내용은
[통합 PR #8438](https://github.com/edwardkim/rhwp/pull/8438)의 머지 SHA
`b8338ba38be288b6e9385f5372d184649323aa9f`에 반영됐다. 원 head를 중복 병합하지
않는다. 후속 제품 보정 `5aa6ee08dd`와 회귀 보강 `c8e4f0ffac` 기준으로 이 PR의
입력과 독립 한컴 Print PDF를 대조한 전쪽 Native/fresh WASM 검증에서 90% 미만과
고정 devel 대비 2%p 초과 하락은 없다. [원 PR 입력별 전쪽 TSV](../assets/review_8438_followup/final-original-inputs/README.md)와
아래의 주장 페이지 review·overlay를 함께 판독했다. 최소 글꼴 전체 Rust 회귀
12,387건 통과·45건 skipped, 선행 [PR #8389](https://github.com/edwardkim/rhwp/pull/8389)·
[PR #8397](https://github.com/edwardkim/rhwp/pull/8397) 2,153쪽 Native/fresh WASM
표시값 하락 0쪽이다. 후속 보정 [PR #8517](https://github.com/edwardkim/rhwp/pull/8517)의 최신 head CI와
병합을 확인했다. 원 PR은 증적 댓글 게시 뒤 중복 반영 사유로 종료한다.

## 2026-11-02 통합 머지 사실과 적용 SHA 재확인

[통합 PR #8438](https://github.com/edwardkim/rhwp/pull/8438)은 `b8338ba38be288b6e9385f5372d184649323aa9f`로 머지됐다. 아래 체리픽 기록의 종전 통합 SHA는 리베이스 전 이력이다. 머지된 이력에서 원본과 커밋 제목이 일치하는 대응은 다음과 같다. 이는 변경 내용의 완전한 동등성이나 개별 시각 판정을 대신하지 않는다.

- 원본 → 머지 이력: `2008497a17` → `234761ecad`, `d6eb7f9345` → `57cfea700d`.
- 제품 코드 `d536455b4e`의 최소 글꼴 전체 회귀는 12,368건 통과·45건 skipped였다. 이 로그에서 확인한 해당 모듈: `issue_8382_hwp5_origin_hwpx_split_budget` 1건. 이 수치는 개별 PR의 독립 Print 검증과는 구분한다.
- 뒤의 중간 후보·검증 대기 문장은 당시 상태이며 최종 통합 결과가 아니다. 원 PR별 최종 시각·기능 검토와 최신 head 일치 확인은 계속한다.

2026-11-03 00시경 KST에도 원 PR head와 열린 상태를 재확인했다. [일괄 조회 결과](../assets/review_8438_followup/original-pr-heads-20261103.md)는 기능·시각 최종 판정을 대신하지 않는다.

## 접수와 적용

- 원 PR: [PR #8396](https://github.com/edwardkim/rhwp/pull/8396), 작성자 `planet6897`, reviewer `jangster77`.
- 원 PR head 조회값: `d6eb7f93457b6e63a1060f7460b3663e2c989c08`. 조회 시 원 PR head와 마지막 체리픽 원본이 일치한다.
- 마지막 적용 원본: `d6eb7f93457b6e63a1060f7460b3663e2c989c08`. 검증 시작 당시 코드 후보: `abea5b028f8f135bdf000ca700e1993ebf0b1973`, 기준 `upstream/devel`: `bc9dfdd057258de59afebeb5121c4bee7398e07f`.
- 관련 이슈: [이슈 #8382](https://github.com/edwardkim/rhwp/issues/8382).
- 선행 PR: 별도 누적 선행 PR이 명시되지 않았다.

후속 `e1f03ffbb3`은 Python 테스트 준비, `af175315e7`과 `e920cba6b0`은 회귀 검사 주석, `a63bb719de`는 검증 경과를 기록했다. `5d1294811b`은 전체 그림의 잘림 오판을 보정했다. `e1b8ab0f54`, `d6fe30c3ad`, `0897582f6c`, `8c4eca265e`에 Native 진단, [PR #8410](https://github.com/edwardkim/rhwp/pull/8410) 집중 6건 통과와 글꼴 대조를 기록했으며 새 코드의 전쪽 출력 검증이 필요하다.

## 변경 주장과 검토 관점

HWP5 출처 HWPX 표 분할 측정이 실제 배치와 같은 저장 조판 프로필을 소비하게 한다.
첫 조각 예산과 행 소유를 확인한다. [이슈 #8382](https://github.com/edwardkim/rhwp/issues/8382) 전체 해결로 확대하지 않는다.

## 체리픽과 보정

- 원본 `2008497a17f901fb4f1b9df381eb948fc15a3e27` → 통합 `dd801e4e51e9e1c705a725a1e819f56faa41cc4c`.
- 원본 `d6eb7f93457b6e63a1060f7460b3663e2c989c08` → 통합 `46c4a7068ab005fe4e7ede7979d418d8f57293f3`.

이 PR의 원본 커밋 적용 중 별도로 기록된 충돌은 없다.

## 검증과 증거

이전 통합 후보의 최소 글꼴 전체 회귀 로그에서 이 PR 관련 다음 모듈의 실행을 확인했다. 새 base 후보의 재실행 결과는 이 값으로 대신하지 않는다.
- [`issue_8382_hwp5_origin_hwpx_split_budget.rs`](../../../tests/cases/issue_8382_hwp5_origin_hwpx_split_budget.rs): 이전 실행 1건 통과, 0건 실패, 0건 건너뜀.

기존 생성 목록으로 최소 글꼴 회귀 12,320건 통과·45건 건너뜀을 확인했다. 생성 목록에서 누락된 [PR #8410](https://github.com/edwardkim/rhwp/pull/8410) 두 모듈의 6건을 목록 재작성 후 같은 환경에서 별도로 실행해 모두 통과했다. 두 실행을 구분하며 한 번의 전체 실행으로 기록하지 않는다.

2026-11-01 고정 후보의 [PR #8389](https://github.com/edwardkim/rhwp/pull/8389)·[PR #8397](https://github.com/edwardkim/rhwp/pull/8397) 전쪽 정밀 대조에서 2,153행 중 Native 12행, WASM 8행이 공개 기준보다 낮았다. 이 수치는 이후 GIF·Canvas 보정 전 결과이며 최종 후보의 재검증 결과가 아니다. [PR #7905](https://github.com/edwardkim/rhwp/pull/7905) 3쪽은 GIF 오른쪽 경계 누락, sample16 35쪽 WASM은 메타파일 내부의 미대응 3픽셀이 확인됐다. [PR #8040](https://github.com/edwardkim/rhwp/pull/8040) 두 원본은 Native·WASM 전쪽이 90% 이상이나 Native 정밀 기준 하락이 남는다. 진행과 근거는 [작업 기록](../../working/archives/task_m100_planet6897_system_fonts_20261031.md)을 따른다. 하락 보정과 전쪽 대조, 각 PR의 독립 Print·Native/fresh WASM 및 직접 판독을 완료해야 한다. [PR #8410](https://github.com/edwardkim/rhwp/pull/8410)·[PR #8412](https://github.com/edwardkim/rhwp/pull/8412)의 새 base 기능도 별도로 보존 검증한다.

원 PR의 최신 head·required check와 통합 후보의 새 검증 결과를 확인하기 전에는 승인이나 merge를 진행하지 않는다.

## 2026-11-02 일괄 대조 추가 증거

원 PR의 네 원본 HWP를 검토 엔진으로 HWPX로 저장하고 같은 원본의 한컴 Print와
96dpi로 전쪽 대조했다. 네 저장본은 `export-hwpx --verify-pages`에서 원본과
쪽수가 같았다. 2020 Print는 호환 세대 2022, 2024 Print는 2024로 측정했다.
이전 기여자 측정과 글꼴 환경이 같다고 단정하지 않는다.

| 입력 / 독립 기준 | 쪽 | Native 최저 | WASM 최저 | TSV |
| --- | ---: | ---: | ---: | --- |
| [headerrow HWPX](../assets/issue_8382/followup8438/headerrow.hwpx) / [2020 PDF](../../../pdf/issue8149/headerrow-2020.pdf) | 31 | 100.00% | 100.00% | [Native](../assets/issue_8382/followup8438/headerrow-native.tsv) · [WASM](../assets/issue_8382/followup8438/headerrow-wasm.tsv) |
| [reservefit HWPX](../assets/issue_8382/followup8438/reservefit.hwpx) / [2020 PDF](../../../pdf/issue8149/reservefit-2020.pdf) | 65 | 100.00% | 100.00% | [Native](../assets/issue_8382/followup8438/reservefit-native.tsv) · [WASM](../assets/issue_8382/followup8438/reservefit-wasm.tsv) |
| [rowfit HWPX](../assets/issue_8382/followup8438/rowfit.hwpx) / [2020 PDF](../../../pdf/issue8149/rowfit-2020.pdf) | 33 | 100.00% | 100.00% | [Native](../assets/issue_8382/followup8438/rowfit-native.tsv) · [WASM](../assets/issue_8382/followup8438/rowfit-wasm.tsv) |
| [71352 HWPX](../assets/issue_8382/followup8438/71352.hwpx) / [2024 PDF](../../../pdf/issue8060/71352_lpg_regulatory_impact-2024.pdf) | 48 | 96.84% | 96.86% | [Native](../assets/issue_8382/followup8438/71352-native.tsv) · [WASM](../assets/issue_8382/followup8438/71352-wasm.tsv) |

원 PR이 지목한 24쪽은 H12 행 4~10이 표에서 빠짐없이 이어지고, 71352의
37쪽 마지막 표 조각도 한컴 PDF의 쪽과 같은 내용을 보인다.
[24쪽 Native review](../assets/issue_8382/followup8438/headerrow-native-review-024.png) · [24쪽 overlay](../assets/issue_8382/followup8438/headerrow-native-overlay-024.png) ·
[24쪽 WASM review](../assets/issue_8382/followup8438/headerrow-wasm-review-024.png) · [24쪽 WASM overlay](../assets/issue_8382/followup8438/headerrow-wasm-overlay-024.png) ·
[37쪽 Native review](../assets/issue_8382/followup8438/71352-native-review-037.png) · [37쪽 Native overlay](../assets/issue_8382/followup8438/71352-native-overlay-037.png) ·
[37쪽 WASM review](../assets/issue_8382/followup8438/71352-wasm-review-037.png) · [37쪽 WASM overlay](../assets/issue_8382/followup8438/71352-wasm-overlay-037.png).

### 새 base 재저장 동일성

검증 기준 base
`d3f7209bbb0fdb1711c5f40a70ad22f0ca0be66d`의 Native 실행 파일로 네 HWP를
다시 HWPX로 저장했다. `--verify-pages`는 네 문서 모두 통과했고, 각각의 저장본은
위 TSV에 사용한 HWPX와 SHA-256이 같다. 위 한컴 Print와 시각 결과를 재사용한다.

### 현재 저장 후보 일괄 재확인

제품 코드 `dd284b5cda`로 같은 네 HWP를 다시 HWPX로 저장했다. `--verify --verify-pages`는 네 입력 모두 IR 차이 없이 각각 31·65·33·48쪽을 유지했고, 저장본 네 개의 SHA-256도 위 독립 Print에 사용한 각 HWPX와 일치했다. 이는 입력·왕복 검증이며 이후 시험 중인 WMFC 변경의 화면 출력 검증을 대신하지 않는다.

같은 제품 코드 `dd284b5cda`의 전쪽 재측정에서 `headerrow` 31쪽, `reservefit` 65쪽, `rowfit` 33쪽은 Native·fresh WASM 양쪽 모두 100.00%였다. `71352` 48쪽은 Native 최저 96.84%, fresh WASM 최저 96.86%, 양쪽 모두 90% 미만 0쪽이었다. 여덟 TSV의 SHA-256이 위 기존 자료와 각각 일치해 재사용한다. 이후 시험 중인 WMFC 후보는 이 결과에 포함되지 않는다.

### 2026-11-02 새 base 최소 글꼴 집중 회귀

검증 기준 base
`d3f7209bbb0fdb1711c5f40a70ad22f0ca0be66d`에서 `issue_8382_hwp5_origin_hwpx_split_budget` 1건을 실행해 모두 통과했다.
전체 선택 범위는 28건 통과이며 전체 회귀 실행 결과가 아니다. 시스템 글꼴을 격리하고
저장소의 재배포 가능한 최소 글꼴만 노출했다. 기존 Print 시각 증거와는 별도로 판정한다.

### 2026-11-02 의존성 리베이스 후 전체 Rust 회귀

최소 글꼴 환경에서 전체 선택 12,369건을 두 실행으로 완료해 모두 통과했다.
첫 실행의 중단과 나머지 307건의 재실행, 정확한 목록 대조는
[공통 실행 근거](../assets/review_8438_followup/rebase-de2295-rust.md)에 기록했다.
이는 이 PR의 시각 검증이나 최종 판정을 대신하지 않는다.

### 2026-11-03 최종 코드의 원 PR 입력 전쪽 재검증

제품 코드 `d56930dda7`의 Native와 같은 코드로 새로 빌드한 fresh WASM으로
이 PR과 관련된 4개 저장 HWPX을 각 독립 한컴 Print PDF와 다시 대조했다.
전쪽 최저는 Native 96.84%(2쪽), fresh WASM 96.86%(2쪽)이며, 모든 입력에서 쪽수 일치·누락 0쪽·90% 미만 0쪽이다.
[입력별 SHA-256·전체 Native/fresh WASM TSV](../assets/review_8438_followup/final-original-inputs/README.md)에
정확한 원본·PDF·페이지 수와 전쪽 결과를 연결했다. 이 검사는 기존 본문의
주장 영역 review/overlay 직접 판독과 함께 판단한다.

## 2026-11-03 후속 보정 PR의 원격 완료 확인

후속 보정 [PR #8517](https://github.com/edwardkim/rhwp/pull/8517)은 code head
`ba0557118ad896f1c410e80da5100fedf10139d8`의
[Build & Test](https://github.com/edwardkim/rhwp/actions/runs/41592450512),
[CodeQL](https://github.com/edwardkim/rhwp/actions/runs/41592450498),
[Render Diff](https://github.com/edwardkim/rhwp/actions/runs/41592450511),
Adapter·Proptest와 CI Impact Policy 통과 뒤
`c97709b59742372a817b3886f442144728fca646`로 `devel`에 병합됐다.
이 원격 완료는 위의 개별 원본·Print PDF·전체 페이지 TSV·대표 비교 판정과 함께
확인한다. 사용자 지정 옵션 2로 이 리뷰와 오늘할일을 문서 전용 후속 PR에 반영하고,
원 PR에는 해당 증적을 게시한 뒤 중복 병합 없이 종료한다.

## Merge 후 contributor PR comment 계획

- 원 PR의 저장 조판 프로필·표 분할 기여가 [PR #8438](https://github.com/edwardkim/rhwp/pull/8438)에
  통합된 사실과 [PR #8517](https://github.com/edwardkim/rhwp/pull/8517)의
  메인터너 보정·최종 병합 SHA를 구분해 한국어로 안내한다.
- 같은 머리행 표 입력의 한컴 Print 24쪽과 비교한 raw 일치율은 Native
  **100.00%**, fresh WASM **100.00%**다.
  [review](../assets/issue_8382/followup8438/headerrow-native-review-024.png)·[overlay](../assets/issue_8382/followup8438/headerrow-native-overlay-024.png) 및
  [Native 전쪽 TSV](../assets/review_8438_followup/final-original-inputs/pr8396-headerrow-native.tsv)·[fresh WASM 전쪽 TSV](../assets/review_8438_followup/final-original-inputs/pr8396-headerrow-wasm.tsv)를
  댓글에 연결한다. 대표 이미지는 병합 SHA에 고정한 raw URL로 직접 표시한다.
- 옵션 2 문서 PR에 이 기록이 반영된 뒤 원 PR head·상태를 다시 확인하고,
  기여자에게 증적 댓글을 게시한 다음 중복 병합 없이 종료한다.

## 2026-11-03 원 PR 댓글·종료 확인

원 PR [#8396](https://github.com/edwardkim/rhwp/pull/8396)에 주장 입력·페이지와 일치하는
[검토 댓글](https://github.com/edwardkim/rhwp/pull/8396#issuecomment-6598203791)을 게시하고
중복 병합 없이 닫았습니다. 게시 본문은 GitHub API로 다시 읽어 확인했습니다.
관련 [이슈 #8382](https://github.com/edwardkim/rhwp/issues/8382): 열림 — 78쪽·전체 쪽수.
코드 [PR #8517](https://github.com/edwardkim/rhwp/pull/8517)의 병합 SHA는
`c97709b59742372a817b3886f442144728fca646`, 검토 문서
[PR #8523](https://github.com/edwardkim/rhwp/pull/8523)의 병합 SHA는
`014be1516bfd4e4c91b0b5f50678fecaa6a1de1f`입니다.
