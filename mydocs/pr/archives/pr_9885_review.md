# PR #9885 리뷰 — Studio 안쪽 표 편집

## 최종 판정

승인. 안쪽 표 편집 명령, Tab·F5·Undo/Redo와 두 저장 형식을 확인했다.

최종 통합 코드 `b454cc204a2313ddbf70f38b4df6a2c14e763137`를 검증했다. 필수 원격 CI를 확인한 뒤 병합한다.

## 접수 정보

[원 PR #9885](https://github.com/edwardkim/rhwp/pull/9885) · pblsketch · devel · reviewer jangster77. 원 head `80497ee0bd75d2752a8e82194570312d5cb9d207`를 `9bbf58dbcc`으로 충돌 없이 적용했다. #9754에서 들어온 엔진의 경로 기반 API를 Studio에 연결한다.

## 변경과 검토 범위

Studio가 커서, 셀 블록, 표 개체 선택의 전체 경로를 전달한다. 행·열 삽입과 삭제, 병합과 분할, 표·셀 속성 및 테두리·배경이 안쪽 표에 적용된다. 대상 경로를 지원하지 않는 명령은 실행 전에 차단한다. 마지막 셀에서 Tab을 누르면 안쪽 표에 새 행을 만들고 첫 셀로 이동한다.

## 검증 입력과 결과

| 경로 | 검사 |
| --- | --- |
| 기준 devel의 엔진 계약 보존 | `issue_9146_nested_table_bypath` 11건이 통과했다. 한 단계 경로와 기존 API의 일치, 잘못된 경로의 무변경, 글자처럼 취급한 중첩 표의 높이·뒤 문단 위치 갱신을 포함한다. |
| 실제 WASM을 쓰는 Studio 회귀 | 안쪽 표만 바꾸는 행·열, 병합·분할, 셀·표 속성, 블록·개체 선택, 삭제와 지원 범위 밖 명령의 차단. |
| Chromium의 Studio | 합성 3×3 바깥 표와 2×2 안쪽 표에서 Tab 행 추가, 새 셀의 캐럿, Undo/Redo, F5 블록 합치기를 확인했다. 기존 공개 `samples/exam_social.hwp`의 블록 동작도 확인했다. |
| 반복 저장 | 실제 WASM으로 편집한 중첩 표를 HWP·HWPX 각각 두 번 저장하고 다시 열어 안쪽 구조·속성 및 바깥 표의 값을 대조했다. |

[통합 검증 영수증](../assets/issue9878_storage_integration/validation.json) · [중첩 표 편집 화면](../assets/issue9878_storage_integration/studio-nested.png)

사용자 명령이 전달하는 편집 대상과 저장 데이터가 바뀐다. 자동 조판 및 Print 렌더러를 변경하지 않으므로 Print PDF·Visual Sweep은 범위에 해당하지 않는다.

[#9146](https://github.com/edwardkim/rhwp/issues/9146)과 [#8138](https://github.com/edwardkim/rhwp/issues/8138)의 엔진 경로 API는 앞서 반영됐다. 이번 검증에서 남아 있던 Studio의 잘못된 편집 대상과 미지원 명령 차단을 확인했다.

[정책·회귀·입력 검증 영수증](../assets/issue9878_storage_integration/validation.json)

## Merge 후 contributor PR comment 계획

Chromium에서 확인한 Tab·F5·Undo/Redo, 양 형식의 반복 저장 결과, 통합 커밋 SHA로 고정한 중첩 표 화면을 남긴다.
