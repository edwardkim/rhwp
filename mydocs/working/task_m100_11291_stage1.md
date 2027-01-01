# #11291 수행계획 — input-handler.ts 분할 1라운드

2027-01-01, base `7f46aab81a`(devel 선두, #11259 캠페인 완결 직후).
브랜치 `task/11291-input-handler-split-r1`.

## 1. 실측과 목표

input-handler.ts 7,396줄(클래스 메서드 ~318개, 본문 ~5,462줄). 1라운드 목표
**6,000줄 이하**. sibling 합계 현황: keyboard 2,946·mouse 2,623·text 1,329·
picture 1,279·table 1,051·connector 262.

## 2. 방법 — #11259가 확보한 관례의 연장

- 기능군당 커밋 1개: 대상 메서드들을 새/기존 sibling 모듈의
  `export function x(this: InputHandler, ...)`로 **순수 이동**하고 클래스에는
  위임 래퍼(`x(...) { return _mod.x.call(this, ...); }`)를 남긴다.
  호출부 무변경·로직 무변경. top-level 상수·helper는 모듈로 동반 이동.
- 이동으로 드러나는 private 접근(TS2341)은 F2 관례(@internal 마커 public)로,
  타입 결손은 실재 정합으로만 처리한다(발명 금지).
- **사전 스캔**: 각 커밋 전에 대상 멤버 이름을 tests·e2e에서 전수 검색 —
  소스 추출 테스트는 동반 갱신(추출 경로가 새 모듈로 바뀌는 경우 포함),
  판단이 필요한 것은 이동 보류(#11253·#11259 반복 교훈의 체크리스트화).

## 3. 커밋 계획(이동량 순)

| 커밋 | 축 | 대상(대표) | 새/기존 모듈 |
| --- | --- | --- | --- |
| S1 | 배치 | finishTextboxPlacement·showTextboxPlacementOverlay·finishPolygonDrawing·폴리곤/글상자 배치 상태 보조 | 신설 input-handler-placement.ts |
| S2 | 드롭 삽입 | insertDroppedImageAtClientPoint·fitDroppedImageSizeRaw·availableDropWidthPx 등 top-level 포함 | input-handler-placement.ts |
| S3 | 서식 | FORMAT_COPY_* 상수 3군·pickDefined·applyHangingIndentAtCursor·getParaFormatTargetsForRange | 신설 input-handler-format.ts |
| S4 | 셀블록/개체 편집 | deleteSelectedCellBlock·cutSelectedObject·copySelectedObject 연접부 | 기존 table/새 모듈 판단 |
| S5 | (수치 확인 후) 캐럿/선택 — cursor 결합도가 높아 1라운드 보류 가능 | updateSelection·updateCaret·emitCursorFormatState | 판단 유보 |

각 커밋: tsc 0 → 전체 npm test → 커밋. 라운드 말: edit-pipeline 49 +
글상자/그림/표 도메인 e2e + studio build + renderer-contract·sweep 바인딩.

## 4. 비범위

로직 변경·시그니처 개선·이중 디스패치 해소(래퍼 유지), cursor.ts 분할,
keyboard/mouse 등 기존 sibling의 재분할. PR 생성은 별도 승인.
