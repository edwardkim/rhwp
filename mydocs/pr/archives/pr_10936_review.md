# PR #10936 셀프 리뷰 — 인쇄 창과 PDF에서 수식 기호 보존

## 최종 판정

**승인**. 2026-12-27에 `edwardkim`이 [PR #10936](https://github.com/edwardkim/rhwp/pull/10936)의 코드와 출력 결과를 검토했다. 남은 병합 조건은 검토 기록만 추가한 최종 커밋의 필수 검사와 최신 `devel`에 대한 병합 확인이다.

[이슈 #7688](https://github.com/edwardkim/rhwp/issues/7688)의 범위는 현재 Studio 화면과 내보내기 경로의 정합성 조사 및 확인된 누락의 보완이다. [선행 검증](pr_9812_review.md)과 [글상자 검토](pr_9814_review.md) 이후 독립 인쇄 창에서 재현한 문제를 다뤘다. 상위 [#536](https://github.com/edwardkim/rhwp/issues/536)의 다중 렌더러 전체 계획은 별도로 관리한다.

## 검토 범위와 재현

- 기준 `69efa5927189d0601b3902212e0664fe220eaad8`에는 #10912·#10913이 포함됐다. 실제 빌드 소스는 `8952315c6e8e01ab9a49f328b46cde1c2806db32`, 검증 자료를 추가한 제출본은 `afca5cf362396efe62fc921759db45341e097de7`이다. 두 커밋의 제품 코드와 테스트는 같다.
- [수식 원본](../../../samples/eq-01.hwp)을 열고 수식 글꼴을 호스트에서만 공급했다. 편집기에서 보이던 기호가 독립 인쇄 창에서 네모가 됐다. 같은 창에 글꼴을 추가하면 복원됐다. 글꼴을 공급하지 않은 대조에서도 정상으로 보였다.
- 독립 SVG는 문서에 넣을 수 있는 수식 글꼴의 문자표를 확인한다. 대소문자만 다른 이름에 대해 본문과 수식이 문서 순서상 같은 글꼴을 선택한다. 미지원 기호는 원문이나 기존 윤곽을 사용한다. 로컬 수식 글꼴 파일은 내보내지 않는다.
- Canvas2D의 전체·부분 인쇄는 휴대용 메트릭으로 전환한 뒤 실제 그리기 동안에만 준비된 수식 글꼴을 연결한다. 문서 교체와 로드 실패, 그리기 예외 시 화면 상태 복원을 확인했다. 기존 줄 구성·기준선·쪽 소속과 파일 직렬화는 유지한다.
- [구현별 근거와 재현 명령](../../report/task_m100_7688_report.md)에서 초기 조사, 이전 PR 검증, 이번에 재실행한 항목을 구분했다. 입력·PDF와 글꼴은 [제출 검증 자료](../assets/issue_7688_equation_print/README.md)에 기록했다.

## 출력 판독

[수정 전후 그림](../../report/assets/issue7688-equation-print/comparison.png)에서 분수, 괄호와 연산자의 관계를 확인했다. Chrome 미리보기·PDF의 1쪽 실루엣이 98.90%에서 99.86%로, Canvas2D 인쇄가 99.10%에서 99.93%로 개선됐다. PDF 추출에서 전용 문자가 12개에서 0개가 됐고 글꼴 공급·미공급 결과 747자가 일치했다. Studio 42쌍 중 41쌍의 PNG가 같았다. 수식 글꼴을 공급한 Canvas2D 인쇄 1쌍에서만 2,676픽셀이 달라졌다.

[한컴 2020 인쇄](../../../samples/issue7688/reference/equation-inline-2020.pdf)와 비교한 직접 출력 1쪽을 96 DPI에서 추가로 측정했다. 전체 쪽의 RGB 채널 차이 임계값은 32다. [Visual Sweep 기준](../../manual/verification/visual_sweep_guide.md#github-merge-comment)에 따라 잉크 영역의 차이와 위치를 함께 판독했다.

| 경로 | 자동 검토 후보 | pixel_match_percent | visual_accuracy_proxy_percent | 2px 실루엣 |
| --- | ---: | ---: | ---: | ---: |
| [Native 비교](../assets/issue_7688_equation_print/eq-01-p001-native-review.png) · [겹침](../assets/issue_7688_equation_print/eq-01-p001-native-overlay.png) | 0/1쪽 | 95.87% | 29.48% | 100.00% |
| [WASM 비교](../assets/issue_7688_equation_print/eq-01-p001-wasm-review.png) · [겹침](../assets/issue_7688_equation_print/eq-01-p001-wasm-overlay.png) | 0/1쪽 | 96.44% | 36.63% | 100.00% |

자동 지표는 획 굵기와 색에도 반응한다. 실루엣 100.00%는 두 자리 표시값이다. 직접 출력의 원본 PNG와 참조 PNG는 앞선 실루엣 실행 때의 입력과 일치했다. 독립 인쇄 창의 글꼴 누락은 별도로 창의 SVG·PDF와 화면을 대조해 판정했다.

- [작은따옴표 대조본](../../report/assets/issue7688-equation-print/quotes.png) 3쪽의 독립 SVG는 빠졌던 작은따옴표가 복원된 뒤 획 모양 차이로 99.21%에서 98.91%가 됐다. 미분 기호와 구분되며 Native Skia 직접 출력은 유지됐다.
- 탭과 수식의 렌더러 간 잉크량 진단은 이전과 같이 24쌍 중 8쌍이 0.20%를 넘는다. 탭 뒤 글자 위치와 수식 기호 표시를 직접 확인했다. 표 1쪽의 CanvasKit 인쇄는 기본 공급에서 96.76%, 요청한 한컴 윤고딕 230을 추가했을 때 98.37%였다. 실제 프린터 및 모든 GPU·운영체제 조합은 검증하지 않았다.
- 직접 출력 12종은 Native와 브라우저 WASM 각 479쪽의 점수·PNG가 기준과 같고 최저 98.72%였다. 보호 문서 24종은 각 2,632쪽, 총 5,264행에서 점수·PNG 차이와 누락이 없었다.
- [공식 판정](../assets/issue_7688_equation_print/numeric-review.json)은 `re_review_required`다. 메인테이너는 기준과 점수·PNG가 같은 기존 미달 616행(Native 419, WASM 197)에 한해 이번 이슈에서 수용했다. 최저는 [시행령 13쪽](../assets/issue_7688_equation_print/decree-p013-native-compare.png)의 Native 97.27%다. 농업직업교육 보고서에만 두 빌드 모두 `MunhwaGothicStd-Regular.otf`를 공급했고 각 경로 609쪽이 일치했다. 정본과 허용치는 변경하지 않았다.

## 로컬 및 원격 검사

로컬에서 Rust 회귀 16,271건(기본 제외 43건), Native Skia 4,262건(무시 11건), 별도 집중 27건을 통과했다. Studio 자동 저장 한 건이 처음 실패해 변경 없이 해당 파일을 다섯 번 재실행하고 전체 3,086건을 두 차례 통과했다. 브라우저 검사 9종, 웹폰트 검사, 서식·Clippy, workspace·Studio 배포 빌드도 통과했다.

제출 커밋에서 [전체 CI](https://github.com/edwardkim/rhwp/actions/runs/52043889499), [인쇄본 등록](https://github.com/edwardkim/rhwp/actions/runs/52043889253), [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/52043889255), [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/52043889347), [Adapter](https://github.com/edwardkim/rhwp/actions/runs/52043889419), [Proptest](https://github.com/edwardkim/rhwp/actions/runs/52043889400)가 성공했다. 검사 33건이 성공했고 7건은 조건에 따라 생략됐다. 변경 코드의 CodeQL 신규 경고는 없다.

[초기 정책 실행](https://github.com/edwardkim/rhwp/actions/runs/52043889013)은 작업 생성 전에 중단됐다. 검사 종료 후 [자동 감사](https://github.com/edwardkim/rhwp/actions/runs/52048289499)가 완료됐고 같은 코드 제출본의 `CI Impact Policy`가 전체 검사 모드에서 성공했다. 병합 뒤 이슈의 완료 항목과 근거를 갱신한다.
