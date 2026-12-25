# PR #10808 셀프 리뷰 · 11월까지의 작업 기록 보관 1차

2026년 12월 25일 · [이슈 #10806](https://github.com/edwardkim/rhwp/issues/10806) · [PR #10808](https://github.com/edwardkim/rhwp/pull/10808) · [보관 기준](../../plans/archive_202611.md)

## 검토 결과

기준 `ff5b9c38c8449916b8a9e60c723f536a2de2f7c0`에서 작업 기록 1,035개를 보관했다. 외부 문서 52개의 상대 링크와 [기여자 검사](../../../scripts/tests/test_release_record_contributors.py)가 읽는 [릴리스 기록](../../working/archives/task_m100_6584_release_notes.md)의 경로를 함께 갱신했다. 기존 동명 자료 7쌍은 두 버전을 모두 보존했다. 12월에 같은 이름을 다시 사용한 [#5447의 실측 보고서](../../report/task_m100_5447_report.md)는 원래 위치에 있다.

- 후보 `eb5d3e8a0b893b5281f10bf0b33cf02644fbea26`의 변경 파일은 GitHub에서도 1,544개다. 추가와 삭제를 분리하면 2,579개다. 기존 Markdown 1,542개 중 415개는 바이트가 같고 1,127개는 링크나 정본 경로만 달라졌다.
- 내부 링크 82,877개 중 4,921개를 고쳤다. 이동 전후 대상과 유효 여부가 모두 같았다. 기본 링크 검사와 메타데이터 검사는 기존 오류 각각 1건과 100건으로 종료 코드 1이며, 두 검사 모두 기준과 출력이 동일했다. 기여자·링크 검사 20건, 정책·워크플로 검사 312건과 공백 검사가 통과했다.
- #10805를 포함한 `devel`의 `5dd9c2d9e949346da90b07fa0151673f6a33467a`와 병합한 예상 트리는 `5e086aa1e159fa944bda9139b563fa5ee3ed2762`다. 12월 작업 기록 8개가 추가된 기준에서도 내부 링크 83,177개의 대상과 유효 여부가 유지됐다.

## 원격 검사와 병합 조건

후보에서 [CI](https://github.com/edwardkim/rhwp/actions/runs/51711700097), [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/51711700140), [Adapter](https://github.com/edwardkim/rhwp/actions/runs/51711700293), [Proptest](https://github.com/edwardkim/rhwp/actions/runs/51711700168)가 성공했다. 체크 30개가 성공했고 7개가 생략됐다. [초기 정책 실행](https://github.com/edwardkim/rhwp/actions/runs/51711697169)은 공개 저장소의 `pull_request_target` 제한으로 시작하지 못했다. 검사 완료 후 [자동 감사](https://github.com/edwardkim/rhwp/actions/runs/51715212061)가 같은 커밋에 성공을 게시했다.

검토 결과 1차 보관 범위를 수용한다. 이 기록을 포함한 커밋의 필수 검사와 정책 감사, 최신 기준과의 병합을 다시 확인한다. 남은 821개는 1차 병합 뒤 최신 기준에서 별도 PR로 처리하므로 이슈는 열어 둔다.
