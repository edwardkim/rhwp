# PR #9826 리뷰 — 문단 내 중복 링크 ID 보호

| 항목 | 값 |
| --- | --- |
| 원 PR | [#9826](https://github.com/edwardkim/rhwp/pull/9826), `turbobit` |
| 관련 이슈 | [#9764](https://github.com/edwardkim/rhwp/issues/9764) |
| 원 head | `051b9215b8a8f340adda2d72314a94bf399f350c` |
| 체리픽 | `55ff8b549ddf6a64fb65497458e611e1c87b2fd9`, 첫 번째 |
| 검토 기준 | `dbabf7f88a3161c46f7c15c1af9150705ada4dfe` |
| 리뷰어 | `postmelee` |

## 검토 내용

편집 대상 문단을 조회하고 같은 ID를 가진 링크가 둘 이상이면 쓰기 전에 오류를 반환한다. 주소 수정·문구 교체·삭제가 모두 같은 대상 판정을 사용한다. 고유 ID를 가진 이웃 링크는 수정할 수 있고 다른 링크의 주소와 범위가 보존된다.

같은 작성자의 [#9830](https://github.com/edwardkim/rhwp/pull/9830)과 링크 편집·저장 단위로 묶었다. 원 작성자와 작성 시각을 유지했다. 두 커밋은 공통 파일을 수정하지 않고, 최신 devel과 순서대로 체리픽할 때 충돌이 없었다.

## 검증 근거

- [원 head의 필수 Build & Test](https://github.com/edwardkim/rhwp/actions/runs/47247166865/job/144771767921)가 통과했다.
- 이전 통합 트리 `df0a1f5f1a83`에서 HWP·HWPX로 두 번 저장하고 잘못 지정한 중복 ID가 문서에 쓰기를 일으키지 않는지 독립적으로 확인했다. 고유 ID 수정을 대조군으로 실행했다.
- 조판 및 기준 이미지 변경은 비해당이다. 편집 오류를 반환하는 경우 같은 문서 바이트가 보존됨을 실제 저장으로 확인했다.
- 최종 코드 후보 `79a299981d7c`의 집중 회귀는 24건 모두 통과했다. 선행 링크 경계 12건, 그림 경계 7건, 두 원 PR의 왕복 저장 2건, HWPX 구역 탭 저장 3건을 함께 실행했다.
- 동일 head의 포맷·공백·테스트 등록 검사, Native Clippy, WASM Clippy, 전체 대상 Clippy와 workspace 빌드가 통과했다.
- macOS 최소 글꼴 환경의 전체 release-test는 14,492건 통과, 45건 건너뜀으로 종료했다.

## 통합 PR 검증

[통합 PR #9874](https://github.com/edwardkim/rhwp/pull/9874)의 제출 head `8f738c234dfba`에서 [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/47348870301/job/145116424789), [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/47348870236), [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/47348870243), [Proptest roundtrip](https://github.com/edwardkim/rhwp/actions/runs/47348870494)과 [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/47354870579)가 통과했다. 후행 기록 head의 검사 뒤 병합하고 원 PR을 종료한다.
