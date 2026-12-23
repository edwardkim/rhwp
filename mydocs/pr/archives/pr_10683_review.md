# PR #10683 개별 검토

- 작성자 holelung. **승인**. 이전 기여 세 건(#10509·#10606·#10646)이 devel에 체리픽 반영되어 첫 기여자는 아니다.
- 원 head `44544c133a8550916639688691edb52fec992d90`, 원 base `54b4cae3c425bf21795a6569cf1de271e383151f`. 최신 `8bdfc50544ec5075b29e0affcd67a0e0a1e5e755`에 충돌 없이 체리픽한 `7f025f164b`를 검토했다. 제품 메인터너 보정 없음.
- 선택의 anchor/focus는 유지하고 viewport 주변의 문단 범위 및 해당 표 bbox만 계산한다. 이미 그린 범위 안에서는 재조회하지 않고 범위 밖 스크롤에서 갱신하며, 구역·문단 순서를 검증할 수 없으면 전체 범위를 사용한다. 원래 선택의 복사·삭제·Undo와 확대·두 쪽 보기, 뒤로 밀린 표의 범위도 검사했다.
- 최신 devel의 기존 WASM 패키지를 공급하여 macOS Chrome headless에서 긴 선택 E2E 49 assertion, selection-layout 278, control-only 표 4, 행 삭제 9, 본문 서식 15 assertion에 성공했다. TypeScript·npm build·manifest 241/241·npm test 3,047 PASS, 2 skip.
- `select-all-cmd-a`는 원판과 후보에서 포커스 대상 동일한 1건 실패(62 PASS), `issue-4272-nested-cell-text-selection`은 output 디렉터리를 올바르게 준비한 뒤에도 양쪽에서 내부 클립보드 생성 assertion 동일 실패다. 후보에서 새로 발생한 차이는 확인되지 않았다. 긴 선택의 복사·삭제·Undo는 추가 E2E에서 실제 성공했다.
- 저장소의 77·157·151·215쪽 문서를 실제 Chrome에서 전체 본문 선택 후 음영 갱신했다. 후보의 `updateSelection`은 각각 8.7·4.6·8.3·6.1ms, 실제 음영 36·13·106·63개였다. 동일 문서에서 전체 텍스트 rect 조회만 별도로 잰 값은 199.8·563.9·392.2·655.6ms였으며, 이 값은 작성자가 기록한 기존 키 입력 Event Timing 전체값과 측정 범위가 다르다. [실측](../assets/issues-oldest-batch25-20261223/pr10683/selection-performance.json) · [로컬 검사](../assets/issues-oldest-batch25-20261223/pr10683/local-validation.json).
- 원 PR 정확한 head의 [CI](https://github.com/edwardkim/rhwp/actions/runs/51224455214) · [Canvas visual diff](https://github.com/edwardkim/rhwp/actions/runs/51224455063) · [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/51228279466) 성공. 성공 20, 생략 20, neutral 1. [원 PR CI 기록](../assets/issues-oldest-batch25-20261223/pr10683/original-ci.json).
- Studio 선택 음영만 변경되어 공식 PDF 정본 비교의 조판·출력 경로에 영향이 없다.

## 최종 통합 후보 재검증

#10678을 보정하고 새롭게 빌드한 WASM으로 동일 E2E 5개를 다시 실행했다. 긴 선택 49, selection-layout 278, control-only 표 4, 표 행 삭제 9, 본문 서식 15 assertion 모두 성공했다. [새 WASM SHA 및 결과](../assets/issues-oldest-batch25-20261223/pr10683/fresh-wasm-e2e.json).

## Merge 후 contributor PR comment 계획

#10683의 원 head와 체리픽 커밋, 최신 통합 후보의 실제 CI 및 검증 결과를 링크한다. 긴 선택 음영만 바뀌었고 네 실물 문서의 측정 범위와 값을 설명한다. 두 기존 E2E 실패의 동일 기준 재현과 성공한 기능 검사를 명시하고, 제품 메인터너 보정 없이 승인한 판정과 #10682 해결을 알린다. 통합 PR 병합 확인 뒤 원 PR에 검토 댓글을 게시하고 종료한다.

개발 Vite의 기본 alias가 루트 `pkg/`를 읽는 것을 확인하고, 브라우저 실제 WASM 응답의 SHA-256 대조를 활성화한 뒤 위 5개 E2E를 재실행했다. 6개의 브라우저 수신 기록 모두 새 빌드 SHA와 일치했다. 기존 지침의 `public/` 자동 동기화 설명은 현재 wrapper와 달라 AGENTS.md·CLAUDE.md를 실제 개발/배포 경로에 맞게 정정했다.
