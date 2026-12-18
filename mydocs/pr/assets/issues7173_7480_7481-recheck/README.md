# 기존 조판 이슈 3건의 현행 재확인

고정 `4929585ada7e2fb2c9dcc9ae2aaba55cd1f52b6a`와 같은 정적 렌더 경로의 병합본 `d425b567b0326003fe6d78a168202b15476b395a`의 실제 Native와 fresh WASM에서 확인했다. 코드 보정은 이번 검토 범위에 없다. 새 Print는 데스크톱 한컴 2020/2024 Hancom PDF의 실제 진단 출력이며 영수증 전처리 `scripts_disabled`를 보존했다. 공식 Print pair를 신규 등록하지 않는다. 제품의 실제 그림·표 소유와 원문 저장선을 직접 확인하고, 진단 인쇄는 그 결과를 뒷받침하는 근거로 사용한다.

| 이슈 | 원 주장 검증 | Native/fresh WASM raw |
| --- | --- | --- |
| #7173 | 동일 SHA 원본 `1480000-201900698-native-neartop-reset.hwp`, 205쪽. 17쪽 그림 pi55만 남고 18쪽 그림 pi64가 해당 쪽에서 시작한다. 35–39쪽 표 pi249는 36–39쪽에 배치된다. | [Native](7173/neartop/native/silhouette.tsv), [WASM](7173/neartop/wasm/silhouette.tsv) 7쪽 최저99.83% |
| #7480 | 공개 `synth_no_ls_overlay_tac_table_flow.hwp`, 1쪽. 저장 줄 없는 글앞으로 글자처럼 취급 표 뒤 글자가 표에 겹치지 않는다. 실제 이상 진단 겹침 및 용지 밖 0. 오른쪽 경계 별도 5건은 원 제보와 구분해서 기록한다. | [Native](7480/overlay/native/silhouette.tsv), [WASM](7480/overlay/wasm/silhouette.tsv) 각99.89% |
| #7481 | 공개 `synth_square_host_title_no_ls.hwp`, `synth_square_host_full_width_table_no_ls.hwp`. 제목이 표 옆 띠에 존재하고 후속 표가 같은 쪽에서 앞 표 아래에 배치된다. 전폭 반례는 제목이 표 위에 있다. 기존 세 관련 회귀 통과. | 제목 [Native](7481/title/native/silhouette.tsv), [WASM](7481/title/wasm/silhouette.tsv) 99.68% / 전폭 [Native](7481/fullwidth/native/silhouette.tsv), [WASM](7481/fullwidth/wasm/silhouette.tsv) 100.00% |

#7173의 과거 203/205 허용 집합은 이미 #7445로 이관·제거됐으며, 기존 원문 그림 소속 검사는 `tac_picture_stored_rewind_next_page`, `issue_7445_biotoxin_source_ownership`에서 실제 실행된다. 공개 #7480/#7481은 제보자가 데스크톱 Print를 보유하지 않아 기존의 웹한글기안기 화면과 비교해야 했던 사례다. 실제 데스크톱 Hancom PDF로 검증했고 그 출력 경로와 영수증 한계를 별도로 명시한다.

대표 Native review 및 overlay는 [#7173 17쪽](7173/neartop/native/review-017.png) · [overlay](7173/neartop/native/overlay-017.png), [18쪽](7173/neartop/native/review-018.png) · [overlay](7173/neartop/native/overlay-018.png), [#7480](7480/overlay/native/review-001.png) · [overlay](7480/overlay/native/overlay-001.png), [#7481 제목](7481/title/native/review-001.png) · [overlay](7481/title/native/overlay-001.png), [전폭](7481/fullwidth/native/review-001.png) · [overlay](7481/fullwidth/native/overlay-001.png)이다. 같은 쪽 WASM raw·PDF·review·overlay도 각 폴더에 함께 있다.
