# [#10759](https://github.com/edwardkim/rhwp/issues/10759) CanvasKit 바탕 합성 굵기

## 원인과 수정

굵은 face가 없는 글꼴의 채움과 외곽선을 0.02em으로 결합했다. 실제 굵은 글꼴에 합성 획을 다시 적용하지 않는다.

[선행 분석](../../../../../mydocs/working/task_m100_10759_stage1.md) · 분석 커밋 `65cef0d4d4` · 수정 커밋 `6c0addaff0`

## 검증

Mac과 Windows 10 Chrome에서 바탕의 일반·굵은 글자를 CanvasKit과 Canvas2D로 비교했다. 원 제보의 이중 획 자체는 이 환경에서 재현되지 않았다.

[재현 경로](../../../../../rhwp-studio/src) · [입력과 SHA-256](../inputs.json)

| 입력 | Native 최저 | WASM 최저 |
| --- | --- | --- |
| 10759 | [100.00%](native/10759/silhouette.tsv) | [100.00%](wasm/10759/silhouette.tsv) |
| 10759 확대 | [Native](native/10759/overlay_001.png) | [WASM](wasm/10759/overlay_001.png) |

[Windows CanvasKit 보정 전](windows/verified-before-canvaskit.png) · [보정 후](windows/verified-after-canvaskit.png) · [Canvas2D](windows/verified-after-canvas2d.png)
