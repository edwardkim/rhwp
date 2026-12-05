# HWP5 변경 추적의 저장 줄 검증

기준 `14b9250ea9a03b805cba67c16637f710bbbb851a`와 검증 소스 `ac5e71ab06b5e7a708ed14c2d2f6038aae8a5395`를 비교했다. 원본 표본은 `samples/issue5169_viewtext_changetracking.hwp`이며, 보존된 한컴 2020 인쇄본은 `pdf/issue7674/issue5169_viewtext_changetracking-2020.pdf`다.

네 원본 문단에 걸친 표지 저장 줄의 시작은 UTF-16 원본 위치 0, 97, 119다. 숨긴 범위를 제외한 위치는 원본에서 0, 26, 48이고 두 글자를 복원한 사본에서 0, 28, 50이다. 저장 줄의 위치로 한컴 인쇄본의 세 줄을 재현했다. 첫 본문 쪽의 네 문단도 줄별 텍스트를 비교했으며, 그중 두 문단에는 8단위 인라인 탭이 있다.

복원 사본은 한컴 2020 11.0.0.9172로 HWP 재저장 후 Hancom PDF 한 쪽씩 인쇄했다. ViewText 텍스트 레코드 483개, 저장 줄 레코드 524개, 변경 범위 레코드 232개가 각각 바이트 단위로 유지됐다. 한컴 재저장 전후 인쇄 PNG 6쪽도 일치했다. 변경 228건 중 200개 레코드가 같았고 나머지 28건은 이전 문단 모양 ID만 재배정됐다.

## 시각 조건

원본과 재저장본의 TSV는 Print, 호환 2022, 96 DPI, PDFium 5.13.0과 2px raw 실루엣 기준이다. 보존본 Native 전쪽에 `HCI Poppy → P052` 공급을 적용하고 HFT 원본 메트릭을 유지했다. 배포판 `fonts-urw-base35`에 설치된 P052 Bold의 SHA-256은 `ba6503baaf0f9e4e40a69cc4c0e57049fbde313fe183aba8fe823208337a94af`이며, 적용한 환경은 `native-archived-font-environment.json`에 있다. 같은 후보 표지의 기본 Native 96.54%가 이 공급에서 99.81%였다. 기준과 후보에 같은 환경을 적용했다.

최신 한컴 인쇄본의 표지에는 HCI Poppy가 들어 있고 보존본에서는 Type 3으로 출력됐다. 같은 미편집 HWP의 두 한컴 인쇄본 사이에서도 제목과 날짜의 문자 윤곽 차이가 재현된다. Native 직접 PDF에서는 HCR Dotum과 Noto Serif KR ExtraLight Bold를 확인했다. Chromium Canvas는 실제 제목 글리프 선택을 추적하고 지정 프로그램으로 강제했을 때 원래 전체 표지 PNG가 다시 나오는 것을 확인했다. 복원본 표지의 제목 글자와 세 줄의 경계 및 글자 밖 구조는 한컴 인쇄와 대응한다.

## 전쪽 대조 결과

| 대상 | 쪽 | Native 기준 → 후보 | WASM 기준 → 후보 |
| --- | --- | --- | --- |
| 원본과 보존된 한컴 Print | 1–6쪽 최저 | 99.54% → 99.54% | 99.49% → 99.49% |
| 복원·재저장본의 표지 | 1쪽 | 57.91% → 95.07% | 57.63% → 94.71% |

원본의 WASM PNG는 전쪽이 같고, Native는 다섯 쪽이 같다. Native 2쪽은 36줄 전체의 텍스트와 렌더 트리가 일치하며 실루엣 점수도 같다. 복원·재저장본의 2–6쪽은 두 백엔드 모두 점수를 유지했다. Native와 WASM의 전체 비교 및 대표 검토 이미지는 이 디렉터리에 있다. [Native 쪽별 기록](native-comparison.json) · [WASM 쪽별 기록](wasm-comparison.tsv)

라틴 글꼴, 회전 그림, 잘린 그림, 묶은 도형의 네 대조 문서는 Native·WASM 여덟 건 모두 100.00%로 표시됐다. 행정업무운영 편람 HWPX 383쪽 Native 전체는 최저 99.97%로 정본을 통과했다. [기여자 대조군](contributor-summary.json) · [편람 전체 TSV](handbook-native.tsv)
