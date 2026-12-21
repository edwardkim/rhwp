# 오래된 열린 이슈 12차 통합 검증

고정한 devel `69604b1408d2ba01fb7b45e74d67055624ed8fc6`, 최종 제품 `2d5c0a40f4c089d01ba5b5df393399c813b5b37c`. 재현 가능한 미해결 이슈 10건, 원 PR #10575·#10576·#10581을 통합했다.

| 이슈 | 분석 기록 |
|---|---|
| #9817 | [원본 문서별 조판 경계](9817/analysis.md) |
| #9858 | [구형 OLE 수식](9858/analysis.md) |
| #9865 | [문단 간 누름틀 값](9865/analysis.md) |
| #9866 | [빈 문단 인라인 제어와 편집 좌표](9866/analysis.md) |
| #9867 | [셀 분할 행 높이](9867/analysis.md) |
| #9868 | [외부 문서 붙여넣기 커서](9868/analysis.md) |
| #9869 | [구역 삽입 및 HWPX 저장](9869/analysis.md) |
| #9870 | [HWPX 누름틀 반복 채우기](9870/analysis.md) |
| #9878 | [고아 BinData와 바탕쪽 참조](9878/analysis.md) |
| #10020 | [본문 편집과 후속 페이지 소속](10020/analysis.md) |

## 원 PR 통합

- [#10575](../../archives/pr_10575_review.md) — 18개 커밋, 부록 복합 채움과 실제 CanvasKit 표지·재저장. Native 56쪽 최저 99.57%, WASM 99.55%. 원 head 동일 환경 WASM 56개 PNG 일치.
- [#10576](../../archives/pr_10576_review.md) — 4개 커밋, 꼬리말·위 캡션·자리차지 그림. 원본 RGB BMP Print 조건을 양쪽에 사용하여 141쪽 최저 Native 99.31%, WASM 99.30%. 원 head의 동일 Mac 조건 양쪽 141쪽 PNG 일치.
- [#10581](../../archives/pr_10581_review.md) — 3개 커밋, 도시농업 보도자료 표 안 목록과 로고 원점. Native·WASM 두 쪽 99.98%, 100.00%. 정상 대조군 포함 원 head 동일 Mac 조건의 WASM 4쪽 PNG 일치.

## 최종 검증

- [직접 비교](direct-validation.json) 20종, Native·WASM 각 1,202쪽. 최저 Native 98.05%, WASM 98.23%. 98% 미만 0쪽. #10581 추가 전 17종의 PNG는 최종 재출력에서 양쪽 각각 1,190쪽 모두 동일했다.
- [정본 보호 비교](protected-validation.json) Native·WASM 각각 24종 2,632쪽, 합계 5,264쪽 공식값 그대로 유지했다. 하락·상승 0쪽.
- [전체 회귀와 로컬 게이트](local-validation.json) 최소 글꼴 전체 15,727건 통과, 실패 0건, 정상 생략 43건. #10581의 신규 세 검사도 실제 실행했으며 시각 검증은 설치 글꼴을 사용했다. Native Skia 라이브러리 4,037건, 21개 개별 검사 220건, fmt·세 Clippy·workspace 빌드·문서 테스트·신규 HWP 6개 보안 검사 6건을 모두 통과했다.
- 로컬 Mac fresh WASM은 `scripts/wasm-pack-locked.sh --target web --out-dir pkg --no-opt`로 빌드했다. 일반 Studio 단위 3,002건 통과, 정상 생략 2건, 제품 빌드, #9866 제어 삽입·표 선택, #10020 반복 저장 및 실제 CanvasKit·Canvas2D 표지 경로를 확인했다.

#10578은 원 PR CI 실패가 남아 이번 통합에 포함하지 않았다. #10579는 접수 시 CI 실패로 제외했고, 최종 조회에서 재실행 성공을 확인했다. 원 PR 자체의 Native 1쪽 97.58%는 사용자 98% 제출 조건 미달이므로 현재 완료한 통합과 분리하여 추가 보정·검증 대상으로 남겼다. 보호문서 공식 점수 및 시각 판정 방법은 기존 계약을 유지한다.
