# PR #11152 검토 — fix(hwp): 글맵시가 든 HWP 를 고쳐 저장해도 글맵시 레코드를 그대로 쓴다 (#11150)

## 최종 판정

**승인 — #11150 해결 범위 검증 완료.**

원 PR의 CI는 성공했다. GitHub가 보고한 병합 상태는 `MERGEABLE`이다. [통합 검증](../assets/integration_11148_11193_20261230/README.md)의 코드 `c28c1d7b6e39602f3fee9d26159624b674c04126`를 기준으로 검토했다. 통합 PR의 원격 CI와 병합은 별도 절차다.

## 접수 정보

- [원 PR #11152](https://github.com/edwardkim/rhwp/pull/11152) · @anthem82 · `devel` · 검토자 jangster77
- 원본 `16ebc93b6e6c27be6caa9a1620595ddf56f8eccd` · 기준 `b0540a9e58e4acf35e74bce091184591ba80a75b`
- 적용 커밋 `0a82cffe8066` · 직접 인쇄 대조 빌드 `bfdf013f1f71a48d81718813d0cf9177e6183cec`
- 종료 요청 [#11150](https://github.com/edwardkim/rhwp/issues/11150)

## 변경과 검토 범위

글맵시가 들어 있는 HWP에서 본문만 고친 뒤 글맵시 레코드와 그림이 남는지 비교한다. #11180의 OLE 도형 분기와 통합할 때 두 경로를 독립적으로 유지한다.

#11180의 도형 파서와 같은 파일을 건드린다. 글맵시 전용 레코드와 OLE 객체 종류를 나누어 보존하고 본문 편집·재저장에서 원본의 글맵시를 대조한다.

## 검증 입력과 결과

검사 파일

- [hwp_text_art_save.rs](../../../tests/cases/hwp_text_art_save.rs)

실제 WASM에서 글맵시를 포함한 [원본](../../../tests/fixtures/hwp_text_art/text_art.hwp)을 연 뒤 본문 앞에 ‘고침’을 삽입했다. 편집 전과 편집 후의 SVG 해시를 각각 기준판과 비교해 두 경우 모두 일치했다.

## 시각 증적과 남은 차이

HWP 본문을 편집하고 두 번 저장·재개방했다. 글맵시 5개의 레코드는 원본과 일치한다. HWPX 변환에서는 사각형 5개가 남는 기존 제약이 있다. 이미 저장본에서 사라진 글맵시의 복구와 HWPX 변환은 이 변경의 범위 밖이다.

## Merge 후 contributor PR comment 계획

검증한 동작과 남은 범위를 원 PR에 알리고 병합 커밋으로 검토 기록을 연결한다.
