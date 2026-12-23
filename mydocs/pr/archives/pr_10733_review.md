# PR #10733 리뷰 — 26차 외부 PR 및 열린 이슈 통합 개선

## 최종 판정

**승인.** 세 원 PR은 메인터너의 제품 코드 보정 없이 수용했다. #10684, #8902, #10709, #10710의 추가 개선과 변경 추적 표 프레임의 회귀 보정도 검증했다. 정본 보호 24문서 5,264쪽 및 시각 검증 대상 전쪽이 98% 이상을 유지했다.

## 접수 및 처리

| 원 PR | 원 head | 개별 리뷰 | 판정 |
| --- | --- | --- | --- |
| [#10708](https://github.com/edwardkim/rhwp/pull/10708) | `d5ffce2fab871f04fc7c444681f20245bda38d92` | [리뷰](pr_10708_review.md) | 승인 |
| [#10713](https://github.com/edwardkim/rhwp/pull/10713) | `38d0bdba652692b19f5873f839941017c89617a9` | [리뷰](pr_10713_review.md) | 승인 |
| [#10717](https://github.com/edwardkim/rhwp/pull/10717) | `23a31c169d9e6befac6ef41783641030f8534cfa` | [리뷰](pr_10717_review.md) | 승인 |

원 PR 9개 커밋을 번호순으로 먼저 배치하고 메인터너 이슈 개선과 검증을 이후에 배치했다. 최종 기준 devel `6ec1a81de9a0f0e4c1e7207be5cdf3101148165b`, 검증한 code head `d9e205f51894bda3e7cf3be678cd206d32665bfc`. 리베이스 결과는 병합 시뮬레이션의 tree와 일치했다. #10732의 차트 원장 갱신 이후 관련 Rust 4건과 Python 13건을 다시 확인했다.

## 실제 개선 및 증적

- [#10684](../../tech/investigations/issue10684/analysis.md) 여러 줄 인라인 글상자, Native 36.26% → 100.00%, WASM 36.23% → 100.00%.
- [#8902](../../tech/investigations/issue8902/analysis.md) 실제 일괄 편집 여섯 API의 문단 국소 재조합, 400문단의 표 속성 개발판 중앙값 13.539ms → 0.032ms, eager/batch 저장·재열기 및 렌더 트리 일치.
- [#10709](../../tech/investigations/issue10709/analysis.md) · [#10710](../../tech/investigations/issue10710/analysis.md) 도시생태현황도 81쪽, Native 및 fresh WASM 최저 99.74%, 원래 98% 미만 11쪽 해결. 합성 HWP/HWPX 각 2쪽 모두 100.00%. 기존 #7587의 표 전용 저장 프레임을 보존했다.
- #10708 3쪽, #10713 HWP 및 HWPX 각 2쪽의 Native·WASM 모두 100.00%. #10717 17쪽 최저 Native 99.08%, WASM 99.09%, 4·5쪽 모두 100.00%. 원 PR 병합 트리와 CI 최적화 WASM을 같은 환경에서 재생하여 17쪽 PNG 및 render tree가 최종 후보와 동일함을 확인했다.
- Native 2,632쪽 최저 98.81%, WASM 2,632쪽 최저 98.82%. 기존 보호값 5,264행 전부 동일, 하락·상승·98% 미만·누락 모두 0. 공식 비교 자료의 글꼴 해시를 확인했다. 공통 보호 4문서 8개 경로 PASS.

[통합 증적](../assets/issues-oldest-batch26-20261224/README.md) · [최종 사전 검사 영수증](../assets/issues-oldest-batch26-20261224/local-validation.json) · [전체 정본 보호](../assets/issues-oldest-batch26-20261224/protected-validation.json).

## 검증 및 CI

Mac 전체 nextest 15,932건 PASS(43 skip), 집중 11건 PASS. Native/WASM Clippy·workspace build·all-targets Clippy·fmt 및 테스트 분할/계층 정책 PASS. Ubuntu Native Skia CI 검사 279건 PASS. macOS fresh WASM은 사용자 호스트 release no-opt 조건으로 생성했다.

- [Print receipt index](https://github.com/edwardkim/rhwp/actions/runs/51415408812) 성공.
- [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/51415408905) 성공.
- [Proptest roundtrip](https://github.com/edwardkim/rhwp/actions/runs/51415409084) 성공.
- [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/51415409010) 성공.
- [CI](https://github.com/edwardkim/rhwp/actions/runs/51415409150) 성공.
- [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/51415408788) 성공.
- [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/51422526039) 성공. 최초 controller startup_failure 이후 자동 재평가가 동일 후보에 성공 상태를 기록했다.
- 정확한 code head의 검사 34개 성공, 7개 skip, 실패·대기 없음.

## 병합 및 후속 처리

코드 head 검증 후 이 리뷰와 최신 devel 오늘할일의 문서 기록을 trailing commit으로 추가한다. trailing head의 실제 CI·정책과 병합 가능 상태를 확인한 뒤 통합 PR을 병합한다. 원 PR 세 건의 지정 리뷰어 종료 리뷰와 증적을 게시하고 요청 해소 및 close를 확인한다. #10704, #10663, #10684, #8902, #10709, #10710에 검증 증거 댓글을 남긴 후 close를 확인한다. #7216은 기존 종료 이슈다. 최종 devel 동기화 및 정리를 진행한다.
