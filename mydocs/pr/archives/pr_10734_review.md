# PR #10734 리뷰 — 결재문서의 표 배치와 단 정의 뒤의 줄 높이

## 최종 판정

**메인터너 보정 후 수용 가능 — #10680·#10681·#10686 해결 범위의 로컬 검증 완료.** 통합 PR #10743의 code head `02eab59a8f98473f41c8864f0e1dc3e1d1b778de` CI가 통과했다. trailing head 검사 및 병합 조건을 확인한다.

## 접수 및 검토

- [원 PR #10734](https://github.com/edwardkim/rhwp/pull/10734), planet6897, 원 head `c86c48c655b7b2b0272887d4a85394b851166e9e`. 리뷰어 jangster77를 지정하고 원 커밋 4건을 순서대로 누적 적용했다.
- 최신 devel `d1cbb40cfc652b34deb89cde3187071c1d322b73`, 원 PR 적용 `ed61c502335672571bce2fab5b25fe995e518fd0`, 메인터너 보정 `b9f6c125e0727fd5d7926438187f2825897fa513`.
- 원 PR head의 CI는 성공 31개, skip 8개, neutral 1개이다(상태 문맥 CI Impact Policy 성공 포함).
- #10680은 가로로 분리된 공동 앵커 자리차지 표의 쪽 나눔 높이, 글자보다 낮은 글자취급 표 줄 및 뒤 문단의 저장 축을 보존한다. 해당 글머리 기호 U+2981의 실제 공급 글꼴 폭을 측정한다. 양수·역순 표 위치, 편집 중 저장 축 비적용 및 다른 제어와의 반례를 검토했다.
- #10681은 표 칸 첫머리의 단 정의가 독립 글줄 높이를 만들지 않게 한다. 단 정의를 제거한 동일 흐름과 책갈피 반례는 기존 회귀 경계에서 검증한다.

## 메인터너 보정 (#10686)

원 PR에서 확인한 4쪽 이중선 약 82px 끊김은 동일 획을 나눠 그릴 때 위쪽 병합 셀의 가상 열과 아래쪽 셀의 실제 열 좌표가 섞이는 문제였다. 위쪽 병합 셀의 원래 획 전체가 같은 선으로 남고 일부 구간의 소유 행만 달라지는 경우에 연속 좌표를 유지한다. 다른 획·색·겹침은 원래 우선순위를 유지한다. 기존 라이브러리의 추가 회귀는 x165.04~246.80 단절로 실패했고 새 후보에서 x56.69~720.25 두 획이 모두 연속했다. [개별 원인 분석](../../tech/investigations/issue10686/maintainer-review.md) 및 [좌표 증적](../assets/issues-oldest-batch28-20261224/10686/border-geometry.json).

## 독립 한컴 대조

공개 중립화 견본과 원 PR에 포함된 한컴 2020 Print PDF를 사용했다. Creator Hwp 2020 11.0.0.9172, Producer Hancom PDF 1.3.0.550, 96 DPI, compat 2022, raw 실루엣 2px 이웃이다. PDF의 사용 글리프 윤곽과 전진폭을 비교해 실제 설치된 프로그램을 공급했다. [글꼴 프로그램 비교](../assets/issues-oldest-batch28-20261224/10734/claim-font-receipts.json).

| 문서 | 공개 쪽수 | 원 PR Native 최저 | 후보 Native 최저 | 원 PR WASM 최저 | 후보 WASM 최저 |
| --- | ---: | ---: | ---: | ---: | ---: |
| approval-plan-flow | 6 | 98.04% | 98.05% | 98.09% | 98.04% |
| approval-column-def-table | 2 | 100.00% | 100.00% | 100.00% | 100.00% |

[6쪽 Native TSV](../assets/issues-oldest-batch28-20261224/10734/native/approval-plan-flow/silhouette.tsv) · [6쪽 WASM TSV](../assets/issues-oldest-batch28-20261224/10734/wasm/approval-plan-flow/silhouette.tsv) · [2쪽 Native TSV](../assets/issues-oldest-batch28-20261224/10734/native/approval-column-def-table/silhouette.tsv) · [2쪽 WASM TSV](../assets/issues-oldest-batch28-20261224/10734/wasm/approval-column-def-table/silhouette.tsv).

실제 원본 두 건도 확보해 독립 한컴 2020 MCP로 6쪽과 2쪽을 각각 새로 인쇄했다. 6쪽 원본 Native 최저 98.28%, WASM 최저 98.26%, 2쪽 원본 두 경로 100.00%이다. 원 작성자가 공개하지 않은 원본의 내용·이미지·파일은 공개 자료에 포함하지 않고 [쪽별 집계](../assets/issues-oldest-batch28-20261224/10734/private-originals-aggregate.json)를 기록한다.

![4쪽 Native 보정 후](../assets/issues-oldest-batch28-20261224/10734/native/approval-plan-flow/review/review_004.png)

![4쪽 WASM 보정 후](../assets/issues-oldest-batch28-20261224/10734/wasm/approval-plan-flow/review/review_004.png)

![2쪽 WASM 직접 비교](../assets/issues-oldest-batch28-20261224/10734/wasm/approval-plan-flow/review/review_002.png)

## 원 PR 대비 비교

실제 최신 devel의 Native 실행 파일 SHA-256은 `0965a7df9d85c6a1c21c979121d1980766bcb6d6d0b5602a12fd124daf4d8ac7`로 직전 #10735 검증에서 기록한 값과 동일하다. [#10735 표준 CI WASM](https://github.com/edwardkim/rhwp/actions/runs/51433958809)의 실제 병합 소스 `1b6c218214170caeb396edbcc244c0f7ac21b50b`와 최신 devel 사이의 변경은 개별 검토·오늘할일 문서뿐임을 확인했고, 산출물의 모든 파일 해시를 검증했다.

| 문서 | devel Native 최저 | 후보 Native 최저 | devel WASM 최저 | 후보 WASM 최저 |
| --- | ---: | ---: | ---: | ---: |
| approval-plan-flow | 25.37% | 98.05% | 25.45% | 98.04% |
| approval-column-def-table | 76.92% | 100.00% | 76.02% | 100.00% |

원 PR 제출 WASM 1·2·3·5·6쪽의 표시값과 이 Mac에서의 측정 차이를 확인했다. 원 PR의 실제 최종 소스 `c86c48c655b7b2b0272887d4a85394b851166e9e`에서 새 release no-opt WASM을 빌드했다(SHA-256 `8991e6515518766fa38985eddfee9dd255a6ea3c45564990ff31d28e17116734`). 같은 Mac·동일 글꼴 파일·독립 Print·출력 방법으로 비교하면 두 문서 전 8쪽 중 7쪽의 PNG 및 render tree SHA-256이 후보와 각각 완전히 일치한다. 이중선 보정 대상 4쪽만 99.69% → 99.93%로 상승한다. 실제 비공개 원본도 같은 환경에서 8쪽 중 7쪽 PNG가 일치하고 보정 4쪽은 99.71% → 99.93%로 상승했다. 현재 Mac에서 원 PR head의 해당 쪽 출력이 통합 후보에 동일하게 보존되었으며, 시각 점수 차이는 두 검증 환경에서 발생했다.

[원 PR 제출값·정확한 devel·원 PR head·후보 전체 쪽별 실측과 해시](../assets/issues-oldest-batch28-20261224/10734/all-page-comparison.json) · [devel CI WASM 출처](../assets/issues-oldest-batch28-20261224/10734/devel-ci-wasm-identity.json).

![원 PR 실제 head WASM 4쪽](../assets/issues-oldest-batch28-20261224/10686/before-wasm-review-004.png)

## 최종 로컬 검증

- 최소 글꼴 격리 Mac nextest 15,949건 통과(43 skip). 추가 테스트 서식 수정과 suite 재생성 뒤 실제 집중 회귀 5건 통과. cargo fmt, Native/WASM Clippy, workspace build/all-targets Clippy, suite/tier 검사 통과.
- Ubuntu 최소 글꼴 격리 CI 동등 Native Skia 라이브러리 및 21 모듈 279건 통과. Mac 최소 글꼴 preflight 1건 통과.
- 보호문서 24종 Native/fresh WASM 5,264쪽 전부 통과, 하락·누락 0쪽. 농업직업교육 보고서 28쪽 두 backend 99.96% → 100.00% 상향. Visual Sweep Python 테스트 292건 통과. [전쪽 검증](../assets/issues-oldest-batch28-20261224/protected-validation.json) · [상향 영수증](../assets/visual-protected-baseline/updates/issues-oldest-batch28-20261224.json).
- [최종 로컬 검증](../assets/issues-oldest-batch28-20261224/local-validation.json).

원 PR 제출 TSV의 CRLF는 원본 파일 바이트를 유지한다. `git -c core.whitespace=cr-at-eol diff --check upstream/devel..HEAD`로 나머지 공백 오류를 확인한다.


Ubuntu에서 최신 devel 위에 원 PR을 체리픽한 보정 전 `ed61c502335672571bce2fab5b25fe995e518fd0`의 release no-opt WASM(SHA-256 `9ca9174e0c0b52c76f240110095150a4141b98219940b4e148c6434f40f5890a`)도 생성했다. 동일 Mac 조건의 공개·비공개 전쪽 결과는 원 PR 최종 head 재실행과 일치하며 최종 후보에서는 4쪽만 개선된다. [원 PR·최종 전쪽 대조](../assets/issues-oldest-batch28-20261224/10734/all-page-comparison.json).

## 통합 CI

[통합 #10743](https://github.com/edwardkim/rhwp/pull/10743)의 code head `02eab59a8f98473f41c8864f0e1dc3e1d1b778de` 관련 [CI](https://github.com/edwardkim/rhwp/actions/runs/51452548202) · [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/51452548146) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/51452548208) · [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/51452548253) · [Proptest](https://github.com/edwardkim/rhwp/actions/runs/51452548197) · [Print receipt](https://github.com/edwardkim/rhwp/actions/runs/51452548125) · [정책 판정](https://github.com/edwardkim/rhwp/actions/runs/51457566939) 검사 완료. 성공 34개, skip 7개, neutral 0개, 실패 0개. [정확한 head 결과](../assets/issues-oldest-batch28-20261224/code-ci.json).

## Merge 후 contributor PR comment 계획

- 원 PR의 실제 최종 head `c86c48c655b7b2b0272887d4a85394b851166e9e`, 최종 판정 **메인터너 보정 후 수용 가능**, 통합 #10743의 실제 병합 SHA를 확인하고 정식 Comment 리뷰를 게시한다.
- 원 기여가 고친 #10680·#10681의 표 배치와 단 정의 경계에 감사드리고, 원 PR에서 별도로 제보한 #10686 이중선 약 82px 단절의 보정 필요성 및 실제 회귀 실패/성공을 설명한다.
- 같은 Mac 환경의 원 PR head와 통합 후보에서 공개 8쪽 중 7쪽 PNG·render tree 해시가 일치하고 4쪽만 99.69% → 99.93%로 상승한 근거를 연결한다. 보호문서 5,264쪽 하락 0쪽과 실제 원본 두 건 전쪽 98% 이상, 전체 회귀 및 통합 CI 결과를 기록한다.
- 공개 견본 6쪽·2쪽의 각각 Native/fresh WASM 전쪽 TSV 및 각 쪽 review·overlay를 실제 병합 SHA의 raw URL로 제공한다. 4쪽 이중선 보정 전후와 2쪽 단 정의 경계의 대표 이미지도 표시한다. 비공개 원본은 집계만 연결한다. [공식 Visual Sweep 안내](../../manual/verification/visual_sweep_guide.md#github-merge-comment).
- raw 이미지 응답 형식과 SHA-256을 devel 파일과 대조하고 댓글 API에서 본문을 확인한 뒤 남은 리뷰 요청이 없는지 확인하여 원 PR을 종료한다.
