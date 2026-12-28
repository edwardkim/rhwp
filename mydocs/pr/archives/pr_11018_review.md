# PR #11018 셀프 리뷰 — 엔진 크레이트 분리 설계

## 최종 판정

**승인.** #11012의 설계 완료 조건 네 가지를 확인했다. 이 기록을 포함하는 최종 커밋의 필수 검사와 정책 감사, 최신 `devel`과의 병합 결과를 확인한 뒤 일반 병합한다.

## 접수 정보

| 항목 | 검토 시점의 값 |
| --- | --- |
| PR과 담당 | [#11018](https://github.com/edwardkim/rhwp/pull/11018), `edwardkim`의 셀프 리뷰, 별도 리뷰어 없음 |
| 기준 | `devel`의 `6e079f39b5eeaf2366c43719b0621a8ab66570c0` |
| 최초 제출본 | `8c58b317569cee48186cc9e0874341ce8aeb20de`, 9개 커밋, 문서 2개와 TSV 14개 추가, 총 956줄 |
| 관련 이슈 | [#11012](https://github.com/edwardkim/rhwp/issues/11012) 참조. [#11013](https://github.com/edwardkim/rhwp/pull/11013)의 CLI 분리 결과를 기준으로 삼았다. |
| 상태 | 2026-12-28, 일반 Open PR, GitHub 병합 가능. 제출 당시 작성자의 다른 열린 PR은 없었다. |

## 변경과 검토 범위

| 설계 완료 조건 | 검토 결과 |
| --- | --- |
| 배포 파일, 크기와 의존 관계 | [포장 원장](../../report/assets/issue11012/packages.tsv)에서 엔진의 Git 소스 9,138,805바이트와 Cargo 압축본 9,108,611바이트를 구분했다. [역방향 참조](../../report/assets/issue11012/reverse.tsv)에는 문서 형식에서 렌더링으로 향하는 참조가 7개 파일에 남는다. |
| 경계 대안과 API 보존 | [경계안 비교](../../report/task_m100_11012_report.md#파일-경계별-실험)에서 형식만 옮기면 루트의 800만 바이트 목표까지 143,622바이트가 남는다. 형식과 렌더링을 나누고 주소 타입의 소유자와 편집 동작을 분리하는 근거를 확인했다. |
| 절감량과 독립 소비 검증 | [세 묶음 재압축](../../report/assets/issue11012/three.tsv)의 합계는 원래보다 535바이트 크다. 이관 뒤에는 매니페스트와 자산 고지를 포함해 다시 포장한다. [검증 계획](../../plans/task_m100_11012_impl.md)에 Rust 공개 경로와 기능 선택, CLI 설치, npm 초기화와 Native·브라우저 동작을 포함했다. |
| CI, 게시 순서와 복구 | [단계별 이관](../../report/task_m100_11012_report.md#이관검증중단-순서)에 기준과 후보의 패키지별 용량 비교, 순차 게시와 복구 조건이 있다. v0.9.4 구현에서 `dev-tools` 선택과 기존 CLI 설치 실패의 해소 여부를 별도로 확인해야 한다. |

## 검증 입력과 결과

- `scripts/crates_io_source_preflight.py`로 기준 커밋의 소스를 다시 포장했다. 15개 Git 압축본과 같은 기준에서 확보한 15개 Cargo 압축본의 파일 수·크기·SHA-256이 원장과 일치했다. [6개 소비 구성](../../report/assets/issue11012/totals.tsv)의 고유 압축본 340개도 크기와 해시를 확인해 합계를 재계산했다.
- `src/`의 Rust 파일 1,675개에서 직접 참조 13,259행과 역방향 참조 53행을 재현했다. [경계 실험 6개](../../report/assets/issue11012/probes.tsv)와 묶음별 크기가 일치했다. 공개 `@rhwp/core@0.9.3`의 ESM 내보내기와 [타입 선언](../../report/assets/issue11012/npm-core-0.9.3.tsv) 23개를 대조했다.
- [PR 유입 분석](../../report/task_m100_11012_report.md#pr-유입과-파일-이관)의 14일 집계와 모의 병합별 커밋을 대조했다. 두 영역을 함께 옮긴 39건 중 위치 충돌 6건과 옛 경로에 새 모듈이 남은 3건을 구분했다. 후자의 네 파일은 이관 도구로 검출해야 한다.
- `git diff --check`와 변경 문서의 상대 링크·앵커 검사를 통과했다. 로컬 병합 트리 `2f416d8a37fb6cff2e527af256351c5d53185004`는 GitHub 시험 병합 `b2b1a62a0d93a7f76fb4c35a698b96cefb993f7c`의 트리와 같았다.
- 최초 제출본의 HWP·HWPX·PDF·글꼴 검증 입력 4개를 로컬 파일과 Git 객체 단위로 대조했다. 조판 원칙 준수 검토에서 실행 경로, 데이터와 테스트 입력 변경은 없었다. 문서 전용 변경이므로 제품의 Rust 전체 회귀·lint와 Native·WASM 시각 검증은 적용하지 않았다.

## 최초 제출본의 GitHub 검사

- [CI 사전 검사](https://github.com/edwardkim/rhwp/actions/runs/52202202102/job/161426444137)가 `all-review-only-no-code-impact`를 선택했다. [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/52202202102/job/161426584746)와 [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/52202201977), [Proptest](https://github.com/edwardkim/rhwp/actions/runs/52202201997), [Adapter 비교](https://github.com/edwardkim/rhwp/actions/runs/52202202051)가 성공했다. 생략된 작업은 실행 건수에 포함하지 않았다.
- [최초 정책 실행](https://github.com/edwardkim/rhwp/actions/runs/52202201862)은 작업 시작 전 `startup_failure`로 끝났다. 선행 워크플로우 완료 후 [후속 정책 감사](https://github.com/edwardkim/rhwp/actions/runs/52202279499)가 위 제출본과 정확한 기준 SHA에 대해 `CI Impact Policy` 성공을 게시했다.
