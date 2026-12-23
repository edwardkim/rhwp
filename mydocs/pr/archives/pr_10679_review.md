# PR #10679 검토

- **승인**. #10522의 두 원본을 최신 devel에서 재현·보정했다. 이번 회차 접수 시 리뷰어 미지정 원 PR은 0건이다.
- 기준 SHA `54b4cae3c425bf21795a6569cf1de271e383151f`, 로컬 제품 코드 head `842590cd61`, PR 코드 CI head `94baebd99f07bfc9b45fff3b5ac2e7e496ef0153`.
- 차트·글머리표·표 종료 경계·각주·중첩 그림 캡션·표 뒤 저장 줄 및 인용부호 전진의 원인, 고정 source와 독립 PDF, 전쪽 TSV 및 실제 representative PNG는 [분석](../../tech/investigations/issue10522/facility-frames.md)과 [검증](../../tech/investigations/issue10522/final/validation.json)에 있다.
- 규제 연구 보고서 227쪽 Native 98.50% 이상 및 fresh WASM 98.51% 이상. 시설오염 241쪽 Native 99.39% 이상 및 fresh WASM 99.34% 이상. 양쪽 총 936쪽, 기준 대비 상승 191쪽, 하락·98% 미만·누락 0쪽. 207쪽 긴 범례의 끝에 작은 잘림은 남아 있다.
- 정본 보호문서 24종 × Native/fresh WASM, 5,264쪽 판정값과 보호 기준 모두 동일. [대조표](../../tech/investigations/issue10522/final/protected.tsv) 및 [공급·해시](../../tech/investigations/issue10522/final/protected-validation.json). sample10 연결 그림 3개를 1쪽 실제 PNG에서 확인했다.
- 최소 글꼴 환경 preflight 및 집중 4건, 전체 nextest 15,908 PASS/43 SKIP/0 FAIL, Native Skia 라이브러리 4,037 PASS/11 ignored 및 CI 동일 통합 모듈 21개 220 PASS, fmt·Native/WASM·workspace Clippy·workspace build·suite 정책·doc-test 완료.
- 동명 전체·소형판의 글리프 공급 확인을 AGENTS.md, CLAUDE.md 및 [Visual Sweep 가이드](../../manual/verification/visual_sweep_guide.md)에 보완했다.

코드 head의 [CI](https://github.com/edwardkim/rhwp/actions/runs/51221501734) · [Canvas visual diff](https://github.com/edwardkim/rhwp/actions/runs/51221501254) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/51221501392) · [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/51221501252) · [Proptest](https://github.com/edwardkim/rhwp/actions/runs/51221501344) · [Print receipts](https://github.com/edwardkim/rhwp/actions/runs/51221501391) · [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/51225422319) 성공. 32개 성공·8개 생략·1개 neutral·0개 실패. 최초 정책 Controller는 job 시작 전 startup_failure였으며 최종 같은 head의 정책 SUCCESS를 확인했다. [코드 CI 기록](../assets/issues-oldest-batch24-20261223/code-ci.json).

## Merge 후 처리

최종 병합 SHA에 포함된 전쪽 TSV·대표 Native/WASM PNG 링크를 #10522에 게시하고 종료를 확인한다. 오늘할일·review 반영 후 devel 동기화와 전용 작업 branch 및 산출물 정리를 진행한다.
