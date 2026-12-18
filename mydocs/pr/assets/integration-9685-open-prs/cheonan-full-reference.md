# 천안시 폐기물처리기본계획 원본과 전쪽 검증

사용자가 제공한 252쪽 HWP는 `samples/issue10455/cheonan-waste-plan-full-252p.hwp`에 원본 바이트 그대로 보존했다. SHA-256 `9c2f56e6be1a90811a4351bcec0f427b3496326b9444c1ff2f0ca4a79100780e`이며 한컴오피스 2010 저장본이다. 한컴 2020 MCP의 실제 Print 252쪽도 `pdf/issue10455/cheonan-waste-plan-full-252p-2020.pdf`에 보존했다. 서버의 `scripts_disabled` 전처리 표식은 [진단 영수증](cheonan-full-print-diagnostic-receipt.json)에 남긴다. 전처리 없는 공식 Print 영수증은 아니므로 보호문서 정본 등록에 사용하지 않는다. 기존 원 PR의 독립 Print 발췌본 3종은 유지한다. [원본과 발췌본의 인쇄 텍스트 대조](cheonan-full-excerpt-text-comparison.json)에서 1–18쪽 텍스트는 전부 일치한다.

후보 Native와 fresh WASM의 전쪽 최저는 원 PR 제출값과 같은 92.88%이다. 원 PR의 제출 범위인 쪽 번호, DOS EPS, 칸 상대 크기를 확인하며 기존 차이가 있는 페이지의 원 head와 후보를 같은 환경에서 다시 확인한다.

- 6–18쪽 목차의 기준 Print에는 쪽 번호가 겹쳐 찍혀 있다. 원 PR이 명시한 로마 숫자 숨김 동작은 원본 관계를 확인한다.
- 41·56쪽 그림의 PDF 내장 이미지 경계와 원본 프레임 차이, 92·93·96쪽의 표 패턴 인쇄 타일, 101쪽의 차트 잔여 차이가 남아 있다. [이미지 경계 비교](cheonan-full-image-frame-comparison.json).
- p1–22 발췌 24쪽 및 원본 전체 24쪽 꼬리말에는 같은 회색 채움 띠가 있다. 원본 TABLE 선언은 2행 1열, 총높이 1,806HU, 칸 높이 1,424/241HU이다. PDF 띠 위쪽은 1038.86px이고 후보는 1041.8px로 약 2.94px 차이다. 원 PR에 기재된 기존 잔여 차이다. 발췌 24쪽은 본문이 대부분 제거된 별도 24쪽짜리 입력이라 이 띠의 소수 픽셀 차이가 실루엣 점수에 크게 나타난다. 사용자가 제공한 실제 전체 원본의 동일 24쪽은 Native 99.85%, fresh WASM 99.86%이며, 원 head와 후보의 Native 252쪽 PNG SHA는 전부 일치했다.
