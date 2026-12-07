# PR #9863 검토 · Direct PDF·Studio·Skia·Metal 12건 통합

## 최종 판정

**승인.** 로컬 필수 검증과 제출 코드의 GitHub CI가 모두 통과했습니다. 이 기록을 포함한 최종 head에서 필수 검사가 성공하면 병합합니다.

## 통합 범위

- [통합 PR #9863](https://github.com/edwardkim/rhwp/pull/9863) · 코드 검증 head `bd17d631532b93fe12f63636a7700222031a3517`
- 로컬 검증 기준 devel `8f667a44b3f35d17be7793038ed39c06ec9f91d9`
- #9836은 지원 중인 Direct PDF 사전 검사 옵션을 공개 도움말에 표시하도록 보완했습니다.

| 원 PR | 확인한 변경 | 판정 | 근거 |
| --- | --- | --- | --- |
| [#9834](https://github.com/edwardkim/rhwp/pull/9834) | Direct PDF에서 직선 복합선 화살촉 출력 | 승인 | [검토](pr_9834_review.md) |
| [#9835](https://github.com/edwardkim/rhwp/pull/9835) | HFT 인쇄 윤곽에 원문 검색 정보 보존 | 승인 | [검토](pr_9835_review.md) |
| [#9836](https://github.com/edwardkim/rhwp/pull/9836) | Direct PDF 사전 검사에서 여러 문제를 JSON으로 보고 | 메인터너 보정 후 수용 가능 | [검토](pr_9836_review.md) |
| [#9838](https://github.com/edwardkim/rhwp/pull/9838) | 타일이 영역 전체를 덮으면 배경 채우기 생략 | 승인 | [검토](pr_9838_review.md) |
| [#9839](https://github.com/edwardkim/rhwp/pull/9839) | UTF-8 원문에서 텍스트 클러스터 빌려 쓰기 | 승인 | [검토](pr_9839_review.md) |
| [#9840](https://github.com/edwardkim/rhwp/pull/9840) | 문자 매핑이 끝난 run의 대체 글꼴 탐색 생략 | 승인 | [검토](pr_9840_review.md) |
| [#9841](https://github.com/edwardkim/rhwp/pull/9841) | 중립 그림 효과의 키 계산과 캐시 조회 생략 | 승인 | [검토](pr_9841_review.md) |
| [#9842](https://github.com/edwardkim/rhwp/pull/9842) | 정적 그림 캐시 대상 그룹에서만 CTM 조회 | 승인 | [검토](pr_9842_review.md) |
| [#9843](https://github.com/edwardkim/rhwp/pull/9843) | 이미지 캐시 점유량 전체 순회 제거 | 승인 | [검토](pr_9843_review.md) |
| [#9844](https://github.com/edwardkim/rhwp/pull/9844) | 텍스트 변형 선택 시 페이지 배경 함께 확인 | 승인 | [검토](pr_9844_review.md) |
| [#9845](https://github.com/edwardkim/rhwp/pull/9845) | 인쇄용 준비 이미지의 디코드 결과 재사용 | 승인 | [검토](pr_9845_review.md) |
| [#9846](https://github.com/edwardkim/rhwp/pull/9846) | macOS Metal 콜백 수명과 AppKit SDK 검증 수정 | 승인 | [검토](pr_9846_review.md) |

## 로컬 검증

최소 글꼴 환경의 nextest 14,469건, Native Skia CI 모듈 21개, Studio 2,845건 및 renderer-contract를 통과했습니다. Apple SDK arm64에서는 Metal producer readback, CoreVideo 종료, AppKit 애니메이션과 타일 그룹을 확인했습니다. Native·fresh WASM 보호 문서 각각 2,023쪽의 PNG가 모두 일치했고 공식 두 자리 보호값의 하락이 없었습니다.

[로컬 검증 영수증](../assets/seo_rii_9834_9846_20261204/local-validation.json) · [보호 문서 전쪽 비교](../assets/seo_rii_9834_9846_20261204/protection/protected-comparison.tsv)

## 제출 코드 CI

| 실행 | GitHub Actions | 결과 |
| --- | --- | --- |
| Print receipt index | [47325000237](https://github.com/edwardkim/rhwp/actions/runs/47325000237) | 성공 |
| Adapter inter-diff | [47325000704](https://github.com/edwardkim/rhwp/actions/runs/47325000704) | 성공 |
| Proptest roundtrip | [47325000509](https://github.com/edwardkim/rhwp/actions/runs/47325000509) | 성공 |
| CodeQL | [47325000438](https://github.com/edwardkim/rhwp/actions/runs/47325000438) | 성공 |
| Render Diff | [47325000365](https://github.com/edwardkim/rhwp/actions/runs/47325000365) | 성공 |
| CI | [47325000467](https://github.com/edwardkim/rhwp/actions/runs/47325000467) | 성공 |

CI의 Build & Test, Lint, Native Skia와 Render Diff의 Canvas 시각 검증 작업이 제출 head에서 실제 성공했습니다. 최초 advisory CI Impact Policy Controller 실행은 GitHub의 job 시작 단계에서 종료됐습니다. Full CI가 실제로 완료됐고 위 결과를 기록했습니다.

## 남은 원 PR

[#9837](https://github.com/edwardkim/rhwp/pull/9837)은 명시적 CanvasKit에서 글리프 조형을 확인했습니다. Windows의 두 글꼴 설치 후에도 한컴 2020·2024 인쇄본과 같은 글리프·기준선의 대조가 성립하지 않아 통합 범위에서 보류했습니다. 상위 [#8701](https://github.com/edwardkim/rhwp/issues/8701)은 계속 추적합니다.
