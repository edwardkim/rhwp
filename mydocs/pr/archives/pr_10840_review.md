# PR #10840 검토 — Gym 운영 종료와 독립 성능 비교 도구·MCP 안내 분리

## 최종 판정

**승인**. [#10828](https://github.com/edwardkim/rhwp/issues/10828)의 Gym 종료 범위를 검토했다.
[셀프 리뷰](https://github.com/edwardkim/rhwp/pull/10840#pullrequestreview-6507060552) 때 취소 상태였던
Proptest의 재실행 성공까지 확인한 뒤 2026년 12월 25일 20시 48분(KST)에
[PR #10840](https://github.com/edwardkim/rhwp/pull/10840)을 `devel`에 일반 병합했다.

| 항목 | 검토 결과 |
|---|---|
| 작성자·검토자 | edwardkim · 본인 PR, 셀프 리뷰 |
| 변경 규모 | 커밋 3개, 파일 2,302개, 842줄 추가, 155,754줄 삭제 |
| 기준 | `dd02c9d02b92115294c81d1a57dc735cced24d2e` |
| 구현 | `ed09f7e52daa2e62fe310f270afda18ec721babe` |
| 검증 기록을 포함한 최종 커밋 | `4d09330dd63e680839adb01501caf90c3a8512a7` |
| [병합 커밋](https://github.com/edwardkim/rhwp/commit/b2c3198bd63b30493436f783c1c9499b92df73b7) | `b2c3198bd63b30493436f783c1c9499b92df73b7` |

병합 직전 충돌이 없었고, 최종 커밋과 로컬 병합 시뮬레이션, GitHub의 병합 예정 트리 및 실제 병합 트리가 모두
`ab796e55ccf6eb3b21403f7a5369a2fcf0228000`으로 일치했다.

## 운영 종료와 호환성

- `gym/` 아래 추적 파일 2,138개 중 2,137개를 제거하고 [독립 성능 비교기](../../../tools/competitive_bench.py)를 옮겼다.
  이전 JSON으로 보고서를 다시 만들 수 있다. 전용 CI에서 유지할 비교기 검사 3개 모듈 163건은 공용 Lint에서 실행했다.
- 부서 배정과 온보딩 경로에서 과제·채점 의존성을 없앴다. 8개 부서의 안내서와 일반 부서 6곳의 CLI 도움말을 확인했다.
  제출물 4,473개와 키를 제외하는 Git 규칙을 유지했다.
- `rhwp://docs/gym`의 이름과 MIME, 응답 구조를 유지했다. 빈 폴더에서 [종료 안내](../../manual/gym_optional_tool.md)와
  종료 직전 커밋에 고정한 문서 링크, 미등록 URI의 오류 응답을 확인했다.
- 다음 승격 시 전용 워크플로의 기존 경로와 파일 해시가 일치하는 삭제에만 같은 후보의 수동 CI 증거를 적용한다.
  실행 누락·다른 해시·파일 재등장 등 11개 반례를 거부했다. 실제 `main` 승격과 기존 배포본 변경은 수행하지 않았다.

## 로컬 검증과 입력

[구현 계획](../../plans/task_m100_10828_impl.md)과 [실행 기록](../../working/task_m100_10828_stage1.md)에
실행 조건과 대조 결과를 남겼다. Rust 전체 회귀 16,094건, Studio 3,078건, 에이전트 검사 39건이 통과했다.
워크플로 계약은 Python 379건과 Node 235건, 변경 분류·재사용 검사는 484건을 통과했다.

조판 원칙과 전쪽 시각 검증은 비해당이다. Rust 제품 변경은 MCP 설명과 안내 리소스에 한정되며,
Studio는 차트 검사의 Gym 메타데이터만 제거했다. 조판·렌더링·저장 경로와 기준 이미지는 그대로다.
연구 노트 HWP와 파생 HWPX는 각각 13건을 통과했고, Chrome에서 차트 편집·실행 취소와 한셀 OLE 대조군을 확인했다.
아래 기존 입력의 실제 파일과 최종 커밋의 내용을 대조했다. 별도 기준 PDF를 사용하지 않았다.

| 입력 | SHA-256 |
|---|---|
| [samples/shift-return.hwp](../../../samples/shift-return.hwp) | `78969c3bbe753373a3d5e983e7a0ea0dbbf132817bb25427f1ebdef851f8bd57` |
| [samples/rnote/labnote-001.hwp](../../../samples/rnote/labnote-001.hwp) | `8401e778edc386f0a87a0df4120a2cf0733aee36c84070ddc864499bde73a1af` |
| [samples/chart/세로막대형/묶은세로막대형.hwp](../../../samples/chart/세로막대형/묶은세로막대형.hwp) | `12e8b4034cb236cc2fc20b777f90628825111e2ee8d8ec81e97f3fa60987d644` |
| [samples/한셀OLE.hwp](../../../samples/한셀OLE.hwp) | `fdc595a2f5f99f97653b91e57b4c74090391495ce5f84ef2e60308ea4b8e9da3` |

## CI와 실행 시간 자료

- [전체 CI](https://github.com/edwardkim/rhwp/actions/runs/51766341648/attempts/2)에서 Archive C의 첫 체크아웃이
  60분 상한을 넘었다. [재실행](https://github.com/edwardkim/rhwp/actions/runs/51766341648/job/160058903154)에서 2,473건이 통과했고
  필수 [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/51766341648/job/160067237117)가 성공했다.
- [Proptest](https://github.com/edwardkim/rhwp/actions/runs/51766341521/job/160072692285)는 첫 시도에서 체크아웃 중 45분 상한에 도달했다.
  두 번째 시도에서 9개 모듈 63건이 통과했다. 정규 회귀와 로컬 디버그 검사에서도 동일한 테스트 63건을 확인했다.
- [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/51766341541), [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/51766341522),
  [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/51766341551), [Print receipt index](https://github.com/edwardkim/rhwp/actions/runs/51766341413)가 성공했다.
  최초 [정책 컨트롤러](https://github.com/edwardkim/rhwp/actions/runs/51766341349)는 시작하지 못했다.
  [완료 후 감사](https://github.com/edwardkim/rhwp/actions/runs/51773947572/attempts/2)와 최종 정책 상태는 성공했다.
  최종 커밋의 검사 결과는 33개 성공, 7개 생략이다.
- [nextest 실행 시간 자료 게시](https://github.com/edwardkim/rhwp/actions/runs/51780351201)에서
  `sourceMergeSha`가 위 병합 커밋과 같고 `published=true`임을 확인했다.
  측정 자료 커밋은 [`f03c296a1a`](https://github.com/edwardkim/rhwp/commit/f03c296a1a46ce4ade94c6dfff794f308be45374)다.

## 남은 범위

같은 소스의 PDF 백엔드와 조합한 패키지 빌드 및 MCP 검사는 통과했다. 기준에서도 재현한 crates.io 용량 초과와
레지스트리 PDF 백엔드의 API 차이, 기존 문서와 보조 검사의 제약은 [실행 기록](../../working/task_m100_10828_stage1.md)에 구분했다.

CI 변경에 대한 [별도 기록 절차](../../manual/pr_review/post_merge.md#711-ci-변경-pr은-옵션-2로-후속-기록)를 적용한다.
기록 반영 뒤 [#6684](https://github.com/edwardkim/rhwp/issues/6684)에 Gym 운영 종료로 튜토리얼 개선을 중단하는 이유를 남기고
그 결과를 #10828의 완료 근거로 연결한다.
