# #10231 5단계 — 거대 셀 작업량과 release 비교

#1949에서 전쪽 SVG를 만들 때 쪽별로 같은 거대 셀을 다시 계산하면 작업량이 증가한다.
공개 HWPX의 `section0.xml`에서 셀에 직접 속하는 문단을 세면 가장 큰 셀은 2,507개이고 전체는 2,773개다.
캐시를 채우는 최초 작업과 같은 셀의 반복 수행을 구분하기 위해 처리한 문단 수를 확인한다.
기존 쪽 수와 SVG 내용 검사를 유지한다.

비교 도구는 기본 탐색과 보고서 재현 절차가 debug 빌드를 사용했다. 기본 빌드는 release로 고정하고
기존 JSON을 읽을 때는 기록된 빌드 조건을 유지한다.

## 관측 근거

- `samples/issue1949_giant_cell_nested_tables_perf.hwpx`의 SHA-256 앞 12자리는 `fc6e5f156de4`, HWP는 `ef10261cd293`이다.
  `pdf/issue1949-original-print-20261024/`의 `original-hwpx-2020.pdf`와 `original-hwp-2024.pdf`는
  각각 `d3af0cbddf49`, `88706653cafe`로 `pdfinfo`에서 모두 115쪽이었다.
- Python zipfile과 ElementTree로 section0의 전체 tc 198개에서 `tc/subList/p`의 개수를 집계했다.
  가장 큰 셀의 2,507문단이 한 번 포함돼야 한다. 입력 전체의 2,773문단을 상한으로 삼으면 이 셀의 두 번째 계산을 검출한다.
- Native Skia 개발 빌드와 `rustc --edition 2021 --test`로 원 검사에 마지막 누계 출력만 붙인 임시 사본을 실행했다.
  115쪽 SVG에서 누적 2,619문단이었다. 두 형식의 쪽 수, 매 쪽 SVG와 중간 쪽 내용, 문단 수 하한과 누적 상한을 모두 통과했다.
  같은 타일을 다시 조회하는 `native_tiled_warm_frames_keep_pixels_and_skip_replay`도 통과했다.
- `python3 -B -m unittest discover -s scripts/tests -p 'test_gym_competitive_bench*.py'` 162건과
  `python3 -B gym/tools/audit.py` 21개 pack이 통과했다. 이전 debug 결과는 그 빌드 조건으로 다시 읽는다.
  실제 CLI를 쓰는 기본 탐색은 Cargo target의 release 디렉터리로 제한했다.
- CLI 실물의 recordFields 합집합은 344개다. JSON·잘못된 옵션과 진단 플래그 14건, MCP 범위 2건,
  출처 1건, 필드 사전 2건, 카탈로그 20건, 도움말 11건, capabilities 17건, MCP 주석 5건이 통과했다.

## 이력 해제 측정

[별도 실행 파일](../report/task_m100_10231/undo_heap.rs)은 현재 문서와 편집기를 유지한 채 `clear_history`의
바로 전후 Rust 전역 할당자에서 살아 있는 요청 바이트의 차를 구한다. 새 프로세스에서 매 입력 횟수마다
같은 파일을 다시 열고, 편집 0회 및 이력을 비운 뒤의 두 번째 호출을 대조군으로 쓴다.
지정한 위치는 0구역 본문이다. 표와 머리말 제어가 있는 KMCC의 0번 문단은 NativeEditor가 거절해
일반 텍스트가 있는 5번 문단을 썼다. 입력 거절 조건은 그대로 두었다.

| 개발 빌드 입력 | 1회 | 2회 | 8회 |
| --- | ---: | ---: | ---: |
| `samples/para-001.hwp` 0번 문단 | 171,283 | 249,873 | 721,560 |
| `samples/hwpx/korean-public-institutions/kmcc-meeting-results-2026.hwpx` 5번 문단 | 422,895 | 634,357 | 1,903,276 |

각각 스냅샷 생성 2·3·9회였다. 편집 0회와 모든 두 번째 호출은 0바이트였다. 할당자 내부의 여유 공간,
유지되는 이력 컨테이너 용량, C++ 힙이나 프로세스 RSS를 포함하지 않는다.
