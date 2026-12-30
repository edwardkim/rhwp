# PR #11193 검토 — 수정: 구형 HYhwpEQ의 점열과 교집합·합집합 기호 배치 복원

## 최종 판정

**메인터너 보정 후 수용 가능 — 아래 검토 범위 검증 완료.** 구형 수식에서 원 글꼴의 빼기 기호가 없는 경우 대체 기호의 전진 폭과 수학축을 보존했다.

보정 담당은 jangster77이다. 보정 커밋 [`bf06e7c1a5`](https://github.com/edwardkim/rhwp/commit/bf06e7c1a52b35b734f8a9fb83b0252304d74188)을 포함한 통합판에 한해 판정했다.

원 PR의 CI는 성공했다. GitHub가 보고한 병합 상태는 `MERGEABLE`이다. [통합 검증](../assets/integration_11148_11193_20261230/README.md)의 코드 `c28c1d7b6e39602f3fee9d26159624b674c04126`를 기준으로 검토했다. 통합 PR의 원격 CI와 병합은 별도 절차다.

## 접수 정보

- [원 PR #11193](https://github.com/edwardkim/rhwp/pull/11193) · @seo-rii · `devel` · 검토자 jangster77
- 원본 `331380378999822ff935c6ef3d32c0209de6fa69` · 기준 `b0540a9e58e4acf35e74bce091184591ba80a75b`
- 적용 커밋 `edd2c001fa44`, `491082d8987c`, `38ea371b5c51`, `86ffd5c46339`, `2d88c23efaac` · 직접 인쇄 대조 빌드 `bfdf013f1f71a48d81718813d0cf9177e6183cec`
- 참조 [#10077](https://github.com/edwardkim/rhwp/issues/10077)

## 변경과 검토 범위

구형 HYhwpEQ의 점열, 교집합과 합집합이 명령 또는 슬롯 형태로 저장된 경우를 각각 검사한다.

## 검증 입력과 결과

검사 파일

- [issue_10077_legacy_hy_symbols.rs](../../../tests/cases/issue_10077_legacy_hy_symbols.rs)

| 입력 | 한컴 인쇄본 | 쪽수 |
|---|---|---:|
| [legacy-hy-commands.hwpx](../../../mydocs/pr/assets/issue_10077/legacy-hy/legacy-hy-commands.hwpx) | [legacy-hy-commands-2020.pdf](../../../mydocs/pr/assets/issue_10077/legacy-hy/legacy-hy-commands-2020.pdf) | 1 |
| [legacy-hy-slots.hwpx](../../../mydocs/pr/assets/issue_10077/legacy-hy/legacy-hy-slots.hwpx) | [legacy-hy-slots-2020.pdf](../../../mydocs/pr/assets/issue_10077/legacy-hy/legacy-hy-slots-2020.pdf) | 1 |

[입력·PDF 해시](../assets/integration_11148_11193_20261230/inputs.tsv) · [전쪽 수치](../assets/integration_11148_11193_20261230/scores.tsv) · [원 PR 대조](../assets/integration_11148_11193_20261230/recheck.tsv) · [검증 글꼴](../assets/integration_11148_11193_20261230/fonts.tsv)

| 문서 | 대표 쪽 | Native 최저 | fresh WASM 최저 |
|---|---:|---:|---:|
| legacy-hy-commands-2020 | 1 | [99.83% (1쪽)](../assets/integration_11148_11193_20261230/cases/11193-legacy-hy-commands-2020/native/review_001.png) | [98.85% (1쪽)](../assets/integration_11148_11193_20261230/cases/11193-legacy-hy-commands-2020/wasm/review_001.png) |
| legacy-hy-slots-2020 | 1 | [99.47% (1쪽)](../assets/integration_11148_11193_20261230/cases/11193-legacy-hy-slots-2020/native/review_001.png) | [98.11% (1쪽)](../assets/integration_11148_11193_20261230/cases/11193-legacy-hy-slots-2020/wasm/review_001.png) |

인쇄 대조 빌드는 `bfdf013f1f71a48d81718813d0cf9177e6183cec`, Studio의 CanvasKit 준비 보정 빌드는 `e9bbb0bdfd0dbb625f9ddd84dd444385779edd3e`이다.

## 시각 증적과 남은 차이

[sample16 화면 대조](../assets/integration_11148_11193_20261230/sample16-screen.json)에서는 18쪽 그림의 재생 제약으로 두 빌드 모두 Canvas2D를 사용했다. 이 결과를 CanvasKit 성공에 포함하지 않았다.

원 글꼴에 빼기 기호가 없을 때 대체 기호의 폭과 높이가 달라져 sample16의 6쪽 점수가 낮아졌다. 원 글꼴에 해당 기호가 있으면 그대로 그린다. [빼기와 보호문서 대조](../../tech/investigations/integration_11148_11193_20261230/legacy-minus.md)

- Native 2쪽 중 최저 99.47%는 `11193-legacy-hy-slots-2020` 1쪽이다. 동일 기준판 대비 하락 0쪽, 2%p 초과 하락 0쪽.
- fresh WASM 2쪽 중 최저 98.11%는 `11193-legacy-hy-slots-2020` 1쪽이다. 동일 기준판 대비 하락 0쪽, 2%p 초과 하락 0쪽.

## Merge 후 contributor PR comment 계획

[전쪽 판정](../assets/integration_11148_11193_20261230/scores.tsv)과 위 표의 문서별 대표 쪽을 원 PR 주장과 연결한다. 두 출력 경로의 비교·겹침 그림을 `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/integration_11148_11193_20261230/cases/<문서>/<경로>/overlay_NNN.png` 형식으로 고정한다. 병합 뒤 파일 접근을 확인하고 직접 판독한 결과를 `--body-file`로 게시한 뒤 API로 다시 읽어 확인한다.
