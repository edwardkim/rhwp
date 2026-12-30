# PR #11166 검토 — 문서 #352: 쪽을 넘는 중첩 표의 병합 묶음을 원본이 나눈 줄에서 나눈다

## 최종 판정

**메인터너 보정 후 수용 가능 — #11161 해결 범위 검증 완료.** 앞서 이동한 표 조각 계산 분기에 병합 칸의 다음 줄 선택을 연결해 충돌을 해소했다.

보정 담당은 jangster77이다. 보정 커밋 [`5ba0a8b32e`](https://github.com/edwardkim/rhwp/commit/5ba0a8b32eabbc7b76af2b4c5cda35360d44c46f)을 포함한 통합판에 한해 판정했다.

원 PR의 CI는 성공했다. GitHub가 보고한 병합 상태는 `CONFLICTING`이다. [통합 검증](../assets/integration_11148_11193_20261230/README.md)의 코드 `c28c1d7b6e39602f3fee9d26159624b674c04126`를 기준으로 검토했다. 통합 PR의 원격 CI와 병합은 별도 절차다.

## 접수 정보

- [원 PR #11166](https://github.com/edwardkim/rhwp/pull/11166) · @planet6897 · `devel` · 검토자 jangster77
- 원본 `ae98f3ea48348b2dbafc7f592ecb49844d5e192f` · 기준 `b0540a9e58e4acf35e74bce091184591ba80a75b`
- 적용 커밋 `5ba0a8b32eab` · 직접 인쇄 대조 빌드 `bfdf013f1f71a48d81718813d0cf9177e6183cec`
- 종료 요청 [#11161](https://github.com/edwardkim/rhwp/issues/11161)

## 변경과 검토 범위

중첩 표의 병합 범위를 가로지르는 쪽 나눔에서 이전 쪽에 배치한 줄을 다시 그리거나 다음 줄을 누락하는지 대조한다.

표 조각 계산이 앞선 변경과 겹쳤다. 병합 칸의 다음 줄을 고르는 분기를 이동된 계산 위치에 적용하고 앞 조각의 마지막 줄과 뒤 조각 첫 줄을 대조한다.

## 검증 입력과 결과

검사 파일

- [issue_11161_nested_rowspan_page_cut.rs](../../../tests/cases/issue_11161_nested_rowspan_page_cut.rs)

| 입력 | 한컴 인쇄본 | 쪽수 |
|---|---|---:|
| [heritage_repair_reasons.hwp](../../../samples/issue11161/heritage_repair_reasons.hwp) | [heritage_repair_reasons-2020.pdf](../../../pdf/issue11161/heritage_repair_reasons-2020.pdf) | 16 |
| [ship_energy_efficiency.hwp](../../../samples/issue11161/ship_energy_efficiency.hwp) | [ship_energy_efficiency-2020.pdf](../../../pdf/issue11161/ship_energy_efficiency-2020.pdf) | 3 |

표지에 HY헤드라인M 6.00을 공급하면 WASM 97.54%였다. 별도 1.00으로 16쪽 전체를 대조한 결과 표지는 100.00%, 최저는 99.82%였다. 인쇄본에서 추출한 윤곽 55개 중 6.00은 55개, 1.00은 49개와 일치했다. 1.00을 인쇄 시 사용된 원본으로 단정할 수 없다.

[입력·PDF 해시](../assets/integration_11148_11193_20261230/inputs.tsv) · [전쪽 수치](../assets/integration_11148_11193_20261230/scores.tsv) · [원 PR 대조](../assets/integration_11148_11193_20261230/recheck.tsv) · [검증 글꼴](../assets/integration_11148_11193_20261230/fonts.tsv)

| 문서 | 대표 쪽 | Native 최저 | fresh WASM 최저 |
|---|---:|---:|---:|
| heritage_repair_reasons-2020 | 16 | [99.82% (11쪽)](../assets/integration_11148_11193_20261230/cases/11166-heritage_repair_reasons-2020/native/review_011.png) | [99.82% (11쪽)](../assets/integration_11148_11193_20261230/cases/11166-heritage_repair_reasons-2020/wasm/review_011.png) |
| ship_energy_efficiency-2020 | 3 | [99.95% (1쪽)](../assets/integration_11148_11193_20261230/cases/11166-ship_energy_efficiency-2020/native/review_001.png) | [99.95% (1쪽)](../assets/integration_11148_11193_20261230/cases/11166-ship_energy_efficiency-2020/wasm/review_001.png) |

인쇄 대조 빌드는 `bfdf013f1f71a48d81718813d0cf9177e6183cec`, Studio의 CanvasKit 준비 보정 빌드는 `e9bbb0bdfd0dbb625f9ddd84dd444385779edd3e`이다.

## 시각 증적과 남은 차이

PDF에 포함된 55개 윤곽과 모두 일치한 HY헤드라인M 6.00으로도 확인했다. [추가 검증 환경](../assets/integration_11148_11193_20261230/headline/environment.json)에서 같은 프로그램을 등록하고 대체 이름을 H2hdrM으로 지정했다. 이 조건에서 [16쪽 WASM 대조](../assets/integration_11148_11193_20261230/headline/scores.tsv)는 원 PR과 통합판이 매쪽 같았다. 두 빌드의 최저는 표지 99.11%다. 14~16쪽은 기준판 73.85%, 46.38%, 26.00%에서 99.91%, 99.99%, 100.00%로 올랐다. 이 대조는 검증 환경에 한정하며 기본 글꼴 선택 정책은 유지한다.

- Native 19쪽 중 최저 99.82%는 `11166-heritage_repair_reasons-2020` 11쪽이다. 동일 기준판 대비 하락 0쪽, 2%p 초과 하락 0쪽.
- fresh WASM 19쪽 중 최저 99.82%는 `11166-heritage_repair_reasons-2020` 11쪽이다. 동일 기준판 대비 하락 0쪽, 2%p 초과 하락 0쪽.

## Merge 후 contributor PR comment 계획

[전쪽 판정](../assets/integration_11148_11193_20261230/scores.tsv)과 위 표의 문서별 대표 쪽을 원 PR 주장과 연결한다. 두 출력 경로의 비교·겹침 그림을 `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/integration_11148_11193_20261230/cases/<문서>/<경로>/overlay_NNN.png` 형식으로 고정한다. 병합 뒤 파일 접근을 확인하고 직접 판독한 결과를 `--body-file`로 게시한 뒤 API로 다시 읽어 확인한다.
