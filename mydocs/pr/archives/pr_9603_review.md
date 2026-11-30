# PR #9603 검토 — 공백 최소폭 회귀 저장본 11개의 재개방 인쇄

**작성자 자체 검토 의견은 승인이다.** devel `fa417fbb3275912083a169f9d3facced9df16dd6` 위의 코드 후보 `4e887afb6a004d17f4b98d500bc056b2f43ee5e8`을 검토했다. [공백 최소폭 회귀 검사](../../../tests/cases/issue_7418_condense_new_word_needs_natural_fit.rs)는 합성 생성 원본과 한컴 저장본을 각각 읽는다. 이번 PR은 저장본 자체를 새 Print 작업으로 여는 경로에서 기준 PDF를 확보한다.

- **입력과 인쇄 경로.** 저장본 11개 모두 고정 코퍼스와 devel에서 바이트가 같고 대응하는 생성 원본과는 해시가 다르다. [영수증](../assets/issue9602/receipts.json)에 각 저장본과 출력 PDF의 경로·SHA-256, 실제 작업 식별자와 한컴 2024 Print 결과가 있다. 표본 하나를 먼저 확인한 뒤 나머지 10개를 각각 인쇄했다. 공용 색인이 지정한 영수증 원문의 SHA-256은 `a41638e34d38860b8ed2707dfcf6b268ece12b41c45467a49ab23ed31a9672c4`이며, 감사기는 11쌍의 두 해시 및 Print 실행·다운로드 기록을 모두 확인했다. 색인 검사와 Print 관련 단위 테스트 15건이 통과했다.
- **페이지 대조.** [기존 인쇄본과의 쪽별 비교](../assets/issue9602/comparison.json)에서 50쪽의 크기·추출 텍스트가 보존됐다. 96 DPI RGB 비교에서 45쪽은 동일했고 `condense_bullet_synthetic` 1쪽과 `list_marker_head_synthetic` 1–4쪽은 각각 244개와 770·780·898·122개의 픽셀이 달랐다. 이 값은 두 한컴 인쇄물 사이의 관측이다. 새 PDF는 저장본 재개방 조건으로 식별되며 [근거와 판독 방법](../assets/issue9602/README.md)에서 해당 문서를 찾을 수 있다.
- **검증 범위.** 원본·PDF 쌍의 추가와 명시적 색인 등록이 이 PR의 변경이다. 코드 후보의 [CI](https://github.com/edwardkim/rhwp/actions/runs/46248191432)와 [Print 색인 검사](https://github.com/edwardkim/rhwp/actions/runs/46248191420)가 통과했다. 최종 병합 판단은 검토 문서를 포함한 head의 원격 검사와 작업지시자 승인을 따른다.
