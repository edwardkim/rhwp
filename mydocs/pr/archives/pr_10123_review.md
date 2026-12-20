# PR #10123 재검토

## 최종 판정

**승인.** Native와 최적화 브라우저 WASM에서 기존 리뷰가 지적한 같은 줄 그림 배치의 보완을 확인했다. 보호 문서 전쪽 대조에서 새 하락·누락은 0건이다. 작업지시자가 이번 네 PR의 기존 보호값 차이와 원 커밋 병합·후속 처리를 승인했다. [메인테이너 보완 요청](https://github.com/edwardkim/rhwp/pull/10123#issuecomment-7549723234) · [기여자 응답](https://github.com/edwardkim/rhwp/pull/10123#issuecomment-7573554627)

## 확인 결과

- 작성자 planet6897, 리뷰어 `edwardkim`, 원 head `b62591fa7208044fb0cfb895844f549fe061fbcf`. 최신 devel `eff4f9b5ee5b58f423649dd866a2682d7ddcf11f`와 병합 충돌 0건. 이 head는 #10128의 선행 커밋이다. [필수 CI](https://github.com/edwardkim/rhwp/actions/runs/48461935678)
- `for_each_tac_object_stack_slot`의 줄별 배치를 세로 정렬 높이와 칸의 실제 그림 배치가 사용한다. 저장 줄이 없는 TAC 그림 전용 문단에서 같은 줄 그림의 높이는 한 번 계상한다.
- 원본과 가운데·아래 정렬의 한 장, 같은 줄 두 장, 다른 줄 두 장을 HWP·HWPX로 검사했다. 입력과 기준 PDF 13쌍의 바이트를 원 head 및 병합 검증 트리와 대조했다.
- 병합 검증 커밋 `2ca0f83cd3189fddc3721911607088e084e0f22e`의 Native에서 원본 1쪽은 86.99% → 99.66%, 대조군 12쪽 최저는 99.64%였다. 96 DPI와 한컴 2020 Print로 측정했다.
- 같은 후보의 최적화 브라우저 WASM에서 원본은 86.82% → 99.66%, 대조군 12쪽 최저는 99.64%였다. HWP와 HWPX 양쪽에서 가운데·아래 정렬과 같은 줄·다른 줄의 그림 소속을 확인했다.
- 원 head CI에서 기본 회귀 Archive A–E와 Native Skia 광범위 회귀가 모두 성공했다. 집중 검사 2건에서 같은 줄의 그림 높이를 한 번만 세고 다른 줄의 그림을 순서대로 배치하는 관계를 확인했다.

## 보호 문서 대조

2026-12-11 KST에 현재 devel `eff4f9b5ee5b58f423649dd866a2682d7ddcf11f`과 네 PR의 병합 검증 후보 `2ca0f83cd3189fddc3721911607088e084e0f22e`를 각각 Native Skia로 빌드하고 표준 WASM 최적화를 거쳤다. 공식 입력, 한컴 Print, DPI 및 문서별로 동일한 글꼴과 공급 순서를 사용했다. [정본 TSV](https://github.com/edwardkim/rhwp/blob/eff4f9b5ee5b58f423649dd866a2682d7ddcf11f/mydocs/pr/assets/visual-protected-baseline/final.tsv)의 SHA-256은 `db73d2a0ef0535ee68cb169d99314687166c2edd04c715edd75646d30c377eca`다.

- 보호 24종, Native·WASM 각 2,632쪽에서 최신 devel과 점수가 전부 일치했다. 새 하락·누락 0건이다.
- 정본 하한 미달은 Native 446행·WASM 230행으로 양쪽 버전의 점수가 전부 같았다. 610행은 PNG까지 일치했다. 나머지 66행(Native 37·WASM 29)의 변경 픽셀은 농업직업교육 보고서의 작은따옴표를 포함한 글자 영역에만 있었고 렌더 트리가 같았다.
- 나머지 출력 차이도 확대 검사했다. Native와 WASM 각각 110쪽 중 109쪽에서 작은따옴표를 포함한 글자 영역만 변경됐다. 편람 HWP 47쪽에서 일부 셀과 괘선의 세로 위치가 표시 좌표 기준 0.1px 달라졌고 두 버전 모두 100.00%였다.
- 농업직업교육 보고서에는 공급 기준의 `MG.TTF`(`7a91c5c5…`)를 확보할 수 없어 같은 로컬 `MunhwaGothicStd-Regular.otf`(`2a21cc8f…`)를 두 버전에 공급했다. 27쪽은 Native 92.67%·WASM 92.55%로 점수가 같았다. 작업지시자가 이 글꼴 조건을 포함한 이번 검토의 기존 하한 미달 676행을 한정 수용했다.
- 비교 환경에 빠졌던 #10198의 Native 글꼴 매핑과 축소 체크아웃의 기존 검증 자료를 복원한 뒤 검증을 완료했다. 공개 글꼴만 노출한 Native 집중 검사 11건, 변경 Markdown 링크 검사, Rust 포맷 검사와 Git diff 검사가 통과했다.

쪽별 점수와 PNG 해시, 그림의 차이 범위를 [검증 근거](../assets/planet6897-20261211/README.md)에 남겼다.

## 병합 및 후속 처리

- 원 PR [10123](https://github.com/edwardkim/rhwp/pull/10123)의 승인 리뷰는 원 커밋 `b62591fa7208044fb0cfb895844f549fe061fbcf`에 제출했다. 병합 직전 `devel`은 `eff4f9b5ee5b58f423649dd866a2682d7ddcf11f`였다.
- 일반 병합 결과는 [`d8e8b69d7d`](https://github.com/edwardkim/rhwp/commit/d8e8b69d7de8f5fc1f383eab0f85c38995a6f38d)이며 로컬에서 시뮬레이션한 트리 `e94308827e56f086e1b02e0bd5de7c74f9237808`와 일치했다. [네 PR의 검증 근거](../assets/planet6897-20261211/README.md)
- 연결 이슈 [#10114](https://github.com/edwardkim/rhwp/issues/10114)는 병합 후 GitHub에서 완료로 닫힌 상태를 확인했다.

## Merge 후 contributor PR comment 계획

저장된 줄 정보가 없는 표 셀에서 그림을 줄마다 배치하고, 그 높이를 세로 정렬에 반영하는 동작을 확인했습니다. 구미시 조례 서식 원본은 Native·WASM 모두 99.66%였고, HWP·HWPX 대조군 12쪽의 최저 일치율은 두 경로 모두 99.64%였습니다. 원 PR에는 병합 SHA와 정확한 head의 필수 CI, 집중 검사 2건의 결과를 적는다. 제출 비교 그림은 이 원 PR의 병합 커밋에서 review 및 overlay를 함께 연결한다. 연결 이슈에는 해결 근거와 같은 비교 자료를 게시한다.
