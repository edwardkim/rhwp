# PR #10245 리뷰 — 첨자 뒤 괄호 간격

## 최종 판정

**메인테이너 보정 후 수용, 일반 병합 완료.** [PR #10257](https://github.com/edwardkim/rhwp/pull/10257) · [`5020388dea`](https://github.com/edwardkim/rhwp/commit/5020388dea3e30b6808d284d2a4a4ab1a9842c0c) → `devel` [`944643d5e2`](https://github.com/edwardkim/rhwp/commit/944643d5e2aaa6dcfcd890a6396807659bdeb989) · 2026-12-13 10:46 KST

원 커밋 [`291464082f`](https://github.com/edwardkim/rhwp/commit/291464082f1a1e2f9b64534ff3c5f34dc92f8af6)의 이력을 보존했다. [이슈 #10149](https://github.com/edwardkim/rhwp/issues/10149) · 자동 종료 확인. [통합 검토](pr_10257_review.md)에서 보완과 수용 범위를 확인할 수 있다.

[로컬 통합 검증](../assets/rionhwang0-20261213/maintainer-review.md)에서 원본은 한컴 2020 인쇄 대비 Native·브라우저 WASM 모두 100.00%였다. 첨자 뒤 괄호의 누적 차이와 저장 줄 높이를 보완했다. HWP 괄호 대조본 두 개의 브라우저 최저는 98.91%다.

## 최초 검토 판정

아래는 기여자가 제출한 원본의 검토 기록이다.

**머지 보류**. 첨자 뒤 여백은 개선됐지만 괄호를 반복하면 위치 차이가 누적된다. 기존 세로 배치가 다른 HWP도 별도 확인이 필요하다. 제출본의 필수 시각 증적도 부족하다.

## 접수 정보

| 항목 | 확인 내용 |
| --- | --- |
| PR · 연결 이슈 | [#10245](https://github.com/edwardkim/rhwp/pull/10245) · [#10149](https://github.com/edwardkim/rhwp/issues/10149) (Fixes · 해결 확인 전까지 열어 둔다) |
| 기여자 · 리뷰어 | RionHwang0, 첫 기여 · edwardkim 요청 및 재조회 확인 (2026-12-13 03:29:43 KST) |
| 원본 | `RionHwang0:fix/10149-script-before-paren` · `291464082f1a1e2f9b64534ff3c5f34dc92f8af6` |
| 대상과 규모 | devel · 커밋 1개, 파일 2개, +91 / −0 |
| 접수 당시 | Open, Ready, mergeable=true, clean · [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/48976403870/job/150650192194) 성공 · [최종 CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/48979958023) 성공 |

Native Skia와 [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/48976403811)도 성공했다. 정책 컨트롤러의 시작 실패 기록과 최종 상태를 구분했다. 표의 값은 검토 시점의 기록이다. 보완과 재검토를 마친 뒤 최신 head의 필수 검사 성공, 충돌 해소와 작업지시자 승인을 다시 확인한다.

## 변경과 검토 범위

`src/renderer/equation/layout/symbol_spacing.rs`와 `tests/cases/issue_10149_script_before_paren.rs`가 원 변경의 전부다. 원격 fork와 제출 SHA가 같았다. 최신 devel `46e99245f7`에 원 커밋을 보존하여 순서대로 합친 `acd74a23d5`에서 검토했다. 제품 보정은 하지 않았다. [공통 검증 환경](../assets/rionhwang0-20261213/README.md)을 참고한다.

## 검증 입력과 결과

위·아래·양첨자를 `operand_end`에서 인정해 `layout/symbol_spacing.rs:208`의 기존 0.07em 여백이 적용된다. [반복한 수식](../assets/rionhwang0-20261213/paren-repeat-none-comparison.png)과 [글리프 원점](../assets/rionhwang0-20261213/origins.tsv)을 대조했다.

- **실행으로 재현된 결함**. 11pt `x ^ {2} ( x - 4 )`의 2와 여는 괄호 원점 차이는 한컴 4.79pt, 기준판 3.75pt, 후보 4.52pt다. M04의 첫 x에서 마지막 닫는 괄호까지 한컴 111.300pt, 기준판 105.847pt, 후보 109.703pt다. 후보는 1.597pt(96dpi에서 2.13px) 왼쪽이다. M08의 아래첨자도 1.573pt가 남는다.
- **조판 원칙 준수 검토**. `layout/script_geometry.rs`에서 첨자의 끝으로 폭을 정한 뒤 행 배치에서 괄호의 원점과 너비를 함께 조정한다. 여는 괄호와 닫는 괄호 모두 이 조건을 거치며 공백 노드는 앞 항을 찾는 단계에서 제외된다. M02·M03 명시적 공백과 M10 일반 항은 끝점 차이가 각각 0.11pt 이하다. 모든 괄호에 동일 보정값을 추가하지 않고 첨자 전진폭과 자동 간격의 경계를 확인해야 한다. 신규 검사는 같은 구현의 y 뒤 괄호만 기준으로 삼아 누적 오차를 찾지 못한다.

## 시각 증적과 남은 차이

[다섯 번 반복한 한 줄](../assets/rionhwang0-20261213/paren-five-none-comparison.png)은 Native 88.80 → 99.79% · WASM 88.31 → 99.80%다. 한컴 저장 HWP도 Native 87.11 → 99.72% · WASM 86.95 → 99.07%로 개선됐다. [여러 줄의 HWP](../assets/rionhwang0-20261213/paren-repeat-none-hwp-none-comparison.png)는 Native 52.07 → 51.70% · WASM 52.28 → 51.93%다. 기존 devel에서도 줄이 위로 당겨졌고 검증본의 실루엣은 일부 하락했다. 세로 배치와 수식 내부 가로 간격을 구분한다. 여는 괄호와 닫는 괄호, 명시 공백, 위·아래·양첨자에 독립 인쇄 대조를 보강한 뒤 재검토한다.

### 검증 입력 커밋 확인과 필수 증거

- 원 PR의 새 집중 검사 2개는 통과했다. 검토용 입력과 한컴 Print PDF는 원 PR에 없다. [입력·인쇄 출처](../assets/rionhwang0-20261213/inputs.tsv), [글꼴](../assets/rionhwang0-20261213/fonts.tsv), [기준과 후보의 쪽별 비교](../assets/rionhwang0-20261213/comparison.tsv)에 재현 근거를 남겼다. 96dpi, 2px 실루엣 기준으로 9개 문서의 두 경로 18행 중 후보 90% 미달 8행, 기준 대비 2%p 초과 하락 0행이다. 기준 미달 문서는 회귀 기대값 고정에 사용하지 않는다.
- **필수 증거 부족**. 원 PR에 Native·WASM 쪽별 TSV가 없어 제출 수치와 통합본을 대조할 수 없다. 새 검사 주석의 측정 근거와 대표 PNG, Native 편람 383쪽 근거도 빠졌다. 보완본에서 다시 확인한다. 원격 CI는 로컬 검증을 대체하지 않는다. 수정 전 제출본에 전체 회귀·보호 전쪽 통과 판정을 내리지 않았다.

## Merge 후 contributor PR comment 계획

RionHwang0 님에게 감사 인사를 전하고 원 기여와 보완 이유, 위 병합 커밋 및 [이슈 #10149](https://github.com/edwardkim/rhwp/issues/10149)의 상태를 알린다. 아래 원본 1쪽의 비교 그림과 겹침 그림을 두 경로 모두 게시한다. 자동 지표와 확대 판독을 구분한다.

### 병합본의 원본 1쪽 대조

[입력](../../../samples/issue10149/repro_sup_paren_gap.hwpx) · [한컴 2020 인쇄](../../../pdf/issue10149/repro_sup_paren_gap-hwpx-2020.pdf) · [측정값과 해시](../assets/rionhwang0-20261213/closure/panels.tsv)

| 1쪽 | 후보 | 실루엣 일치율 | pixel match | visual_accuracy_proxy_percent |
|---|---:|---:|---:|---:|
| Native | 0/1 | 100.00% | 99.86496% | 27.35507% |
| 브라우저 WASM | 0/1 | 100.00% | 99.85295% | 22.07020% |

`x²(x−4)`에서 첨자 뒤 여는 괄호가 떨어져 보이고 앞뒤 문자와 수식이 같은 줄에 놓였다. 96dpi에서 색상 보정 전 2px 실루엣으로 측정했다. 두 픽셀 지표는 잉크의 차이를 보여 주는 보조값이다.

- Native [비교](../assets/rionhwang0-20261213/closure/10245-native-p001-review.png) · [겹침](../assets/rionhwang0-20261213/closure/10245-native-p001-overlay.png)
- 브라우저 WASM [비교](../assets/rionhwang0-20261213/closure/10245-wasm-p001-review.png) · [겹침](../assets/rionhwang0-20261213/closure/10245-wasm-p001-overlay.png)
