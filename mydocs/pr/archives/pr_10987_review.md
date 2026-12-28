# PR #10987 검토 — 표·문단의 쪽 배치와 개체 편집, WMF·차트 표시 개선

## 최종 판정

**메인터너 보정 후 승인**. jangster77이 제출한 [통합 PR #10987](https://github.com/edwardkim/rhwp/pull/10987)은 외부 PR 7건의 커밋 13개를 반영했다. [구현 검토](pr_10987_review_impl.md)와 [증적 목록](../assets/integration_10947_10960_20261227/README.md)에 검증 범위와 차이를 기록했다.

| 원 PR | 작성자 | 검토 범위 | 최종 판정과 검토 문서 |
|---|---|---|---|
| [#10947](https://github.com/edwardkim/rhwp/pull/10947) | planet6897 | WMF XOR 채움과 병합 행 이월 | [메인터너 보정 후 승인](pr_10947_review.md) |
| [#10950](https://github.com/edwardkim/rhwp/pull/10950) | anthem82 | 찾아 바꾸기 전후 개체 위치와 서식 유지 | [승인](pr_10950_review.md) |
| [#10951](https://github.com/edwardkim/rhwp/pull/10951) | anthem82 | 그림을 지운 자리에서 이어 쓰기와 붙여넣기 | [승인](pr_10951_review.md) |
| [#10954](https://github.com/edwardkim/rhwp/pull/10954) | planet6897 | 감춘 빈 줄과 음수 위치의 연속 표 배치 | [승인](pr_10954_review.md) |
| [#10959](https://github.com/edwardkim/rhwp/pull/10959) | planet6897 | 마지막 탭 앞의 낱말 간격 보존 | [승인](pr_10959_review.md) |
| [#10960](https://github.com/edwardkim/rhwp/pull/10960) | planet6897 | 표 안 차트와 이어진 표의 영역 분리 | [메인터너 보정 후 승인](pr_10960_review.md) |
| [#10967](https://github.com/edwardkim/rhwp/pull/10967) | planet6897 | 되감긴 저장 줄의 쪽 소속과 꼬리말 표 여백 | [메인터너 보정 후 승인](pr_10967_review.md) |

## 기준판 변경과 재검증

- 최초 [코드 검사](https://github.com/edwardkim/rhwp/actions/runs/52116628049) 뒤 [#10981](https://github.com/edwardkim/rhwp/pull/10981) 반영으로 GitHub에서 충돌이 발생했다. `459b81bd16e189cff2e0bf623b572d94583b47c7`를 반영해 두 E2E 목록을 모두 남겼다. [중복 경로 대조](../assets/integration_10947_10960_20261227/overlap.md)에서 기준판과 통합본의 4종 49쪽이 두 경로 모두 PNG 단위로 같았다.
- 이어서 문서만 추가한 devel `dd9e1410c2fe`와 병합을 시뮬레이션해 충돌이 없음을 확인했다. 제품·검사 코드와 입력이 동일하므로 직전 검증을 유지했다.
- 기존 검사의 Ctrl 단축키를 플랫폼에 맞게 바꿔 Ctrl과 macOS Option을 모두 검증했다. 본문과 표 칸에서 단어 경계 6, 8, 6, 0을 확인했다. 본문·표 칸·중첩 칸의 삭제 후 커서 6조합과 [치환·저장·재열기 8조합](../assets/integration_10947_10960_20261227/replace-reopen.json)을 확인했다.
- [로컬 검사](../assets/integration_10947_10960_20261227/local.md)에서 Rust 전체 회귀 16,344건 통과, 43건 생략. Studio 3,110건 통과, 2건 생략. 새 코드에 맞춰 Native·fresh WASM을 빌드했다. 로컬 WASM은 web 대상 `--no-opt`로 검증했다.
- 두 경로에서 [8종 334쪽](../assets/integration_10947_10960_20261227/pages.tsv)과 [3종 67쪽](../assets/integration_10947_10960_20261227/additional.md)의 최저값은 Native 98.05%, fresh WASM 98.10%다. [보호문서 24종](../assets/integration_10947_10960_20261227/protected.tsv)의 5,264행은 공식 기준과 동일했다. 원 PR과 다른 환경에서 제출표보다 낮은 쪽은 같은 조건으로 원 PR을 다시 빌드해 대조했다.
- 인쇄 판정은 공개 재현본을 대상으로 한다. 비공개 원본 두 건은 쪽수만 확인했다. [머리말과 표 그림](../assets/integration_10947_10960_20261227/picture-check/README.md)은 원 PR에서 보고한 17쪽만 확인했다.

## GitHub Actions

[코드 제출본](https://github.com/edwardkim/rhwp/commit/dcdd88630c5e90d1753104d05fb1abd381b3785c) `dcdd88630c5e90d1753104d05fb1abd381b3785c`에서 성공 35개, 생략 7개, 중립 0개였다. [전체 CI](https://github.com/edwardkim/rhwp/actions/runs/52130301788) · [Native Skia](https://github.com/edwardkim/rhwp/actions/runs/52130301788/job/161200175896) · [프론트엔드](https://github.com/edwardkim/rhwp/actions/runs/52130301788/job/161200175999) · [화면 대조](https://github.com/edwardkim/rhwp/actions/runs/52130301728/job/161198114824) · [CI 정책](https://github.com/edwardkim/rhwp/actions/runs/52136140845)

초기 `pull_request_target`의 [정책 검사](https://github.com/edwardkim/rhwp/actions/runs/52130296563)와 [이전 실행 정리](https://github.com/edwardkim/rhwp/actions/runs/52130297841)는 작업을 만들기 전에 시작 오류가 났다. 위 집계는 같은 코드 커밋에 실제 게시된 검사 결과다. 실행 정리 검사와 [후속 정책 판정](https://github.com/edwardkim/rhwp/actions/runs/52136140845)은 모두 성공했다.

문서 커밋 검사와 병합 가능 상태를 다시 확인한다. 병합 후에는 #10924·#10926·#10945·#10948·#10949·#10956·#10957 및 원 PR 7건에 병합 SHA에 고정한 증적을 남기고 종료와 리뷰 요청 해제를 확인한다. 외부 저장소의 두 참조 이슈는 종료 대상에서 제외했다.
