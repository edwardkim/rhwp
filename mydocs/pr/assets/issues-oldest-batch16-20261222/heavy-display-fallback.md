# #9275 HY견고딕 미설치 환경의 굵기

조달청 공개 원본 `samples/issue9275/position-info.hwp` 및 한컴 2020 인쇄본 `pdf/issue9275/position-info-2020.pdf`로 검증했다. 원본 글꼴을 공급한 기존 Native 출력은 9쪽 최저 99.77682%였다.

현재 공개 첨부의 1쪽 표지는 HY헤드라인M, 2쪽 업무 소제목 네 곳은 HY견고딕으로 저장되어 있다. 두 글꼴을 맑은 고딕으로 공급하는 명시 글꼴 환경에서 기준 direct PDF의 표지 제목은 MalgunGothic Regular였다. 글꼴을 선택할 때 원본의 굵은 표시용 패밀리 속성을 언어 슬롯마다 보존해 실제 paint의 굵기 판정에 전달한다. 문서 속성의 굵게 비트 및 원본 메트릭은 유지한다.

R6 direct PDF의 제목 전체는 MalgunGothicBold로 공급됐다. PDF text trace에서 제목 및 괄호의 실제 글꼴을 확인했다. 회귀는 실물의 제목 표시 굵기 및 원본 9쪽 유지 조건을 검사한다.

R8 fresh WASM의 공개 `setFontEnvironment`에서 같은 대체 설정을 주고 SVG를 출력했다. 표지 제목 각 글자는 맑은 고딕 선택과 `font-weight="bold"`를 보였고 문서 쪽 수는 9쪽이다.

2쪽 HY견고딕 소제목 네 곳도 실제 direct PDF의 MalgunGothicBold로 확인했다. 원본 표지의 실제 H2HDRM 프로그램을 `H2HDRM-variant-2.TTF`로 좁혀 공급하니 Native와 WASM 각각 9쪽 최저 99.78%였다.
