# PR #10244 리뷰 — 수식 Vert의 이중 세로선

## 최종 판정

**메인테이너 보정 후 수용, 일반 병합 완료.** [PR #10257](https://github.com/edwardkim/rhwp/pull/10257) · [`5020388dea`](https://github.com/edwardkim/rhwp/commit/5020388dea3e30b6808d284d2a4a4ab1a9842c0c) → `devel` [`944643d5e2`](https://github.com/edwardkim/rhwp/commit/944643d5e2aaa6dcfcd890a6396807659bdeb989) · 2026-12-13 10:46 KST

원 커밋 [`d1d80e919f`](https://github.com/edwardkim/rhwp/commit/d1d80e919f7ff4813c27ee573d778a00b93f5d22)의 이력을 보존했다. [이슈 #10147](https://github.com/edwardkim/rhwp/issues/10147) · 인접 수식 명령 대조를 위해 열어 둠. [통합 검토](pr_10257_review.md)에서 보완과 수용 범위를 확인할 수 있다.

[로컬 통합 검증](../assets/rionhwang0-20261213/maintainer-review.md)에서 원본은 한컴 2020 인쇄 대비 Native·브라우저 WASM 모두 100.00%였다. 이중 세로선 전진폭을 고쳤고 별도 커밋으로 글자 테두리와 #10147의 1번 증상 중 네 명령도 보완했다. 인접 명령의 기존 차이는 따로 남아 있다. #10147을 자동 종료하지 않는다.

## 최초 검토 판정

아래는 기여자가 제출한 원본의 검토 기록이다.

**머지 보류**. Vert는 기호가 됐지만 두 선 사이의 글자가 붙고 한 줄 대조본이 90%에 못 미친다. 제출본의 필수 시각 증적도 부족하다.

## 접수 정보

| 항목 | 확인 내용 |
| --- | --- |
| PR · 연결 이슈 | [#10244](https://github.com/edwardkim/rhwp/pull/10244) · [#10147](https://github.com/edwardkim/rhwp/issues/10147) (Refs · 2번 항목만 해당, 이슈 유지) |
| 기여자 · 리뷰어 | RionHwang0, 첫 기여 · edwardkim 요청 및 재조회 확인 (2026-12-13 03:29:41 KST) |
| 원본 | `RionHwang0:fix/10147-vert-title-case` · `d1d80e919f7ff4813c27ee573d778a00b93f5d22` |
| 대상과 규모 | devel · 커밋 1개, 파일 2개, +36 / −0 |
| 접수 당시 | Open, Ready, mergeable=true, clean · [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/48974637750/job/150642008243) 성공 · [최종 CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/48977880987) 성공 |

Native Skia와 [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/48974637610)도 성공했다. 정책 컨트롤러의 시작 실패 기록과 최종 상태를 구분했다. 표의 값은 검토 시점의 기록이다. 보완과 재검토를 마친 뒤 최신 head의 필수 검사 성공, 충돌 해소와 작업지시자 승인을 다시 확인한다.

## 변경과 검토 범위

`src/renderer/equation/symbols.rs`와 `tests/cases/issue_10147_vert_title_case.rs`가 원 변경의 전부다. 원격 fork와 제출 SHA가 같았다. 최신 devel `46e99245f7`에 원 커밋을 보존하여 순서대로 합친 `acd74a23d5`에서 검토했다. 제품 보정은 하지 않았다. [공통 검증 환경](../assets/rionhwang0-20261213/README.md)을 참고한다.

## 검증 입력과 결과

[철자별 대조](../assets/rionhwang0-20261213/case-control-none-comparison.png)에서 `Vert`가 네 글자에서 두 줄 기호로 바뀌었다. `vert`는 한 줄, `vErT`는 문자다. #10147의 첫 항목인 다른 혼합 명령 해석은 범위 밖에 있다.

- **실행으로 재현된 결함**. 11pt `Vert x Vert`에서 첫 선과 x의 원점 간격이 다르다. 철자별 문서 Pair 행의 한컴 2020·2024는 10.554pt, 인쇄용 SVG는 4.380pt다. 대문자 VERT도 기준판부터 폭이 좁다. 단순 기호 치환으로 이 기존 문제가 Vert까지 이어진다.
- **조판 원칙 준수 검토**. `symbols.rs:417`의 U+2016을 `layout_symbol`이 배치한다. `layout/symbol_advances.rs:68`의 398/1000em은 11pt에서 4.378pt이고 측정 결과와 맞는다. 한컴 PDF에서 해당 글리프는 Haansoft Batang의 U+2225였다. 코드값과 실제 글꼴, 모양과 양옆 공간을 함께 확인해야 한다. 새 회귀가 U+2016을 직접 고정해 이 차이를 검사하지 못한다.

## 시각 증적과 남은 차이

[단일 수식 대조](../assets/rionhwang0-20261213/vert-pair-none-comparison.png)는 Native 60.86 → 59.07% · WASM 59.25 → 65.16%다. 한컴에서 저장한 HWP도 Native 60.86 → 59.07% · WASM 59.25 → 65.16%다. 첫 선과 x의 간격, 뒤 선의 위치가 모두 좁고 선의 높이도 다르다. `Vert`와 `VERT`는 공통으로 보완하고 `vert`·혼합 표기·구분자는 유지해야 한다. 둘 이상의 식이 있는 HWP의 줄 높이 차이도 따로 확인한다.

### 검증 입력 커밋 확인과 필수 증거

- 원 PR의 새 집중 검사 2개는 통과했다. 검토용 입력과 한컴 Print PDF는 원 PR에 없다. [입력·인쇄 출처](../assets/rionhwang0-20261213/inputs.tsv), [글꼴](../assets/rionhwang0-20261213/fonts.tsv), [기준과 후보의 쪽별 비교](../assets/rionhwang0-20261213/comparison.tsv)에 재현 근거를 남겼다. 96dpi, 2px 실루엣 기준으로 7개 문서의 두 경로 14행 중 후보 90% 미달 14행, 기준 대비 2%p 초과 하락 0행이다. 기준 미달 문서는 회귀 기대값 고정에 사용하지 않는다.
- **필수 증거 부족**. 원 PR에 Native·WASM 쪽별 TSV가 없어 제출 수치와 통합본을 대조할 수 없다. 새 검사 주석의 측정 근거와 대표 PNG, Native 편람 383쪽 근거도 빠졌다. 보완본에서 다시 확인한다. 원격 CI는 로컬 검증을 대체하지 않는다. 수정 전 제출본에 전체 회귀·보호 전쪽 통과 판정을 내리지 않았다.

## Merge 후 contributor PR comment 계획

RionHwang0 님에게 감사 인사를 전하고 원 기여와 보완 이유, 위 병합 커밋 및 [이슈 #10147](https://github.com/edwardkim/rhwp/issues/10147)의 상태를 알린다. 아래 원본 1쪽의 비교 그림과 겹침 그림을 두 경로 모두 게시한다. 자동 지표와 확대 판독을 구분한다.

### 병합본의 원본 1쪽 대조

[입력](../../../samples/issue10147/repro_eq_case.hwpx) · [한컴 2020 인쇄](../../../pdf/issue10147/repro_eq_case-hwpx-2020.pdf) · [측정값과 해시](../assets/rionhwang0-20261213/closure/panels.tsv)

| 1쪽 | 후보 | 실루엣 일치율 | pixel match | visual_accuracy_proxy_percent |
|---|---:|---:|---:|---:|
| Native | 0/1 | 100.00% | 99.42966% | 27.15412% |
| 브라우저 WASM | 0/1 | 100.00% | 99.40608% | 25.27892% |

다섯 줄을 확대해 혼합 철자가 보존되고 `Vert`의 두 선이 구분되는지, 글자 테두리가 수식 끝까지 이어지는지 확인했다. 96dpi에서 색상 보정 전 2px 실루엣으로 측정했다. 두 픽셀 지표는 잉크의 차이를 보여 주는 보조값이다.

- Native [비교](../assets/rionhwang0-20261213/closure/10244-native-p001-review.png) · [겹침](../assets/rionhwang0-20261213/closure/10244-native-p001-overlay.png)
- 브라우저 WASM [비교](../assets/rionhwang0-20261213/closure/10244-wasm-p001-review.png) · [겹침](../assets/rionhwang0-20261213/closure/10244-wasm-p001-overlay.png)
