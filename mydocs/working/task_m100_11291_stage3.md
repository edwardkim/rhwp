# #11291 input-handler 분할 3라운드 수행계획 (2027-01-01)

base: `9427483f75`(2라운드 병합 직후 devel). 브랜치 `task/11291-input-handler-split-r3`.

## 1. 대상 — 캐럿/선택 군(2라운드 보류분)

| 멤버 | 위치 | 크기 | this 표면 |
| --- | --- | --- | --- |
| emitCursorFormatState | 1817 | 66줄 | 9개 |
| updateCaret | 2943 | 80줄 | 15개 |
| updateSelection | 3223 | 121줄 | 7개 |

→ 신설 `input-handler-caret.ts`. 목표 **5,476 → ~5,200줄**.

## 2. 결합 실사 판정 (보류 사유 해소)

- this 표면은 넓으나 전부 클래스 멤버 소비 — 순환 임포트·상태 구조 변화 없음.
  호출 86+13+4곳은 전부 `this.x()` → **래퍼 유지로 호출부 무변경**(R1·R2 규약 동일).
- private 공개 전환 8개: adjustExitedFieldEndCaretRect·
  checkTransparentBordersTransition·compositionOverlayStartRect·
  scrollCaretIntoView·bodyTableRectsInRange·firstPageOfParagraph·
  getVisiblePages·lastCellKey (@internal 마커, #11259 관례).
- 테스트 참조 15파일 — N1 추출기(engineMemberSource)가 input-handler 계열
  전 파일을 탐색하므로 대부분 무갱신 통과 예상. 잔존 원문 서명·indexOf 꼴만
  선별 전환(R2 방식).

## 3. 규약(1·2라운드 계승)

`export function x(this: InputHandler, …)` + 클래스 위임 래퍼, 본문 바이트
불변, 뮤테이션 원장 합계 보존, 커밋마다 tsc 0·npm test 전체, 라운드 말
edit-pipeline e2e 49건·studio build. 조판·렌더링 비접촉(Visual Sweep 비해당).
