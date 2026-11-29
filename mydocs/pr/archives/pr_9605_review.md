# PR #9605 검토 — 자리차지 중첩 표 세로 정렬의 독립 Print

**작성자 자체 검토 의견은 승인이다.** devel `fa417fbb3275912083a169f9d3facced9df16dd6` 위의 코드 후보 `f56693f2738aac1acef354b6cf1de45d7536ef4a`을 검토했다. [기존 조판 검사](../../../tests/cases/stored_nested_content_flow.rs)는 자리차지 표를 담은 셀의 높이와 여백에서 정렬 이동을 계산한다. #7200의 인쇄 자료가 보호하는 overlay와 width의 원본은 flow 세 문서와 다르다. [원본 설명](../../../samples/stored-nested-content-flow/README.md)에서 새 Print의 위치 판독과 영수증을 찾을 수 있다.

- **독립 입력과 인쇄.** 고정 코퍼스와 devel에서 같은 바이트의 Top·Center·Bottom 합성 입력을 각각 확인했다. Windows 한컴 2020 `11.0.0.9172`의 서로 다른 세 작업으로 인쇄하고 다운로드했다. [영수증](../assets/issue9604/receipts.json)에 기재한 세 쌍의 실제 바이트 해시 여섯 개가 모두 일치했다. devel 감사기는 현행 드라이버 기록을 `candidate`로 두고 [#9595의 감사기](https://github.com/edwardkim/rhwp/pull/9595)는 다운로드·인쇄 결과를 포함해 `verified`로 판정했다.
- **쪽 판독.** 각 PDF 360 × 600 pt 한 쪽을 렌더링해 같은 세 문구와 표가 Top·Center·Bottom 순으로 아래로 이동하는 것을 확인했다. PDFium으로 각 문구가 한 번씩 존재함을 확인하고 글리프 경계를 읽었다. 같은 입력의 rhwp Render Tree에서 측정한 Start의 이동은 +18.7px와 +37.4px였다. 한컴 PDF 환산값은 +18.556px와 +37.272px였다. [실행물, 좌표와 재현 방법](../assets/issue9604/README.md)은 동일 문구의 정렬 간 이동을 기준으로 한다.
- **병합 범위.** 합성 fixture 설명, 기준 PDF 3개, 영수증, 측정 방법을 함께 검토했다. 자동 색인 반영에는 동시 변경 중인 공통 색인의 통합 순서와 #9595의 계약을 확인해야 한다. 코드 후보의 [CI](https://github.com/edwardkim/rhwp/actions/runs/46249701286)는 성공했다. 최종 병합은 검토 문서를 포함한 head의 검사 결과와 작업지시자 승인을 따른다.
