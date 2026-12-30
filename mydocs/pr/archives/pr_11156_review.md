# PR #11156 검토 — fix(search): 그림이나 각주가 사이에 낀 글자를 한 낱말로 찾지 않는다 (#11155)

## 최종 판정

**승인 — #11155 해결 범위 검증 완료.**

원 PR의 CI는 성공했다. GitHub가 보고한 병합 상태는 `MERGEABLE`이다. [통합 검증](../assets/integration_11148_11193_20261230/README.md)의 코드 `c28c1d7b6e39602f3fee9d26159624b674c04126`를 기준으로 검토했다. 통합 PR의 원격 CI와 병합은 별도 절차다.

## 접수 정보

- [원 PR #11156](https://github.com/edwardkim/rhwp/pull/11156) · @anthem82 · `devel` · 검토자 jangster77
- 원본 `778bce2632bbf42756e4b92056775c174b0108bc` · 기준 `b0540a9e58e4acf35e74bce091184591ba80a75b`
- 적용 커밋 `70b193a502ed` · 직접 인쇄 대조 빌드 `bfdf013f1f71a48d81718813d0cf9177e6183cec`
- 종료 요청 [#11155](https://github.com/edwardkim/rhwp/issues/11155)

## 변경과 검토 범위

그림이나 각주가 두 글자 사이에 있는 경우를 연속된 문자열과 대조한다. 검색과 일괄 바꾸기가 제어 문자를 건너뛰는지 확인한다.

그림과 각주의 제어 위치에서 검색 단위를 끊는다. 화면에 붙어 보이는 글자도 제어 문자를 건너 일괄 치환하면 내용이 없어질 수 있어 치환 후 개체 수도 검사한다.

## 검증 입력과 결과

검사 파일

- [search_word_split_by_control.rs](../../../tests/cases/search_word_split_by_control.rs)

실제 WASM에서 [각주가 있는 입력](../../../samples/search_word_split_by_control/marks.hwpx)과 [개체가 있는 입력](../../../samples/search_word_split_by_control/objects.hwpx)의 ‘나나’를 ‘새글자’로 모두 바꿨다. 치환 수는 각각 1건과 2건이었다.

## 시각 증적과 남은 차이

실제 입력에서 검색과 모두 바꾸기를 대조하고 HWP와 HWPX 모두 저장·다시 열기를 두 번씩 수행했다. 제어 문자가 끼어 있는 두 조각을 연결해 치환하지 않았다.

## Merge 후 contributor PR comment 계획

검증한 동작과 남은 범위를 원 PR에 알리고 병합 커밋으로 검토 기록을 연결한다.
