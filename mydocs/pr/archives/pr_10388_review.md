# PR #10388 Native Skia 통합 테스트 병렬 빌드 검토

## 최종 판정

**승인.** [#10388](https://github.com/edwardkim/rhwp/pull/10388)은 작업지시자 승인과 [작성자 자체 검토](https://github.com/edwardkim/rhwp/pull/10388#pullrequestreview-6359717123)를 거쳐 2026-12-16에 일반 권한으로 devel에 병합했다. 검토 시 리뷰 요청과 미해결 의견은 없었다. CI 변경 기록은 옵션 2로 분리했다.

| 항목 | 검토 기록 |
|---|---|
| 대상 | postmelee → devel, 파일 4개, +129 / −2 |
| 기준 | `8ef3b7808e9f3a0f3d305937e7edf79822735c2d` |
| 검증한 코드 | `6637f17f9b774039ed2fb522082b45d261f4503c` |
| 병합 | [5e721279d80681f0fedcd6719383c09e7b118b9c](https://github.com/edwardkim/rhwp/commit/5e721279d80681f0fedcd6719383c09e7b118b9c), 시뮬레이션과 병합 트리 `e75f61e3a95c` 일치 |

## 검토 근거

[전용 묶음 실험](https://github.com/postmelee/rhwp/actions/runs/49603909074)은 빌드에서 Rust 파일 15개를 포함한 246개 경로가 빠져 채택하지 않았다. 기존 통합 대상 13개 묶음과 독립 2개를 함께 빌드하고 모듈별 실행 명령은 유지했다. [첫 비교](https://github.com/postmelee/rhwp/actions/runs/49616430267)에서 라이브러리별 필터 결과가 0건일 수 있음을 확인해 라이브러리는 합산하고 통합 모듈은 각각 판정했다. 분류기에 등록한 모듈을 파생 목록과 대조하고 누락·중복·0건을 거부한다.

[최종 포크 비교](https://github.com/postmelee/rhwp/actions/runs/49621340617)에서 기준의 빌드·실행 입력 5,525개와 해시를 유지했다. 후보는 CI 스크립트 2개를 추가로 읽었다. 모듈별 실행 입력 101쌍과 고유 추적 파일 30개의 해시가 일치했다. Linux 라이브러리 58건과 통합 21개 모듈 220건의 ID와 판정이 같았다. 누락·중복·생략은 없었다. 실패를 주입한 세 작업 모두 종료 코드 101로 후속 실행을 중단했다.

캐시 미적중 기준 1회와 후보 2회의 정상 검사 구간은 1,255초에서 중앙값 1,153초로 줄었다. CPU 모델이 다르고 표본이 작다. 실패 주입까지 합친 실험 작업은 1,428초에서 중앙값 1,562초로 늘었다. 앞쪽 테스트에서 실패해도 나머지 대상까지 미리 빌드하는 비용이 있다. [실제 PR](https://github.com/edwardkim/rhwp/actions/runs/49627118507/job/152838269427)은 캐시 복원 후 19분 3초에 같은 278건을 통과했다. [필수 집계](https://github.com/edwardkim/rhwp/actions/runs/49627118507/job/152858309735)는 PR 생성 후 28분 18초에 완료됐다. 전체 검사 중 33건이 성공했고 6건은 조건에 따라 생략됐다.

## 로컬 검증과 한계

macOS의 개인 글꼴을 격리한 환경에서 필터 검사 276건이 통과했다. 전체 라이브러리는 4,036건 통과, 12건 무시였다. Rust 포맷, 기본·WASM·워크스페이스 Clippy, 워크스페이스 빌드, 테스트 대상 48개, actionlint, 정책 검사 370건과 관련 Node 검사 74건을 확인했다.

추가 검사 55건을 같은 작업 경로와 동일한 WASM으로 기준과 후보에 각각 실행했다. 양쪽 모두 33건 통과, 22건 실패였다. Linux 전용 자원 격리 7건, 글꼴 생성·계보·투영 13건, PDF 코덱과 가져오기 2건의 테스트 이름과 오류 첫 줄이 일치했다. 두 커밋의 제품 소스와 검사 입력은 동일하다. 기존 실패를 통과로 집계하지 않았고 임계값이나 기대값을 바꾸지 않았다.

제품의 조판·배치·저장·출력 계약과 시각 회귀 입력에는 변경이 없어 새 시각 TSV 및 구현 계획서 대상에서 제외했다. [#9911](https://github.com/edwardkim/rhwp/issues/9911)에서 후속 관측을 계속한다.

[실행 시간 자료 게시](https://github.com/edwardkim/rhwp/actions/runs/49641610836/job/152889744812)에서 `sourceMergeSha`가 원 PR 병합 SHA와 일치하고 `published=true`임을 확인했다. [자료 커밋 a7cd5a36e12b5ca52f4bdbf8ac0144a0712aa27c](https://github.com/edwardkim/rhwp/commit/a7cd5a36e12b5ca52f4bdbf8ac0144a0712aa27c)에 반영됐다.
