# PR #10509 검토 — 머리말·꼬리말 편집 Tab 문자 삽입

## 최종 판정

**승인 — 원 PR의 수정 범위 로컬 검증 완료.**

- [원 PR #10509](https://github.com/edwardkim/rhwp/pull/10509) · 작성자 `holelung` · reviewer `jangster77`.
- 첫 기여자이며 관련 이슈 #10505 종료 대상이다. 기존 공개 PR 이력은 이 PR 한 건이다.
- 원 head `1ecf0c3c98bfdd7344a06e2da37f5dcde99839a4` → `67291610e14caf882f8f91838783ec068212fcff`. 통합 기준 `72546043517bcde8b80e1b3bbbd528a56bd8243a`, 충돌 없이 적용했다.
- 실제 Studio 검증 head `67291610e14caf882f8f91838783ec068212fcff`. Rust 소스가 동일한 기준 `72546043517bcde8b80e1b3bbbd528a56bd8243a`의 새 호스트 WASM 빌드 해시를 확인해 공급했다.

## 주장별 검토

머리말·꼬리말의 `onKeyDown` 분기에서 Tab을 처리한다. 탭 문자는 기존 `insertTextInHeaderFooter`로 삽입하고 `InsertTextInHeaderFooterCommand`를 record하여 Undo/Redo에서 동일한 편집 단위를 유지한다. 선택이 있으면 선택 치환 경로를 사용한다. Shift+Tab은 포커스 이동을 차단하고 텍스트를 유지하며 Ctrl/Alt/Meta 조합은 기존 경로에 전달한다. IME 조합 직후 중복 키를 소비하는 기존 검사를 갱신했다.

| 검토 경계 | 실제 결과 |
| --- | --- |
| 머리말·꼬리말 실제 Chrome Tab / Shift+Tab | 텍스트, 편집 문맥, 포커스, 커서 오프셋 유지·삽입 정상 |
| 선택 치환 / Undo·Redo | 선택한 문자 한 개가 탭으로 치환되고 한 글자 단위 복원 정상 |
| HWP·HWPX 저장 반복 | 두 영역·두 형식 모두 저장 → 재열기 → 재저장 → 재열기 후 `AB\t\t` 유지 |
| 신규 E2E | 32 assertion 통과, 실패 0 |
| 관련 E2E | Home/End 23, 머리말·꼬리말 선택 #4121 56, IME navigation 통과 |
| Studio / 패키지 | 단위 2,986건 통과, 2건 생략, TypeScript·Vite·extension smoke 통과 |

[실제 검증 기록](../assets/integration-20261218-10500-10509-front/studio-validation.json).

이번 수정은 Studio의 키 입력 라우팅 변경이므로 독립 Print PDF 조판 대조는 비해당이다. 실제 문서 편집·저장 반복에 대한 검증은 위에 포함됐다. 메인터너 코드 보정은 필요하지 않았다. 첫 기여에 감사드리며 통합 CI와 병합을 확인한 뒤 검토 결과를 원 PR에 안내한다.

E2E manifest 검사에서 `ios-fallback-history-issue3415.test.mjs` 1건 미등재가 기존 devel에서도 같은 조건으로 확인됐다. 이번 PR의 `header-footer-tab-key.test.mjs`는 manifest에 등록됐다. 기존 미등재 오류의 원인 파일은 변경 범위에 없다.
