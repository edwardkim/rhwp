# #7881 저장 조판 자료 출처 정정

기존 `samples/hwpx/hancom-hwp/[2027] 온새미로 1 본교재.hwp`는 9a0e63e76c에서 추가됐고 제품 버전은 8.0.0.466이다. 구역 1 문단 143의 저장 줄은 2개, 첫 줄 `column_start=0`, `vertical_pos=405759`이며 원본 HWPX와 불일치한다. 기존 변환 도구는 Git 기록만으로 특정할 수 없다.

원본 HWPX를 MCP 한컴 2020(11.0.0.9172)에서 HWP로 다시 저장했다. 새 HWP의 동일 문단은 1줄, `column_start=850`, `vertical_pos=43076`으로 원본과 일치한다. 이 HWP와 원본 HWPX를 각각 Hancom PDF로 출력한 결과는 모두 A4 46쪽이며 두 PDF의 SHA-256도 동일하다. 새 HWP 및 독립 PDF를 원래 기준 경로에 배치하고 잘못된 저장 줄을 가진 기존 바이트를 `tests/fixtures/issue7881/onsamiro-legacy-conversion.hwp`에 보존했다. 예전 저장 줄의 복원 회귀는 같은 입력으로 계속 검사하고, 새 저장본의 줄 좌표와 46쪽을 추가로 검사한다.

PDF에 사용된 Haansoft Batang 대체 글꼴을 검증용 환경에 선언했다. 원본이 요청한 KBL 점프체 B TTF, a로케트, KoPubWorld돋움체_Pro Medium의 대체는 실제 Hancom PDF와 대조해 확인했다. 이 선언은 문서 비교 시에 사용한다.

| 경로 | 쪽수 | 최저 raw 실루엣 | 98% 미만 |
|---|---:|---:|---:|
| Native | 46 | 98.77% | 0 |
| fresh WASM | 46 | 98.86% | 0 |

[Native 전쪽](native.tsv), [WASM 전쪽](wasm.tsv), [글꼴 환경](print-reference-environment.json), [입력과 PDF 해시](source-sha256.txt), [변환 작업](convert-results.json), [PDF 출력 작업](pdf-results.json).

새 저장본의 HWP5 원본 보존 및 재구축 왕복 IR 비교는 발산 0건이었다. 기존 잘못 분류된 파일의 `list_header_width_ref` 115건 허용값은 정정한 실제 한컴 저장본에 적용할 필요가 없어 제거했다.

집중 회귀 7건 모두 통과했다.
