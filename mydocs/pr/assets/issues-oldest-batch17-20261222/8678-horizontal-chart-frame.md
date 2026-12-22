# #8678 가로 막대의 자동 축 잔여 조판

기존 데스크톱 한컴 2020 Print 6개 원본(15쪽)을 최신 devel과 대조했다. 값축 시작·끝·눈금은 기존 수정으로 일치한다. 다만 `axis_residual_set1` 5·6쪽(97.55%, 93.77%), `axis_residual_set2` 4·5쪽(93.58%, 94.45%), `bar_axis_floor` 1쪽(95.01%)에서 가로 막대의 플롯 위·아래 위치가 다르다. `bar_axis_floor`의 현재 차트 프레임 상단 y132, 플롯 위 y145, 아래 y339이며 PDF는 상단 y131, 플롯 위 y139, 아래 y341이다(96dpi). 여러 크기의 같은 유형 차트에서도 위쪽 +6px 및 아래쪽 -2px 차이가 반복된다.

명시 스타일의 제목 없는 2D 가로 막대는 기존 공통 여백 대신 상단 0.6×기본 여백(8px), 하단 기존 예약에서 1/8 기본 여백을 빼는 독립 Print와 대조한 프레임을 적용한다. 데이터 범위·눈금 및 세로/3D 차트의 조판 계약을 유지한다.

Native 보정 결과(15쪽): `axis_residual_set1` 5·6쪽 99.93%·99.99%, `axis_residual_set2` 4·5쪽 99.99%·100.00%, `bar_axis_floor` 100.00%. 다른 쪽은 이전 표시값과 같아 최저 99.78%, 하락 0쪽이다.

fresh WASM 전 15쪽의 최저 raw 실루엣은 99.74%이다. 데스크톱 인쇄의 격자 상하 원점(y139~341px)을 ±2px로 검사하는 회귀 검사와 기존 자동 축 6건이 모두 통과했다. [Native 전쪽 TSV](8678/native) · [WASM 전쪽 TSV](8678/wasm).

대표 시각 대조는 [Native 5쪽](8678/native/axis_residual_set1/overlay_005.png), [fresh WASM 5쪽](8678/wasm/axis_residual_set1/overlay_005.png), [Native 제2문서 4쪽](8678/native/axis_residual_set2/overlay_004.png), [WASM 제2문서 4쪽](8678/wasm/axis_residual_set2/overlay_004.png), [가로 막대 1쪽](8678/native/bar_axis_floor/overlay_001.png)이다.
