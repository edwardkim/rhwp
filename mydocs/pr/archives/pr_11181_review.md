# PR #11181 검토 — 문서 #759: 옛 저장본의 글꼴 빈칸과 분수식 폭, 표의 마지막 조각을 한글 인쇄본에 맞춘다

## 최종 판정

**메인터너 보정 후 수용 가능 — 아래 검토 범위 검증 완료.** 단순 수식과 분수식의 처리 조건을 분리하고 충돌한 IR 검사를 모두 유지했다.

보정 담당은 jangster77이다. 보정 커밋 [`a8dd8868d6`](https://github.com/edwardkim/rhwp/commit/a8dd8868d6f43fc9ed0d3ae4fdfa4047fb470fee), [`e769b11841`](https://github.com/edwardkim/rhwp/commit/e769b11841bcb937b11adfd865e2d5195ef8ea7f)을 포함한 통합판에 한해 판정했다.

원 PR의 CI는 성공했다. GitHub가 보고한 병합 상태는 `MERGEABLE`이다. [통합 검증](../assets/integration_11148_11193_20261230/README.md)의 코드 `c28c1d7b6e39602f3fee9d26159624b674c04126`를 기준으로 검토했다. 통합 PR의 원격 CI와 병합은 별도 절차다.

## 접수 정보

- [원 PR #11181](https://github.com/edwardkim/rhwp/pull/11181) · @planet6897 · `devel` · 검토자 jangster77
- 원본 `045019807a4da40a80cc0c6db8eb35e06390585a` · 기준 `b0540a9e58e4acf35e74bce091184591ba80a75b`
- 적용 커밋 `a8dd8868d6f4`, `d9478e791941`, `893ac835c5d2`, `e769b11841bc`, `c03f0e9bbc3e`, `e9d70754aa52`, `a482a5fcc02e` · 직접 인쇄 대조 빌드 `bfdf013f1f71a48d81718813d0cf9177e6183cec`
- 외부 참조 [planet6897/rhwp-issue-docs#759](https://github.com/planet6897/rhwp-issue-docs/issues/759)

## 변경과 검토 범위

옛 저장본의 공백 폭과 분수식 너비, 표의 마지막 조각에 남는 줄을 확인한다. #11148에서 추가한 수식의 단순·논리 프레임 경계와 함께 검토한다.

구형 분수식 폭을 계산하는 조건이 #11148의 기준선 처리와 겹쳤다. 단순·논리 프레임만 건너뛰고 분자와 분모가 있는 수식은 분수식의 폭을 계산하도록 양쪽 조건을 유지했다. IR 검사 항목도 함께 보존했다.

## 검증 입력과 결과

검사 파일

- [docs_759_font_space_fraction_and_last_row.rs](../../../tests/cases/docs_759_font_space_fraction_and_last_row.rs)

| 입력 | 한컴 인쇄본 | 쪽수 |
|---|---|---:|
| [gstp-concession-effect-report.hwp](../../../samples/docs759/gstp-concession-effect-report.hwp) | [gstp-concession-effect-report-2020.pdf](../../../pdf/docs759/gstp-concession-effect-report-2020.pdf) | 81 |

[입력·PDF 해시](../assets/integration_11148_11193_20261230/inputs.tsv) · [전쪽 수치](../assets/integration_11148_11193_20261230/scores.tsv) · [원 PR 대조](../assets/integration_11148_11193_20261230/recheck.tsv) · [검증 글꼴](../assets/integration_11148_11193_20261230/fonts.tsv)

| 문서 | 대표 쪽 | Native 최저 | fresh WASM 최저 |
|---|---:|---:|---:|
| gstp-concession-effect-report-2020 | 66 | [98.42% (71쪽)](../assets/integration_11148_11193_20261230/cases/11181-gstp-concession-effect-report-2020/native/review_071.png) | [98.45% (14쪽)](../assets/integration_11148_11193_20261230/cases/11181-gstp-concession-effect-report-2020/wasm/review_014.png) |

인쇄 대조 빌드는 `bfdf013f1f71a48d81718813d0cf9177e6183cec`, Studio의 CanvasKit 준비 보정 빌드는 `e9bbb0bdfd0dbb625f9ddd84dd444385779edd3e`이다.

## 시각 증적과 남은 차이

[35쪽의 두 글꼴 공급 조건](../assets/integration_11148_11193_20261230/docs759/README.md)을 모두 남겼다. 혼합 공급 38종에서 99.56% → 99.54%, TTF·TTC 29종에서 99.54% → 99.57%였다. 제출값 99.68%는 같은 환경의 원 PR에서도 재현되지 않았다.

- Native 81쪽 중 최저 98.42%는 `11181-gstp-concession-effect-report-2020` 71쪽이다. 동일 기준판 대비 하락 0쪽, 2%p 초과 하락 0쪽.
- fresh WASM 81쪽 중 최저 98.45%는 `11181-gstp-concession-effect-report-2020` 14쪽이다. 동일 기준판 대비 하락 0쪽, 2%p 초과 하락 0쪽.

## Merge 후 contributor PR comment 계획

[전쪽 판정](../assets/integration_11148_11193_20261230/scores.tsv)과 위 표의 문서별 대표 쪽을 원 PR 주장과 연결한다. 두 출력 경로의 비교·겹침 그림을 `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/integration_11148_11193_20261230/cases/<문서>/<경로>/overlay_NNN.png` 형식으로 고정한다. 병합 뒤 파일 접근을 확인하고 직접 판독한 결과를 `--body-file`로 게시한 뒤 API로 다시 읽어 확인한다.
