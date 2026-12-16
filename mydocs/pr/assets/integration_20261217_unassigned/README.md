# 2026-12-17 미배정 PR 통합 검증

검증한 기준은 `5f84083f1ebb7e243411576c63543c8a8c3460e6`, 후보의 제품 소스는
`a7c5e280b5ee2b39eddd06d05e5f277b3446a270`입니다. 원 PR 30건의 고정 head와 체리픽
내역은 개별 검토에 있습니다. Native 실행 파일과 fresh WASM 패키지는 로컬에서 해당 커밋으로
빌드했습니다.

- 최소 글꼴 환경에서 전체 회귀 15,391건과 집중 회귀 141건을 통과했습니다. 전체 회귀에서
  기능 조건으로 제외된 46건은 통과 수와 별개입니다.
- 보호 문서 24종의 Native와 fresh WASM 5,264쪽을 대조했습니다. [보호 문서 대조표](protected-validation.json)에
  공식값보다 낮은 쪽 0건, 로컬 기준보다 낮은 쪽 0건을 기록했습니다.
- Studio 단위 검사 2,979건을 통과했고 2건은 조건부 제외됐습니다. 같은 fresh WASM을 실제 Chrome에서
  로드해 화면 재생, IME, 1,000쪽 스크롤·확대, Shift+Tab과 HWP·HWPX 2회 저장을 확인했습니다.
  추가 #2214 검사에서는 기존 945.9px ±0.2 기대값에 대해 기준과 후보가 모두 938.2px로 실패했습니다.
  이 확인에는 동일한 기대값과 실행 경로를 적용했습니다.
- 조판 증적에는 원 PR이 공개한 TSV, 통합 후보의 전쪽 TSV와 대표 쪽 review·overlay를 함께 두었습니다.
  독립 한컴 Print, 96 DPI, raw 실루엣의 소수 둘째 자리 표시값을 사용했습니다.

CI의 Native Skia 검사 277건과 그림·수식·Direct PDF의 집중 검사도 통과했습니다.
[저장·PDF의 Linux 동시 처리 검사](native-background-ffi.json)와
[PDF 가져오기 기능 선택 검사](native-pdf-import.json)를 확인했습니다.
[원 PR head와 전체 판정](source-heads.json)에서 후보에 반영된 범위를 확인할 수 있습니다.

[통합 PR #10440](https://github.com/edwardkim/rhwp/pull/10440)의 제출 head는 `6fa8f6c0de0af8fa6f90edb2de99de99254e5f98`입니다. [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/49896522631)와 [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/49896521995)에서 이 head를 확인합니다.
