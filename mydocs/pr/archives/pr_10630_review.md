# PR #10630 리뷰 — HWP 문서 연결의 쪽 번호와 각주 번호 이어받기 보존 (문서 #1299)

## 최종 판정

**승인.** 최종 로컬 검증 통과.

## 접수 정보

| 항목 | 값 |
|---|---|
| 원 PR·작성자 | [#10630](https://github.com/edwardkim/rhwp/pull/10630) / planet6897 |
| 원 head | `90c234bafaf09d2af720567efd0e520e99cdf2d0` |
| 최신 기준 | `71722cf49610aae079d1627923949af8961f3d46` |
| 검토 브랜치 | `review/integration-20261222-batch16` |
| 최종 코드 | `38543250c748cc4aaa5a243961418637cce1f11b` |
| 리뷰어 | jangster77 |

| 원 커밋 | 체리픽 커밋 |
|---|---|
| `f6c958b2a665d938aa64f636d4aec9d09680345e` | `6d9986bb6efd18df959f67de0abc51b0e397b49f` |
| `90c234bafaf09d2af720567efd0e520e99cdf2d0` | `bf9df1543b85b79d94c86ce74250ce65aff284a4` |

## 변경 검토와 증적

문서 연결 속성의 HWP 저장 위치와 HWPX 헤더의 복원 범위를 확인했다. 실제 1326793, 1343047, 156528605, 156547957의 원본 쪽/각주 계승 1/0은 기준 왕복에서 0/0, 후보 왕복과 편집 후 재열기에서 1/0으로 보존됐다. 네 조합과 구형 인쇄 설정 분리 회귀가 포함됐다. 원본 4종을 실제 WASM에서 편집 후 HWP를 거쳐 HWPX로 두 번 저장하고 재열어 원래 번호 계승 속성을 모두 확인했다.

[원본 검증 기록](../assets/issues-oldest-batch16-20261222/original-pr-claims.json).

## 최종 공통 검증

최종 Native·fresh WASM 직접 비교, 전체 회귀 15,821건, Native Skia 라이브러리 57건 및 21그룹 220건, 보호문서 5,264쪽 하락 0건, Rust lint·release·workspace 빌드와 Studio 검증을 모두 통과했다. 최종 제품 코드 이후 테스트 입력만 정정했으며 전체 회귀를 재실행했다. [통합 검증](../assets/issues-oldest-batch16-20261222/README.md).

## Merge 후 contributor PR comment 계획

원 head `90c234bafaf09d2af720567efd0e520e99cdf2d0` 반영 범위와 1326793·1343047·156528605·156547957의 번호 계승 1/0 보존, HWP 경유 및 fresh WASM 두 차례 저장·재열기 결과를 설명한다. 원 PR의 핵심 주장은 편집·저장 또는 구조 검증으로, 실제 원본과 저장 속성·명령 결과에 대해 확인했다. [원본 검증 기록](../assets/issues-oldest-batch16-20261222/original-pr-claims.json)과 [통합 결과](../assets/issues-oldest-batch16-20261222/README.md)를 최종 통합 PR 및 merge SHA로 고정해 연결한다. 이 원 PR의 주장에 한컴 PDF 시각 일치율은 해당하지 않는다. 통합 전체 보호 검증과 code CI 완료 사실을 함께 적고, 원 PR에 Comment 리뷰를 남긴 뒤 남은 리뷰 요청 정리 및 종료를 확인한다.
