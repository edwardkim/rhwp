# PR #9848 리뷰 — CLI 중첩 표 칸 주소 지원

## 최종 판정

**승인 — 원 코드 head의 집중 검증과 GitHub Full CI를 확인했다.** 기록 커밋을 포함한 최신 head의 필수 검사와 병합 가능 상태를 확인한 뒤 원 PR을 병합한다.

## 접수 정보

| 항목 | 값 |
| --- | --- |
| 원 PR과 작성자 | [PR #9848](https://github.com/edwardkim/rhwp/pull/9848) · `marsimon` |
| 연결 이슈 | [#9587](https://github.com/edwardkim/rhwp/issues/9587) |
| 리뷰어 | `postmelee` · 2026-12-04 17:12:05 KST, GitHub API 확인 |
| 원 head | `marsimon/rhwp:task/9587-cli-nested-table-cell` · `07e1f39f3460d1670b0ae993d0a4a5fd5bd5f8d6` |
| 병합 기준 | `upstream/devel` · `a6f8fafae37c3287c93eb126db7e9112890b34aa` |

## 검토 범위

`export-tables`에서 칸마다 다시 시작하는 중첩 표 번호를 외부 표 번호와 바깥 칸 좌표로 한정한다. 주소 해석은 실제 모델의 앵커 칸과 컨트롤 경로를 사용한다. 최상위 표의 삽입과 삭제는 깊이 1 경로에서 기존 편집 API를 호출한다. 문단 분할과 병합도 최상위 표용 호출을 유지한다.

정상 주소의 결과와 실패 시 원본 보존을 검토했다. 칸 내부 글상자를 경유하는 표의 거절 분기는 코드로 확인했다. 해당 구조를 갖는 공개 입력에 대한 실행 증적은 원 PR에서 확보하지 못했다.

## 검증 결과

| 검사 | 결과 |
| --- | --- |
| 실제 CLI 집중 회귀 | 원 head에서 빌드한 CLI·라이브러리와 동일 Rust 테스트 소스를 연결해 **4건 통과**. 같은 중첩 번호를 가진 이웃 칸 보존, 깊은 주소, HWPX 편집·재열기와 HWP 교차 저장·재저장, 잘못된 주소·dry-run의 무출력을 확인했다. |
| 포맷·공백·테스트 등록 | `cargo fmt --all -- --check`, `git diff --check`, suite manifest 계약 24건 및 등록 검사 통과. |
| 원 코드 head의 전체 CI | 고정 SHA의 [CI 실행](https://github.com/edwardkim/rhwp/actions/runs/47288988529)에서 lint와 전체 기본 기능 테스트, Build & Test가 성공했다. 추가 CodeQL, Adapter inter-diff, Proptest도 성공했다. 전체 로컬 회귀는 해당 CI 결과를 재사용했다. |
| 최신 devel 병합 시뮬레이션 | 원 head를 기준 `a6f8fafae37c`와 병합하는 `git merge-tree --write-tree` 종료 코드 0. 직전 검증 기준 이후 들어온 #9855의 변경은 문서 범위다. |
| 조판 원칙 · 시각 검증 | 주소와 저장 명령의 연결을 검토했다. 조판 계산이나 출력 백엔드의 변경은 비해당이다. |

집중 검증은 macOS의 격리 프로필을 사용했다. 시스템 글꼴 237개와 라이선스가 확인된 저장소 내장 글꼴을 허용하고, 프로필의 시스템 경로 외 글꼴 노출이 0개임을 확인했다. 입력은 `samples/issue5787/nested_square_table_horz_offset.hwp` 및 `samples/issue3637/regulatory_impact_nested_table_escape.hwpx`였다. 검증한 CLI의 SHA-256은 `84609514c01a98ea8dc82edc7db74e32a1326f533cae796553e47795416622a6`이다.

## 병합 후 확인

병합 SHA와 #9587의 자동 종료 여부를 확인한다. 명령 형식은 [CLI 매뉴얼](../../manual/cli_commands.md)에 반영됐다.
