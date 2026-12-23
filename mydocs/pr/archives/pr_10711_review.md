# PR #10711 셀프 리뷰 — Studio 표시 언어 잔존 문구 전수 보정

- 작성자 jangster77. [PR #10711](https://github.com/edwardkim/rhwp/pull/10711), Closes #10707.
- 기준 `2a523a47a54ff102bc9f0ea3864b661ebbb66dc8`, 제품 head `80081b4f1f`, CI head `910c78070b72e9e35b80fa8a8507477cad4f3838`.
- #10708은 원 PR CI 실패로 제외하고 리뷰어 요청을 해제했다. 원 PR은 별도 검토를 위해 열어 두었다.

## 변경 및 로컬 검증

- 영어/한국어 전환 시 동적 메뉴, AI·여백 메모, 비교·이력, 재사용 대화상자 및 신규 기본 이름의 언어를 갱신한다. 사용자 입력값과 기존 문서 이름은 보존한다.
- TypeScript 일반·CI 단위 검사, `npm test` 3,053 성공·2 생략·0 실패, Studio build 성공. 실제 Chrome 언어 전환 전수 검사 43개, 언어 설정 32개, AI 패널 102개, 메모 UI E2E 성공.
- 영어 메뉴 237개·명령 200개 및 정적 번역 표식에서 한국어 UI 잔존 0개. 조판·Rust 변경이 없어 보호문서 시각 검증과 Native 전체 회귀를 생략했다.
- [검증](../assets/issue10707/validation.md) · [영어 AI/메모](../assets/issue10707/panels-en.png) · [영어 책갈피 기본 이름](../assets/issue10707/bookmark-en.png).

## CI 및 판정

- **승인**. 해당 code head의 [CI](https://github.com/edwardkim/rhwp/actions/runs/51347072898), [Canvas](https://github.com/edwardkim/rhwp/actions/runs/51347072508), [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/51347072668), [Adapter](https://github.com/edwardkim/rhwp/actions/runs/51347072524), [Proptest](https://github.com/edwardkim/rhwp/actions/runs/51347072765), [Print receipts](https://github.com/edwardkim/rhwp/actions/runs/51347072462) 성공.
- 초기 정책 controller의 startup_failure 이후 [자동 재평가](https://github.com/edwardkim/rhwp/actions/runs/51351836571) 성공. Check run 19개 성공, 20개 생략, 1개 중립, 정책 status 성공, MERGEABLE/CLEAN.
- 후속 문서만 추가한 trailing head에서 fast-pass 및 필수 검사를 확인한 뒤 병합한다.
