# PR #10616 검토 — 오래된 이슈 13차 10건과 원 PR 5건

## 최종 판정

**메인터너 보정 후 승인.** 원 기여 PR 5건과 이슈 10건을 검토해 원 주장과 독립 한컴 Print의 배치·저장 계약을 보존했다. 원 PR #10578·#10579의 통합 충돌·검증 입력과 원장을 보완했다.

## 접수와 통합 기준

- [통합 PR #10616](https://github.com/edwardkim/rhwp/pull/10616), 코드 head `0d05423e940ff3391d2572637b8405ac7c069ab2`, 실제 렌더 제품 `0002ca6849018a194b892136a215c3c28455ee46`.
- 최초 접수 기준 `f6b98eddf30265ef308cd05471065ca655442e9b`, 최종 병합 후보 기준 `6c6f1dcd56a4ed9cf5da142418af34ba8ebb76f2`. #10614의 표 저장 함수 및 #10615의 독립 AppKit·Swift 변경은 병합 트리에 보존했다. 두 PR은 원 작성자 경로로 별도 병합됐다.
- [이슈별 분석·입력·직접 시각 증적](../assets/issues-oldest-batch13-20261221/README.md) · [검증 기록](../assets/issues-oldest-batch13-20261221/validation.json).

| 원 PR | 판정 | 검토 기록 |
| --- | --- | --- |
| [#10578](https://github.com/edwardkim/rhwp/pull/10578) | 메인터너 보정 후 승인 | [검토](pr_10578_review.md) |
| [#10579](https://github.com/edwardkim/rhwp/pull/10579) | 메인터너 보정 후 승인 | [검토](pr_10579_review.md) |
| [#10603](https://github.com/edwardkim/rhwp/pull/10603) | 승인 | [검토](pr_10603_review.md) |
| [#10606](https://github.com/edwardkim/rhwp/pull/10606) | 승인 | [검토](pr_10606_review.md) |
| [#10609](https://github.com/edwardkim/rhwp/pull/10609) | 승인 | [검토](pr_10609_review.md) |

## 로컬 검증

- 전체 최소 글꼴 회귀 15,752건. 신규 평가결과서의 원래 배치와 저장 정규화를 보완한 두 원장 행 관련 실패 검사 2건은 같은 실행 파일로 재실행해 통과했다. 기존 skip 43건.
- Native Skia 라이브러리 및 CI 집중 21개 모듈, 신규 샘플 보안 6건, fmt, Native·WASM Clippy, workspace build·Clippy, doc test, 자동 수집·unit tier, Studio unit 3,002건·E2E 15개 assertion·typecheck·build 통과.
- Native·fresh WASM 23종 45쪽씩 직접 대조한 최저 raw 98.64%·98.69%, 98% 미만 0쪽. 원 PR 2020 대조 조건의 일부 점수 차이는 동일 Mac 기준·후보 PNG의 byte-identical로 확인했다.
- 보호문서 24종×2,632쪽씩 총 5,264쪽 하락·누락 0쪽. 농업직업교육 보고서 196쪽 Native 99.73→99.74%, WASM 99.74→99.75%. 두 상승값 정본 갱신 및 기준 검사 32건, 기여자 공통 8건 검증 완료.
- 실제 브라우저 로컬 글꼴 공급·Canvas2D·CanvasKit compat/default, screen/print의 batch13 대조 통과. 원 PR 문서의 report-only 백엔드 차이는 기준 엔진과 같은 앱에서 별도 확인했다. [브라우저 기록](../assets/issues-oldest-batch13-20261221/intake/browser-consumer-validation.json).

## CI와 후속 처리

코드 head `0d05423e940ff3391d2572637b8405ac7c069ab2`의 GitHub Actions 33개 성공·7개 정상 생략, 실패 0 및 CI Impact Policy 성공. [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/50773960408) · [Canvas visual diff](https://github.com/edwardkim/rhwp/actions/runs/50773960236) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/50773960263) · [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/50778312040). [CI 결과 기록](../assets/issues-oldest-batch13-20261221/code-ci.json).

오늘할일 기록과 이 검토서를 후행 문서 커밋에 반영하고 최종 head의 필수 체크 및 병합 가능 상태를 확인한다. 병합 후 다음 절차에서 고정 merge SHA의 증적과 원 PR 검토 댓글, 해결 이슈 10건 종료 및 branch·output 정리를 완료한다.
