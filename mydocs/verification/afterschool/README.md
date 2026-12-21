# 한컴 2024 호환 모드의 첫 표 배치

2026-12-21 Native 및 fresh WASM · 코드 `6f1a34918aaae69910905d95de3b684fa1e3e48b` · 기준 `4929585ada7e2fb2c9dcc9ae2aaba55cd1f52b6a`

[문서 이슈 1251](https://github.com/planet6897/rhwp-issue-docs/issues/1251)은 한컴 2020 기준으로 종료됐다. 여기서는 같은 원본의 한컴 2024 Print와 명시적 2024 호환 모드를 비교했다. 기본 모드에서는 수정 전후 13쪽의 렌더 트리가 모두 같다.

## 측정과 판독

[원본](../../../samples/afterschool/1030205.hwp)과 [한컴 2024 인쇄 PDF](../../../pdf/afterschool/1030205-2024.pdf)를 96 DPI로 비교했다. `visual_sweep.py --silhouette-only --compat 2024`의 색상 경계 보정 전 2px 내용 실루엣 일치율이다. 두 경로 모두 13쪽이며 1쪽 100.00%, 최저 3쪽 99.93%, 10쪽이 100.00%다.

| 경로 | 전쪽 | 1쪽 | 비교 | 겹쳐 보기 |
| --- | --- | --- | --- | --- |
| Native Skia | [TSV](native.tsv) | [PNG](native-page-001.png) | [비교](native-review-001.png) | [겹쳐 보기](native-overlay-001.png) |
| fresh WASM Canvas | [TSV](wasm.tsv) | [PNG](wasm-page-001.png) | [비교](wasm-review-001.png) | [겹쳐 보기](wasm-overlay-001.png) |

제목 표 앞 제어 줄과 표 줄의 저장 원점은 0 HU와 700 HU다. 첫 줄의 높이에는 표의 전체 높이 5638 HU가 반복된다. 2024 호환 조판은 빈 앵커의 700 HU를 회수했으나 그리기는 표를 9.33px 아래에 두었다. 수정 전 제목 표 아래끝은 177.1px로 담당 부서 표 위끝 171.5px와 겹쳤다. 수정 후 제목 표 위끝 96.3px, 아래끝 167.7px이며 담당 부서 표와 용어 정의의 위치는 유지됐다.

`stored_tac_lines`에서 확인한 단 첫 독립 표 줄을 `typeset.rs`에서 측정할 때 회수한 앞줄과 뒤에서 복원할 줄간격을 제외한다. `InlineBoxPlacement`로 수용 원점과 끝을 그리기에 전달한다. `stored_tac_page`는 실제 표 소유 줄의 저장 원점을 대조해 후속 표가 빈 앵커의 좌표축을 재사용하지 않도록 한다. #5524 레터헤드의 뒤 간격 600 HU가 한 번만 반영되어 13번 문단이 2024에서는 첫 쪽, 기본 모드에서는 둘째 쪽에 놓인다.

[행정업무운영 편람 Native 383쪽](handbook.tsv)은 최저 99.97%로 정본 대비 하락이 없었다.

## 최신 devel과의 병합 검증

`devel@69604b1408`과 병합한 결과에서 [5G 보도자료의 회귀 검사](https://github.com/edwardkim/rhwp/blob/69604b1408d2ba01fb7b45e74d67055624ed8fc6/tests/cases/docs_1169_spectrum.rs)가 실패했다. 첫 표의 앵커를 회수한 뒤 후속 표의 조판과 그리기가 같은 원점과 줄 끝을 공유하지 않아 보도 일시 표와 담당 부서 표가 약 4.7px 겹쳤다. 첫 표의 실제 저장 줄 원점과 수용 위치를 `StoredColumnFrame`에 함께 기록했다. 같은 단의 후속 표가 이 기준과 일치하고 줄 전진이 양수이면 음수 줄간격을 포함한 끝 위치를 그리기에 전달한다.

기존 검사와 한컴 2024 인쇄본의 기준을 유지했다. 두 표의 시작점 차이가 저장 줄 전진 4,140 HU(55.2px)와 일치하고 경계선이 맞닿는다. 수정 전후의 코드를 같은 devel에 각각 병합하고 글꼴을 동일하게 공급해 Native 96 DPI에서 5쪽을 대조했다. 1쪽은 97.17%에서 99.88%로 개선됐고 2~5쪽은 각각 99.84%, 99.86%, 99.82%, 99.92%로 유지됐다. 방과후학교 13쪽의 Native PNG는 기존 제출본과 모두 동일했다.

## SHA-256

- Native 실행 파일 `6e5d0e5c61972853b1108fe0291eb2863f07a03a6bfafd22f238efbd11f45d48`
- fresh WASM `f6a3297cec1663443fd591a91f3791abd7427dd592cd2cad016c3bf6e9dbdeb6`
- 원본 `f718f8fb07379eb2cbc8bf03ab07f080820e728e7ad7793b09b56934761a3d63`
- 한컴 2024 PDF `48945eaf1f97f84bd750e10a736c4e960430fcb4454f823ad9b04b57554e7c8e`
