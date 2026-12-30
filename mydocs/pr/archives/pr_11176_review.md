# PR #11176 검토 — 문서 #646·#761: 잘린 그림의 배율, 로고 칸, 점선과 구두점 폭, 묶음 안 호를 한글 인쇄본에 맞춘다

## 최종 판정

**메인터너 보정 후 수용 가능 — 아래 검토 범위 검증 완료.** 겹침 처리 후 비어 있는 표시 문자열 때문에 CanvasKit이 불필요한 글꼴을 요구하는 문제를 고쳤다.

보정 담당은 jangster77이다. 보정 커밋 [`6a98b8638d`](https://github.com/edwardkim/rhwp/commit/6a98b8638d7acea64ece6bc136d79acc150a9104)을 포함한 통합판에 한해 판정했다.

원 PR의 CI는 성공했다. GitHub가 보고한 병합 상태는 `MERGEABLE`이다. [통합 검증](../assets/integration_11148_11193_20261230/README.md)의 코드 `c28c1d7b6e39602f3fee9d26159624b674c04126`를 기준으로 검토했다. 통합 PR의 원격 CI와 병합은 별도 절차다.

## 접수 정보

- [원 PR #11176](https://github.com/edwardkim/rhwp/pull/11176) · @planet6897 · `devel` · 검토자 jangster77
- 원본 `d81e26f8407296b7fcbf0a69b9028d180acb13f2` · 기준 `b0540a9e58e4acf35e74bce091184591ba80a75b`
- 적용 커밋 `70d54200f13f`, `9be3421dd94d`, `2a44803f697b`, `e0bc73dda7ea`, `ca58681c796b`, `5b5a351d96bd`, `92f3c64162fe` · 직접 인쇄 대조 빌드 `bfdf013f1f71a48d81718813d0cf9177e6183cec`
- 외부 참조 [planet6897/rhwp-issue-docs#646](https://github.com/planet6897/rhwp-issue-docs/issues/646), 외부 참조 [planet6897/rhwp-issue-docs#761](https://github.com/planet6897/rhwp-issue-docs/issues/761)

## 변경과 검토 범위

자르기 영역과 원래 그림의 배율을 분리하고 로고가 든 칸, 점선, 구두점, 묶음 내부 호의 경계를 대조한다.

## 검증 입력과 결과

검사 파일

- [docs_646_picture_crop_and_group_arcs.rs](../../../tests/cases/docs_646_picture_crop_and_group_arcs.rs)

| 입력 | 한컴 인쇄본 | 쪽수 |
|---|---|---:|
| [aluminium-research-brief.hwp](../../../samples/docs646/aluminium-research-brief.hwp) | [aluminium-research-brief-2020.pdf](../../../pdf/docs646/aluminium-research-brief-2020.pdf) | 13 |
| [listed-reits-press-release.hwp](../../../samples/docs646/listed-reits-press-release.hwp) | [listed-reits-press-release-2020.pdf](../../../pdf/docs646/listed-reits-press-release-2020.pdf) | 29 |

[입력·PDF 해시](../assets/integration_11148_11193_20261230/inputs.tsv) · [전쪽 수치](../assets/integration_11148_11193_20261230/scores.tsv) · [원 PR 대조](../assets/integration_11148_11193_20261230/recheck.tsv) · [검증 글꼴](../assets/integration_11148_11193_20261230/fonts.tsv)

| 문서 | 대표 쪽 | Native 최저 | fresh WASM 최저 |
|---|---:|---:|---:|
| aluminium-research-brief-2020 | 4 | [98.58% (1쪽)](../assets/integration_11148_11193_20261230/cases/11176-aluminium-research-brief-2020/native/review_001.png) | [98.60% (1쪽)](../assets/integration_11148_11193_20261230/cases/11176-aluminium-research-brief-2020/wasm/review_001.png) |
| listed-reits-press-release-2020 | 4 | [98.27% (6쪽)](../assets/integration_11148_11193_20261230/cases/11176-listed-reits-press-release-2020/native/review_006.png) | [98.26% (6쪽)](../assets/integration_11148_11193_20261230/cases/11176-listed-reits-press-release-2020/wasm/review_006.png) |

인쇄 대조 빌드는 `bfdf013f1f71a48d81718813d0cf9177e6183cec`, Studio의 CanvasKit 준비 보정 빌드는 `e9bbb0bdfd0dbb625f9ddd84dd444385779edd3e`이다.

## 시각 증적과 남은 차이

실제 표시 문자열이 비어 있는 글자에 신문체 파일을 요구해 Canvas2D로 전환됐다. 겹침 문자 처리 뒤 표시할 내용이 없는 항목에서만 이 요구를 제외했다.

- Native 42쪽 중 최저 98.27%는 `11176-listed-reits-press-release-2020` 6쪽이다. 동일 기준판 대비 하락 0쪽, 2%p 초과 하락 0쪽.
- fresh WASM 42쪽 중 최저 98.26%는 `11176-listed-reits-press-release-2020` 6쪽이다. 동일 기준판 대비 하락 0쪽, 2%p 초과 하락 0쪽.

## Merge 후 contributor PR comment 계획

[전쪽 판정](../assets/integration_11148_11193_20261230/scores.tsv)과 위 표의 문서별 대표 쪽을 원 PR 주장과 연결한다. 두 출력 경로의 비교·겹침 그림을 `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/integration_11148_11193_20261230/cases/<문서>/<경로>/overlay_NNN.png` 형식으로 고정한다. 병합 뒤 파일 접근을 확인하고 직접 판독한 결과를 `--body-file`로 게시한 뒤 API로 다시 읽어 확인한다.
