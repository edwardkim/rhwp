# PR #11173 검토 — 문서 #676: 신명 태그래픽·한양그래픽의 영문·숫자·기호 폭을 한글 인쇄본에 맞춘다

## 최종 판정

**메인터너 보정 후 수용 가능 — 아래 검토 범위 검증 완료.** 결합 기호 뒤의 전진 폭과 실제 표시할 보조 기호의 글꼴 준비를 보완했다.

보정 담당은 jangster77이다. 보정 커밋 [`218520f0fb`](https://github.com/edwardkim/rhwp/commit/218520f0fb7b59986c06ed33a9b2c33370b81d64), [`cd72285f83`](https://github.com/edwardkim/rhwp/commit/cd72285f8393f0dcfb98b08e58f6258d8bda22b7), [`a1cc7fd8f9`](https://github.com/edwardkim/rhwp/commit/a1cc7fd8f9f0f1968ba9e4b5d4e044d6cfc3f5df)을 포함한 통합판에 한해 판정했다.

원 PR의 CI는 성공했다. GitHub가 보고한 병합 상태는 `MERGEABLE`이다. [통합 검증](../assets/integration_11148_11193_20261230/README.md)의 코드 `c28c1d7b6e39602f3fee9d26159624b674c04126`를 기준으로 검토했다. 통합 PR의 원격 CI와 병합은 별도 절차다.

## 접수 정보

- [원 PR #11173](https://github.com/edwardkim/rhwp/pull/11173) · @planet6897 · `devel` · 검토자 jangster77
- 원본 `b18083b785fdffd0a95d126022d57013384a7249` · 기준 `b0540a9e58e4acf35e74bce091184591ba80a75b`
- 적용 커밋 `40a4b4f830d2`, `d3b8be570e09`, `2c998a2f30c3` · 직접 인쇄 대조 빌드 `bfdf013f1f71a48d81718813d0cf9177e6183cec`
- 외부 참조 [planet6897/rhwp-issue-docs#676](https://github.com/planet6897/rhwp-issue-docs/issues/676)

## 변경과 검토 범위

신명 태그래픽·한양그래픽의 인쇄 폭을 일반체와 굵은체로 나눈다. 표지와 장 제목 외에도 기호 뒤 글자의 원점을 확인한다.

다른 PR이 추가한 IR 검사 항목과 정렬 순서를 맞췄다. 태그래픽과 한양그래픽의 결합 기호 뒤 글자가 옆으로 밀려 결합 기호와 전각 문자의 전진 폭을 구분했다. 글꼴 선택과 폭 계산을 따로 대조한다.

## 검증 입력과 결과

검사 파일

- [docs_676_legacy_taegraphic_widths.rs](../../../tests/cases/docs_676_legacy_taegraphic_widths.rs)

| 입력 | 한컴 인쇄본 | 쪽수 |
|---|---|---:|
| [hft-hanyang-graphic-bold-probe.hwpx](../../../samples/docs676/hft-hanyang-graphic-bold-probe.hwpx) | [hft-hanyang-graphic-bold-probe-2020.pdf](../../../pdf/docs676/hft-hanyang-graphic-bold-probe-2020.pdf) | 4 |
| [hft-hanyang-graphic-probe.hwpx](../../../samples/docs676/hft-hanyang-graphic-probe.hwpx) | [hft-hanyang-graphic-probe-2020.pdf](../../../pdf/docs676/hft-hanyang-graphic-probe-2020.pdf) | 4 |
| [hft-sinmyeong-taegraphic-bold-probe.hwpx](../../../samples/docs676/hft-sinmyeong-taegraphic-bold-probe.hwpx) | [hft-sinmyeong-taegraphic-bold-probe-2020.pdf](../../../pdf/docs676/hft-sinmyeong-taegraphic-bold-probe-2020.pdf) | 4 |
| [hft-sinmyeong-taegraphic-probe.hwpx](../../../samples/docs676/hft-sinmyeong-taegraphic-probe.hwpx) | [hft-sinmyeong-taegraphic-probe-2020.pdf](../../../pdf/docs676/hft-sinmyeong-taegraphic-probe-2020.pdf) | 4 |
| [road-dust-feasibility-task-order.hwp](../../../samples/docs676/road-dust-feasibility-task-order.hwp) | [road-dust-feasibility-task-order-2020.pdf](../../../pdf/docs676/road-dust-feasibility-task-order-2020.pdf) | 6 |

[입력·PDF 해시](../assets/integration_11148_11193_20261230/inputs.tsv) · [전쪽 수치](../assets/integration_11148_11193_20261230/scores.tsv) · [원 PR 대조](../assets/integration_11148_11193_20261230/recheck.tsv) · [검증 글꼴](../assets/integration_11148_11193_20261230/fonts.tsv)

| 문서 | 대표 쪽 | Native 최저 | fresh WASM 최저 |
|---|---:|---:|---:|
| hft-hanyang-graphic-bold-probe-2020 | 3 | [99.53% (4쪽)](../assets/integration_11148_11193_20261230/cases/11173-hft-hanyang-graphic-bold-probe-2020/native/review_004.png) | [99.52% (4쪽)](../assets/integration_11148_11193_20261230/cases/11173-hft-hanyang-graphic-bold-probe-2020/wasm/review_004.png) |
| hft-hanyang-graphic-probe-2020 | 3 | [99.39% (4쪽)](../assets/integration_11148_11193_20261230/cases/11173-hft-hanyang-graphic-probe-2020/native/review_004.png) | [99.39% (4쪽)](../assets/integration_11148_11193_20261230/cases/11173-hft-hanyang-graphic-probe-2020/wasm/review_004.png) |
| hft-sinmyeong-taegraphic-bold-probe-2020 | 3 | [98.45% (3쪽)](../assets/integration_11148_11193_20261230/cases/11173-hft-sinmyeong-taegraphic-bold-probe-2020/native/review_003.png) | [98.46% (3쪽)](../assets/integration_11148_11193_20261230/cases/11173-hft-sinmyeong-taegraphic-bold-probe-2020/wasm/review_003.png) |
| hft-sinmyeong-taegraphic-probe-2020 | 4 | [98.32% (3쪽)](../assets/integration_11148_11193_20261230/cases/11173-hft-sinmyeong-taegraphic-probe-2020/native/review_003.png) | [98.16% (3쪽)](../assets/integration_11148_11193_20261230/cases/11173-hft-sinmyeong-taegraphic-probe-2020/wasm/review_003.png) |
| road-dust-feasibility-task-order-2020 | 2 | [99.67% (1쪽)](../assets/integration_11148_11193_20261230/cases/11173-road-dust-feasibility-task-order-2020/native/review_001.png) | [99.67% (1쪽)](../assets/integration_11148_11193_20261230/cases/11173-road-dust-feasibility-task-order-2020/wasm/review_001.png) |

인쇄 대조 빌드는 `bfdf013f1f71a48d81718813d0cf9177e6183cec`, Studio의 CanvasKit 준비 보정 빌드는 `e9bbb0bdfd0dbb625f9ddd84dd444385779edd3e`이다.

## 시각 증적과 남은 차이

[Studio 인쇄 대조](../assets/integration_11148_11193_20261230/studio-print.tsv)에서 기본 환경의 글꼴 차이를 확인했다. [한컴 대조용 선언](../../tech/investigations/integration_11148_11193_20261230/hanyang-graphic-2020.json)으로 출력한 결과와 기본 환경 결과를 별도로 남겼다.

일반 텍스트의 기호를 보완할 때 감지된 함초롬바탕이 준비 목록에서 빠져 일부 입력이 Canvas2D로 전환됐다. 로컬 후보를 준비하는 단계까지 확인했다. [기호와 너비](../../tech/investigations/integration_11148_11193_20261230/11173.md)

- Native 22쪽 중 최저 98.32%는 `11173-hft-sinmyeong-taegraphic-probe-2020` 3쪽이다. 동일 기준판 대비 하락 0쪽, 2%p 초과 하락 0쪽.
- fresh WASM 22쪽 중 최저 98.16%는 `11173-hft-sinmyeong-taegraphic-probe-2020` 3쪽이다. 동일 기준판 대비 하락 0쪽, 2%p 초과 하락 0쪽.

## Merge 후 contributor PR comment 계획

[전쪽 판정](../assets/integration_11148_11193_20261230/scores.tsv)과 위 표의 문서별 대표 쪽을 원 PR 주장과 연결한다. 두 출력 경로의 비교·겹침 그림을 `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/integration_11148_11193_20261230/cases/<문서>/<경로>/overlay_NNN.png` 형식으로 고정한다. 병합 뒤 파일 접근을 확인하고 직접 판독한 결과를 `--body-file`로 게시한 뒤 API로 다시 읽어 확인한다.
