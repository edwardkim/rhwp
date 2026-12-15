# PR #10338 리뷰 — Actions 캐시 용량별 세대 보존

## 최종 판정

**승인.** 캐시 사용량별 보존 범위와 삭제 직전 보호 조건을 코드와 로컬 계약 검사에서 확인했다. 통합 PR의 최종 head CI는 병합 전 별도로 확인한다.

## 접수 정보

| 항목 | 확인 |
| --- | --- |
| 원 PR | [#10338](https://github.com/edwardkim/rhwp/pull/10338), postmelee, 대상 `devel` |
| 원 head | `5505f14356f53995eb71a349004e57c7e007062b` |
| 통합 기준 및 적용 SHA | `11c085913a0ea4bfbc80569028cd3b232a95c071` → `22fdbf5b9dc4456cf4194f5425692302a58e9e01` |
| 리뷰어와 원 head CI | `jangster77` · [필수 검사](https://github.com/edwardkim/rhwp/actions/runs/49334574624) 성공 |
| 관련 이슈 | [#9911](https://github.com/edwardkim/rhwp/issues/9911) 참조 |

## 변경과 검증

- 캐시의 ref·version·키 그룹별 최신 세대를 보존한다. 용량 정리에서 낮은 사용률과 최근 사용, 임계 구간의 정리 목표 및 끝 조건을 확인했다.
- 열린 PR의 ref, 작업 대기·실행, 새 캐시 등록과 접근 시각 변경을 확인해 삭제를 보류한다. 삭제 직전에 목록과 실행 상태를 다시 조회한다. API 조회와 삭제 간에 새로 시작하는 실행을 원자적으로 막는 기능은 GitHub API에서 제공되지 않아 보존 조건의 한계로 기록했다.
- `dry_run`에서는 삭제 호출 없이 예정 캐시를 집계한다. 빈 목록, 목록 조회 실패, 삭제 실패의 중단 조건을 테스트했다. 실제 저장소의 캐시를 지우는 워크플로 실행은 검토 과정에서 수행하지 않았다.
- 워크플로와 계약 테스트가 같은 통합 후보에서 `actionlint -color=false .github/workflows/cache-generation-sweep.yml`와 `python3 -m unittest discover -s scripts/tests -p test_cache_sweep_workflow.py`를 실행했다. 워크플로 문법 검사와 계약 테스트 34건이 통과했다.
- 변경은 GitHub Actions 워크플로, 운영 문서 및 계약 테스트에 한정돼 시각 검증은 이 원 PR에 해당하지 않는다. CI 변경에 따른 후속 기록은 옵션 2를 적용한다.

## Merge 후 contributor PR comment 계획

원 PR의 최종 리뷰에 통합 PR과 병합 SHA 및 CI 링크를 적고, 캐시 세대 보호와 계약 검사 결과를 안내한다. #9911은 참조로 연결한다.

## 통합 병합과 CI

[통합 PR #10364](https://github.com/edwardkim/rhwp/pull/10364)의 최종 head `ac1d493eb94e41a93eb54ae49fe3eb9b9e15b008`에서 [Full CI](https://github.com/edwardkim/rhwp/actions/runs/49519745869)를 확인했다.
병합 커밋은 [`39e7ec4f1ec7d7fc591b7f1cd3bc10ffb152b0db`](https://github.com/edwardkim/rhwp/commit/39e7ec4f1ec7d7fc591b7f1cd3bc10ffb152b0db)다. 캐시 CI 변경이 포함되어 병합 후 기록은 옵션 2로 반영한다.
