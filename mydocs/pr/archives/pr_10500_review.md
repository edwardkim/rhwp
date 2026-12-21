# PR #10500 검토 — 찾기 창과 커맨드 팔레트의 저장 단축키

## 최종 판정

**승인 — 원 PR의 수정 범위 로컬 검증 완료.**

- [원 PR #10500](https://github.com/edwardkim/rhwp/pull/10500) · 작성자 `qetqet910` · reviewer `jangster77`.
- 기존 기여 #10459의 후속 변경이다. 관련 이슈 #10497 종료 대상.
- 원 head `3ffc483888363bb5d1fb14477070ed7d837d9e11`, 통합 기준 `72546043517bcde8b80e1b3bbbd528a56bd8243a`.
- 코드 커밋 `2b9d10414adfd9c1df3f74f94b35e963482bad7b` → `0fcaaa379818d1acf78385c9fd7e7ff986e89ac9`. 원 head에 반영된 devel 병합은 통합 기준에 이미 포함돼 있다. 충돌 없이 적용했다.
- 실제 Studio 검증 head `67291610e14caf882f8f91838783ec068212fcff`. Rust 소스가 동일한 기준 `72546043517bcde8b80e1b3bbbd528a56bd8243a`의 새 호스트 WASM 빌드 해시를 확인해 공급했다.

## 주장별 검토

찾기 창과 커맨드 팔레트는 document capture에서 키 전파를 정지한다. `setupGlobalShortcuts`의 capture 리스너에서 찾기 창의 Ctrl/Meta+S를 문서 저장으로 전달하고, 반복 keydown은 추가 저장하지 않는다. 커맨드 팔레트·모달에서는 브라우저 기본 저장을 막는다. 찾기 창의 포커스가 유지되며 일반 편집기의 기존 저장 분기와 줄 간격 입력값 확정도 보존한다.

| 검토 경계 | 실제 결과 |
| --- | --- |
| Studio 찾기 창 / 커맨드 팔레트 | 기본 저장 차단, 한글 문서 저장 각각 1회 / 0회 |
| 패키징한 Chrome extension `viewer.html` | 찾기 창 `.hwp` 저장 1회, 커맨드 팔레트 0회, 양쪽 `defaultPrevented=true`, 입력란 포커스 유지 |
| 기존 편집기, 모달, 한글 입력·IME 및 줄 간격 입력 | 11개 저장 단축키 E2E assertion 통과 |
| 관련 E2E | 커맨드 팔레트 10개, 찾기 첫 클릭·IME 1개, 찾기 횟수 갱신 정상 종료 |
| Studio / 패키지 | 단위 2,986건 통과, 2건 생략, TypeScript·Vite·extension smoke 통과 |

[실제 검증 기록](../assets/integration-20261218-10500-10509-front/studio-validation.json).

이 변경의 조판 원칙·전쪽 시각 검증은 비해당이다. Rust 조판 및 저장 바이트 형식은 변경하지 않으며, 실제 HWP 저장 바이트가 입력값을 확정한 문서와 같은지 기존 E2E에서 직접 확인했다. 메인터너의 코드 보정은 필요하지 않았다. 통합 코드 head의 GitHub 검사에 모두 통과했다.

## GitHub 코드 검증

통합 [PR #10511](https://github.com/edwardkim/rhwp/pull/10511)의 코드 head `b3dee32abe62e2a835a4a0bddbb2ba22c5aa9a88`에서 성공 20, 정책상 생략 19, CodeQL 요약 neutral 1개를 확인했다. 필수 Build & Test, 최종 CI Impact Policy 성공. [CI](https://github.com/edwardkim/rhwp/actions/runs/50287122387) · [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/50287122184) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/50287122342) · [Adapter](https://github.com/edwardkim/rhwp/actions/runs/50287122442) · [Proptest](https://github.com/edwardkim/rhwp/actions/runs/50287122146) · [Print](https://github.com/edwardkim/rhwp/actions/runs/50287122279) · [최종 CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/50291214712).

## Merge 후 contributor PR comment 계획

기존 저장 단축키 보완에 이어 찾기 창과 커맨드 팔레트까지 개선해 주셔서 감사합니다. 원 head `3ffc483888363bb5d1fb14477070ed7d837d9e11`을 [통합 PR #10511](https://github.com/edwardkim/rhwp/pull/10511)에 반영했습니다.

**승인**입니다. Studio의 실제 저장 단축키 E2E 11개 및 패키징한 Chrome 확장 검사를 모두 통과했습니다. 찾기 창은 Ctrl+S로 `.hwp` 저장 picker가 1회 호출되고 입력 포커스가 유지되며, 커맨드 팔레트는 기본 저장만 차단하고 picker 호출이 0회였습니다. 관련 커맨드 팔레트·찾기·IME 검사, Studio 2,986건, TypeScript 및 빌드도 통과했습니다. 메인터너 코드 보정 없이 원 변경을 수용했습니다.

통합 코드 head의 CI, Render Diff, CodeQL, Adapter 및 Proptest 성공을 확인했습니다. 병합 후 실제 merge SHA로 고정한 [개별 검토 문서](https://github.com/edwardkim/rhwp/blob/b3dee32abe62e2a835a4a0bddbb2ba22c5aa9a88/mydocs/pr/archives/pr_10500_review.md) 및 [검증 자료](https://github.com/edwardkim/rhwp/blob/b3dee32abe62e2a835a4a0bddbb2ba22c5aa9a88/mydocs/pr/assets/integration-20261218-10500-10509-front/studio-validation.json)를 전달합니다.
