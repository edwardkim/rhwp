# 배경 표 아래의 보도 시점과 제목 배치

[문서 이슈 #123](https://github.com/planet6897/rhwp-issue-docs/issues/123)의 국토교통부 보도설명자료를 2026-12-21에 대조했다. 기준은 `19bfdc969df9eca535a9d80b37a1fadb9cb13c18`, 보정 코드는 `dd79c61b615b964c15ac0dbda7b33030d96ecd04`이다.

## 저장 줄의 전진

[원본 HWPX](../../../samples/docs123/airport.hwpx)의 첫 문단은 글 뒤에 놓인 기관명 표를 담고 있다. 첫 줄의 `vertpos`는 0 HU, `vertsize`는 1500 HU, `spacing`은 -600 HU다. 다음 문단의 저장 시작점 900 HU는 이 합과 일치한다. [한컴 2022 인쇄본](../../../pdf/docs123/airport-2022.pdf)에서 보도 시점 글자는 기관명 표의 아래 선과 제목 표 사이에 있다.

기존 코드가 음수 줄 간격을 0으로 계산하면서 다음 문단까지의 거리를 1500 HU로 봤다. 이 값은 저장된 900 HU와 달라서 첫 문단 줄이 본문 흐름에서 빠졌다. 배경 표의 위치는 그대로인데 보도 시점 표가 12px 위로 올라가 글자와 선이 겹쳤다.

- `typeset/controls/decoration_host.rs`의 `stored_decoration_host_line_advance_hu`에서 저장 줄 간격의 부호를 보존한다. 두 문단의 실제 저장 줄이 있고 양수인 원점 차이가 줄 높이, 줄 간격과 문단 간격의 합에 1 HU 이내로 맞을 때만 그 차이를 사용한다. 합성 줄과 쪽·단 경계의 역행은 제외한다.
- `commit_decoration_host_text_with_storage`가 빈 문단과 전진량을 함께 기록한다. 배경 표는 별도 개체로 한 번 그린다. 본문 배치에서 `textless_shape_host::classify`와 `textless_host_ladder_line_advance`가 같은 저장 줄을 확인한다. 단 위끝 75.57px에서 다음 줄까지 12px가 반영돼 보도 시점 표의 위끝이 105.32px에서 117.32px로 이동했다.
- [회귀 검사](../../../tests/cases/docs_123_airport.rs)는 실제 렌더 트리에서 보도 시점 글자의 위치와 유일성, 표 순서, 첫 줄의 전진과 전체 쪽수를 확인한다. 기준에서 보도 시점 글자와 기관명 표 아래 선이 겹쳐 실패했고 보정 후 통과했다. #7047 임대차계약서 3쪽, #8510 창업 경진대회 5쪽, `tac-img-02.hwpx` 66쪽의 Native 렌더 트리와 PNG는 기준과 모두 같았다.

## 인쇄 대조

[원본과 인쇄 자료](https://github.com/planet6897/rhwp-issue-docs/tree/ad99a552ce43ec1c092aff36b111798f2d02ef50/oracle10k/01323_156672435)의 Git blob을 대조했다. 원 출처의 PDF 파일명은 `hancom_print_2020.pdf`이며 문서 속성과 출처 기록은 Hwp 2022 12.0.0.4547, Hancom PDF 1.3.0.547이다. 두 빌드에 같은 [글꼴 세트](fonts.sha256)를 공급하고 `visual_sweep.py --silhouette-only --compat 2022 --dpi 96`로 비교했다. 지표는 색상 경계 보정 전 2px 내용 실루엣 일치율이다. 전체 1쪽이며 최저값은 1쪽의 값과 같다.

| 경로 | 기준 TSV | 보정 TSV | 보정 결과 |
| --- | ---: | ---: | --- |
| Native Skia | [56.55%](base-native.tsv) | [100.00%](native.tsv) | [비교](native-review-001.png) · [겹쳐 보기](native-overlay-001.png) |
| fresh WASM Canvas | [57.45%](base-wasm.tsv) | [99.97%](wasm.tsv) | [비교](wasm-review-001.png) · [겹쳐 보기](wasm-overlay-001.png) |

[보도 시점과 제목](header.png), [담당 부서와 하단 그림](footer.png)은 위에서부터 기준 Native, 인쇄본, 보정 Native, 보정 WASM 순이다. [인용문 확대](quote.png)는 인쇄본, 보정 Native, 보정 WASM 순이다. 보정 WASM의 잔여 차이는 인용문 글자 가장자리의 25픽셀이다. 표 경계와 줄의 소속, 본문과 하단 그림의 순서를 확인했다.

[행정업무운영 편람 383쪽](handbook.tsv)은 382쪽이 100.00%이고 최저 99.97%로 정본 대비 하락이 없었다. [기여자 공통 검사 4개 문서](common/)는 두 경로 모두 100.00%였다.

## SHA-256

- 원본 HWPX `ffa22e976b2cf7af5e3fbfa80678efd71e5acce4dc0bf8486630c79d3f06e15b`
- 한컴 2022 PDF `aac0c1e380df87309e7797260a68a24a38c6a3003c21f986babb0a0d6aae897d`
- Native 실행 파일 `37f2a88f9b964d8a22827f3b18443737d7fb9d5c3ed15c537f6af8e629273ea5`
- fresh WASM `9ce32abbc555c5af5cbe0c89f04a18b7551d5cae4bf481c07caf0d0fd0cc38c1`
