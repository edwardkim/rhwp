# PR #10813 검토 — 기본 브랜치의 Fuzz smoke 설치 복구

## 최종 판정

[PR #10813](https://github.com/edwardkim/rhwp/pull/10813)의 [셀프 리뷰](https://github.com/edwardkim/rhwp/pull/10813#pullrequestreview-6504450380)와 전체 CI, 수동 Fuzz smoke를 확인하고 `main`에 병합했다. 작성자의 리뷰는 GitHub에서 `COMMENTED`로 집계됐다. 메인테이너가 이 PR의 승인 리뷰 1건 요건에 한해 예외를 승인했다. 병합 전후 `main`의 보호 설정은 같다.

| 구분 | SHA |
| --- | --- |
| 기준 | `d29161a12171a8dab4982089752b25414fd2bd4f` |
| 검증한 커밋 | `b1cf15f6b98ba7482316dd2745ea2bcc25db46a7` |
| [병합 커밋](https://github.com/edwardkim/rhwp/commit/915ddb6e8aebd2ff147a14e280b38646f4939141) | `915ddb6e8aebd2ff147a14e280b38646f4939141` |
| 검증본과 병합본의 공통 트리 | `4539c87331257c883d57f73c3eb98e0bbdbd87f4` |

## 수정과 검증

[예약 실행](https://github.com/edwardkim/rhwp/actions/runs/51711265334)의 설치 오류를 Rust 1.93.1에서 재현했다. [devel의 수정](pr_10811_review.md)과 동일하게 `cargo-fuzz 0.13.2`를 배포본의 잠금 파일로 설치하고 명령을 회귀 검사에 추가했다. 변경은 이 두 파일에 한정했다. 러너, 캐시, 검사 대상, 권한과 실행 제한은 유지했다. 제품의 조판·저장 경로에는 변경이 없다.

- 로컬과 [워크플로 계약 검사](https://github.com/edwardkim/rhwp/actions/runs/51725280800/job/159901540312)에서 Python 374건과 Node 231건이 통과했다. 새 검사는 수정 전 실패하고 수정 후 통과했다.
- [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/51725280800/job/159909803680), [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/51725280719), [Adapter](https://github.com/edwardkim/rhwp/actions/runs/51725280729), [Proptest](https://github.com/edwardkim/rhwp/actions/runs/51725280732)와 [수동 Fuzz smoke](https://github.com/edwardkim/rhwp/actions/runs/51725313882)를 포함해 같은 제출 커밋의 검사 36건이 성공했고 6건은 생략됐다.
- [여섯 타깃의 실제 로그](pr_10811_review.md#같은-수정의-원격-실행)에서 각각 `cargo-platform 0.3.3` 컴파일, `cargo-fuzz 0.13.2` 설치, 빌드와 61초간의 퍼징을 확인했다.

## 병합 후 확인

`devel`과 새 `main`의 병합 시뮬레이션 결과는 `devel`의 트리와 같다. [nextest 실행 시간 자료](https://github.com/edwardkim/rhwp/actions/runs/51725245312)는 #10811의 `devel` 병합 시 게시됐다. 이 자료의 갱신 워크플로는 `main`에 push할 때 실행되지 않는다.

병합으로 [GitHub Pages 자동 배포](https://github.com/edwardkim/rhwp/actions/runs/51729745188)가 시작됐다. [이슈 #10810](https://github.com/edwardkim/rhwp/issues/10810)은 수정이 포함된 첫 `main` 예약 실행에서 여섯 작업의 설치·빌드·퍼징 결과를 확인한 뒤 종료한다.
