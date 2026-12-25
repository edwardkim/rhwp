# PR #9607 검토 — 위첨자 독립 Print 쪽수 등록

**적합.** `devel`의 `fa417fbb3275912083a169f9d3facced9df16dd6`과 제출 커밋
`9cf907dadcc7116f6fad551024f31fad72809208`을 대조했다. 위첨자 원문 줄이 같은 표의
동일 셀과 문서 3쪽에 남는지 검증한 기록의 원본·Print를 쪽수 재생성에 연결한다.
[관계형 검증 기록](../../working/archives/task_m100_7642_stage1331.md) ·
[독립 Print 기록](../../../pdf/issue7642-failed-regression-print-20261015/superscript-print-provenance.json)

- 고정 원본 HWP의 SHA-256과 저장 버전 `12.0.0.3650`을 확인했다. 쪽수는 rhwp의 기존
  v0.9.1 실행물 3쪽과 동일 원본의 한컴 2020 method 0 PDF 3쪽이며, PDFium과 Poppler
  모두 그 PDF를 세 쪽으로 읽었다.
- 두 기존 PDF는 파일명에 원본 형식 태그가 없어 같은 원본의 canonical 선택에서는
  확인할 수 없었다. 명시 등록 전 재생성은 0행, 등록 후는 기록에 지정된 3쪽 PDF를 사용한
  `3 / 3` 1행이었다. 같은 조건의 두 대상 한정 재생성은 SHA-256 `03b0a396d5342066450d2371a2f42889fe810bf83daf53bfe75458c0b5e4d901`로
  일치했다. 신규 주석·행과 등록 항목을 빼면 기존 781행과 109개 등록을 그대로 복원한다.
- `tools/test_oracle_pdf_selection.py` 18건이 통과했다. 같은 제출 커밋의 Build & Test와
  CI Impact Policy가 성공했다. [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/46250633496) ·
  [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/46253240981)

기록을 포함한 head의 필수 검사와 병합 승인을 확인한다.
