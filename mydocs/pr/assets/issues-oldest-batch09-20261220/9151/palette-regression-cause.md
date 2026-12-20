# #9151 팔레트 보정의 기존 HSL 회귀 경계

R15 전체 최소 글꼴 회귀에서 `issue_7406_ole_chart::scheme_luminance_is_applied_in_hsl_space`가 실패했다. 기존 테스트는 스타일 및 글꼴 테마 참조가 없는 bare DrawingML에서 accent4에 lumMod=40000과 lumOff=60000을 적용한 결과 `0xffe699`를 확인한다. R15는 스타일 부재만으로 Hancom 기본 색표를 골라 `0xfff099`를 반환했다. HSL 계산 자체는 동일하며 색의 출처 선택 경계가 지나치게 넓었다.

실제 MASC 직접 생성 4종에는 명시된 chart style이 없고 `<a:latin typeface="+mn-lt"/>` 등 기본 글꼴 테마 참조가 있다. 기존 독립 한컴 2020 ZIP/OLE 예제는 style 102와 hncChartStyle, 명시 글꼴 이름을 가지고 있다. 원본 색표 선택의 근거를 명시 스타일 부재와 실제 테마 참조가 함께 있는 범위로 제한하고 bare DrawingML에서는 기존 색표를 유지한다. 기존 HSL 회귀, MASC 실제 색상 및 원본의 Native/WASM 판정을 다시 검사한다.
