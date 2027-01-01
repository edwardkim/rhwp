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

## 4. 1라운드 결과 (2027-01-01)

| 커밋 | 내용 | 수치 |
| --- | --- | --- |
| S1 `620985347d` | 배치 8메서드+오버레이 helper → placement·overlay-svg 신설 | 7,396→6,976 |
| S2 `d6a699019c` | 드롭 삽입+top-level helper → drop 신설 | 6,976→**6,840** |

**목표 6,000 미달(-556 달성, -840 잔여)** — S3·S4를 실측 근거로 보류했다:

- **S3(서식, ~700줄) 보류**: 착수 후 화이트박스 추출 계약이 **7파일·25단언**에
  밀집(혼재 추출·정규식·경로·상호 호출 형태가 뒤얽힘)함을 실측. 드립식 동반
  갱신이 손실을 키워 #11253 교훈대로 **전량 리셋**(S1·S2 커밋 상태로 0-diff
  복귀, 3,153 녹색 재확인). 이동 자체보다 "테스트 계약의 모듈 경로 내성화"가
  선행돼야 한다.
- **S4(셀블록/개체 편집) 보류**: clipboard-object-cut-safety(단언 35건의
  잘라내기 안전망)가 copy/cut 군집을 eval 연결 실행으로 추출 — 핵심 안전망
  재작성 없이는 이동 불가. 군집도 비연속(4442/5781·5900/6023).
- S5(캐럿/선택)는 계획대로 유보.

### 후속 제안(2라운드 설계 입력)

1. **추출 계약 내성화 선행 라운드**: 해당 테스트들이 "파일 경로+가시성 서명"
   대신 공용 추출 helper(멤버명만으로 클래스/모듈 양쪽 탐색)를 쓰게 리팩토링
   → 이후 S3·S4 이동이 테스트 무갱신으로 가능해진다.
2. 또는 저위험 소형 군집 추가 발굴로 수치 보완.

게이트(현 head): tsc 0 · npm test 3,153/3,153 · (S1·S2 커밋별 게이트 기록은
각 커밋 메시지) · edit-pipeline e2e는 PR 전 최종 head에서 재실행 예정.
