# #11259 설계 — this 계약 타입화 캠페인 (stage2)

2027-01-01. stage1 §4의 판정(삭제 전제 붕괴)에 따른 재설계. 이슈 재정의 게시 완료.

## 1. 실측 기반

- `this: any` 함수 127개 / 7파일: keyboard 30 · mouse 28 · picture 24 · text 20 ·
  table 17 · connector 7 · table-relocate 1.
- 클래스 쪽 패턴: `private x(...) { _module.x.call(this, ...) }` 래퍼가 디스패치
  표면. sibling 교차 호출은 `this.x(...)`(any 경유)라 컴파일러가 못 본다.
- TS6133 111건 = 이 사각지대의 지도(stage1 소비자 지도 실측 53/53).

## 2. 설계 결정

- 계약 타입은 별도 인터페이스가 아니라 **`this: InputHandler` 직접 지정**을
  기본으로 한다. 이유: sibling이 소비하는 this 표면은 111건 외에도 wasm·
  eventBus·cursor 등 수백 멤버라 별도 인터페이스는 중복 선언 지옥이 된다.
  대가: private 멤버 접근이 TS2341로 드러난다 — 이것이 **의도된 산출물**
  (공개 필요 표면의 정확한 목록)이다.
- 드러난 소비 멤버는 `/** @internal sibling 계약 */` 주석과 함께 public 화한다
  (런타임 무변경·타입 전용). noUnusedLocals 는 private 만 검사하므로 이 과정만으로
  해당 진단은 소거되지만, 침묵이 목적이 아니라 **추적 가능성**이 목적이다 —
  F3에서 교차 호출을 직접 import 로 바꿔 래퍼 실참조를 복원해야 진짜 미사용이
  컴파일러로 식별된다.
- 단계별 PR 분리(F1 파일럿 → F2 파일별 전환 → F3 래퍼 정리 → F4 플래그 상시화).
  각 단계 tsc·전체 npm test, 최종 edit-pipeline 49 e2e + ci.yml Frontend 레인.

## 3. F1 파일럿 범위 (이번 구현 요청)

- `input-handler-connector.ts`의 7개 함수를 `this: InputHandler`로 전환.
- TS2341 목록을 실측해 공개 전환 멤버를 최소 집합으로 확정(@internal 주석).
- 전환 비용(함수당 수정량·연쇄 오류 유형)을 기록해 F2 계획의 입력으로 삼는다.
- 게이트: tsc 0 · npm test 전체 · connector 관련 e2e(connector-midpoint 등) CDP 실행.

## 4. 위험

- public 화로 겉보기 API 확대 — studio 내부 모듈이므로 수용하되 @internal 로 표식.
- input-handler 는 대형 파일이라 동시 진행 PR과 rebase 마찰 — 단계 PR을 작게 유지.

## 5. F1 파일럿 실측 (2027-01-01)

| 항목 | 실측 |
| --- | --- |
| 전환 | connector 7함수 `this: any`→`this: InputHandler` + `import type` 1줄(타입 전용이라 순환 무해) |
| 드러난 private 접근 | TS2341 27곳 / **고유 12멤버** — 코어 인프라 8(wasm·container·eventBus·virtualScroll·viewportManager·cursor·caret·selectionRenderer) + connector 상태 3 + 메서드 1(renderPictureObjectSelection) |
| 처리 | 전원 `/** @internal sibling 계약(#11259) */` + public (생성자 파라미터 프로퍼티 5·필드 6·메서드 1) |
| any가 숨긴 타입 결손 | TS2339 4곳 — `ShapeProperties`에 Rust가 실제 방출하는 `scInstId`(object_ops/shape.rs)·`instanceId`(object_ops/common.rs) 선언 부재 → 실재 정합 보강 |
| 연쇄 인자 타입 오류 | 0건 |
| 게이트 | tsc 0 · npm test 3,153/3,153 · connector-midpoint e2e 종료 0(두 시나리오 확인) |

### F2 계획 입력

- 비용 패턴: 함수당 전환은 기계적, 비용의 본체는 "드러난 멤버의 공개 판정"이다.
  코어 인프라 8종은 전 파일 공유라 F2에서 재등장 비용 0 — 파일이 늘수록
  신규 공개 멤버는 해당 모듈 상태·헬퍼로 수렴할 것.
- any가 숨긴 타입 결손(이번 ShapeProperties류)이 파일마다 소수 나올 것으로
  예상 — 각각 Rust 방출처 대조로 실재 정합만 허용(발명 금지).

## 6. F2 완료 실측 (2027-01-01)

`this: any` **127→0건**. 파일별 커밋(각 tsc 0·npm test 3,153 녹색):

| 파일 | 함수 | 신규 공개 멤버 | any가 숨긴 실재 정합(대표) |
| --- | --- | --- | --- |
| connector(F1) | 7 | 12 | ShapeProperties.scInstId/instanceId(Rust 방출 대조) |
| table | 17 | 27 | tableRef.path(#7189)·pendingEnterCellHit·controlIdx 레거시 폴백 보존 |
| picture | 24 | 10+2 | ControlLayoutItem x1~y2·cellPath, resizeTransformJournal·rotationAngle·dropXY, expando 선언, multiRefs type 좁힘 |
| mouse | 28 | 56+1 | findPictureAtClick 반환을 모듈 정본 타입으로, connectorStartRef 필드명 교정(index), hyperlinkHover expando |
| keyboard | 30 | 37+2 | CursorState.rect 공개, findNearestControlBackward 반환 실재(place류 forward 전용 → Partial 합류) |
| text | 20 | 28+1 | focusTextarea(DeleteHost), _iosAnchor 단언, Boolean→!= null 내로잉형 |
| table-relocate | 1 | 0 | — |

- 공개 멤버 누적 약 180(중복 제외, 전부 `@internal sibling 계약(#11259)` 마커).
  다른 클래스 3건 포함(TableObjectRenderer.layer·CursorState.rect·
  tableBboxFetchFailures는 TableBboxCacheHost 구조 요구).
- 동작 보존 규칙 준수: strict null 노출 지점은 `?.` 금지, `!` 단언으로 any 시절
  의미(널이면 throw) 유지. 가드 확정 지점만 국소 단언·캐스트(각 주석).
- 화이트박스 추출 테스트 ~17파일의 private 서명 문자열 갱신. 오치환 1건
  (style-dialog 동명 멤버) 즉시 복원 — 치환 전 대상 파일 검증 교훈.
- 최종 게이트: tsc 0 · npm test 3,153/3,153 · **edit-pipeline e2e 49/49** ·
  renderer-contract 계약 로드 통과 · studio build OK · connector-midpoint e2e.
  textbox-picture-ops-1273의 FAIL 1은 변경 제외 상태에서도 동일한 기존 현상.

F3(래퍼 직접 import 전환·진짜 미사용 식별)·F4(플래그 상시화)는 후속 PR.
