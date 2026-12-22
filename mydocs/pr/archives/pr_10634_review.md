# PR #10634 리뷰 — fix(section): 나누기가 걸린 문단 옆에서 구역을 나눠도 나누기를 지킨다

## 최종 판정

**승인.** 최종 로컬 검증 통과.

## 접수 정보

| 항목 | 값 |
|---|---|
| 원 PR·작성자 | [#10634](https://github.com/edwardkim/rhwp/pull/10634) / semanticist21 |
| 원 head | `9af3d4c40a2d4d2c750caa1ed9fa9b70540c97f4` |
| 최신 기준 | `71722cf49610aae079d1627923949af8961f3d46` |
| 검토 브랜치 | `review/integration-20261222-batch16` |
| 최종 코드 | `38543250c748cc4aaa5a243961418637cce1f11b` |
| 리뷰어 | jangster77 |

| 원 커밋 | 체리픽 커밋 |
|---|---|
| `9af3d4c40a2d4d2c750caa1ed9fa9b70540c97f4` | `c1643cee3052739aeb3828c939e48f95be2fd41c` |

## 변경 검토와 증적

다음 문단의 쪽·단 나누기 및 다단 나누기 경계의 구역 분리 시 동작을 검토했다. 기존 나누기 없는 문단 경로를 유지하고 새 section 앞 빈 문단의 나누기 소유권을 이동한다. 실제 fresh WASM `splitSection`에서 쪽·단·두 단 설정 나누기의 문단 시작/끝 6개 조합을 확인했다. 기준판 4개 실패, 후보 6개 정상으로 바뀌었고 HWP/HWPX 각 2회 저장·재열기 24건에서 문단 내용·쪽수·단 정의가 유지됐다. 저장 HWPX의 나누기 소유 문단을 직접 확인했다. [실제 WASM 검증](../assets/issues-oldest-batch16-20261222/pr10634-section-wasm.json).

[원본 검증 기록](../assets/issues-oldest-batch16-20261222/original-pr-claims.json).

## 최종 공통 검증

최종 Native·fresh WASM 직접 비교, 전체 회귀 15,821건, Native Skia 라이브러리 57건 및 21그룹 220건, 보호문서 5,264쪽 하락 0건, Rust lint·release·workspace 빌드와 Studio 검증을 모두 통과했다. 최종 제품 코드 이후 테스트 입력만 정정했으며 전체 회귀를 재실행했다. [통합 검증](../assets/issues-oldest-batch16-20261222/README.md).

## Merge 후 contributor PR comment 계획

원 head `9af3d4c40a2d4d2c750caa1ed9fa9b70540c97f4` 반영 범위와 합성 빈 문서의 실제 splitSection 6개 경계, HWP·HWPX 저장 및 재열기 24건을 설명한다. 독립 검증의 기준판 4개 실패, 후보 6개 정상 결과와 [구역 나누기 기록](../assets/issues-oldest-batch16-20261222/pr10634-section-wasm.json)을 함께 연결한다. 원 PR의 핵심 주장은 편집·저장 또는 구조 검증으로, 실제 원본과 저장 속성·명령 결과에 대해 확인했다. [원본 검증 기록](../assets/issues-oldest-batch16-20261222/original-pr-claims.json)과 [통합 결과](../assets/issues-oldest-batch16-20261222/README.md)를 최종 통합 PR 및 merge SHA로 고정해 연결한다. 이 원 PR의 주장에 한컴 PDF 시각 일치율은 해당하지 않는다. 통합 전체 보호 검증과 code CI 완료 사실을 함께 적고, 원 PR에 Comment 리뷰를 남긴 뒤 남은 리뷰 요청 정리 및 종료를 확인한다.
