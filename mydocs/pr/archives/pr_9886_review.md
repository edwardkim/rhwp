# PR #9886 리뷰 — HWPX에서 지운 차트 자원 정리

## 최종 판정

메인터너 보정 후 수용 가능 — #9884 해결 범위의 로컬 검증 완료. 바탕쪽 참조 보존과 HWPX 차트 자원 정리가 함께 동작한다.

최종 통합 코드 `b454cc204a2313ddbf70f38b4df6a2c14e763137`를 검증했다. 필수 원격 CI를 확인한 뒤 병합한다.

## 접수 정보

[원 PR #9886](https://github.com/edwardkim/rhwp/pull/9886) · ArcSolver · devel · reviewer jangster77. 원 head `170d423a260dfd136f920e8e57fa1c9dc2be9fcf`. 시험 `f649b183d3`, 원 구현 `d5d4d4f696`, 최종 통합 보정 `b454cc204a`. 해결 범위는 [#9884](https://github.com/edwardkim/rhwp/issues/9884)다.

## 변경과 검토 범위

본문과 표 셀에서 차트를 지우면 저장 사본에서 해당 OOXML 차트 및 대체 OLE를 정리한다. 남은 차트 번호에 빈 자리가 있어도 다시 읽으며, 불러올 때부터 참조가 없는 자원의 기존 보존 정책을 유지한다.

원 PR을 먼저 적용한 뒤 마지막 #9880 바탕쪽 보정과 `bin_data_prune.rs`의 참조 수집부가 충돌했다. HWP 바탕쪽의 원시 순번 보존을 먼저 반영하고 HWPX 차트의 저장 ID를 기존 `content_index`로 별도 조회한다. 순번은 종전 방식으로 옮기며 차트의 저장 ID 자체는 유지한다. 반복 참조는 한 번만 조회한다.

## 검증 입력과 결과

| 편집·저장 경계 | 확인 |
| --- | --- |
| 본문 차트 삭제 | `tests/fixtures/inline-control-move/chart-before.hwpx`에서 삭제 후 차트 XML 및 대체 OLE가 모두 빠지고, 재열기에서 깨진 참조가 없다. |
| 유지와 실행 취소 | 편집하지 않은 저장본 및 삭제를 실행 취소한 저장본에 두 파트가 보존되며, 저장 후에도 편집 중 문서의 자원은 남는다. |
| 표 셀 차트 삭제 및 반복 저장 | `tests/fixtures/container_charts/container-charts.hwpx`에서 한 차트만 지운 뒤 두 번 저장·재열기했다. 다른 세 차트의 6개 파트는 바이트를 유지했고 본문 참조도 유효했다. |
| 공유 코드 회귀 | #9880의 바탕쪽 원시 순번, 실제 바탕쪽 그림 및 기존 그림·발췌·차트 테스트를 같은 통합 코드에서 확인했다. |

판정 증적은 HWPX ZIP의 파트 내용과 실제 `DocumentCore` 재열기 결과다. Print 조판 및 렌더러를 변경하지 않았다. [차트 저장·재열기 영수증](../assets/issue9878_storage_integration/chart-storage.json) · [전체 검증](../assets/issue9878_storage_integration/validation.json)

[정책·회귀·입력 검증 영수증](../assets/issue9878_storage_integration/validation.json)

## Merge 후 contributor PR comment 계획

지운 차트의 두 자원만 빠지고, 남은 파트 6개와 참조가 두 번 저장한 결과에서도 유지됐음을 보정 SHA 및 #9884 종료와 함께 기록한다.
