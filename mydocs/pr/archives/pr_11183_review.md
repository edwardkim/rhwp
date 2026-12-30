# PR #11183 검토 — test: 병합 칸의 쪽 끝과 WMF 창의 한 화소 경계 검사 보강 (#10904, #11056)

## 최종 판정

**메인터너 보정 후 수용 가능 — 아래 검토 범위 검증 완료.** 병합 칸과 WMF 검사를 보존하고, 내부 논리 창 끝의 한 화소 경계를 구분했다.

보정 담당은 jangster77이다. 보정 커밋 [`4d65962dd6`](https://github.com/edwardkim/rhwp/commit/4d65962dd6d9a093eb6ab38116f623600250b862), [`560eb2d73d`](https://github.com/edwardkim/rhwp/commit/560eb2d73d66dc62b52ce0e779619bb8b088d1f4)을 포함한 통합판에 한해 판정했다.

원 PR의 CI는 성공했다. GitHub가 보고한 병합 상태는 `MERGEABLE`이다. [통합 검증](../assets/integration_11148_11193_20261230/README.md)의 코드 `c28c1d7b6e39602f3fee9d26159624b674c04126`를 기준으로 검토했다. 통합 PR의 원격 CI와 병합은 별도 절차다.

## 접수 정보

- [원 PR #11183](https://github.com/edwardkim/rhwp/pull/11183) · @seo-rii · `devel` · 검토자 jangster77
- 원본 `5f0bff90fbfd98142868e73aa2a2c8fb30358922` · 기준 `b0540a9e58e4acf35e74bce091184591ba80a75b`
- 적용 커밋 `4d65962dd6d9`, `a054aeb140ba` · 직접 인쇄 대조 빌드 `bfdf013f1f71a48d81718813d0cf9177e6183cec`
- 참조 [#10904](https://github.com/edwardkim/rhwp/issues/10904), 참조 [#11056](https://github.com/edwardkim/rhwp/issues/11056)

## 변경과 검토 범위

앞쪽에서 이어진 병합 칸의 쪽 나눔과 WMF 창 끝의 1화소 차이를 확인한다. 안쪽 논리 창의 크기와 복원한 외부 장치 크기를 구별한다.

원본은 회귀 사례를 보강한다. #11169와 겹친 WMF 검사를 함께 유지했다. 내부 창과 복원한 장치 사이의 차이가 한 화소인지 두 화소인지 구별하지 못하는 경우가 있어 제품의 좌표 환산도 보정했다.

## 검증 입력과 결과

검사 파일

- [issue_10904_rowbreak_carried_span.rs](../../../tests/cases/issue_10904_rowbreak_carried_span.rs)
- [wmf_shared_bitmap_serialization.rs](../../../tests/cases/wmf_shared_bitmap_serialization.rs)

#11169와 함께 WMF 창 상태 복원과 화면 끝 좌표의 관계를 검사했다. [메인터너 보정 근거](../../tech/investigations/integration_11148_11193_20261230/11183.md)를 참조한다.

## 시각 증적과 남은 차이

한 화소 경계 검사와 #11169의 인쇄 대조를 함께 검토했다. [관련 입력과 쪽별 결과](../assets/integration_11148_11193_20261230/scores.tsv)에서 11169로 시작하는 행을 확인할 수 있다.

## Merge 후 contributor PR comment 계획

검증한 동작과 남은 범위를 원 PR에 알리고 병합 커밋으로 검토 기록을 연결한다.
