# 2026-12-19 통합 PR 검토 증적

## 대상 및 검증 기준

- devel 기준: `c502cd8ed5dcdd1ab245555a6c0521add717dcc5`.
- 원 PR: #10519, #10523, #10527, #10530, #10532 및 추가 #10533.
- 최종 Native/fresh WASM 제품 source: `3391853362da35da0c72c16b85a467fb8a2452cb`. 로컬 Mac WASM은 지침에 따른 no-opt 빌드다. #10533(`103e18430d`)는 Studio 붙여넣기 분기만 변경하여 해당 실행 파일과 렌더 증적을 재사용하고 Studio 검사는 새 head에서 다시 수행했다.
- 시각 비교는 독립 데스크톱 한컴 2020/2024 Hancom PDF Print, 96 DPI, raw 실루엣(2px 이웃)을 적용한다. 기존 동일 SHA 입력과 PDF를 재사용하고 #10532의 추가 실제 편집 사본에 대해서만 독립 Print를 새로 확보했다.

## 검증 결과

- [최종 로컬 검사](local-validation.json): 최소 글꼴 nextest 15,562건 통과(43 skip), Native Skia library 4,037건 및 21개 모듈 220건, fmt, native/WASM/workspace Clippy, workspace build, doc test 8건, Visual Sweep Python 계약 292건 모두 통과.
- [보호문서 전쪽 대조](protected-validation.json): 24개 문서, 두 backend 5,264쪽, 하락 0쪽, 상승 4건. 농업직업교육 보고서 239쪽 99.34→99.95%, 379쪽 99.70→100.00% (두 backend), [정본 갱신 영수증](../visual-protected-baseline/updates/integration-20261219-10519-10532.json).
- [기여자 공통 보호 8개 조건](contributor-gate.json) 통과. 편람 HWPX Native 383쪽은 정본 보호 검사에서 같은 입력·PDF·backend를 이미 비교했다.
- [Mac 최신 devel 대비 전체 비교](current-base-comparison.json): 원 PR 비교 대상 20개 조건, Native/fresh WASM 합계 1,252쪽. #10532의 5개 실제 편집 사본 12쪽은 별도 증적이다.
- [Studio 실제 backend 검증](studio/actual-backend-comparison.json): 기호, 행 삽입, anchor ladder는 CanvasKit/Canvas2D에서 실제 확인했다. restriction 문서에서는 양쪽 source가 동일한 preflight 작업량 한도로 Canvas2D 전환했다. 교원평가 문서에서 원본 2개 글꼴을 추가하면 양쪽 모두 CanvasKit 선택 후 동일한 한양신명조 family 준비 오류를 재현한다. pps 문서는 양쪽 모두 산돌고딕 L 미설치로 Canvas2D에 전환한다. 이 출력을 CanvasKit 통과로 판정하지 않는다.

## 개별 PR 증적

- #10519 [원 PR head 대조](pr10519/original-head-control/comparison.json). 동일 Linux 환경, 두 backend 46쪽 모두 원 PR head와 최종 후보의 PNG 및 raw 점수 일치.
- #10523 [한양견명조 굵기 전진 분석](pr10523/gyeonmyeongjo-tracking-cause.md), [3쪽 review](pr10523/restriction_overseas_study/native/review_003.png), [overlay](pr10523/restriction_overseas_study/native/overlay_003.png). Native 86.12→100.00%, WASM 99.94%. 원 PR의 별도 #10522 잔여 범위는 계속 기록한다. [Mac WASM 원 head 518쪽 대조](pr10523/original-head-control/mac-wasm/comparison.json)에서 하락 0쪽·상승 9쪽, [원본 글꼴 Linux Native 518쪽 대조](pr10523/original-head-control/native-clean/comparison.json)에서 상승 9쪽, 시설오염 12쪽 Linux raw 0.01%p 차이는 [직접 Print 문자 원점 개선](pr10523/en-dash-p12/README.md)으로 확인했다. 원 PR 게시값과 Mac 최종값은 모두 99.90%다.
- #10527 [실제 원본 글꼴 추가 확인](pr10527/exact-font-check/comparison.json). 교원평가 40쪽의 괘선 수정 범위 15쪽은 Native/fresh WASM 모두 100.00%까지 상승했다. 원 head 동일 Linux 비교 90쪽 전부 점수 및 PNG 일치. [전쪽 비교](pr10527/original-head-control/comparison.json).
- #10530 anchor_ladder 및 pps_design_eval_guideline_comparison 전쪽 TSV와 대표 이미지. [원 head 동일 환경 Native 40쪽](pr10530/original-head-control/comparison.json) 점수 및 PNG 일치, 게시 WASM 40쪽 대비 하락 0쪽.
- #10532 [실제 편집/저장/재열기](pr10532/final-wasm-row-edit.jsonl), [최종 사본 30개 동일 확인](pr10532/final-saved-byte-identity.json), [독립 Print 영수증](pr10532/mcp-print-receipts.json). Dot 검토로 즉시 2쪽의 독립 단언을 보강했다.
- #10533 [동일 WASM 수정 전후 실제 Chrome E2E](pr10533/validation.json). 본문 오염과 커서 이탈을 재현하고 해결, 실행 취소 통과. [수정 전 화면](pr10533/before-error.png). Studio unit 2,988건 성공, 2 skip, 타입·build·WASM bindings 통과.
