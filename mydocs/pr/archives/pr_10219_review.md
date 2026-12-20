# PR #10219 미주 단 배치 상태 재사용 검토

## 최종 판정

**메인터너 보정 후 수용 가능.** `turbobit`의 원 제출 커밋 `9fb338710d4861cb6de439802dd4bac1851deafd`와 앞선 기여 2개를 보존했다. `2f29a41f77c27119f461e6d497e20f69ec0d3465`에서 새 회귀 파일 2개의 첫머리에 독립 한컴 Print 실측값과 증거를 추가했다. 제품 코드와 테스트의 실행 로직은 원 기여와 같다. [선행 PR #10214](https://github.com/edwardkim/rhwp/pull/10214)의 문단 준비 결과 재사용이 이미 적용된 상태에서 검토했다. [원 커밋 CI](https://github.com/edwardkim/rhwp/actions/runs/48839506731)와 [원 커밋 정책 감사](https://github.com/edwardkim/rhwp/actions/runs/48846310218)도 성공했다. `4a1fa05336faaa012e16c7af7e5b807eac1919b0`의 CI 및 셀프 리뷰를 확인하고 `affde1d04fe65724f6ed8e524e2b35a7ffffd3b6` 기준으로 일반 병합했다. 실제 병합 트리 `0379097e43731f4d3f340187b9b099f1e3298836`이 병합 시뮬레이션 결과와 일치했다. [원 PR](https://github.com/edwardkim/rhwp/pull/10219) · [수용 PR #10234](https://github.com/edwardkim/rhwp/pull/10234) · [병합 `1b16e99597`](https://github.com/edwardkim/rhwp/commit/1b16e99597a367a9e31a62b59a90272cd7eebce0) · [셀프 리뷰](https://github.com/edwardkim/rhwp/pull/10234#pullrequestreview-6311278627)

## 동작과 확인 범위

`measure_endnote_column_with_items`에서 미주 단의 높이를 다시 계산할 때 이미 배치한 상태를 최대 네 개 보관한다. 조판 문맥·앞 항목·관련 문단이 같으면 `build_single_column`이 배치 커서와 엔진 상태를 복원해 나머지 항목을 놓는다. 재생을 처음부터 다시 수행해 흐름 하단과 점유 하단의 비트 일치를 비교하는 모드도 있다. 미주 문서 31개를 열어 `RHWP_ENDNOTE_REPLAY_RESUME=check`와 `off`로 실행했다. 비트 불일치와 쪽수 차이는 0건이었다. 상태 저장 계약·재생 동등성·문단 재사용·미주 재측정 집중 검사 8건을 통과했다. [재생 대조](../assets/pr10219/final/replay-cross-check.tsv)

재사용은 현재 미주 호출의 항목 순서와 체크포인트 뒤 두 항목에 의존한다. 앞 항목 배치가 단 전체에서 같은 문단의 마지막 항목을 조회하는 경로가 있으므로 새 호출자가 추가될 때 입력 동등성과 전체 재생 대조 사례를 함께 확인해야 한다. 두 상태를 복원하는 경계는 `replay_resume.rs`에서 판정하고 `measure.rs`에서 소비한다. 흐름 하단과 실제 점유 하단, 형식별 조판 규칙과 저장 줄의 사용 조건은 기존 배치와 같다. 새 테스트는 항목 소비량·쪽수·페이지 SVG 사이의 관계를 검사한다.

## Native와 최적화 WASM 전쪽 대조

96 DPI에서 독립 한컴 Print를 래스터화하고 색상 경계 보정 전 2px 실루엣과 PNG를 비교했다. 목표 미주 문서 5개는 Native·Chrome 각 91쪽의 점수와 PNG가 `devel`과 같다. 9월 교육 HWPX의 7·9·13·16·19·20·21쪽은 기존 90% 미달이다. 20쪽의 최저는 Native 51.50%, WASM 51.05%였다. 목표 문서 중 기존 98% 미달의 합집합 13쪽은 양쪽 점수와 PNG가 같은 경우에만 이번에 한해 수용했다. 10월 교육과 11월 실전은 전쪽에서 두 경로 모두 98% 이상이었다. [쪽별 점수와 해시](../assets/pr10219/final/target-comparison-native-wasm.tsv) · [측정 근거와 대표 PNG](../assets/pr10219/README.md)

[#10216](https://github.com/edwardkim/rhwp/pull/10216)이 반영한 특수교육통계 지침 91쪽도 두 빌드가 모두 같다. 한컴 Print 대비 최저는 Native 99.06%, Chrome 99.11%였다. 첫 Chrome 실행에서 동명 글꼴 후보의 등록 용량 한도를 확인했다. Native에서 실제 선택한 파일과 face, 독립 Print의 굵은 글꼴과 기호를 근거로 공급 36개를 고정한 뒤 91쪽의 두 출력을 확인했다. [검증 글꼴 36개의 해시](../assets/pr10219/final/10216-wasm-fonts.tsv) · [#10216 검토](pr_10216_review.md)

보호 5,264행은 두 빌드의 점수 및 PNG가 같다. 정본 글꼴 공급 4,046행과 농업직업교육 보고서의 대체 글꼴 진단 1,218행을 대조했다. 지정 `MG.TTF`를 확보할 수 없어 양쪽에 로컬 `MunhwaGothicStd-Regular.otf` (`2a21cc8f1ec413efbdc5dfbc792724d14bc9345b8ab3e6e39de903ff68de9c62`)를 공급했다. 각 경로의 609쪽이 같았고 최저는 Native 92.67%, WASM 92.55%였다. #10226과 같은 쪽·표시값의 공식 하한 미달 676행(Native 446, WASM 230)에만 작업지시자가 승인한 한정 수용을 적용했다. #10226과 PNG 해시가 달라진 농업 보고서 WASM 4쪽도 현재 기준과 후보는 같았다. `sample10`의 첫 WASM 실행에서 연결 그림 세 개가 빠졌음을 확인하고 양쪽에 공급해 763쪽을 다시 검증했다. 표지의 raw 99.96%를 재현했다. 편람 HWP·HWPX 각 383쪽의 최저는 모두 130쪽으로 Native 99.96504%, WASM 99.96448%였다. [정본 대조](../assets/pr10219/final/protected-page-comparison.tsv) · [농업 보고서 대조](../assets/pr10219/final/protected-agri-comparison.tsv) · [기존 하한 미달](../assets/pr10219/final/protected-existing-below.tsv) · [#10226 검토](pr_10226_review.md)

## 빌드 출처와 회귀

전체 Rust `release-test` 14,991건(건너뜀 45건), CI Native Skia 4,256건(ignored 12건)과 Rust lint 묶음은 [검증 코드 `e243eb6772`](https://github.com/edwardkim/rhwp/commit/e243eb6772db9116796171047d9f618254d9a812)에서 실행했다. [#10209](https://github.com/edwardkim/rhwp/pull/10209)가 합류한 제출 직전에는 공개 표본 6개와 대응 Print, 증거 및 등록 원장만 늘었다. 기존 검증 입력 63개의 파일 내용과 Git blob을 대조했다. [입력 해시](../assets/pr10219/final/verified-inputs-unchanged.tsv)

새 기준과 후보를 각각 다시 빌드해 Native와 JS의 해시를 앞선 검증본과 대조했다. 최적화 WASM은 vendor 진단 경로 문자열 22개(기준)·0개(후보)가 달랐고 다른 바이트는 같았다. 첫 후보 설치에서 공유 Cargo 캐시가 기준 바이너리를 반환한 것을 해시 비교로 검출했다. 해당 실행을 폐기하고 후보 소스를 실제로 다시 컴파일했다. 새 후보의 실행 파일과 브라우저가 읽은 WASM 해시도 확인했다. [두 빌드 비교](../assets/pr10219/final/product-comparison.json)

새 빌드로 공개기관 표본 6개의 Native·Chrome 각 23쪽 점수와 PNG가 같았다. 최저는 각각 99.91%, 99.93%다. 9월 교육 HWPX WASM 23쪽도 앞선 검증과 일치했다. 최종 커밋에서 Rust format, native·WASM·workspace Clippy, workspace 빌드, suite 검사와 코퍼스·미주 집중 회귀 96건 및 #10216 Native 검사 4건을 통과했다. 새 Print 영수증 6개와 두 checkout에서 색인 검사 각 8건도 확인했다. [새 표본 대조](../assets/pr10219/final/public-institution-fresh-comparison.tsv) · [9월 교육 WASM](../assets/pr10219/final/endnote-fresh-comparison.tsv) · [검사 요약](../assets/pr10219/final/final-local-checks.json)

최종 커밋의 필수 검사와 정책 감사가 성공했다. Rust는 CodeQL 분석을 통과했다. [종합 표시](https://github.com/edwardkim/rhwp/runs/150518019082)는 선택 범위 밖인 Actions·JavaScript/TypeScript·Python 설정 세 개로 인해 `neutral`이었고 PR의 열린 코드 스캐닝 경고는 0건이었다. [CI](https://github.com/edwardkim/rhwp/actions/runs/48936624604) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/48936624404) · [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/48936624427) · [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/48936624556) · [Proptest roundtrip](https://github.com/edwardkim/rhwp/actions/runs/48936624446) · [Print receipt index](https://github.com/edwardkim/rhwp/actions/runs/48936624409) · [최종 정책 감사](https://github.com/edwardkim/rhwp/actions/runs/48940021806)

## 열기 성능과 편집

Chrome에서 각 문서를 한 번 예열한 뒤 두 빌드를 교대로 7회 측정했다. 표는 문서 생성부터 첫 쪽수 반환까지의 중앙값이다. 파일 전송과 화면 표시는 측정 범위에서 제외했다. 앞선 검증본의 수치와 구분해 마지막 비교 결과를 기록한다.

| 문서 | `devel` | 후보 | 변화 |
| --- | ---: | ---: | ---: |
| 10월 교육 HWPX | 1,710.4ms | 1,477.0ms | 13.65% 감소 |
| 9월 교육 HWPX | 2,672.2ms | 2,657.1ms | 0.57% 감소 |
| 미주 사이 20 HWP | 2,783.4ms | 2,801.3ms | 0.64% 증가 |
| 11월 실전 HWP | 2,111.2ms | 1,962.1ms | 7.06% 감소 |

Native CLI의 열기 중앙값은 네 문서에서 3.89~15.60% 줄었다. 10월 교육·11월 실전의 미주 편집본을 HWP와 HWPX로 각각 두 차례 저장하고 열었다. 네 조합의 편집 내용과 단계별 페이지 렌더 트리 해시가 두 빌드에서 일치했다. [Chrome 실측](../assets/pr10219/final/timing-chrome.json) · [Native 실측](../assets/pr10219/final/timing-summary.tsv) · [반복 저장](../assets/pr10219/final/roundtrip-chrome.json)

## Merge 후 contributor PR comment 계획

[Visual Sweep 게시 기준](https://github.com/edwardkim/rhwp/blob/devel/mydocs/manual/verification/visual_sweep_guide.md#github-merge-comment)에 따라 후보 수는 문서별로 양쪽에서 동일한 실루엣 raw 90% 미만 쪽수로 표시한다. 대표 쪽의 픽셀은 `pixel_match_percent`, 내용은 `visual_accuracy_proxy_percent`이다. 한컴 Print 대비 RGB 최대 채널 차이가 32를 넘는 픽셀로 각각 전체와 잉크 영역의 자동 일치율을 계산했다. [대표 쪽 보조값과 PNG 해시](../assets/pr10219/final/comment-metrics.tsv)

| 문서·대표 쪽 | raw 90% 미만 쪽 / 전쪽 | Native 픽셀 / 내용 | Chrome WASM 픽셀 / 내용 |
| --- | ---: | ---: | ---: |
| 10월 교육 HWPX 17쪽 | 0 / 18 | 94.90575% / 52.06190% | 95.41178% / 56.62578% |
| 9월 교육 HWPX 20쪽 | 7 / 23 | 91.68384% / 18.30402% | 91.59337% / 18.81450% |
| 9월 미주 간격 HWP 21쪽 | 0 / 24 | 95.17987% / 36.10351% | 95.49765% / 40.59186% |
| 11월 실전 HWP 18쪽 | 0 / 21 | 95.31513% / 45.30515% | 95.65693% / 49.94761% |

보조값은 직접 판독과 함께 해석했다. 10월 교육 17쪽과 11월 실전 18쪽에서는 두 단의 미주·수식 순서와 하단 배치가 유지됐다. 9월 교육 20쪽에서는 오른쪽 단의 26번과 27번이 한컴보다 위에 있고, 미주 간격 문서 21쪽에서는 25번과 26번 사이의 배치에 미세한 차이가 보인다. 두 쪽 모두 변경 전후의 출력은 동일했다. 위 표와 동일한 4쪽을 원 PR에 첨부한다.

- [10월 교육 17쪽](../assets/pr10219/oct-note-page17-review.png)
- [9월 교육 20쪽](../assets/pr10219/sep-note-page20-review.png)
- [9월 미주 간격 21쪽](../assets/pr10219/sep-gap-page21-review.png)
- [11월 실전 18쪽](../assets/pr10219/nov-note-page18-review.png)

지정 리뷰어 `edwardkim`이 원 커밋과 증거 보정 사유, 수용 PR과 병합 SHA, Chrome 실측 및 한정 수용 범위를 원 PR에 Comment 리뷰로 안내한다. 그림은 `https://raw.githubusercontent.com/edwardkim/rhwp/1b16e99597a367a9e31a62b59a90272cd7eebce0/mydocs/pr/assets/pr10219/<파일명>`의 HTTP 200과 PNG 형식 및 원본 해시를 확인했다. 운영 기록 반영 뒤 UTF-8 파일을 `--body-file`로 게시하고 API에서 본문·검토 SHA·리뷰 요청을 재조회한 뒤 화면에서 그림을 확인한다.

현재 미주 단 하단 재생은 기본 활성화를 유지한다. 배치가 읽는 범위를 확장할 때는 문단 판이 달라지는 입력과 전체 재생 대조를 우선 검토한다. 잉크 범위 재생과 배치 상태 복사 비용은 [#10177](https://github.com/edwardkim/rhwp/issues/10177)에서 별도로 추적한다.
