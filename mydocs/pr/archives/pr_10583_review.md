# PR #10583 리뷰 — 오래된 이슈 12차 10건 및 원 PR 3건 통합

## 최종 판정

**승인** — 최종 로컬 검증 및 code head의 필수 CI 성공을 확인했다. 문서-only trailing head를 검증한 뒤 병합한다.

## 접수 정보

| 항목 | 값 |
|---|---|
| PR | [#10583](https://github.com/edwardkim/rhwp/pull/10583), 작성자 jangster77, devel |
| 기존 base | `69604b1408d2ba01fb7b45e74d67055624ed8fc6` |
| 제품 SHA | `2d5c0a40f4c089d01ba5b5df393399c813b5b37c` |
| 검증 포함 code head | `6cfd53534a9cffea7ac9e0255d17c06d7d99e2ca` |
| 관련 이슈 | #9817·#9858·#9865·#9866·#9867·#9868·#9869·#9870·#9878·#10020 및 #10573 |

## 변경과 검토 범위

오래된 미해결 10건의 원본 재현을 완료하고 글·표·그림·각주 저장 기하, 구형 OLE 수식과 미리보기, 누름틀·셀 분할·외부 삽입·BinData 보존 및 국소 편집 시 후행 쪽 소속을 보정했다. 각 [원인 분석·증적](../assets/issues-oldest-batch12-20261221/README.md)을 참조한다.

- 원 PR [#10575](pr_10575_review.md) 승인 — 18개 커밋, 부록 복합 채움 및 실제 CanvasKit·재저장.
- 원 PR [#10576](pr_10576_review.md) 승인 — 4개 커밋, 꼬리말·위 캡션·자리차지 그림, 원본 RGB BMP Print 조건.
- 원 PR [#10581](pr_10581_review.md) 승인 — 3개 커밋, 표 안 목록과 분할 표 로고 원점.
- #10578은 원 PR CI 실패, #10579는 접수 시 CI 실패 및 원 PR Native 1쪽 97.58% 때문에 후속 보정 검토로 분리했다.

## 로컬 검증

| 검사 | 결과 |
|---|---|
| 최소 글꼴 전체 nextest | 15,727 passed / 실패 0 / 정상 skip 43 |
| Native Skia | 라이브러리 4,037건 / 개별 21모듈 220건 통과 |
| suite 생성·정본 확인·generator test | 통과, #10581 신규 3건 실제 수집 |
| fmt·native/wasm/workspace Clippy·workspace 빌드·doc test | 모두 통과 |
| 신규 sample 보안 검사 | HWP 6종 명시 전달, 6건 통과 |
| Studio | 3,002 passed / 2 skip, 제품 빌드와 실제 제어 삽입·표 선택·저장·CanvasKit 표지 검증 통과 |
| Native·fresh WASM 직접 비교 | 20종 각각 1,202쪽, 최저 98.05% / 98.23%, 98% 미만 0쪽 |
| 정본 보호 | 24종 각각 2,632쪽, 총 5,264쪽 공식값 일치, 하락·상승 0쪽 |

[로컬 검사](../assets/issues-oldest-batch12-20261221/local-validation.json) · [직접 비교](../assets/issues-oldest-batch12-20261221/direct-validation.json) · [보호 비교](../assets/issues-oldest-batch12-20261221/protected-validation.json).

직접 비교는 독립 데스크톱 한컴 2020·2024 Hancom PDF Print, 96 DPI 공식 raw 실루엣 2px 이웃을 사용했다. 원본별 저장 버전과 인쇄 제품·글꼴 프로그램 증거는 개별 분석 및 원 PR review에 기록했다. 실제 설치 글꼴로 시각 검증했고 회귀 테스트는 최소 글꼴로 실행했다. Mac 로컬 fresh WASM은 `scripts/wasm-pack-locked.sh --target web --out-dir pkg --no-opt` 빌드다. 정식 최적화 CI는 별도로 확인한다.

## Code head CI

code head `6cfd53534a9cffea7ac9e0255d17c06d7d99e2ca`의 실제 GitHub Actions 성공 33개·정상 생략 6개·실패 0개를 확인했다. 필수 Build & Test는 SUCCESS이며, CI Impact Policy는 지침상 advisory이고 최종 평가 대기 상태다. 현재 diff에는 CI workflow·판정 정책 변경이 없다. [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/50715271702) · [Canvas](https://github.com/edwardkim/rhwp/actions/runs/50715271487) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/50715271561) · [Adapter](https://github.com/edwardkim/rhwp/actions/runs/50715271525) · [Proptest](https://github.com/edwardkim/rhwp/actions/runs/50715271627).

## 병합 및 후속 처리

동일 제품 code head의 CI 성공을 확인한 후 현재 `upstream/devel`의 오늘할일을 보존해 문서-only trailing commit을 추가한다. trailing head의 실제 fast-pass 판정과 required check가 성공하면 해당 SHA로 병합한다. 원 PR 3건·해결 이슈 11건의 정확한 merge SHA 기반 증적 댓글을 게시하고 종료한다. 로컬·원격 작업 branch와 검토 산출물을 정리하고 devel을 동기화한다.
