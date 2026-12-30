# PR #11169 검토 — 문서 #674·#453·#549: 쪽을 넘는 표 줄과 행, SaveDC 안 창을 줄인 WMF 그림을 한글 인쇄본에 맞춘다

## 최종 판정

**메인터너 보정 후 수용 가능 — 아래 검토 범위 검증 완료.** WMF의 내부 논리 창과 장치의 끝을 구분해 #11183의 한 화소 경계 검사도 만족시켰다.

보정 담당은 jangster77이다. 보정 커밋 [`560eb2d73d`](https://github.com/edwardkim/rhwp/commit/560eb2d73d66dc62b52ce0e779619bb8b088d1f4)을 포함한 통합판에 한해 판정했다.

원 PR의 CI는 성공했다. GitHub가 보고한 병합 상태는 `MERGEABLE`이다. [통합 검증](../assets/integration_11148_11193_20261230/README.md)의 코드 `c28c1d7b6e39602f3fee9d26159624b674c04126`를 기준으로 검토했다. 통합 PR의 원격 CI와 병합은 별도 절차다.

## 접수 정보

- [원 PR #11169](https://github.com/edwardkim/rhwp/pull/11169) · @planet6897 · `devel` · 검토자 jangster77
- 원본 `3c689df5bffe5fa5ba36b2204d21408ceddd5533` · 기준 `b0540a9e58e4acf35e74bce091184591ba80a75b`
- 적용 커밋 `b62185ccefa9`, `9080a68854f5`, `7a63386fcb96`, `bc0ffd2b8031`, `7cd6ac539707`, `732cbfdf01bf`, `4e20bd06ea29` · 직접 인쇄 대조 빌드 `bfdf013f1f71a48d81718813d0cf9177e6183cec`
- 외부 참조 [planet6897/rhwp-issue-docs#674](https://github.com/planet6897/rhwp-issue-docs/issues/674), 외부 참조 [planet6897/rhwp-issue-docs#453](https://github.com/planet6897/rhwp-issue-docs/issues/453), 외부 참조 [planet6897/rhwp-issue-docs#549](https://github.com/planet6897/rhwp-issue-docs/issues/549)

## 변경과 검토 범위

표의 행 경계와 쪽을 넘는 줄을 검사하고, WMF에서 장치 상태 저장·복원 전후 좌표계가 섞이지 않는지 #11183과 함께 확인한다.

#11183의 한 화소 경계 사례와 함께 검사했다. SaveDC 안쪽의 창을 복원 뒤 장치 전체로 늘리면 부분 그림이 왜곡된다. 안쪽 논리 창의 마지막 화소와 바깥 장치 경계를 분리했다.

## 검증 입력과 결과

검사 파일

- [docs674_row_boundaries_and_nested_window.rs](../../../tests/cases/docs674_row_boundaries_and_nested_window.rs)

| 입력 | 한컴 인쇄본 | 쪽수 |
|---|---|---:|
| [exemption_license_table.hwp](../../../samples/docs674/exemption_license_table.hwp) | [exemption_license_table-2020.pdf](../../../pdf/docs674/exemption_license_table-2020.pdf) | 6 |
| [labor_trend_proposal.hwp](../../../samples/docs674/labor_trend_proposal.hwp) | [labor_trend_proposal-2020.pdf](../../../pdf/docs674/labor_trend_proposal-2020.pdf) | 12 |
| [water_industry_plan.hwp](../../../samples/docs674/water_industry_plan.hwp) | [water_industry_plan-2020.pdf](../../../pdf/docs674/water_industry_plan-2020.pdf) | 5 |

[입력·PDF 해시](../assets/integration_11148_11193_20261230/inputs.tsv) · [전쪽 수치](../assets/integration_11148_11193_20261230/scores.tsv) · [원 PR 대조](../assets/integration_11148_11193_20261230/recheck.tsv) · [검증 글꼴](../assets/integration_11148_11193_20261230/fonts.tsv)

| 문서 | 대표 쪽 | Native 최저 | fresh WASM 최저 |
|---|---:|---:|---:|
| exemption_license_table-2020 | 6 | [99.94% (1쪽)](../assets/integration_11148_11193_20261230/cases/11169-exemption_license_table-2020/native/review_001.png) | [99.94% (1쪽)](../assets/integration_11148_11193_20261230/cases/11169-exemption_license_table-2020/wasm/review_001.png) |
| labor_trend_proposal-2020 | 10 | [99.85% (11쪽)](../assets/integration_11148_11193_20261230/cases/11169-labor_trend_proposal-2020/native/review_011.png) | [99.85% (11쪽)](../assets/integration_11148_11193_20261230/cases/11169-labor_trend_proposal-2020/wasm/review_011.png) |
| water_industry_plan-2020 | 4 | [99.75% (5쪽)](../assets/integration_11148_11193_20261230/cases/11169-water_industry_plan-2020/native/review_005.png) | [99.75% (5쪽)](../assets/integration_11148_11193_20261230/cases/11169-water_industry_plan-2020/wasm/review_005.png) |

인쇄 대조 빌드는 `bfdf013f1f71a48d81718813d0cf9177e6183cec`, Studio의 CanvasKit 준비 보정 빌드는 `e9bbb0bdfd0dbb625f9ddd84dd444385779edd3e`이다.

## 시각 증적과 남은 차이

- Native 23쪽 중 최저 99.75%는 `11169-water_industry_plan-2020` 5쪽이다. 동일 기준판 대비 하락 0쪽, 2%p 초과 하락 0쪽.
- fresh WASM 23쪽 중 최저 99.75%는 `11169-water_industry_plan-2020` 5쪽이다. 동일 기준판 대비 하락 0쪽, 2%p 초과 하락 0쪽.

## Merge 후 contributor PR comment 계획

[전쪽 판정](../assets/integration_11148_11193_20261230/scores.tsv)과 위 표의 문서별 대표 쪽을 원 PR 주장과 연결한다. 두 출력 경로의 비교·겹침 그림을 `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/integration_11148_11193_20261230/cases/<문서>/<경로>/overlay_NNN.png` 형식으로 고정한다. 병합 뒤 파일 접근을 확인하고 직접 판독한 결과를 `--body-file`로 게시한 뒤 API로 다시 읽어 확인한다.
