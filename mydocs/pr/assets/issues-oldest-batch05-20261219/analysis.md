# 오래된 열린 이슈 다섯 번째 묶음의 재현과 원인 분석

검토 기준은 최신 devel `0846847824ee07b2bf28b709d9ab077ff9a8ae99`이다. 열린 순서의 열 건을 검토했다. 비교용 실행 파일은 실제 제품 소스가 동일한 `88150a60c0efd2bf0a71245338fe3e0f6bf111f8`에서 생성했고, 검토 기준과 실행 소스 사이에 제품 코드 변경이 없음을 확인했다. 신고 원본의 입력과 독립 Print PDF는 별도 해시를 기록한다.

## #7625 — 서로 다른 앵커 기준의 글뒤 개체 순서

작성자가 공개한 합성 HWPX에서 용지 기준 표(글뒤, zOrder 0~5)와 문단 기준 직인(글뒤, zOrder 6)이 겹친다. 실제 한컴 2024 Hancom PDF Print에서 직인은 표 위에 보인다. 기존 레이아웃은 본문 Column의 그리기와 용지 기준 개체의 그리기를 서로 다른 그룹으로 처리해 직인이 흰 표 배경에 가려진다. 원 작성자의 공개 구현 `1c762317028cba61f7488127e299f3c1f01c95f3`을 현재 공통 paint 순서 구조에 적용했다. 같은 글앞·글뒤 면에 놓이는 본문 직속 비 TAC 그림·표의 문서 주소, 그림 테두리, 캡션 소유권, 본문 clip을 보존하고 용지 기준 개체와 같은 순서 축에 배치한다.

원본 두 쪽과 독립 한컴 2024 Print는 `samples/issue7625`, `pdf/issue7625`에 보존했다. [출력 영수증](print-receipts.json)은 전처리 없음 및 실제 인쇄 경로를 기록한다. 새 구조 회귀는 2쪽 직인 하나가 zOrder가 작은 용지 기준 표들보다 높은 순서임을 확인한다.

## #7634 — 문단 병합의 끝 글자 모양 참조

신고자의 control-only 예를 그대로 실행하면 끝의 글자 모양 참조 `(24,49)`와 다음 문단 시작 참조 `(24,22)`가 같은 위치에 남았다. 실제 결합 경계부터 붙이는 문단의 참조가 소유하도록 하고 끝 위치의 오래된 참조를 제거한다. 다음 문단의 첫 참조 상속 규칙과 동일 위치의 최종 참조를 보존한다. 붙이는 문단에 참조가 없을 때는 기존 상속 상태를 유지한다. 세 단위 검사는 신고 사례, 첫 참조가 0보다 큰 입력과 중복 참조, 참조 없이 상속하는 경우를 포함한다.

## #7636 — 명시적 문단 앞 쪽 나눔 해제

기존 WASM 공개 메서드 목록에 `clearPageBreakAtParagraphStart`가 없었다. 명시적 0x04 비트만 제거하고 기존 HWP/HWPX parser의 공통 break 분류 및 문단 재조판을 재사용한다. 동시 단·구역·다단 비트와 자연 쪽 경계의 소유권을 보존한다. 반복 호출은 false를 반환하고 문단은 병합하지 않는다. 기존 #7218 합성 입력의 쪽 나눔 해제, HWP/HWPX 저장 후 재열기, 동시 비트 및 잘못된 주소를 검사한다.

집중 회귀 테스트는 최소 글꼴 격리 환경에서 8건 모두 통과했다. 전쪽 시각 비교와 최종 전체 검증 결과는 별도 최종 검토 기록에 둔다.

## 다른 일곱 이슈의 현재 상태

| 이슈 | 재현 결과 및 판정 |
| --- | --- |
| #7632 | `106a5cf1921c9572ea6bdd5adb1079f931baf1f1`에서 기존 표 외곽 폭 보존 수정이 반영됐다. 신고자의 합성 API 재현에서 행 삭제 후 48,000 HU이며 HWP/HWPX 각 두 차례 재저장 후에도 유지됐다. 기존 해결 확인. |
| #7637 | `b96229c141d0b16a511a8b26c1fc4dae2f5eabe0`의 중첩 표 문단 서식 경로가 현행 devel에 있다. 실제 Studio의 depth 2/3 선택, 범위, 캐럿, 캡션, Undo/Redo 및 HWP/HWPX 저장 runner 통과. 기존 해결 확인. |
| #7639 | 5,277행, 52,694셀 원본의 최신 WASM 페이지 수 162로 기존 한컴 162쪽과 일치한다. 로딩 5.27~6.52초, 편집 deferred 입력 17.8ms, 동기식 flush 3.81초 관측. #7877·#7897에서 해결한 부분과 남은 동기 재조판 성능은 구분한다. 원 이슈의 후속 추적은 유지한다. |
| #7666 | 신고자 fork와 원본·대조군 URL이 404다. 동일한 그림 속성과 저장 줄 정보가 없는 별도 합성 재현에서는 한컴과 RHWP 모두 2쪽이나 분할 위치가 다르다. 신고자가 비교한 3쪽 원본과 동일 원인인지 확인되지 않으므로 원본 확보 전 이 결함의 해결을 선언하지 않는다. |
| #7683 | 비공개 원본이 없고 보고된 분할 표의 그림 위치를 독립 한컴 결과와 대조할 수 없다. |
| #7684 | 네 비공개 문서의 실제 입력과 출력 증거가 확보되지 않았다. |
| #7688 | 여러 backend의 추적 항목과 진행 중인 관련 이슈를 포함한다. 단일 확정 결함의 해결 범위를 특정할 수 없다. |


## #7636 실제 한컴 재저장·Print 검증

기존 #7218 합성 marked fixture에는 앞 세 문단의 저장 vertpos가 모두 0인 캐시와 뒤 두 문단의 편집 생성 위치가 섞여 있었다. pageBreak만 직접 0으로 바꾼 devel 진단본은 81.18%였으며, 후보의 같은 입력에서 API 호출·저장 후 출력과 RGB 픽셀 차이는 0이었다. 새 독립 Print에서도 같은 81.18%였으므로 API가 새 시각 하락을 만든 것은 아니다. 이 기존 저장 줄 상태는 [devel 진단](issue7636/diagnosis/base-bit-only-review-001.png)과 [overlay](issue7636/diagnosis/base-bit-only-overlay-001.png), [후보 review](issue7636/diagnosis/candidate-review-001.png)와 [overlay](issue7636/diagnosis/candidate-overlay-001.png)에 보존했다.

같은 marked HWPX를 실제 한컴 2020으로 HWP 저장한 [원본](issue7636/inputs/marked-hancom-2020.hwp)의 [저장 영수증](issue7636/hancom-save-receipt.json)을 확보했다. fresh WASM API로 쪽 나눔을 해제해 2쪽→1쪽, 반복 호출 false를 확인했다. HWP·HWPX 각각 두 차례 저장·재열기를 실행했다. [HWP 저장본](issue7636/inputs/cleared-2.hwp)과 [HWPX 저장본](issue7636/inputs/cleared-2.hwpx)을 같은 한컴 2020 Hancom PDF Print로 인쇄했다. 실제 Native·fresh WASM 모두 각 저장본의 전쪽 100.00%였다. 기존 합성 자료에서 진단한 저장 줄 문제와 실제 정상 한컴 저장본의 API 동작을 함께 명시한다.

## #1017 회귀 검사 소비 경계

최소 글꼴 전체 nextest는 15,538건 중 15,537건 통과, #1017의 검사 도우미 한 건 실패였다. 본문 직속 개체가 원래 clip을 보존하는 과정에서 기존 layer tree의 clipPath 노드가 노출됐다. 도우미가 clipRect만 순회하고 clipPath를 거절했다. 실제 PageLayerTree에서 워터마크는 기존과 동일한 seq 127, behindText, image/png이고 첫 textRun 뒤에 존재한다. CanvasKit replay plane 검사도 유지된다. [base layer 순서](issue1017/issue1017-base-layer-order.json)와 [후보 layer 순서](issue1017/issue1017-candidate-layer-order.json).

복학원서의 독립 한컴 2020 Hancom PDF Print를 다시 산출했다. 실제 표시 글꼴과 결측 기호 공급을 동일한 개별 프로그램으로 고정하고 Native 98.98631%, fresh WASM 98.95150%를 확인했다. 각 backend의 base·후보 PNG 해시는 같고 RGB 픽셀 차이는 0이다. [비교](issue1017/comparison.json), [Native review](issue1017/native/review-001.png)·[overlay](issue1017/native/overlay-001.png), [fresh WASM review](issue1017/wasm/review-001.png)·[overlay](issue1017/wasm/overlay-001.png).

기존 검사의 목적과 기대값을 그대로 유지하고 두 종류의 clip 노드를 순회하도록 도우미만 보완했다. 해당 두 검사 모두 다시 통과했다. 제품 소스는 변경하지 않았다.
