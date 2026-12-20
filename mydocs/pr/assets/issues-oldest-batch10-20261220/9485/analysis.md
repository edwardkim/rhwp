# #9485 HWP3 외부 길이와 점 개수의 할당 경계

기준 devel `4c2b23ac86`. 원 신고의 fuzz 로그에는 함수명이 없으므로 같은 crashing input을 단정하지 않는다. 현재 `Hwp3DrawingPolygon`, `Hwp3DrawingCurve`, `Hwp3DrawingExtendedPolygon`의 `point_count`는 256 MiB라는 바이트 상한과 직접 대조된다. 최대 허용값 268,435,456개 × `[i32; 2]` 8바이트 = 2 GiB의 `Vec::with_capacity` 요청이 실제 입력을 읽기 전에 발생한다. 신고된 단일 할당 크기와 같은 유효한 반례다. 또한 가변 record의 길이가 상한 안이어도 잘린 입력에서 길이 전체를 먼저 할당한다.

점을 실제 읽은 뒤에만 보관하고 점 및 확장 속성의 전체 바이트 크기를 할당 상한에 대조한다. 길이 지정 record도 실제 읽은 바이트만 누적하며 truncated 입력은 기존 오류 처리 계약대로 반환한다. 정상 polygon, curve, extended polygon과 HWP3 원본의 파싱을 회귀에서 함께 확인한다.

## 집중 검증

2026-12-20 macOS에서 공용 `target/pr-review`, `release-test` 프로필과 사용자 글꼴 파일 및 개인 Font Registry 접근을 차단한 프로세스 프로필로 실행했다. 신규 `issue_9485_hwp3_record_allocation` 2건과 기존 `issue_9032_hwp3_date_code_hchars` 1건이 통과했다. `samples/hwp3-*.hwp` 중 HWP3 파일 헤더가 있는 17종의 `info --json` 결과를 고정 devel 실행 파일과 통합 후보에서 각각 비교했고 전체 17종이 일치했다. 이 비교는 문서 정보와 파싱 성공 여부를 확인하며 전체 조판·시각 검증을 대체하지 않는다. 로그와 비교 JSON은 `output/pr-review/issues-oldest-batch10-20261220/`에 보존했다.
