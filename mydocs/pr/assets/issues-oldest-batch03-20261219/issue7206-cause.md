# #7206 기존 개선 및 잔여 위치 차이

`c80a8370ab294259557c850c2e54495ecd0e79c0`의 #7432에서는 4쪽 이어받은 컷 행이 본문을 +7px 초과하는 진입 가드를 복구했다. 기존 기록 Native 4/5쪽 97.149/95.62958%, WASM 97.14679/95.60362%. 그때 8쪽 +4.57px, 전체 13 대 12쪽 및 일부 글자 증가가 열린 사유였다. 당시 PDF는 파일명이 -2020이지만 실제 Creator Hwp 2022이고 다른 HWP 기준은 cairo 1.18.0이다. 현재는 새 실제 Hancom 2020 Print를 사용한 진단(전처리 표식 `scripts_disabled`) 결과를 유지한다.

최신 동일 원본의 기존 상자 회귀 및 layout-anomaly 확인에 모두 통과하고 12쪽 개수도 일치한다. 다만 4/8쪽 Native 판정 90.72/92.32%. 새 Print의 4쪽 하단 상자 위치 및 전체 구조·글자 순서는 맞으나 상자 아래 경계가 다르고 본문이 약 4px 위에 놓인다. 4쪽 외곽 `pi=5`의 실제 하단1029.7px, 본문 하단1046.9px. 결론 상자 p8도 Native 하단1029.4px이고 PDF의 대응하는 경계1036.47px이다. 새 PDF의 4쪽 하단 직사각형 끝1035.99px. 해당 문서의 다른 정본 후보는 현재 정책 부적합이므로 새 기준을 임의 공식 등록하지 않는다. 컷 조각 면적의 일반 계약을 보존하면서 저장된 상자 높이/셀 안쪽 여백의 소비 경로를 분석할 예정이다.

12:03 KST 원 입력은 확장자 hwpx임에도 실제 CFB HWP5이며, rhwp info --json은 hancom-office-2010 8.5.8.1232, 12쪽을 확인한다. #7432 커밋에 보존된 같은 경로의 매직도 d0cf11e0a1b11ae1이다. 과거 기록의 HWPX 표현만으로 소비 코드를 선택하지 않는다. 실제 PDF/Native 글줄 매칭은 matched-text-line-positions.json에 보존했다. 물리 4쪽은 중첩 표 pi70 종료 이후 pi72의 본문이 약 −4.6px, 8쪽은 nested pi136 마지막 줄까지 약 +2.6px이던 line bbox 오차가 pi138 시작에서 −3.3px로 바뀐다. 같은 글꼴/글줄 내 상대 편차가 일정하므로 두 조각의 연결 간격에 우선 원인을 좁힌다. PDF 추출 bbox는 glyph ink와 다른 좌표이며 실제 raw 비교를 최종 확인에 사용한다.

12:45 KST 실제 `dump --section 0 --para 5`의 저장 행/문단 증거: 외곽 표 3×1, Cell[1] 225문단, RowBreak, declared row1 754578HU. p70 vpos20124/lh24823/ls512, p71 45459/700/288, p72 46447/27798/860. p136 vpos308/lh46267/ls752, p137 47327/100/40, p138 47467/26813/900. p136 저장 line box 616.893px에 비해 관측 내부표 frame 높이는 약609.3px로 약7.6px 짧다. p70 lh330.973px는 관측 frame 331px과 거의 일치한다. 실제 셀 내부표의 margin·frame·저장 사다리 소비 경계를 구분해야 하며 모든 문단에 일률 6px 보정하는 방식은 부적절하다. `current-host5-dump.log` 원본 저장값 보존.

13:30 KST 동일 Print의 `get_drawings` 채움 사각형에서 p4 pi70 실제 y317.093..647.612 높이330.519px, Native y317.4..648.4(331.0), 일치. pi72 마지막 merged cell 채움 y700.833..1035.987이고 Native 표 전체가 y670.3..1029.5, 즉 마지막 행 높이 부족이 남는다. p8 pi138의 실제 채움 y683.093..1036.467, height353.374px, 저장 cell.height26533HU=353.773px, Native y683.9..1029.4, height345.5px. p72는 저장 행 높이1248+1100+25168HU=366.88px인데 Native 표 전체359.2px로 약7.7px 짧다. p138과 동일한 약8px의 마지막 nested frame 축소가 관측된다. 바깥 본문 하단1046.9px 내에서 독립 Print는 여유가 있으므로 실제 source row frame을 축소한 경로를 우선 추적한다. 복잡한 텍스트 재조판과 전체 행 높이 변경은 실제 진단 후 결정한다.

13:35 KST `RHWP_DIAG_SCAN=1 ... dump-pages` 실제 산출 `row-scan-current.log`: p4 start/end cut `[75]→[90]`, content_budget992.733, consumed978.467, fragment982.2267. p8 `[164]→[168]`, consumed978.400, fragment982.1600. 두 쪽 모두 가용996.493px에서 약14.3px 남으며 overflow retry 가 발생하지 않는다. 이전 #7432의 초과 가드 재시도 문제가 아닌 선택한 마지막 child 전체 프레임의 측정량 부족이다. `row_step.rs`는 `stored_nested_plain_cut_frame_extra`의 정확한 source extra를 이미 부모 쪽 가용 안에서 소비하나 현재 함수는 recursive_cut이 없으면 continue한다. 저장 page reset 직전 완전한 atomic child unit이 선택되었는지 실제 단위 조회를 먼저 추가해 검증하고, 원래 선언 프레임의 필요한 높이만 그 조건에서 회복할 수 있는지 검토한다. paint 측의 available_h만 늘리면 부모 frame의 축소가 남으므로 scanner와 paint의 같은 계약이 필요하다.

## 실제 CellUnit 이중 차감 확인

`RHWP_DIAG_CELL_UNITS=1,0`의 선택 단위 `[75,90)` 합 1001.400px, 마지막 원자 표 p72 unit 382.106667px(원본 27798+860HU), 조각 소비978.467px으로 정확히 860HU(11.4667px)가 두 번 차감됐다. `[164,168)` 합 1002.400px, 마지막 p138 unit369.506667px(26813+900HU), 소비978.400px 역시 900HU(12px) 두 번 차감됐다. 둘 다 `nested_row=None`, `nested_cut=None`, 다음 문단에서 `hard_break/stored_frame_break/page_frame_reset=true`. `advance_row_cut`은 nested atom의 visible fit tail을 빼고 나서 최종 stored reset trailing trim을 재차 뺀다. `row_cut_height_in_source_band`도 두 값을 더해 차감한다. 자식 투영도 같은 두 값을 더한다. 같은 마지막 unit의 후행 공간은 한 번만 계산하고, 원래 내부 내용 컷은 유지해야 한다.

## 2026-12-19 현행 재검증

`b4dd686a08badf192d9e12061c4388451ebe3182`의 제품 코드는 앞서 측정한 `11078aa600ff34219c5c9b3894cec379f3f91f62`와 동일하다. 기존 12쪽 독립 PDF에 대해 현재 12쪽, layout anomaly의 overflow·overlap·offCanvas·textOverlap은 0이다. 그러나 10쪽 하단 네모 상자의 둘째 줄 `에서 보증공급이 보다 정교해질 것으로 기대`는 Native 원본 PNG에서 사라진다. 문서 내 페이지별 텍스트 수는 10쪽에서 694 대 712로 재측정했으며 7쪽의 56자 차이는 PDF의 차트 이미지 내부 레이블이다. 따라서 #7206의 결함은 현재도 존재하고 기존 네 개 검사 통과만으로 종료하지 않는다. 현재 4/8쪽 Native 90.69/92.22%의 원인과 10쪽 누락을 보정한 뒤 전체 문서를 다시 대조해야 한다. 새 MCP 2024 Print는 12쪽이나 `input_extension_normalized+scripts_disabled`여서 정본으로 등록하지 않는다.

## 1차 공통 차감 보정

10쪽 `p188`의 원본 atom은 64.88px(원본 4162+704HU)이며 기존 렌더 트리는 46.1px 프레임으로 축소했다. 같은 704HU 종료 여백이 두 번 빠지며 둘째 줄이 사라졌다. `advance_row_cut_inner`, 물리 쪽 높이 산정, 자식 컷 투영 및 수직 정렬에서 같은 종료 여백을 한 번만 차감하도록 변경했다. 12쪽 수는 유지됐으며 Native 4쪽 90.69→100.00%, 6쪽 92.01→99.90%, 8쪽 92.22→99.99%, 10쪽 98.22→100.00%와 둘째 줄 전체 복원을 확인했다. 2쪽만 94.88%로 남았다. 2쪽 하단 도식은 PDF에 포함된 동일 그림이 기준 y831.89px인데 현재 y888.5px로 옮겨졌다. 원본은 셀 내 한 문단에 7개 overlay 사각형과 양의 문단 기준 위치를 가진 자리차지 그림을 함께 앵커한다. 그림에만 셀 가운데 정렬을 적용해 발생한 차이를 동일 문단 앵커의 원점 소비로 보정한다.

## 최종 Native 집중 검증

같은 저장 문단의 오버레이 사각형을 기준으로 자리차지 그림의 독립 정렬을 방지했으며, 2쪽의 그림 y888.5→832.8px(독립 PDF 831.89px), raw 94.86→99.76%로 확인했다. 기존 12쪽 독립 Print에 대한 Native 전쪽 최저 98.64%, 4·10·11·12쪽 100.00%다. 10쪽의 원문 마지막 줄은 같은 쪽에서 정확히 한 번 추출되고 다른 쪽으로 넘겨지지 않는다. 두 관계형 회귀가 최소 글꼴 환경에서 통과했다.

## 한컴 2024 공식 Print 기준 확보

원본 CFB의 Scripts/DefaultJScript는 새 문서 생성 시와 체크박스 클릭 시의 빈 함수만 포함하고 열기 이벤트가 없다. 스크립트를 실행하지 않고 복제본의 Scripts 저장소만 제거하고 실제 형식에 맞게 .hwp 확장자로 저장했다. [정규화 입력의 전체 스트림 SHA-256 비교](issue7206/input-normalization.json)에서 Scripts의 두 스트림을 제외한 21개 스트림이 원본과 바이트 단위로 동일하다. 별도 원본을 보존하고 정규화의 범위를 기록했다. 이 복제본은 MCP 한컴 2024 13.0.0.4225의 Hancom PDF Print에서 `input_preprocess: none`, 12쪽으로 성공했다. [영수증](issue7206/print-receipt-2024.json). 기존 Hwp 2022 참고 출력과 별개로 해당 공식 2024 입력·인쇄 기준을 대조한다.
