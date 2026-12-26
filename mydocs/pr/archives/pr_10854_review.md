# PR #10854 통합 검토 — 표 조판·인쇄, 클립보드 저장, 그림 순서와 PDF 문자 보존

## 최종 판정

**메인터너 보정 후 승인** [통합 PR #10854](https://github.com/edwardkim/rhwp/pull/10854)의 최종 코드 `98c2bbd5265079526bf6f8769fd5e1ef85eec23a`, 자료를 포함한 CI head `7587bae7bc389e5a941e23dc2de5b689b0d8edc1`를 확인했다. 병합 전 후행 문서 커밋의 검사와 원 PR head를 다시 확인한다.

## 원 PR과 추가 보정

- [#10802](pr_10802_review.md)는 승인했다. 메모 모양 선언과 실제 레코드 수를 맞췄다. 한컴 2020 인쇄본 6쪽에서 16구간의 시작과 끝을 확인했다.
- [#10807](pr_10807_review.md)은 승인했다. 본문 그림과 도형의 순서, 되돌리기, HWP·HWPX 재열기를 확인했다. 문단·단 기준 그림끼리의 화면 순서는 #10797에서 다룬다.
- #10803·#10804는 작성자가 #10805와 겹치는 범위를 확인하고 닫았다. 체리픽에서 제외했다. [#10790 보정](../assets/oldest-batch36-20261225/README.md)은 기존 기준판에서 재현한 저장 줄 누락만 고쳤다. HWPX 재열기 뒤 시작 위치 0·24·72가 남았고 기존 배치는 유지됐다.

- [#10812](pr_10812_review.md)는 승인했다. 셀을 나눈 뒤 새 셀의 테두리가 원래 셀의 어느 변을 따르는지 HWP·HWPX로 저장해 다시 확인했다.
- [#10817](pr_10817_review.md)은 메인터너 보정 후 승인했다. 인라인 표와 캡션, 아동정책 19·30쪽 그림의 흰 사각형을 보정했다. 이전 Native에서 누락된 세 영역을 [Native](../assets/oldest-batch36-20261225/10817/crop-coverage-native.json)와 [fresh WASM](../assets/oldest-batch36-20261225/10817/crop-coverage-wasm.json)에서 각각 대조해 남은 누락이 0픽셀임을 확인했다.
- [#10818](pr_10818_review.md)은 승인했다. 호환 PDF의 낱말 사이 공백과 화면 출력을 대조했다.
- [#10827](pr_10827_review.md)은 메인터너 보정 후 승인했다. 미편집 표의 저장 높이와 반복 재열기, 워드 호환 문단의 가운데 맞춤을 확인했다.
- [#10829](pr_10829_review.md)는 승인했다. 줄·칸을 넣는 방향과 병합 셀의 모양을 대조했다.

화학제품 보고서는 한컴 2020 103쪽을 기준으로 Native 최저 99.40%, fresh WASM 최저 98.61%였다. [인쇄본별 대조](../assets/oldest-batch36-20261225/10817/print-generations.json)에서 F13 글꼴 참조가 손상된 한컴 2024는 95쪽만 확인했다.

## 통합 검증

`7587bae7bc389e5a941e23dc2de5b689b0d8edc1`의 검사 결과는 성공 35개, 생략 7개, 중립 0개다. [Cancel stale PR runs](https://github.com/edwardkim/rhwp/actions/runs/51819891707) · [Print receipt index](https://github.com/edwardkim/rhwp/actions/runs/51819891652) · [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/51819891772) · [Proptest roundtrip](https://github.com/edwardkim/rhwp/actions/runs/51819891613) · [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/51819891590) · [CI](https://github.com/edwardkim/rhwp/actions/runs/51819891831) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/51819891826)

자동화의 별도 실행에서 [CI Impact Policy Controller](https://github.com/edwardkim/rhwp/actions/runs/51819889617) startup_failure, [Cancel stale PR runs](https://github.com/edwardkim/rhwp/actions/runs/51819888366) startup_failure 상태를 확인했다. 최종 head의 필수 검사 및 동일 head의 성공한 실행을 대조했다.

[첫 브라우저 검사](https://github.com/edwardkim/rhwp/actions/runs/51805450739/job/160158317773)에서 편람 140쪽의 그림 4개가 12개 명령으로 분리됐다. 바탕쪽 JPEG를 한 장으로 유지한 뒤 기존 그림 4개 검사와 로그인 영역 양방향 미일치 0픽셀을 확인했다. 본문 JPEG의 3·9개 분할도 유지했다. [최종 재검증](../assets/oldest-batch36-20261225/master-validation.json)에서 Native와 fresh WASM 각각 444쪽의 출력과 기준 래스터가 이전 증적과 일치했다.

[초기 실행 기록](../assets/oldest-batch36-20261225/local-validation.json) · [입력과 공급 해시](../assets/oldest-batch36-20261225/inputs.json) · [커밋 대응](../assets/oldest-batch36-20261225/cherry-pick.json) · [빌드](../assets/oldest-batch36-20261225/builds.json)

- 집중 회귀 236건, 전체 회귀 16,127건, Native Skia 라이브러리 3,855건, 모듈 21개 220건이 통과했다. 전체 회귀 43건과 라이브러리 11건은 제외됐다.
- #10855를 반영한 `af2b32b48c1c597a985a5c6146e204f218627fcf`의 전체 회귀 16,127건, Studio 3,081건 전부와 Vite 빌드를 확인했다. HwpCtrl은 36건을 통과했다. 브라우저 검사에서 붙여넣기, 메모, 되돌리기와 도형 위치를 확인했다.
- [보호문서 5,264쪽](../assets/oldest-batch36-20261225/protected-bands.tsv) 최저는 Native 98.81%, WASM 98.82%였다. 정본 미달은 없었고 상승은 Native 0쪽, WASM 0쪽이었다. [공통 문서 4종](../assets/oldest-batch36-20261225/common/contributor-gate.json)도 통과했다. [도형 1쪽](../assets/oldest-batch36-20261225/10790/representatives.json)은 두 경로 모두 100.00%로 기준과 후보의 PNG·렌더 트리가 일치했다.

## 후속 처리

#10801·#10796·#10798·#10814·#10799의 종료 여부와 직접 검증 결과를 확인하고 원 PR의 리뷰 요청을 정리한다. #10790은 이미 종료됐으며 저장 정보 보정의 근거만 남긴다. 최신 `devel`과 병합 시 기존 오늘할일을 보존한다.
