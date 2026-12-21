# PR #10606 리뷰 — 본문 다문단 글자 서식 배치

## 최종 판정

**승인.** 실제 편집·되돌리기·재저장과 Studio 검사를 통과했다.

## 접수 정보

| 항목 | 값 |
| --- | --- |
| 원 PR·작성자·base | [#10606](https://github.com/edwardkim/rhwp/pull/10606) / holelung / devel |
| 원 head | `f39f4d0d9c207d6e91fde66e60885a32e8e05f8d` |
| 통합 기준 | `f6b98eddf30265ef308cd05471065ca655442e9b` |
| 통합 제품 후보 | `0002ca6849018a194b892136a215c3c28455ee46` |
| reviewer | jangster77 |

## 변경과 검토 범위

본문 다문단의 적용·실패 복구·Undo/Redo를 한 번의 batch로 처리한다. 같은 문단 하나의 편집과 셀 내부 기존 동작을 보존하고 HWP·HWPX에 반복 저장하고 재열기한 결과를 확인한다.

## 검증 입력과 결과

이 PR의 변경은 Studio command 호출 순서와 편집 성능이다. 시각 비교는 통합 제품의 다른 조판 변경에서 수행하며, 이 PR은 새 문서 실사용 E2E와 unit·typecheck·build로 확인한다.

실제 fresh WASM Studio E2E 15개 assertion 통과. 본문 다문단 batch 호출·한 문단 개별 호출·Undo/Redo·HWP/HWPX 저장과 재저장 후 재열기를 확인했다. Studio unit 3,002건 통과·2건 skip, TypeScript 및 제품 빌드 통과.

## 시각 증적과 남은 차이

제품의 조판·렌더링 producer 변경은 다른 원 PR에서 검증했다. #10606은 실제 편집 명령 및 반복 저장 검사로 판정한다.

## Merge 후 contributor PR comment 계획

병합 SHA 고정 Native/fresh WASM raw·review·overlay 이미지와 원 PR 주장 보존 여부, 메인터너 보정 근거가 있는 경우 그 근거를 한국어 존댓말로 게시한다. 실제 CI의 성공 여부 및 최신 devel 반영을 확인한다.
