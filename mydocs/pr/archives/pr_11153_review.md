# PR #11153 검토 — fix(studio): 표의 왼쪽·위쪽 바깥 선을 눌러도 표를 고른다 (#11151)

## 최종 판정

**승인 — #11151 해결 범위 검증 완료.**

원 PR의 CI는 성공했다. GitHub가 보고한 병합 상태는 `MERGEABLE`이다. [통합 검증](../assets/integration_11148_11193_20261230/README.md)의 코드 `c28c1d7b6e39602f3fee9d26159624b674c04126`를 기준으로 검토했다. 통합 PR의 원격 CI와 병합은 별도 절차다.

## 접수 정보

- [원 PR #11153](https://github.com/edwardkim/rhwp/pull/11153) · @anthem82 · `devel` · 검토자 jangster77
- 원본 `3097c97195e14d1e4305ad1f67cdc527510cef3d` · 기준 `b0540a9e58e4acf35e74bce091184591ba80a75b`
- 적용 커밋 `871ad55283ed` · 직접 인쇄 대조 빌드 `bfdf013f1f71a48d81718813d0cf9177e6183cec`
- 종료 요청 [#11151](https://github.com/edwardkim/rhwp/issues/11151)

## 변경과 검토 범위

표 바깥쪽에서 선을 누른 경우, 안쪽 셀을 누른 경우와 중첩 표를 구분한다. 표를 고르는 동작이 셀 커서를 빼앗는지 확인한다.

표의 왼쪽과 위쪽 외곽선을 누르면 바깥 여백을 먼저 찾던 입력 처리 경로를 바꾼다. 표 선택과 셀 안쪽 문자 편집을 실제 브라우저에서 각각 검사한다.

## 검증 입력과 결과

검사 파일

- [table-outer-border-select.test.mjs](../../../rhwp-studio/e2e/table-outer-border-select.test.mjs)
- [table-outer-border-select.test.ts](../../../rhwp-studio/tests/table-outer-border-select.test.ts)

Chrome에서 표 테두리 선택 검사를 실행해 첫 쪽의 1·2단계 중첩 표와 다음 쪽의 표를 확인했다. 입력 처리만 바뀌어 인쇄 조판은 별도 변경 대상이 아니다.

## 시각 증적과 남은 차이

표 안쪽 문자 편집과 바깥 선 선택을 분리해 검사했다. 인쇄 결과로 마우스 선택 동작을 판단할 수 없어 Chrome에서 선택 대상을 확인했다.

## Merge 후 contributor PR comment 계획

검증한 동작과 남은 범위를 원 PR에 알리고 병합 커밋으로 검토 기록을 연결한다.
