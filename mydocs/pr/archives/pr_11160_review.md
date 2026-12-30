# PR #11160 검토 — 문서 #147·#207·#314·#320: 그림과 표 뒤 글줄, 쪽을 넘는 그림, 칸 안 그림 캡션의 자리를 한글 인쇄본에 맞춘다

## 최종 판정

**승인 — 아래 검토 범위 검증 완료.**

원 PR의 CI는 성공했다. GitHub가 보고한 병합 상태는 `MERGEABLE`이다. [통합 검증](../assets/integration_11148_11193_20261230/README.md)의 코드 `c28c1d7b6e39602f3fee9d26159624b674c04126`를 기준으로 검토했다. 통합 PR의 원격 CI와 병합은 별도 절차다.

## 접수 정보

- [원 PR #11160](https://github.com/edwardkim/rhwp/pull/11160) · @planet6897 · `devel` · 검토자 jangster77
- 원본 `ce2c8cea8522a4851a2630fa3061c5cc0c7d984f` · 기준 `b0540a9e58e4acf35e74bce091184591ba80a75b`
- 적용 커밋 `30130b7f4077`, `eda34f0a626a`, `3358dea60694`, `b68954f808dd`, `09ac274776a4`, `eca4205ed30b` · 직접 인쇄 대조 빌드 `bfdf013f1f71a48d81718813d0cf9177e6183cec`
- 외부 참조 [planet6897/rhwp-issue-docs#147](https://github.com/planet6897/rhwp-issue-docs/issues/147), 외부 참조 [planet6897/rhwp-issue-docs#207](https://github.com/planet6897/rhwp-issue-docs/issues/207), 외부 참조 [planet6897/rhwp-issue-docs#314](https://github.com/planet6897/rhwp-issue-docs/issues/314), 외부 참조 [planet6897/rhwp-issue-docs#320](https://github.com/planet6897/rhwp-issue-docs/issues/320)

## 변경과 검토 범위

그림과 표가 이어진 문단의 다음 줄 원점, 쪽을 넘는 그림과 칸 안 그림의 캡션 위치를 대조한다.

## 검증 입력과 결과

검사 파일

- [docs147_picture_and_table_origins.rs](../../../tests/cases/docs147_picture_and_table_origins.rs)
- [issue_10177_extent_resume_verdict.rs](../../../tests/cases/issue_10177_extent_resume_verdict.rs)

| 입력 | 한컴 인쇄본 | 쪽수 |
|---|---|---:|
| [drug_reevaluation.hwp](../../../samples/docs147/drug_reevaluation.hwp) | [drug_reevaluation-2020.pdf](../../../pdf/docs147/drug_reevaluation-2020.pdf) | 7 |
| [seedling_training_notice.hwp](../../../samples/docs147/seedling_training_notice.hwp) | [seedling_training_notice-2020.pdf](../../../pdf/docs147/seedling_training_notice-2020.pdf) | 4 |
| [semiconductor_report.hwp](../../../samples/docs147/semiconductor_report.hwp) | [semiconductor_report-2020.pdf](../../../pdf/docs147/semiconductor_report-2020.pdf) | 2 |
| [volunteer_launch.hwp](../../../samples/docs147/volunteer_launch.hwp) | [volunteer_launch-2020.pdf](../../../pdf/docs147/volunteer_launch-2020.pdf) | 7 |

육묘업 공고의 WASM에서 한컴 윤체 L을 공급한 뒤에도 4쪽 제목에 223픽셀이 남았다. 같은 위치의 같은 픽셀인데도 분모 차이로 원 PR 99.91%, 후보 99.90%였다. 두 빌드에 같은 HY헤드라인M 1.00을 함께 공급하니 4쪽 모두 같은 점수가 됐고 4쪽은 100.00%였다.

[입력·PDF 해시](../assets/integration_11148_11193_20261230/inputs.tsv) · [전쪽 수치](../assets/integration_11148_11193_20261230/scores.tsv) · [원 PR 대조](../assets/integration_11148_11193_20261230/recheck.tsv) · [검증 글꼴](../assets/integration_11148_11193_20261230/fonts.tsv)

| 문서 | 대표 쪽 | Native 최저 | fresh WASM 최저 |
|---|---:|---:|---:|
| drug_reevaluation-2020 | 1 | [99.92% (2쪽)](../assets/integration_11148_11193_20261230/cases/11160-drug_reevaluation-2020/native/review_002.png) | [99.92% (2쪽)](../assets/integration_11148_11193_20261230/cases/11160-drug_reevaluation-2020/wasm/review_002.png) |
| seedling_training_notice-2020 | 4 | [99.97% (3쪽)](../assets/integration_11148_11193_20261230/cases/11160-seedling_training_notice-2020/native/review_003.png) | [99.84% (3쪽)](../assets/integration_11148_11193_20261230/cases/11160-seedling_training_notice-2020/wasm/review_003.png) |
| semiconductor_report-2020 | 2 | [99.83% (2쪽)](../assets/integration_11148_11193_20261230/cases/11160-semiconductor_report-2020/native/review_002.png) | [99.53% (1쪽)](../assets/integration_11148_11193_20261230/cases/11160-semiconductor_report-2020/wasm/review_001.png) |
| volunteer_launch-2020 | 7 | [99.30% (1쪽)](../assets/integration_11148_11193_20261230/cases/11160-volunteer_launch-2020/native/review_001.png) | [99.18% (1쪽)](../assets/integration_11148_11193_20261230/cases/11160-volunteer_launch-2020/wasm/review_001.png) |

인쇄 대조 빌드는 `bfdf013f1f71a48d81718813d0cf9177e6183cec`, Studio의 CanvasKit 준비 보정 빌드는 `e9bbb0bdfd0dbb625f9ddd84dd444385779edd3e`이다.

## 시각 증적과 남은 차이

- Native 20쪽 중 최저 99.30%는 `11160-volunteer_launch-2020` 1쪽이다. 동일 기준판 대비 하락 0쪽, 2%p 초과 하락 0쪽.
- fresh WASM 20쪽 중 최저 99.18%는 `11160-volunteer_launch-2020` 1쪽이다. 동일 기준판 대비 하락 0쪽, 2%p 초과 하락 0쪽.

## Merge 후 contributor PR comment 계획

[전쪽 판정](../assets/integration_11148_11193_20261230/scores.tsv)과 위 표의 문서별 대표 쪽을 원 PR 주장과 연결한다. 두 출력 경로의 비교·겹침 그림을 `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/integration_11148_11193_20261230/cases/<문서>/<경로>/overlay_NNN.png` 형식으로 고정한다. 병합 뒤 파일 접근을 확인하고 직접 판독한 결과를 `--body-file`로 게시한 뒤 API로 다시 읽어 확인한다.
