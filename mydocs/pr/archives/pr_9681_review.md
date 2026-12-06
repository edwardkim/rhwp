# PR #9681 자체 검토 — 표 행 높이 표본의 한컴 Print 근거

검토한 코드 head는 `409646717e1adab02f7fdf89ad770cc3e10853e2`입니다. [기존 합성 표본](../../../samples/task2169/README.md) 두 개에 대해 빈 문단과 중첩 표 앵커의 배치를 독립 한컴 Print로 확인할 수 있습니다. 원본 HWPX와 렌더링 코드는 코드 diff에 포함되지 않습니다.

- 두 원본·PDF의 실제 SHA-256을 [영수증](../assets/issue9627/receipts.json)과 대조했습니다. 한컴 2020 `11.0.0.9172`, `hancom2020_pdf_driver_one_up`, method 0, 입력 전처리 없음이 요청 결과와 다운로드 기록에 일치했습니다. PDF는 각각 A4 한 쪽이며, PDF의 본문 문자열을 대응 원본과 확인했습니다. [색인](../../../tools/oracle_public/print_receipt_index.json) 검사에서 영수증 파일 11개·기록 199행을 대조했고 새 두 쌍은 모두 `verified`였습니다. 관련 감사기 검사 6건을 통과했습니다.
- v0.9.1 `981ce66b4183b13c1a3b5907e04a8969c8c42034`의 macOS Native Skia와 Chromium WASM Canvas2D를 사용했습니다. 각 백엔드가 두 문서에서 모두 1쪽을 출력했고 96 DPI·2px 허용 raw 실루엣은 네 결과 모두 100.00%였습니다. 해시와 측정 범위는 [#9627 검증 기록](https://github.com/edwardkim/rhwp/issues/9627)에 있습니다.
- 코드 head의 [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/46447563328/job/141970360937), [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/46447562971), [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/46447563050), [Proptest](https://github.com/edwardkim/rhwp/actions/runs/46447563155), [Print 색인 검사](https://github.com/edwardkim/rhwp/actions/runs/46447562921), [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/46453623223)가 통과했습니다.

병합에 동의합니다. 이 기록을 포함한 최종 head의 필수 검사와 실제 review-only fast-pass 결과를 확인한 뒤 통합합니다.
