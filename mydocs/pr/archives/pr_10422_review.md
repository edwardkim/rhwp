# PR #10422 검토

[원 PR](https://github.com/edwardkim/rhwp/pull/10422)의 head `ad8c250366eecdf8c2a8ac90a6a66dc75a8a9202`를 고정했습니다.
통합 순서는 23번째입니다.

## 제출 변경과 검증 범위

문단 끝을 넘겨 입력해도 실제 삽입 위치와 붙여넣은 서식이 유지된다.

- 확인 대상은 본문과 표 칸, 각주 경계, HWP/HWPX 두 번 저장과 페이지 국소 편집입니다.
- 충돌을 해소한 파일은 `src/document_core/commands/text_editing.rs`입니다.

## 적용 커밋

- `88d0b55998e7` → `7dbc6533a767`
- `ad8c250366ee` → `bb1d59536b4d`

## 확인한 통합판 산출물

기준 `devel`은 `5f84083f1ebb7e243411576c63543c8a8c3460e6`이고 검증한 통합판은 `a7c5e280b5ee2b39eddd06d05e5f277b3446a270`입니다.

## 판정

**메인터너 보정 후 승인**

쪽 국소 편집과 실제 삽입 위치 반환을 합쳐 본문과 셀의 반환 좌표, 각주 경계, HWP·HWPX 두 번 재저장이 같이 통과했습니다.

### 확인한 Rust 검사

- `tests/cases/insert_offset_past_end.rs`의 8건이 통과했다.

[공통 검증 기록](../assets/integration_20261217_unassigned/README.md)

## Merge 후 contributor PR comment 계획

- 원 head `ad8c250366eecdf8c2a8ac90a6a66dc75a8a9202`의 판정과 실제 확인 범위를 남깁니다.
- 병합한 [통합 PR #10440](https://github.com/edwardkim/rhwp/pull/10440)와 [제출 head CI](https://github.com/edwardkim/rhwp/actions/runs/49896522631)를 연결합니다.
- 지정 리뷰어의 Comment 리뷰가 남고 리뷰 요청이 해소됐는지 확인한 뒤 원 PR을 종료합니다.
