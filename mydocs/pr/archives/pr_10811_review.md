# PR #10811 검토 — Fuzz smoke의 도구 설치 복구

## 최종 판정

[PR #10811](https://github.com/edwardkim/rhwp/pull/10811)의 [셀프 리뷰](https://github.com/edwardkim/rhwp/pull/10811#pullrequestreview-6504175427)를 마치고 `devel`에 병합했다. 예약 실행은 기본 브랜치에서 동작하므로 [#10810](https://github.com/edwardkim/rhwp/issues/10810)에서 [main 대상 PR #10813](https://github.com/edwardkim/rhwp/pull/10813)과 실제 작업 결과를 추적한다.

- 기준 `71f96fa3be0e5d4ac35aa5a41e615138d39b0ad8`
- 검증한 커밋 `3f59a61abede328904e871fee02b1f9440d031b9`
- [병합 커밋](https://github.com/edwardkim/rhwp/commit/804b38638b1825ed4d2d4e01c90d15ca4c84cb8a)과 검증본의 트리는 모두 `50e701e24b782c5ccabaca0934741332d913eedd`다.

## 원인과 수정

같은 `main` 커밋 `d29161a121`의 [12월 24일 실행](https://github.com/edwardkim/rhwp/actions/runs/51493752503)은 성공했고 [25일 실행](https://github.com/edwardkim/rhwp/actions/runs/51711265334)은 여섯 작업이 모두 설치 단계에서 종료 코드 101로 중단됐다. 두 실행에서 선택한 도구는 `cargo-fuzz 0.13.2`였다. 의존성을 새로 해석한 결과 `cargo-platform`이 0.3.3에서 Rust 1.97 이상이 필요한 0.3.5로 바뀌었다.

Rust 1.93.1에서 빈 Cargo 환경으로 기존 실패를 재현했다. `cargo install cargo-fuzz --version '=0.13.2' --locked`로 설치하자 배포본의 잠금 파일에 명시된 0.3.3을 빌드했고 `cargo fuzz --version`은 0.13.2를 출력했다. 설치 명령을 제외한 YAML 구조, 여섯 타깃, 러너, 실행 시간, 메모리 한도와 권한이 유지됐다. 이후 도구를 갱신할 때도 고정한 Rust 버전에서 새 배포본의 잠금 파일로 설치되는지 확인한다.

## 검증과 후속 기록

신규 회귀 검사는 변경 전 실패, 변경 후 성공했다. `actionlint`와 `git diff --check`를 통과했다. 로컬과 [CI의 워크플로 계약 검사](https://github.com/edwardkim/rhwp/actions/runs/51721488216/job/159889389540)에서 Python 378건과 Node 231건이 생략 없이 통과했다.

[Build & Test](https://github.com/edwardkim/rhwp/actions/runs/51721488216/job/159899503725), [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/51721488224), [Adapter](https://github.com/edwardkim/rhwp/actions/runs/51721488263), [Proptest](https://github.com/edwardkim/rhwp/actions/runs/51721488226)를 포함해 30개 검사가 성공했고 7개는 생략됐다. [최초 정책 실행](https://github.com/edwardkim/rhwp/actions/runs/51721488114)은 작업 시작 전에 종료됐으며 [완료 이벤트의 정책 감사](https://github.com/edwardkim/rhwp/actions/runs/51725107040)가 동일 커밋의 성공을 확정했다.

[실행 시간 자료 게시 로그](https://github.com/edwardkim/rhwp/actions/runs/51725245312/job/159901222448)에서 `sourceMergeSha`가 위 병합 커밋과 같고 `published`가 `true`임을 확인했다. [게시 커밋](https://github.com/edwardkim/rhwp/commit/4956bbbeaccb342376cf70d7078ddab21f33d14c) 확인 뒤 운영 기록을 분리했다.

## 같은 수정의 원격 실행

기본 브랜치용 [PR #10813](https://github.com/edwardkim/rhwp/pull/10813)의 `b1cf15f6b98ba7482316dd2745ea2bcc25db46a7`에서 [Fuzz smoke를 수동으로 한 번 실행](https://github.com/edwardkim/rhwp/actions/runs/51725313882)했다. 이 커밋과 #10811의 변경은 같으며 각 기준 브랜치의 기존 캐시 설정을 유지했다.

Ubuntu 24.04의 여섯 로그에서 모두 `cargo-platform 0.3.3` 컴파일과 `cargo-fuzz 0.13.2` 설치를 확인했다. 여섯 작업은 빌드를 마치고 각각 61초 동안 실행됐으며 전부 성공했다. 아래 수치는 이 실행에서 libFuzzer가 보고한 반복 횟수다.

| 타깃별 로그 | 실행 횟수 |
| --- | ---: |
| [`parse_hml`](https://github.com/edwardkim/rhwp/actions/runs/51725313882/job/159901446926) | 241,716 |
| [`parse_hwp`](https://github.com/edwardkim/rhwp/actions/runs/51725313882/job/159901446866) | 123,719 |
| [`parse_hwp3`](https://github.com/edwardkim/rhwp/actions/runs/51725313882/job/159901446915) | 8,763 |
| [`parse_hwpx`](https://github.com/edwardkim/rhwp/actions/runs/51725313882/job/159901446879) | 27,305 |
| [`parse_ooxml_chart`](https://github.com/edwardkim/rhwp/actions/runs/51725313882/job/159901446841) | 385,340 |
| [`parse_wmf`](https://github.com/edwardkim/rhwp/actions/runs/51725313882/job/159901446545) | 102,863 |

예약 작업에서 복구됐는지는 `main` 반영 뒤 해당 커밋을 포함하는 첫 예약 실행으로 확인한다.
