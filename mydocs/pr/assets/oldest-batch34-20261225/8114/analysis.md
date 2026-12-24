# [#8114](https://github.com/edwardkim/rhwp/issues/8114) 직접 구성한 HWP의 그림과 표

## 원인과 수정

그림 변환 행렬과 잘라내기 범위가 비어 있던 신규 모델을 유효한 그림으로 저장한다. 첫 문단의 본문보다 큰 그림과 뒤 표의 쪽 순서를 바로잡았다.

[선행 분석](../../../../../mydocs/working/task_m100_8114_stage2.md) · 분석 커밋 `330714241e` · 수정 커밋 `160a67131a`

## 검증

빈 문서와 합성 PNG에서 만든 HWP를 한컴 2024로 열어 인쇄했다. 그림과 표가 두 쪽에서 각각 일치했다.

[재현 경로](../../../../../tests/cases/issue_8114_generated_bindata.rs) · [입력과 SHA-256](../inputs.json)

| 입력 | Native 최저 | WASM 최저 |
| --- | --- | --- |
| 8114 | [100.00%](native/8114/silhouette.tsv) | [100.00%](wasm/8114/silhouette.tsv) |
| 8114 확대 | [Native](native/8114/overlay_001.png) | [WASM](wasm/8114/overlay_001.png) |

## 그림의 용지 경계와 회귀 검사

제보의 189×267mm 그림을 그대로 사용했다. `samples/issue8114/8114-new.hwp`의 SHA-256은 `b12c37a2b30f599f91a0b21cb5b1c30a6663ca5ddc8189e74de4e4773b6c5fd4`이다. [기준·후보의 좌표와 인쇄 정보](print-proof.json)에서 용지 이탈과 본문 하단 초과는 각각 1건이다. 기준판의 첫 쪽에 있던 그림이 후보에서 둘째 쪽으로 옮겨졌고 크기와 좌표는 동일하다. 그림 오른쪽 34px와 아래 18.92px는 용지 밖이며, 본문 아래로는 132.31px가 넘어간다.

한컴 2024 인쇄본도 둘째 쪽에서 그림을 용지 경계까지 그린다. 원본 이미지 높이는 1169px이고 PDF에 들어간 그림은 1150px이다. [Native 2쪽](native/8114/review_002.png)과 [WASM 2쪽](wasm/8114/review_002.png)에서 인쇄 영역과 그림 위치가 일치한다. 이 합성 입력의 두 검사에 각각 1건을 등록해 추가 이탈을 검출한다. 두 쪽의 순서와 수는 별도 쪽수 검사와 전쪽 Visual Sweep으로 확인했다.
