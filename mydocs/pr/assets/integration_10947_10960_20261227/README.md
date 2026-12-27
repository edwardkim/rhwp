# 2026-12-27 통합 검증 #10947 · #10950 · #10951 · #10954 · #10959 · #10960 · #10967

[조판 및 CanvasKit 원인 분석](analysis.md) · [#10981 병합 후 추가 대조](overlap.md) · [#10950 반복 저장 검증](replace-reopen.json)

## 한글 인쇄본과 쪽수

저장소의 원본과 한글 2020 11.0.0.9172, Hancom PDF 1.3.0.550으로 인쇄한 PDF의 해시·쪽수를 [쪽수 대조 자료](../../../../tests/fixtures/oracle_page_count_verified_references.json)에 고정했다. 모두 제출된 인쇄본을 검증해 사용했다. 쪽수는 PDF 순번이며 문서 하단에 인쇄된 쪽 번호와 다를 수 있다.

| 입력 | 인쇄 쪽수 |
|---|---:|
| docs871/marine-gifted-report.hwp |209|
| docs897/self-evaluation-index.hwp |103|
| issue10924/hidden-blank-lines-page-end.hwp |3|
| issue10945/negative-offset-captioned-table-stack.hwp |2|
| issue10926/recruitment_plan_review.hwpx |9|
| issue10926/justified_tab_edges.hwpx |1|
| issue10926/justified_tab_words.hwpx |1|
| issue10956/restart-counts-preceding-lines.hwp |6|

#10967의 [보조 검증 3종 67쪽](additional.md)까지 합치면 11종 401쪽이다. 6쪽 견본은 기준판에서 7쪽으로 갈라졌고 보정 후에는 인쇄본과 같은 6쪽이다.

빈 줄 감추기 견본은 쪽 단위 인쇄 대응을 [Native](hidden-blank-lines-page-end-native.tsv)와 [fresh WASM](hidden-blank-lines-page-end-wasm.tsv)으로 확인했다.

## 전쪽 대조

[개별 쪽수와 해시](pages.tsv) · [시각 판정과 입력 해시](evidence.json) · [보호문서 5,264행](protected.tsv) · [보호 검증 입력](protected.json) · [로컬 회귀 검사](local.md)

통합 후보 `de57376f03`에서 8종 334쪽씩 Native와 fresh WASM으로 비교했다. 각각 최저 98.24%, 98.45%다. 96 DPI, print, 2px 이웃, 색상 경계 보정 전 실루엣을 소수 둘째 자리로 표시했다. 도구의 90% 검사를 통과한 뒤 쪽마다 98% 하한을 따로 검사했다. 전쪽 TSV용 실행은 `--silhouette-only`다. 이때 판정이 기록되지 않은 경우에도 생성한 지표에 같은 `pr_review_gate` 함수를 적용했다. 26개 대표 쪽의 경로별 원본 PNG와 PDF PNG를 재사용해 review와 overlay를 만들었고 각 수치를 전쪽 TSV와 다시 대조했다.

- `author`는 PR 첨부 수치, `source_local`은 같은 Mac에서 다시 빌드한 원 PR, `devel`은 `459b81bd16`, `picked`는 체리픽 직후, `final`은 조판 보정 후다. #10967의 `picked`는 메인터너 보정 전 원 PR을 독립 빌드한 값이다. #10954와 #10967의 기준판은 여분의 쪽이 생겨 PDF와 대응하는 쪽만 비교했다. 후보에서 쪽수 차이는 없다.
- 작성자와 다른 환경에서 제출표보다 낮은 쪽이 해양 보고서 120/100쪽, 자체 평가 지표 34/43쪽, 감춘 빈 줄 1/0쪽, 저장 줄 되감김 2/1쪽 있었다(Native/WASM 순). 이를 회귀 여부와 구분하려고 각 원 PR을 같은 입력·인쇄본·글꼴과 도구로 다시 실행했다. 같은 환경의 원 PR 대비 하락한 쪽은 없다. #10959 세 문서는 제출표 대비 하락이 없어 별도 원 PR 빌드를 생략했다.
- 해양 보고서 60쪽은 91.88→99.93%, 91.97→99.95%, 자체 평가 지표 103쪽은 96.59→99.97%, 96.46→99.92%다. [이유와 보정 범위](analysis.md)를 기록했다. 원문 비공개 자료는 수용 판정 입력에서 제외했다.
- 인쇄본에는 `scripts/visual_sweep.py --compat 2022 --dpi 96 --embed-fonts=full --page-workers 4`를 적용했다. Native는 문서별 검증 글꼴 경로, WASM은 같은 경로와 새로 빌드한 `--wasm-pkg`를 썼다. 두 보고서의 WASM에는 [해양](10947-wasm-fonts.json)·[자체 평가](10960-wasm-fonts.json) 설정과 Noto Sans KR Regular, Noto Serif KR Regular·Bold를 추가했다.
- 보호문서 24종 2,632쪽씩 두 경로에서 공식 표시값이 모두 같았다. 보호 하한을 변경하지 않았다. 한도 변경은 CanvasKit 문서 검사에만 적용한다. [변경 전후 fresh WASM 비교](budget.json)에서 7종 328쪽의 인쇄 PNG와 TSV 해시가 모두 같았다. 이후 #10967을 더한 통합 후보에서 보호문서 24종을 다시 검사했다.

## Studio에서 확인한 실제 렌더러

[기준판·후보의 요청과 실제 선택, 쪽별 화면 해시](studio/sessions.json)

Chrome에서 CanvasKit 기본 모드를 직접 지정했다. 로컬 글꼴 차단 시 최초 기준판(`184c850965`)과 한도 변경 전 후보 모두 3종이 CanvasKit을 썼다. 3종은 글꼴 준비, 1종은 문서 검사 한도에서 중단됐다. 글꼴 접근을 허용한 뒤 한도 변경 전 6종, 한도만 변경한 직후 7종이 CanvasKit을 선택했다. 이때 빠지는 그림을 확인해 직접 재생할 수 없는 경우의 문서 준비 처리를 추가했다. 최종적으로 #10967을 포함한 8종 가운데 6종이 CanvasKit, 아래 2종이 Canvas2D다. 두 문서의 아래 4개 화면은 Canvas2D 지정 세션과 각각 PNG 해시가 같다.

| 문서·쪽 | 직접 재생할 수 없는 내용 | 한도만 변경 | 누락 방지 후 |
|---|---|---|---|
| 해양 26 | WMF 변환 도식 | [전](studio/before-26.png) | [후](studio/after-26.png) |
| 해양 56 | 하단 차트 | [전](studio/before-56.png) | [후](studio/after-56.png) |
| 해양 77 | 차트 2개 | [전](studio/before-77.png) | [후](studio/after-77.png) |
| 자체 평가 30 | 칸 안 차트 | [전](studio/before-30.png) | [후](studio/after-30.png) |

한도는 전체 작업과 쪽수 중 먼저 도달한 경계에서 적용된다. 해양 209쪽의 사전 검사는 139쪽·200,000 작업에서 중단되던 상태에서 [209쪽·299,634 작업](seven-kit.json)으로 완료됐다. 기본 모드의 자동 선택 적합성과 명시적 CanvasKit 요청 결과는 별개다. Node에서 같은 문서를 열어 사전 검사만 4회 측정한 시간은 변경 전 1,194/473/459/494ms, 변경 후 1,409/1,033/679/675ms였다. 다른 검증을 병행한 참고값이다. 검사량이 늘어난 큰 문서의 첫 화면은 더 늦어질 수 있다. 화면에 2,000쪽을 한꺼번에 그리지는 않는다.
