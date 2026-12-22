# PR #10631 리뷰 — HWPX 그룹 도형의 링크와 글상자 편집 설정 보존 (문서 #1297·#1298)

## 최종 판정

**승인.** 최종 로컬 검증 통과.

## 접수 정보

| 항목 | 값 |
|---|---|
| 원 PR·작성자 | [#10631](https://github.com/edwardkim/rhwp/pull/10631) / planet6897 |
| 원 head | `96574739e053e5807ff2f18d810fc7e37d7c7b0c` |
| 최신 기준 | `71722cf49610aae079d1627923949af8961f3d46` |
| 검토 브랜치 | `review/integration-20261222-batch16` |
| 최종 코드 | `38543250c748cc4aaa5a243961418637cce1f11b` |
| 리뷰어 | jangster77 |

| 원 커밋 | 체리픽 커밋 |
|---|---|
| `e28e12ea8431745dbe325420fc6a0c63e04a2c45` | `30f2fd8e67d231154a62728f3454e7a41c53bc43` |
| `3c96f7339f95bdb84a9be7a8b5fb016ccaf14956` | `10bad3a49c7e4b2cbbf51089dccbfd4762187fdd` |
| `96574739e053e5807ff2f18d810fc7e37d7c7b0c` | `76b8cf045445c6a77ce3f0273d39af10e4cbd262` |

## 변경 검토와 증적

그룹 링크와 도형별 글상자 편집 설정을 구분했다. 156672384, 156686456 원본의 그룹 href가 기준 저장에서 누락되고 후보 두 번 저장 및 편집·저장·재열기에서 보존된다. 각 도형 링크 및 editable의 혼합 값은 원 PR 회귀의 검사 대상이다. 실제 WASM에서도 두 원본을 편집 후 두 번씩 저장·재열어 원래 속성이 모두 유지됐다.

[원본 검증 기록](../assets/issues-oldest-batch16-20261222/original-pr-claims.json).

## 최종 공통 검증

최종 Native·fresh WASM 직접 비교, 전체 회귀 15,821건, Native Skia 라이브러리 57건 및 21그룹 220건, 보호문서 5,264쪽 하락 0건, Rust lint·release·workspace 빌드와 Studio 검증을 모두 통과했다. 최종 제품 코드 이후 테스트 입력만 정정했으며 전체 회귀를 재실행했다. [통합 검증](../assets/issues-oldest-batch16-20261222/README.md).

## Merge 후 contributor PR comment 계획

원 head `96574739e053e5807ff2f18d810fc7e37d7c7b0c` 반영 범위와 실제 두 원본의 그룹 링크 및 글상자 editable 값, 반복 편집·저장 보존 결과를 설명한다. 원 PR의 핵심 주장은 편집·저장 또는 구조 검증으로, 실제 원본과 저장 속성·명령 결과에 대해 확인했다. [원본 검증 기록](../assets/issues-oldest-batch16-20261222/original-pr-claims.json)과 [통합 결과](../assets/issues-oldest-batch16-20261222/README.md)를 최종 통합 PR 및 merge SHA로 고정해 연결한다. 이 원 PR의 주장에 한컴 PDF 시각 일치율은 해당하지 않는다. 통합 전체 보호 검증과 code CI 완료 사실을 함께 적고, 원 PR에 Comment 리뷰를 남긴 뒤 남은 리뷰 요청 정리 및 종료를 확인한다.
