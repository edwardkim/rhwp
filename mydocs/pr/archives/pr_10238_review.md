# PR #10238 리뷰 — 글자처럼 취급한 그림과 이웃 글자의 아래 밑줄

## 최종 판정

**메인테이너 보정 후 수용·병합 완료.** [#10238](https://github.com/edwardkim/rhwp/pull/10238)의 원 기여 5개 커밋을 보존하고 메인테이너가 보완했다. [#10372](https://github.com/edwardkim/rhwp/pull/10372)에서 `devel`에 일반 병합했다.

원 기여는 공고문 QR 그림의 밑줄을 복원했다. 그림과 앞뒤 글자의 글자 모양을 다르게 지정하면 원 PR은 그림에 필요한 선을 누락하거나 불필요한 선을 그린다. 이 경우와 저장 줄 정보가 없는 HWPX를 함께 수정했다. 이 판정은 원 기여를 보존한 보완본에 적용한다.

## 셀프 리뷰와 병합 확인

- [#10372](https://github.com/edwardkim/rhwp/pull/10372) · edwardkim · 수정: 그림과 이웃 글자의 아래 밑줄을 각 서식에 맞게 표시 (#10202, #10238)
- 제출 커밋 [`0dd5c8b3a14ba8a1175e972888e4c5d778d97fc2`](https://github.com/edwardkim/rhwp/commit/0dd5c8b3a14ba8a1175e972888e4c5d778d97fc2)의 [PR CI](https://github.com/edwardkim/rhwp/actions/runs/49552665879)와 [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/49552665925), Rust CodeQL, Adapter, Proptest, 인쇄 영수증 검사가 성공했다. [정책 컨트롤러 최초 실행](https://github.com/edwardkim/rhwp/actions/runs/49552665702)은 작업 생성 전에 `startup_failure`로 끝났고, [후속 정책 감사](https://github.com/edwardkim/rhwp/actions/runs/49559169539)에서 같은 head와 base에 대해 `mode=selective`, `success`를 확인했다. Rust 분석에서 검출한 경고는 0건이었다. Actions·JavaScript·Python은 변경이 없어 정책상 분석 대상에서 빠졌다. 세 구성의 비교가 생략돼 GitHub의 CodeQL 종합 표시는 `neutral`이다.
- [셀프 리뷰](https://github.com/edwardkim/rhwp/pull/10372#pullrequestreview-6352720691) 후 [`39de0c7a465e065ccd130d130c8f7fa106e7e8f0`](https://github.com/edwardkim/rhwp/commit/39de0c7a465e065ccd130d130c8f7fa106e7e8f0)로 병합했다. 부모는 `781ba14247e8e0a54d9961d6d716b13ff412e651`와 `0dd5c8b3a14ba8a1175e972888e4c5d778d97fc2`이며 병합 트리 `63d024e28d6c03dbba1cdb1ebcb0a73b41beafa8`는 제출 시 사전 병합 결과와 같다.
- [nextest 실행 시간 자료](https://github.com/edwardkim/rhwp/actions/runs/49559544748)의 `sourceMergeSha`가 이 병합 SHA와 일치했다. 결과는 `published`이고 자료 커밋은 [`2e0abbe5ec4b49f0bca71957add4f59146f8f7f1`](https://github.com/edwardkim/rhwp/commit/2e0abbe5ec4b49f0bca71957add4f59146f8f7f1)다.
- [#10202](https://github.com/edwardkim/rhwp/issues/10202)는 기록 시점에 [자동 종료](https://github.com/edwardkim/rhwp/issues/10202#issuecomment-7737794095)됐고 `completed`를 확인했다. 기록 반영 뒤 검증 근거를 게시한다. 원 PR은 기여자의 마지막 커밋을 통합한 `55a306be42`로 GitHub에서 `MERGED` 상태가 됐다. 기여자에게 보완 결과를 알린다.

## 접수 정보

| 항목 | 확인한 값 |
| --- | --- |
| PR·작성자·대상 | [#10238](https://github.com/edwardkim/rhwp/pull/10238) · planet6897 · devel |
| 원 head | `48bc2514a0489f2d8b2b465715cbbbe857b82387` |
| 접수 상태 | Open, 일반 PR. 리뷰어 edwardkim·jangster77. [원 PR Build & Test](https://github.com/edwardkim/rhwp/actions/runs/49197058663/job/151356720215) 성공, GitHub에서 병합 가능 |
| 기준과 규모 | PR 조회 시 base `ea761a9921`의 표시 규모는 85개 파일이다. 검증 당시 refs/heads/devel `781ba14247e8e0a54d9961d6d716b13ff412e651`와 비교한 실제 차이는 5개 커밋, 18개 파일, +371/−19다. |
| 원 기여 보존 | `706647687d` → `ab1d86f17f` → `18da594cf6` → `b3ff984eff` → `48bc2514a0`. 최초 검토 병합 `55a306be42`는 devel `514c5c68e7` 기준이다. |
| 검증 대상 | 보완 소스 `4fe3629eead3b789c8b9263185f4f55dc870f76e`와 회귀·인쇄 자료 `19647fb496956eefef0ffc72baf5b5cbee11b591`. 이후 변경은 검토 기록과 증적이다. |
| 관련 이슈 | [#10202](https://github.com/edwardkim/rhwp/issues/10202) 공고문 1쪽 QR 안내 그림의 파란 밑줄. 원 PR의 종료 문구와 별도로 devel 병합 뒤 이슈의 실제 상태를 확인한다. |

## 변경과 검토 범위

본문과 표 셀의 글자처럼 취급한 그림이 대상이다. 표·수식 자체의 장식이나 위쪽 밑줄, 그림을 띄워 배치한 문단의 규칙을 확장하지 않았다. 선행 #10200은 이미 devel에 들어가 있다.

1. 한컴이 저장한 첫 두 줄에서 A, 그림 제어, B의 원본 UTF-16 위치는 각각 0·1·9다. 첫 줄은 그림에만, 둘째 줄은 글자에만 밑줄이 있다. 가시 글자 위치로 서식을 조회하면 이 구별이 사라진다.
2. `7bfd6aa169`는 문단별 `control_utf16_positions`와 `find_active_char_shape`로 그림 자체의 서식을 찾는다. `03fbcc9a38`는 표 전체 및 일부 출력에서 셀이 직접 그린 그림의 실제 상자를 읽는다. `aa588bf917`에서 #10364·#10368을 반영했다.
3. `445c160df5`는 저장 줄 정보가 없는 HWPX의 `layout_inline_flow_plan`에도 같은 장식을 적용한다. `4fe3629eea`는 한컴의 HWP 저장 시 바뀌는 DASH·DOT 순서를 그리기 단계에서 맞추고 이웃 글자와 선의 계산을 공유한다.

## 검증 입력과 결과

[쪽별 증적·한컴 인쇄·확대 비교](../assets/pr10238/README.md)와 [실제 문서·PDF 해시](../assets/pr10238/inputs.tsv)를 함께 본다. 공고문은 원 PR의 Hwp 2024 13.0.0.564 Hancom PDF 인쇄본을 사용했다. 별도 한컴 2020 인쇄 시도는 검증 실패로 제외했다. 추가 대조 문서 세 쌍은 한컴 2020 11.0.0.9172로 인쇄했고 [MCP 영수증](../assets/pr10238/receipts.json)을 확인했다.

| 검토 항목 | 판정 | 근거 |
| --- | --- | --- |
| 제출 전 로컬 검증과 PR 상태 | 충족 | 아래 검사 목록과 원 PR CI를 구분했다. |
| 기존 이슈·해결 PR의 선행 분석 | 충족 | #10202, #10200, 원 기여와 초기 병합본을 비교했다. 원 PR Native는 HWP 대조의 첫 세 줄에서 0·1·1획, 저장 줄 정보가 없는 HWPX는 0·0·0획이었다. 한컴은 둘 다 1·0·2획이다. |
| 구현 근거와 일반성 | 충족 | 그림의 제어 번호와 해당 UTF-16 위치의 서식으로 결정하며 파일·셀 번호에 따른 분기가 없다. |
| 측정·배치 일관성 | 충족 | 배치된 그림 상자에서 실제 왼쪽과 너비, 줄 기준선 아래 하강을 읽는다. 글자와 그림이 같은 하강을 사용한다. |
| 리베이스 반영 PR의 기능 보존 | 충족 | 최신 devel을 병합해 재빌드했다. #10364 관련 4종 34쪽은 [Native](../assets/pr10238/added-native.tsv)·[WASM](../assets/pr10238/added-wasm.tsv)에서 각각 점수와 PNG가 같다. #10368은 문서다. |
| 최종 출력 소비 계약 | 충족 | `layout_composed_paragraph_in_frame`과 `layout_inline_flow_plan`에서 `apply_line_object_underlines`를 호출한다. 셀이 나중에 그리는 그림은 `layout_cell_inline_picture`에서 나온 실제 영역을 사용한다. `emit_picture_underline`이 선을 추가하며 SVG·Skia·웹 캔버스가 공통 장식 계산을 사용한다. |
| 분할·이어받기 계약 | 비해당 | 표의 컷, 높이 예약, 행 소유·이어받기 분기는 변경하지 않았다. 셀의 전체·부분 경로에서 그림을 그린 뒤 선을 추가한다. |
| 줄 소속과 점유 높이 | 충족 | 배치가 끝난 줄에서만 그림을 수집한다. 그림 밑줄은 재측정·줄 나눔에 참여하지 않는다. 글자 전용 줄과 무장식 그림도 검사했다. |
| 사례와 증거의 독립성 | 충족 | 원본에 더해 글자·그림·무장식·이중선·반복선 대조본을 한컴에서 인쇄했다. 생성한 입력의 저장값과 독립 인쇄를 구별했다. |
| 기준값 변경 | 비해당 | 정본·허용치·글꼴 목록 변경 없음. 원 PR TSV는 줄 끝만 정리했다. |
| 회귀 추가·변경의 선행 조건 | 충족 | 네 문서 10쪽의 Native·최적화 WASM 최저 98.05%·98.04% 확인 후 [관계형 검사](../../../tests/cases/issue_10202_tac_picture_underline.rs)를 추가했다. 그림 폭과 줄의 소속, 획의 수·간격과 이웃 글자의 서식을 검사한다. |
| 90% 통과 후 확대 판독 | 충족 | QR 그림에 닿는 파란 선, 검은 표 괘선, 글자와 그림의 독립 밑줄, 이중선과 반복선을 인쇄본과 대조했다. |
| 주장과 검증 범위 | 충족 | 1쪽 그림과 대조본에서 직접 확인했다. [빌드 해시](../assets/pr10238/builds.tsv)와 현재 판정의 제한을 아래에 적었다. |
| 검증 입력 커밋 확인 | 충족 | [파일 목록](../assets/pr10238/inputs.tsv)의 원본과 인쇄본을 저장소에서 읽어 해시를 확인했다. 새 입력에 50 MiB 이상 PDF는 없다. |

## 시각 증적과 남은 차이

- 96 DPI, 2px, 색상 경계 보정 전 실루엣으로 [Native](../assets/pr10238/supply-native.tsv)와 [최적화 WASM](../assets/pr10238/supply-wasm.tsv)을 확인했다. 공고문 첫 쪽은 97.29%에서 98.05%·98.04%로 개선됐다. [Native 확대](../assets/pr10238/gne-native-detail.png)와 [브라우저 확대](../assets/pr10238/gne-wasm-detail.png)에서 파란 선이 QR 안내 그림 아래로 이어진다. 2~7쪽은 devel과 각각 같은 PNG다. 기여자 TSV와 첫 쪽의 차이 0.01%p는 원 수치와 함께 기록했다.
- [정적 HWP](../assets/pr10238/qr-static-2020-native-detail.png)와 [재조판 HWPX](../assets/pr10238/qr-mixed-2020-wasm-detail.png)는 100.00%다. 12pt·24pt 선 모양은 양쪽 모두 99.93%다. 네 문서에서 90% 미만과 누락은 0쪽이다.
- [보호 문서 24종](../assets/pr10238/protected-summary.tsv)의 5,264건은 기준 `781ba14247`과 정밀 점수·표시값·PNG가 같다. 하한 조정을 적용하지 않은 [자동 판정](../assets/pr10238/numeric-review.json)은 `re_review_required`다. 2026-12-15 작업지시자는 이 PR에 한해 기존 미달 Native 430쪽·WASM 210쪽과 농업직업교육 보고서의 대체 글꼴 사용을 수용했다. 공식 글꼴 대조의 제한과 대표 쪽 확대 판독 결과는 [공급·비교 기록](../assets/pr10238/README.md#정본-보호-검증)에 남겼다.
- 행정업무운영 편람 HWPX의 [Native 383쪽](../assets/pr10238/current/native/handbook-hwpx.tsv)은 최저 99.97%, 미달 0쪽이다.

## 로컬 검사

검증 전용 작업공간과 공용 `target/pr-review`를 사용했다. Rust 집중·전체·Native 검사는 공개 글꼴 5개만 노출한 최소 환경에서 실행했다.

| 검사 | 결과 |
| --- | --- |
| `node scripts/run-rust-test.mjs --cargo-test issue_10202_tac_picture_underline -- --profile release-test --features native-skia` | 4건 통과. 전체 실행에서도 같은 4건 통과 |
| `cargo nextest run --locked --cargo-profile release-test --tests --no-fail-fast` | 실행한 15,242건 통과, 느린 검사 5건 포함, 46건 건너뜀. nextest 0.9.137에서 권장 버전 0.9.140과 선택적 JUnit 설정 키 경고가 있었다. |
| `cargo test --locked --profile release-test --features native-skia --lib`와 CI에 명시한 Native 통합 검사 | [라이브러리 4개·통합 모듈 21개](../assets/pr10238/native-tests.tsv) 전부 실행. 라이브러리 4,037건 및 통합 220건 통과, 라이브러리 12건 제외 |
| `cargo fmt --all -- --check`, `cargo clippy --locked -- -D warnings`, `cargo clippy --locked -p rhwp --lib --target wasm32-unknown-unknown -- -D warnings` | 모두 통과 |
| `cargo build --locked --workspace`와 `cargo clippy --locked --workspace --all-targets -- -D warnings` | 모두 통과 |
| `scripts/rust-test-suite-manifest.mjs` 준비와 base 비교, `scripts/rust-unit-test-tiers.mjs` 확인 | 48개 통합 대상 확인. 단위 검사 정책 4,092건 통과 |
| Native Skia CLI와 wasm-pack release web, wasm-opt | 새 빌드에서 10쪽씩 출력. 편집·파일 쓰기 및 Studio 코드는 변경하지 않아 이전 저장본 변환과 Studio UI 검사는 비해당 |

전체 회귀와 보호 WASM 측정 중 중단된 실행은 종료 기록을 판정에 사용하지 않았다. 전체 회귀는 다시 실행했고, 브라우저에서는 같은 빌드의 체크포인트를 사용했다. 최종 48개 자료 묶음의 전체 쪽수와 각 PNG·TSV·생성 프로그램의 해시를 대조했다.

원 PR의 head와 기준 devel은 2026-12-15 22:31 KST에 다시 확인했다. `git merge-tree --write-tree upstream/devel HEAD` 결과는 검증한 `19647fb496`의 트리 `91cc266417138f0f0a88747f222237e42998ea62`와 같았다. 같은 시점에 edwardkim이 작성한 열린 PR은 없었다.

## Merge 후 contributor PR comment 계획

위에 확인한 병합 SHA와 CI 링크를 사용한다. [Visual Sweep 절차](../../manual/verification/visual_sweep_guide.md#github-merge-comment)와 [증적](../assets/pr10238/README.md), 실제 병합 SHA의 Native·WASM 확대 그림을 첫 댓글에 연결한다. `--body-file`로 게시한 뒤 API에서 본문과 한글, 그림 주소를 확인한다. 아래는 게시 시 사용할 요약이다.

공고문 1쪽의 [Native 비교](../assets/pr10238/current/native/gne-review.png)·[겹침](../assets/pr10238/current/native/gne-overlay.png), [WASM 비교](../assets/pr10238/current/wasm/gne-review.png)·[겹침](../assets/pr10238/current/wasm/gne-overlay.png)을 첫 리뷰에 함께 넣는다. 공고문 7쪽의 실루엣 점수와 구분해 1쪽에서만 측정한 보조값을 아래에 남긴다.

| 경로 | flagged | pixel match | visual_accuracy_proxy_percent | 실루엣 |
| --- | --- | ---: | ---: | ---: |
| Native Skia | 0/1 | 93.59961% | 52.58256% | 98.05% |
| WASM Canvas 2D | 0/1 | 93.35132% | 51.19397% | 98.04% |

96 DPI에서 픽셀 차이 문턱값 32로 전체 픽셀과 잉크 영역을 각각 비교했다. 자동 비교 수치는 보조 자료다. QR 안내 그림 아래 파란 선이 그림 폭을 채우며 검은 표 괘선과 구별되는 것을 확대 확인했다.

> @planet6897 님, 공고문 QR 그림의 밑줄을 복원해 주셔서 감사합니다. 원 기여를 보존하면서 그림과 앞뒤 글자에 서로 다른 서식을 준 경우와 저장 줄 정보가 없는 HWPX도 함께 보완했습니다. 공고문 7쪽 중 첫 쪽은 Native 98.05%·WASM 98.04%로 개선됐고 나머지 6쪽은 기존 출력과 같았습니다. 한컴 2020에서 따로 인쇄한 글자·그림 대조본 두 건은 두 경로 모두 100.00%였습니다. 선 모양 대조본은 99.93%였습니다.
