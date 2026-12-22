# PR #10628 리뷰 — 검증: 메모 변환과 중복 쪽 번호 문서의 편집 결과 확인 (문서 #1286·#1268·#1266)

## 최종 판정

**메인터너 보정 후 승인.** 최종 로컬 검증 통과.

## 접수 정보

| 항목 | 값 |
|---|---|
| 원 PR·작성자 | [#10628](https://github.com/edwardkim/rhwp/pull/10628) / planet6897 |
| 원 head | `9909a5ea4aaa90cdc05a52868095c9eb028acfa6` |
| 최신 기준 | `71722cf49610aae079d1627923949af8961f3d46` |
| 검토 브랜치 | `review/integration-20261222-batch16` |
| 최종 코드 | `38543250c748cc4aaa5a243961418637cce1f11b` |
| 리뷰어 | jangster77 |

| 원 커밋 | 체리픽 커밋 |
|---|---|
| `f1f59135004b164fd6b950f4188f5930d45a0fd6` | `8fa7a4495adba9e0a9840fde95d31790d98b3528` |
| `c9639ca675df4e0dd189efa5e30bf86ce538e2af` | `a3619528ddfabfe04cac13de0054b8abdfc2a01b` |
| `280919cbafadf5147fff21a967ae3c5e4c2e8068` | `732fccc45d2783369ade9f3a64f9536bfaf35053` |
| `9909a5ea4aaa90cdc05a52868095c9eb028acfa6` | `fed21de6c9648cb93b118d0f71f04a4cdea80d66` |

## 변경 검토와 증적

변환과 편집의 검증용 정규화·재열기 경로를 확인했다. #10323의 imageAssets 검증과 원 PR의 verify_hwpx_export가 같은 변환 코드에서 충돌해 두 계약을 유지하도록 보정했다. 실제 70888, 3215047, 21504369의 기준 코드 종료 3이 후보에서 0으로 바뀌었다. 최종 Native의 실제 원본 변환·편집 검증 34단계 중 해당 원본은 모두 종료 코드 0이며, 재저장 이후 확인도 정상이다. 원 PR 변경은 변환 검증 계약이다.

[원본 검증 기록](../assets/issues-oldest-batch16-20261222/original-pr-claims.json).

## 최종 공통 검증

최종 Native·fresh WASM 직접 비교, 전체 회귀 15,821건, Native Skia 라이브러리 57건 및 21그룹 220건, 보호문서 5,264쪽 하락 0건, Rust lint·release·workspace 빌드와 Studio 검증을 모두 통과했다. 최종 제품 코드 이후 테스트 입력만 정정했으며 전체 회귀를 재실행했다. [통합 검증](../assets/issues-oldest-batch16-20261222/README.md).

## Merge 후 contributor PR comment 계획

원 head `9909a5ea4aaa90cdc05a52868095c9eb028acfa6`의 변환·편집 저장 검증 개선을 반영했다. 충돌 보정은 `732fccc45d2783369ade9f3a64f9536bfaf35053`에서 선행 #10323의 imageAssets와 verify_hwpx_export 계약을 함께 유지한 것이다. 원본 70888, 3215047, 21504369의 기준 종료 코드 3 → 후보 0 및 추가 문서 편집·변환 재저장 검증을 설명한다. 원 PR의 핵심 주장은 편집·저장 또는 구조 검증으로, 실제 원본과 저장 속성·명령 결과에 대해 확인했다. [원본 검증 기록](../assets/issues-oldest-batch16-20261222/original-pr-claims.json)과 [통합 결과](../assets/issues-oldest-batch16-20261222/README.md)를 최종 통합 PR 및 merge SHA로 고정해 연결한다. 이 원 PR의 주장에 한컴 PDF 시각 일치율은 해당하지 않는다. 통합 전체 보호 검증과 code CI 완료 사실을 함께 적고, 원 PR에 Comment 리뷰를 남긴 뒤 남은 리뷰 요청 정리 및 종료를 확인한다.
