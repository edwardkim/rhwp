# PR #9601 검토 — 중첩 표 세로 정렬의 독립 Print 증거

**적합.** `devel`의 `fa417fbb3275912083a169f9d3facced9df16dd6`과 제출 커밋
`ad882a81b6f9f575778916c9f5568e21b55b4ea7`을 대조했다. 변경은 기존 합성 HWPX 네 개에
대응하는 PDF·영수증·위치 재현 문서와 공통 색인 항목이다. [판독과 재현](../assets/valign-fixtures-print/README.md) ·
[영수증](../assets/valign-fixtures-print/receipts.json)

- 네 원본은 Print 입력과 SHA-256이 일치했다. 한컴 2020 `11.0.0.9172` one-up PDF의
  작업 ID와 다운로드 해시·크기를 대조했고 PDFium·Poppler에서 모두 한 쪽을 확인했다.
  가운데 정렬 세 쪽의 위아래 여백과 아래 정렬 한 쪽의 내부 표 위치를 좌표와 96 DPI
  화면에서 확인했다.
- 공통 영수증 색인과 감사기·색인 테스트 10개가 통과했다. 기존 로컬 `rhwp v0.9.1`
  실행물로 SVG 게이트를 돌려 Center 2건, Bottom 1건, under-count 가드 1건을 확인했다.
  현행 감사기는 새 형식의 네 쌍을 `candidate`로 두며, #9595의 `f3cedb80` 감사기는
  실제 작업·파일 근거를 대조해 모두 `verified`로 판정했다. 원본과 PDF를 각각 교체하면
  해시 불일치를, 다운로드 기록을 빼면 증거 누락을 검출했다. [영수증 계약](https://github.com/edwardkim/rhwp/pull/9595)
- 제출 커밋에 대한 Build & Test와 CI Impact Policy가 성공했다. 로컬과 CI 검증은
  고정 PDF와 작업 기록의 재현 및 기존 검사에 적용했다. [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/46247233453) ·
  [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/46247233346)

기록을 포함한 head의 필수 검사와 병합 승인을 확인한다.
