# #11291 수행계획 — input-handler 분할 2라운드

2027-01-01, base `e88f5eb739`(devel 선두, 1라운드 병합). 브랜치
`task/11291-input-handler-split-r2`. 시작 수치 5,995줄. 목표 **5,300줄 이하**.

## 1. 커밋 계획(군집 실사 기반)

| 커밋 | 축 | 대상(줄수 실사) | 모듈 |
| --- | --- | --- | --- |
| R2-1 | 클립보드/개체 편집 | performCopy(5061)·copySelectedObject·performCut·cutSelectedObject·deleteSelectedCellBlock — 5061~5423 연속 ~363줄 | 신설 input-handler-clipboard.ts |
| R2-2 | 서식 복사/붙여넣기 | performFormatPaste(5424~)·copyFormatAtCursor·hasCopiedFormat(4396) ~90줄 | 기존 format 합류 |
| R2-3 | undo/선택 복원 | handleUndo·handleRedo·restoreSelectionAfterUndo/Redo — 2071~2310 ~240줄 | 신설 input-handler-undo.ts |
| 보류 | 캐럿/선택(updateCaret·updateSelection·emitCursorFormatState) | 분산·cursor 핵심 결합 — 수치 확인 후 3라운드 판단 | — |

## 2. 규약(1라운드 확정분 계승)

- 순수 이동: `export function x(this: InputHandler, …)` + 위임 래퍼, **본문
  바이트 불변**, 드러난 private 접근은 @internal public, 원장 합계 보존 갱신.
- clipboard-object-cut-safety fixture: 이동 멤버는 **기본 추출(실체)**로
  되돌리고, picture 위임이 의도인 deleteObjectControl만 includeDelegates 유지
  (이름별 옵션 분기). sandbox 파라미터 집합은 본문 불변이라 기존과 동일.
- format-paste-command.test의 input-handler 전문 정규식(hasCopiedFormat 등)은
  N1 추출기/corpus 기반으로 동반 갱신.
- 각 커밋 tsc 0·전체 npm test. 라운드 말 edit-pipeline 49 e2e·studio build.

## 3. 비범위

캐럿/선택 군 이동, cursor.ts 분할, 로직 변경. PR 생성은 별도 승인.
