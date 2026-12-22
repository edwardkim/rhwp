# PR #10635 리뷰 — HWPX 표 셀의 subList 메타데이터 보존 (문서 #1296)

## 최종 판정

**승인.** 최종 로컬 검증 통과.

## 접수 정보

| 항목 | 값 |
|---|---|
| 원 PR·작성자 | [#10635](https://github.com/edwardkim/rhwp/pull/10635) / planet6897 |
| 원 head | `1782d90dc46db437753a59f02fb2fface783d4c7` |
| 최신 기준 | `71722cf49610aae079d1627923949af8961f3d46` |
| 검토 브랜치 | `review/integration-20261222-batch16` |
| 최종 코드 | `38543250c748cc4aaa5a243961418637cce1f11b` |
| 리뷰어 | jangster77 |

| 원 커밋 | 체리픽 커밋 |
|---|---|
| `38ed2897628828766c8b42d68994531dc17130b1` | `d1447ea2d6cb1dab2f0788b691738ae18505078b` |
| `1782d90dc46db437753a59f02fb2fface783d4c7` | `92be02431fe1e6f2ee27d40e6a820840e2927403` |

## 변경 검토와 증적

표 셀 하위 목록의 metatag를 셀 이름과 구별하여 저장하는 코드다. 실제 156742286과 156690746의 원본 태그 12/1개는 기존 저장에서 누락되고 후보 두 번 저장 및 편집·재열기에서 유지된다. 중첩 셀·빈 값과 생략의 회귀도 포함됐다. 두 실제 원본의 WASM 편집·재저장 4회에서 13개 원래 메타데이터의 값과 위치가 유지됐다.

[원본 검증 기록](../assets/issues-oldest-batch16-20261222/original-pr-claims.json).

## 최종 공통 검증

최종 Native·fresh WASM 직접 비교, 전체 회귀 15,821건, Native Skia 라이브러리 57건 및 21그룹 220건, 보호문서 5,264쪽 하락 0건, Rust lint·release·workspace 빌드와 Studio 검증을 모두 통과했다. 최종 제품 코드 이후 테스트 입력만 정정했으며 전체 회귀를 재실행했다. [통합 검증](../assets/issues-oldest-batch16-20261222/README.md).

## Merge 후 contributor PR comment 계획

원 head `1782d90dc46db437753a59f02fb2fface783d4c7` 반영 범위와 156742286·156690746의 12+1개 metatag와 셀 소속·편집·반복 저장 보존을 설명한다. 원 PR의 핵심 주장은 편집·저장 또는 구조 검증으로, 실제 원본과 저장 속성·명령 결과에 대해 확인했다. [원본 검증 기록](../assets/issues-oldest-batch16-20261222/original-pr-claims.json)과 [통합 결과](../assets/issues-oldest-batch16-20261222/README.md)를 최종 통합 PR 및 merge SHA로 고정해 연결한다. 이 원 PR의 주장에 한컴 PDF 시각 일치율은 해당하지 않는다. 통합 전체 보호 검증과 code CI 완료 사실을 함께 적고, 원 PR에 Comment 리뷰를 남긴 뒤 남은 리뷰 요청 정리 및 종료를 확인한다.
