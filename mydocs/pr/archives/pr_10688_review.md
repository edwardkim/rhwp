# PR #10688 셀프 리뷰 — Studio 표시 언어·한영 UI 번역

- 작성자: jangster77. **승인**. [PR #10688](https://github.com/edwardkim/rhwp/pull/10688) / [이슈 #5852](https://github.com/edwardkim/rhwp/issues/5852).
- 검토 base `44ca27a941c2c864b3744ca65fbc48c113aa1ced`, code head `4a6b211d882bdf585d62ca87b82a4de47a8963b9`. 변경 범위는 Studio UI, 테스트, 지침 및 증적이다. 관련 Rust 소스·저장 형식·조판 엔진 변경은 없다.

## 검토 및 검증 결과

- 첫 페인트와 번들에서 URL → 저장 선택 → 브라우저 언어 → 한국어의 순서를 일치시켰다. 환경 설정 일반 탭과 지구본 버튼의 세 언어 선택, 다음 실행 적용, 현재 문서 보존 및 자동 선택의 저장값 삭제를 확인했다.
- 한·영 각 2,750개 카탈로그 키·자리표시자 일치, 신규 UI 항목의 양 언어 동시 추가와 실제 동작 검증을 자동 검사 및 `AGENTS.md`·`CLAUDE.md`·`CONTRIBUTING.md`·[i18n 지침](../../../rhwp-studio/src/i18n/README.md)에 반영했다. 내부 ID·글꼴명·문서 데이터의 실제 값은 보존했다.
- macOS fresh dev WASM 빌드, 실제 Vite 응답 SHA-256 대조, CI unit 타입 검사, production build, Studio 테스트 3,050 PASS/2 SKIP/0 FAIL, WASM bindings·editor embed 7 PASS, Chrome 언어 선택 15 PASS, 한·영 반응형 1,584 PASS, 대화상자 66개 화면 조합을 확인했다. 동일 원본의 양 언어 쪽수와 HWP 저장 바이트가 일치했다. 검증 중 발견한 언어 선택 항목 잘림은 폭을 보정해 재검증했다.
- 개발 서버 병렬 기동 중 일부 브라우저 대기가 시간 초과했으며 순차 재실행으로 성공했다. Windows·Linux·Firefox의 별도 전수 검증은 수행하지 않았다. 관련 Native 조판·보호문서 검사는 비해당이며 GitHub Canvas visual diff는 실제 성공했다.
- [구현 및 검증 기록](../../plans/task_m100_5852_impl.md) · [한국어 설정](../assets/issue_5852/language-ko.png) · [영어 설정](../assets/issue_5852/language-en.png) · [영어 하이퍼링크](../assets/issue_5852/hyperlink-en.png) · [영어 PDF 가져오기](../assets/issue_5852/pdf-import-en.png).

## 코드 head CI

동일 head의 [CI](https://github.com/edwardkim/rhwp/actions/runs/51307278673) (Frontend package gates·Build & Test), [Canvas visual diff](https://github.com/edwardkim/rhwp/actions/runs/51307278495), [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/51307278682), [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/51307278717), [Proptest](https://github.com/edwardkim/rhwp/actions/runs/51307278445), [Print receipts](https://github.com/edwardkim/rhwp/actions/runs/51307278477), [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/51312350962) 성공을 확인했다. 최초 controller 실행은 startup_failure였으나 완료된 workflow의 재평가로 exact head 상태가 `success`, `mode=selective`, `rfp=0`, `rust=0`, `fe=package`, `fc=1`, `render=1`, `ql=js`로 발행됐다. Check run 20 성공·20 생략·1 neutral, 정책 commit status 성공. required Build & Test 성공, 충돌 없음.

## 병합 및 후속 처리 계획

검증한 code head 위에 이 review와 오늘할일만 trailing commit으로 추가한다. 최신 trailing head의 required check 및 실제 fast-pass 판정 성공 후 병합한다. 병합된 SHA로 실제 이미지 링크를 고정해 #5852의 최초 제안과 논의에 대한 감사, 반영 기능·검증·해결 근거를 게시하고 종료 여부를 확인한다. 개발 브랜치 동기화 후 이번 전용 브랜치와 임시 산출물을 정리한다.
