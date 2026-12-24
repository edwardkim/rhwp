# #10789 셀 그림의 인라인 전환과 크기 변경

[제보의 WASM 재현](https://github.com/edwardkim/rhwp/issues/10789)을 `d687ae289f`에서 실행했다. 폭 20000 HU 칸, 8000×3000 HU 그림을 글자처럼 취급으로 바꾸면 편집 직후와 HWP 재열기에서 첫 줄의 오른쪽 끝이 483.9px다. 칸 끝은 383.8px다. 그림 위끝은 115.3px로 표 위끝 136.0px보다 20.7px 높다. HWPX 재열기에서는 377.0px, 137.9px로 정상이다. [원본](https://raw.githubusercontent.com/turbobit/rhwp/283406e16cdc178aa5f5a4294b4a7d269b310e72/mydocs/pr/assets/cell-inline-picture/cell-inline-picture-before.hwp) 1쪽은 한컴 2024 Print 대비 Native 44.59%, WASM 44.32%였다.

`set_cell_picture_properties_by_path_native`는 캡션 줄과 외곽을 갱신하지만 안쪽 문단의 저장 줄은 그대로 남겼다. 인라인 전환과 인라인 크기 변경에 한해 실제 칸의 너비로 재조판하고 후속 문단의 세로 위치와 바깥 표의 측정값을 갱신한다. 편집 직후, HWP와 HWPX 재열기에서 칸 내부의 글과 그림, 후속 줄, 표의 세로 범위를 검사한다. 동일 속성을 다시 쓰는 동작과 앞뒤 배치 그림은 별도로 확인한다.
