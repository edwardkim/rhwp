# PR #11187 검토 — 조판: 저장 줄이 없는 표 문단의 앞뒤 간격과 쪽 끝 행을 한글 인쇄본에 맞춤 (문서 이슈 #354)

## 최종 판정

**승인 — 아래 검토 범위 검증 완료.**

원 PR의 CI는 성공했다. GitHub가 보고한 병합 상태는 `MERGEABLE`이다. [통합 검증](../assets/integration_11148_11193_20261230/README.md)의 코드 `c28c1d7b6e39602f3fee9d26159624b674c04126`를 기준으로 검토했다. 통합 PR의 원격 CI와 병합은 별도 절차다.

## 접수 정보

- [원 PR #11187](https://github.com/edwardkim/rhwp/pull/11187) · @planet6897 · `devel` · 검토자 jangster77
- 원본 `d44988ed0bb4c3a6e41b0e08e3e7b2551626c5f7` · 기준 `b0540a9e58e4acf35e74bce091184591ba80a75b`
- 적용 커밋 `f13f9435e2c6`, `cbfbf7ca5a93` · 직접 인쇄 대조 빌드 `bfdf013f1f71a48d81718813d0cf9177e6183cec`
- 외부 참조 [planet6897/rhwp-issue-docs#354](https://github.com/planet6897/rhwp-issue-docs/issues/354)

## 변경과 검토 범위

줄 정보가 없는 표 문단의 앞뒤 간격과 마지막 행의 쪽 소속을 확인한다. 저장 줄이 있는 표까지 간격을 다시 계산하는지 확인한다.

## 검증 입력과 결과

검사 파일

- [docs354_unstored_table_host_lines.rs](../../../tests/cases/docs354_unstored_table_host_lines.rs)

| 입력 | 한컴 인쇄본 | 쪽수 |
|---|---|---:|
| [theater_safety_rule_analysis.hwp](../../../samples/docs354/theater_safety_rule_analysis.hwp) | [theater_safety_rule_analysis-2020.pdf](../../../pdf/docs354/theater_safety_rule_analysis-2020.pdf) | 19 |

[입력·PDF 해시](../assets/integration_11148_11193_20261230/inputs.tsv) · [전쪽 수치](../assets/integration_11148_11193_20261230/scores.tsv) · [원 PR 대조](../assets/integration_11148_11193_20261230/recheck.tsv) · [검증 글꼴](../assets/integration_11148_11193_20261230/fonts.tsv)

| 문서 | 대표 쪽 | Native 최저 | fresh WASM 최저 |
|---|---:|---:|---:|
| theater_safety_rule_analysis-2020 | 15 | [99.63% (12쪽)](../assets/integration_11148_11193_20261230/cases/11187-theater_safety_rule_analysis-2020/native/review_012.png) | [99.74% (12쪽)](../assets/integration_11148_11193_20261230/cases/11187-theater_safety_rule_analysis-2020/wasm/review_012.png) |

인쇄 대조 빌드는 `bfdf013f1f71a48d81718813d0cf9177e6183cec`, Studio의 CanvasKit 준비 보정 빌드는 `e9bbb0bdfd0dbb625f9ddd84dd444385779edd3e`이다.

## 시각 증적과 남은 차이

15쪽은 기본 설정에서 한컴 인쇄 시 사용한 대체 글꼴과 차이가 난다. [제출된 글꼴 선언](../assets/docs354/font-environment.json)과 [실제 출력별 차이](../assets/integration_11148_11193_20261230/studio-print.tsv)를 함께 확인했다.

- Native 19쪽 중 최저 99.63%는 `11187-theater_safety_rule_analysis-2020` 12쪽이다. 동일 기준판 대비 하락 0쪽, 2%p 초과 하락 0쪽.
- fresh WASM 19쪽 중 최저 99.74%는 `11187-theater_safety_rule_analysis-2020` 12쪽이다. 동일 기준판 대비 하락 0쪽, 2%p 초과 하락 0쪽.

## Merge 후 contributor PR comment 계획

[전쪽 판정](../assets/integration_11148_11193_20261230/scores.tsv)과 위 표의 문서별 대표 쪽을 원 PR 주장과 연결한다. 두 출력 경로의 비교·겹침 그림을 `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/integration_11148_11193_20261230/cases/<문서>/<경로>/overlay_NNN.png` 형식으로 고정한다. 병합 뒤 파일 접근을 확인하고 직접 판독한 결과를 `--body-file`로 게시한 뒤 API로 다시 읽어 확인한다.
