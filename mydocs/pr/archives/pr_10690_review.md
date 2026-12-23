# PR #10690 셀프 리뷰 — 부분 조판 글꼴 로드 실패 격리

- 작성자 jangster77. **승인**. [PR #10690](https://github.com/edwardkim/rhwp/pull/10690) · [이슈 #10689](https://github.com/edwardkim/rhwp/issues/10689). [#10041](https://github.com/edwardkim/rhwp/issues/10041)은 부분 조판 전반의 추적 이슈로 유지한다.
- 검토 base `0f0eeca90fdb6a8a8c227652cffaa60c79a7e958`, code head `c127af154232b643ed3b4f0399564ac49de408a1`, 제품 코드 `6c27c9bcec26ffac742198a8141fb6988329a1f8`. 변경 범위는 Studio Worker 글꼴 등록, 회귀와 증적이다.

## 원인 및 판정

- 실제 Mac Chrome에서 `samples/kps-ai.hwp`의 요청 글꼴 HY헤드라인M(`H2hdrM`)에 대해 `H2HDRM-variant-2.TTF`에 존재하는 잘못된 cmap으로 OTS가 `Range glyph reference too high (65535 > 16841)` 및 `Invalid font data in ArrayBuffer.`를 반환했다. 기존 Worker가 이 실패를 문서 열기 전체로 전파하는 것을 재현했다. 다른 설치본 `H2HDRM.TTF`는 정상 로딩됐다.
- 수정은 `installViewportFontFace()`의 바이너리 face 등록 경계에서 SyntaxError·NetworkError만 해당 face 실패로 처리한다. 다른 오류와 요청 취소는 전파하고 정상 face 설치 및 기존 시스템 글꼴 대체 경로는 유지한다. 사용자 설치 글꼴이나 HWP 원본의 변경은 없다.
- 실제 동일 결함 글꼴로 `kps-ai.hwp` 부분 조판 열기·첫 화면 표시·전체 편집기 77쪽 전환을 확인했다. 공개 합성 글꼴의 cmap을 손상시킨 E2E는 수정 전 동일 오류로 실패했고, 수정 뒤 정상 face 공급 대조군과 첫 쪽 픽셀 SHA-256 일치, 실제 옵션 사용·결함 글꼴 및 정상 글꼴 요청·전체 편집기 전환을 통과했다. 취소와 예상하지 않은 오류도 회귀에서 확인했다.
- fresh dev WASM 및 실제 Chrome 수신 해시 일치, TypeScript·생산용 빌드·Studio 3,051 PASS/2 SKIP/0 FAIL, 집중 16 PASS, E2E manifest 243/243. 기존 #10041의 편람 383쪽·HWP3 11쪽 편집·복구·HWP/HWPX 반복 저장·인쇄 검증 통과. 조판 엔진·Native 출력·저장 형식에 변경이 없어 공식 보호문서 비교는 비해당이다. Windows·Linux 브라우저 별도 검증은 수행하지 않았다.
- [원인 및 검증 기록](../../plans/task_m100_10689_impl.md) · [실제 부분 조판](../assets/issue_10689/actual-viewport.png) · [전체 편집기 77쪽](../assets/issue_10689/actual-full-editor.png).

## 코드 head CI

동일 head의 [CI](https://github.com/edwardkim/rhwp/actions/runs/51319901757) (Frontend package gates·Build & Test) · [Canvas visual diff](https://github.com/edwardkim/rhwp/actions/runs/51319901718) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/51319901626) · [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/51319901305) · [Proptest](https://github.com/edwardkim/rhwp/actions/runs/51319901439) · [Print receipts](https://github.com/edwardkim/rhwp/actions/runs/51319901431) · [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/51325311905) 성공. 최초 controller startup_failure 이후 exact head의 재평가에서 `success`, `mode=selective`, `rfp=0`, `rust=0`, `fe=package`, `fc=1`, `render=1`, `ql=js`가 발행됐다. Check run 20 성공·20 생략·1 neutral, 정책 commit status 성공. required Build & Test 성공 및 충돌 없음.

## 병합 후 처리 계획

이 review와 오늘할일만 code head 위에 trailing commit으로 반영하고, 최신 head의 실제 fast-pass와 required check 성공을 확인해 병합한다. 병합 SHA를 기준으로 #10689에 오류 원인과 수정 후 화면·검증을 게시하고 종료를 확인한다. #10041은 전체 부분 조판 추적 이슈로 유지한다. 이후 devel 동기화 및 전용 브랜치·임시 산출물 정리를 완료한다.
