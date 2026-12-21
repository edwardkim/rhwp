# 같은 Mac의 원 PR head 대비 자영업 생태계 보고서 변경 쪽

원 PR head `5c516b1e72973d49a6d8c7761eb30d356408aefd`의 Native와 이번 통합 후보를 동일한 130쪽 원본, 독립 한컴 2020 Print, 글꼴 프로그램, 96 DPI 및 2022 호환 조건에서 재출력했다. 128쪽 PNG의 SHA-256이 일치했고 60·81쪽만 달라졌다. 130쪽 raw 표시값의 하락은 0건이다.

60쪽의 두 로마 숫자 Ⅺ·Ⅻ 영역에서 192픽셀이 변했다. 해당 두 TextRun의 x/y/w/h는 동일하며 공식 표시값 99.98%를 유지한다. [원 head](source/review_060.png) · [원 head overlay](source/overlay_060.png) · [통합](integrated/review_060.png) · [통합 overlay](integrated/overlay_060.png).

81쪽의 연구자 이름들에 들어간 U+22C5 `⋅`의 폭은 원 head 6.3px에서 후보 12.2px로 복원됐다. 같은 셀의 서진형 이름 시작이 202.3→199.4px, 다음 이름 시작이 246.4→249.3px로 이동했다. y 413.4px 및 연구 결과 열의 시작 338.8px는 동일하다. #9566 보정 `51918ccd03`에서 Malgun Gothic의 결측 U+22C5에 HCR Dotum의 970/1000em 전진을 사용한 결과로, 원 head 99.65%에서 후보 100.00%로 개선됐다. [원 head](source/review_081.png) · [원 head overlay](source/overlay_081.png) · [통합](integrated/review_081.png) · [통합 overlay](integrated/overlay_081.png).
