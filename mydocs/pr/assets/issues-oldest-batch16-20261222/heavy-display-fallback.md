# #9275 HY견고딕 미설치 환경의 굵기

조달청 공개 원본 `samples/issue9275/position-info.hwp` 및 한컴 2020 인쇄본 `pdf/issue9275/position-info-2020.pdf`로 검증했다. 원본 글꼴을 공급한 기존 Native 출력은 9쪽 최저 99.77682%였다.

원본 제목의 HY견고딕을 맑은 고딕으로 공급하는 명시 글꼴 환경에서 direct PDF의 기존 제목은 MalgunGothic Regular였다. 글꼴을 선택할 때 원본의 굵은 표시용 패밀리 속성을 언어 슬롯마다 보존해 실제 paint의 굵기 판정에 전달한다. 문서 속성의 굵게 비트 및 원본 메트릭은 유지한다.

R6 direct PDF의 제목 전체는 MalgunGothicBold로 공급됐다. PDF text trace에서 제목 및 괄호의 실제 글꼴을 확인했다. 회귀는 실물의 제목 표시 굵기 및 원본 9쪽 유지 조건을 검사한다.
