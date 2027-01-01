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

## 4. R2 결과 (2027-01-01)

| 커밋 | 내용 | 수치 |
| --- | --- | --- |
| R2-1 `75be23cf25` | 클립보드/삭제 8멤버(실사로 paste·delete 3멤버 확장) → clipboard 신설. 안전망 fixture 이름별 분기(위임 그래프 검사는 deleteObjectControl만) | 5,995→5,682 |
| R2-2 `df20390ecf` | 서식 복사/붙여넣기 3멤버 → format 합류(corpus형 핀은 무갱신 통과) | →5,642* |
| R2-3 `256b36c890` | undo/이력 복원 6멤버 → undo 신설. 로컬 methodBlock 3종을 비엔진 보존형으로 재정의 | →**5,476** |

(*중간 수치는 근사 — 최종 실측 5,476.)

**2라운드 목표(5,300 이하) 근접 미달 — 5,476(-519, 누적 7,396→5,476, -26%).**
캐럿/선택 군(updateCaret·updateSelection·emitCursorFormatState ~270줄)은 계획
대로 보류 범위였으나, 이동 시 5,200대 진입 가능 — cursor 결합 실사 결과에
따라 이번 브랜치에서 추가할지 3라운드로 넘길지 판단 여지.

게이트: 커밋마다 tsc 0·npm test 3,153. 최종 edit-pipeline e2e 49/49·
studio build OK. 원장 합계 보존(ih 14·clipboard 10·undo 0·format +0).
