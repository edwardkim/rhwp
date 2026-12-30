# PR #11148 검토 — fix(equation): restrict unpositioned host-frame paint bypass to simple/logical frames (#11147)

## 최종 판정

**메인터너 보정 후 수용 가능 — 아래 검토 범위 검증 완료.** 합성 수식의 기준선 검증에 필요한 한컴 2020 인쇄본을 추가했다. #11147의 바깥 위첨자 위치는 이번 종료 범위에서 제외한다.

보정 담당은 jangster77이다. 보정 커밋 [`3487b589da`](https://github.com/edwardkim/rhwp/commit/3487b589da980de5a4f8992e707590244d54b346)을 포함한 통합판에 한해 판정했다.

원 PR의 CI는 성공했다. GitHub가 보고한 병합 상태는 `MERGEABLE`이다. [통합 검증](../assets/integration_11148_11193_20261230/README.md)의 코드 `c28c1d7b6e39602f3fee9d26159624b674c04126`를 기준으로 검토했다. 통합 PR의 원격 CI와 병합은 별도 절차다.

## 접수 정보

- [원 PR #11148](https://github.com/edwardkim/rhwp/pull/11148) · @kyu7002 · `devel` · 검토자 jangster77
- 원본 `07950adcbce570788cc118fa6c9d8e5cbfb37ba8` · 기준 `b0540a9e58e4acf35e74bce091184591ba80a75b`
- 적용 커밋 `17ef053bdd06` · 직접 인쇄 대조 빌드 `bfdf013f1f71a48d81718813d0cf9177e6183cec`
- 참조 [#11147](https://github.com/edwardkim/rhwp/issues/11147)

## 변경과 검토 범위

저장 좌표가 없는 합성 수식에서 단순·논리 프레임만 우회하는지 대조한다. 분자와 분모를 따로 배치하는 분수까지 우회하면 #11181의 마지막 행 계산이 달라질 수 있다.

합성 수식의 독립 인쇄 기준이 필요해 한컴 2020 PDF를 추가했다. #11181의 분수식 너비 계산과 합친 뒤에는 단순·논리 프레임에 한정한 조건을 유지했다. 첫 기여이므로 병합 뒤에는 첫 기여 환영과 함께 이 구분을 설명한다.

## 검증 입력과 결과

검사 파일

- [issue_11147_compound_eq_baseline.rs](../../../tests/cases/issue_11147_compound_eq_baseline.rs)

| 입력 | 한컴 인쇄본 | 쪽수 |
|---|---|---:|
| [synth_compound_eq.hwpx](../../../mydocs/pr/assets/issue_11147/synth_compound_eq.hwpx) | [synth_compound_eq-2020.pdf](../../../pdf/issue11147/synth_compound_eq-2020.pdf) | 1 |

[입력·PDF 해시](../assets/integration_11148_11193_20261230/inputs.tsv) · [전쪽 수치](../assets/integration_11148_11193_20261230/scores.tsv) · [원 PR 대조](../assets/integration_11148_11193_20261230/recheck.tsv) · [검증 글꼴](../assets/integration_11148_11193_20261230/fonts.tsv)

| 문서 | 대표 쪽 | Native 최저 | fresh WASM 최저 |
|---|---:|---:|---:|
| synth_compound_eq-2020 | 1 | [100.00% (1쪽)](../assets/integration_11148_11193_20261230/cases/11148-synth_compound_eq-2020/native/review_001.png) | [100.00% (1쪽)](../assets/integration_11148_11193_20261230/cases/11148-synth_compound_eq-2020/wasm/review_001.png) |

인쇄 대조 빌드는 `bfdf013f1f71a48d81718813d0cf9177e6183cec`, Studio의 CanvasKit 준비 보정 빌드는 `e9bbb0bdfd0dbb625f9ddd84dd444385779edd3e`이다.

## 시각 증적과 남은 차이

#11147의 대응 범위는 저장 줄이 없는 복합 수식의 기준선이다. 원 이슈의 바깥 위첨자는 별도 위치 문제가 겹쳐 있으므로 이 검토에서 이슈 전체를 닫지 않는다. 작성자 예시와 한컴 2020으로 다시 인쇄한 합성 근호·분수의 범위를 구분했다.

- Native 1쪽 중 최저 100.00%는 `11148-synth_compound_eq-2020` 1쪽이다. 동일 기준판 대비 하락 0쪽, 2%p 초과 하락 0쪽.
- fresh WASM 1쪽 중 최저 100.00%는 `11148-synth_compound_eq-2020` 1쪽이다. 동일 기준판 대비 하락 0쪽, 2%p 초과 하락 0쪽.

## Merge 후 contributor PR comment 계획

[전쪽 판정](../assets/integration_11148_11193_20261230/scores.tsv)과 위 표의 문서별 대표 쪽을 원 PR 주장과 연결한다. 두 출력 경로의 비교·겹침 그림을 `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/integration_11148_11193_20261230/cases/<문서>/<경로>/overlay_NNN.png` 형식으로 고정한다. 병합 뒤 파일 접근을 확인하고 직접 판독한 결과를 `--body-file`로 게시한 뒤 API로 다시 읽어 확인한다.
