# PR #9830 리뷰 — 중첩 셀 그림 삽입과 링크 보존

| 항목 | 값 |
| --- | --- |
| 원 PR | [#9830](https://github.com/edwardkim/rhwp/pull/9830), `turbobit` |
| 관련 이슈 | [#9766](https://github.com/edwardkim/rhwp/issues/9766) |
| 원 head | `0215d0390d4c6340b0915ee7d8eecda879ab7afd` |
| 체리픽 | `79a299981d7cdf1c8068b17a711a6808e71c957e`, 두 번째 |
| 검토 기준 | `dbabf7f88a3161c46f7c15c1af9150705ada4dfe` |
| 리뷰어 | `postmelee` |

## 검토 내용

중첩 셀에 그림을 삽입할 때 기존 위치 기록 함수를 호출한다. 새 그림을 위한 확장 개체의 8개 원시 슬롯이 보존되고 앞선 링크의 필드 범위가 그림으로 확장되지 않는다.

같은 작성자의 [#9826](https://github.com/edwardkim/rhwp/pull/9826) 다음에 체리픽했다. 원 작성자와 작성 시각을 유지하고 최신 devel에서 두 수정이 함께 적용되는지 확인했다.

## 검증 근거

- [원 head의 필수 Build & Test](https://github.com/edwardkim/rhwp/actions/runs/47264102827/job/144822073360)가 통과했다.
- 이전 통합 트리 `df0a1f5f1a83`에서 중첩 셀의 문단 중간과 끝에 그림을 각각 삽입했다. HWP·HWPX 형식별 첫 저장과 재저장 모두에서 링크 주소·범위와 삽입한 그림 바이트가 유지됐다. 선행 [#9799](https://github.com/edwardkim/rhwp/pull/9799)의 링크 경계 검사도 12건 통과했다.
- 조판 및 기준 이미지 변경은 비해당이다. 변경한 경로는 셀에 삽입하는 그림의 저장 위치와 필드 보존을 검사한다.
- 최종 코드 후보 `79a299981d7c`의 집중 회귀는 24건 모두 통과했다. 선행 링크 경계 12건, 그림 경계 7건, 두 원 PR의 왕복 저장 2건, HWPX 구역 탭 저장 3건을 함께 실행했다.
- 동일 head의 포맷·공백·테스트 등록 검사, Native Clippy, WASM Clippy, 전체 대상 Clippy와 workspace 빌드가 통과했다.
- macOS 최소 글꼴 환경의 전체 release-test는 14,492건 통과, 45건 건너뜀으로 종료했다.

## 통합 PR 검증

[통합 PR #9874](https://github.com/edwardkim/rhwp/pull/9874)의 제출 head `8f738c234dfba`에서 [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/47348870301/job/145116424789), [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/47348870236), [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/47348870243), [Proptest roundtrip](https://github.com/edwardkim/rhwp/actions/runs/47348870494)과 [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/47354870579)가 통과했다. 후행 기록 head의 검사 뒤 병합하고 원 PR을 종료한다.
