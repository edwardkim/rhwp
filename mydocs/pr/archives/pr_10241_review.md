# PR #10241 리뷰 — 구버전 HWP의 문단 시작 번호

## 최종 판정

**메인테이너 보정 후 수용, 일반 병합 완료.** [PR #10257](https://github.com/edwardkim/rhwp/pull/10257) · [`5020388dea`](https://github.com/edwardkim/rhwp/commit/5020388dea3e30b6808d284d2a4a4ab1a9842c0c) → `devel` [`944643d5e2`](https://github.com/edwardkim/rhwp/commit/944643d5e2aaa6dcfcd890a6396807659bdeb989) · 2026-12-13 10:46 KST

원 커밋 [`cc0a99630b`](https://github.com/edwardkim/rhwp/commit/cc0a99630bf0db26dc1cc8fca4bb0340e499609e)의 이력을 보존했다. [이슈 #10073](https://github.com/edwardkim/rhwp/issues/10073) · 자동 종료 확인. [통합 검토](pr_10257_review.md)에서 보완과 수용 범위를 확인할 수 있다.

[로컬 통합 검증](../assets/rionhwang0-20261213/maintainer-review.md)에서 원본은 한컴 2020 인쇄 대비 Native·브라우저 WASM 모두 100.00%였다. 구버전 HWP의 시작 번호 26과 사용자가 지정한 재시작을 분리했다. Node.js의 최적화 WASM에서 동일·교차 저장 20건, Chrome에서 재시작 값 1·9·26을 지정한 9건을 통과했다.

## 최초 검토 판정

아래는 기여자가 제출한 원본의 검토 기록이다.

**머지 보류**. 구버전 문단의 시작 번호는 복원되지만 사용자가 지정한 새 번호에 기존 시작값이 중복 적용된다. 제출본의 필수 시각 증적도 부족하다.

## 접수 정보

| 항목 | 확인 내용 |
| --- | --- |
| PR · 연결 이슈 | [#10241](https://github.com/edwardkim/rhwp/pull/10241) · [#10073](https://github.com/edwardkim/rhwp/issues/10073) (Fixes · 해결 확인 전까지 열어 둔다) |
| 기여자 · 리뷰어 | RionHwang0, 첫 기여 · edwardkim 요청 및 재조회 확인 (2026-12-13 03:29:39 KST) |
| 원본 | `RionHwang0:fix/10073-numbering-start-number` · `cc0a99630bf0db26dc1cc8fca4bb0340e499609e` |
| 대상과 규모 | devel · 커밋 1개, 파일 2개, +94 / −3 |
| 접수 당시 | Open, Ready, mergeable=true, clean · [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/48965908198/job/150615096136) 성공 · [최종 CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/48968967062) 성공 |

Native Skia는 건너뛰었고 Render Diff 실행은 없었다. 정책 컨트롤러의 시작 실패 기록과 최종 상태를 구분했다. 표의 값은 검토 시점의 기록이다. 보완과 재검토를 마친 뒤 최신 head의 필수 검사 성공, 충돌 해소와 작업지시자 승인을 다시 확인한다.

## 변경과 검토 범위

`src/parser/doc_info.rs`와 `tests/cases/issue_10073_numbering_start_number.rs`가 원 변경의 전부다. 원격 fork와 제출 SHA가 같았다. 최신 devel `46e99245f7`에 원 커밋을 보존하여 순서대로 합친 `acd74a23d5`에서 검토했다. 제품 보정은 하지 않았다. [공통 검증 환경](../assets/rionhwang0-20261213/README.md)을 참고한다.

## 검증 입력과 결과

HWP 문서 파일 형식 5.0 revision 1.3 §4.2.8 표 38과 한컴 인쇄를 대조했다. 5.0.2.4의 시작 번호만 26인 네 문단은 기준판에서 1부터 표시됐고, 후보에서 26부터 표시됐다. HWPX 변환 후 한컴 2020 재인쇄에서도 26·27·28·29가 보였다. 시작값 0·1 대조군과 5.0.2.2 문서도 확인했다.

- **실행으로 재현된 결함**. `numbering-5024-start-26.hwp`의 둘째 문단에 `setNumberingRestart(0,1,2,9)`를 적용했다. Native와 Chrome에서 26·9·10·11을 기대했으나 26·34·35·36이 됐다. 같은 HWP의 devel은 1·9·10·11이다. [Chrome 화면](../assets/rionhwang0-20261213/restart-comparison.png) · [기준판](../assets/rionhwang0-20261213/base-restart.tsv) · [후보](../assets/rionhwang0-20261213/candidate-restart.tsv)
- **조판 원칙 준수 검토**. 구버전 번호 정의를 `parse_numbering`이 첫 수준으로 전달한다. `NumberingRestart::NewStart`는 지정값을 뜻한다. `src/renderer/layout.rs:3168`에서 9를 만든 뒤 `src/renderer/layout/utils.rs:254`의 `expand_numbering_format`이 다시 25를 더한다. 번호 정의의 처음 값과 명시적 재시작을 구분해 번호를 한 번만 적용해야 한다.
- **기존 동작**. 시작값을 명시한 HWPX에서는 devel에서도 34가 된다. 재시작 값 9가 저장·재열기로 사라지는 현상도 기존 시작값 1에서 확인했다. 최초 편집 시 중복 가산과 별도로 추적한다.
- **저장 대조**. 본문 편집 후 HWP와 HWPX의 동일·교차 형식 2차 저장을 5개 입력에 적용했다. [기준판 16/20](../assets/rionhwang0-20261213/base-roundtrip.tsv), [후보 20/20](../assets/rionhwang0-20261213/candidate-roundtrip.tsv)이다. 이 검사는 일반 편집과 번호 정의의 보존을 다룬다. 재시작은 별개다. 5.0.3.2의 7수준 명시값 5~11도 유지했다.

## 시각 증적과 남은 차이

[시작 번호 26 비교](../assets/rionhwang0-20261213/numbering-5024-start-26-comparison.png)는 Native 93.27 → 100.00% · WASM 93.58 → 100.00%다. 번호 세로 위치와 본문 순서가 일치했다. 재시작 1·9·26 및 이전 목록 이어 가기를 정상 대조군과 검증한 뒤 재검토한다.

### 검증 입력 커밋 확인과 필수 증거

- 원 PR의 새 집중 검사 2개는 통과했다. 검토용 입력과 한컴 Print PDF는 원 PR에 없다. [입력·인쇄 출처](../assets/rionhwang0-20261213/inputs.tsv), [글꼴](../assets/rionhwang0-20261213/fonts.tsv), [기준과 후보의 쪽별 비교](../assets/rionhwang0-20261213/comparison.tsv)에 재현 근거를 남겼다. 96dpi, 2px 실루엣 기준으로 4개 문서의 두 경로 8행 중 후보 90% 미달 0행, 기준 대비 2%p 초과 하락 0행이다. 기준 미달 문서는 회귀 기대값 고정에 사용하지 않는다.
- **필수 증거 부족**. 원 PR에 Native·WASM 쪽별 TSV가 없어 제출 수치와 통합본을 대조할 수 없다. 새 검사 주석의 측정 근거와 대표 PNG, Native 편람 383쪽 근거도 빠졌다. 보완본에서 다시 확인한다. 원격 CI는 로컬 검증을 대체하지 않는다. 수정 전 제출본에 전체 회귀·보호 전쪽 통과 판정을 내리지 않았다.

## Merge 후 contributor PR comment 계획

RionHwang0 님에게 감사 인사를 전하고 원 기여와 보완 이유, 위 병합 커밋 및 [이슈 #10073](https://github.com/edwardkim/rhwp/issues/10073)의 상태를 알린다. 아래 원본 1쪽의 비교 그림과 겹침 그림을 두 경로 모두 게시한다. 자동 지표와 확대 판독을 구분한다.

### 병합본의 원본 1쪽 대조

[입력](../../../samples/issue10073/numbering-5024-start-26.hwp) · [한컴 2020 인쇄](../../../pdf/issue10073/numbering-5024-start-26-hwp-2020.pdf) · [측정값과 해시](../assets/rionhwang0-20261213/closure/panels.tsv)

| 1쪽 | 후보 | 실루엣 일치율 | pixel match | visual_accuracy_proxy_percent |
|---|---:|---:|---:|---:|
| Native | 0/1 | 100.00% | 99.85262% | 38.75933% |
| 브라우저 WASM | 0/1 | 100.00% | 99.83746% | 34.71596% |

시작 번호 26과 뒤의 27·28·29가 차례대로 표시되고 목록 본문이 같은 줄에 놓였다. 96dpi에서 색상 보정 전 2px 실루엣으로 측정했다. 두 픽셀 지표는 잉크의 차이를 보여 주는 보조값이다.

- Native [비교](../assets/rionhwang0-20261213/closure/10241-native-p001-review.png) · [겹침](../assets/rionhwang0-20261213/closure/10241-native-p001-overlay.png)
- 브라우저 WASM [비교](../assets/rionhwang0-20261213/closure/10241-wasm-p001-review.png) · [겹침](../assets/rionhwang0-20261213/closure/10241-wasm-p001-overlay.png)
