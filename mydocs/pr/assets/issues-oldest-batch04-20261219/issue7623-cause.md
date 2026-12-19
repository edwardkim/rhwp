# #7623 문자 모양과 실제 공급 글꼴

공개 원본의 U+1D372와 U+26AA를 실제 한컴 2020 Print와 비교했다. 현재 devel의 Mac Native와 fresh WASM은 이미 흰 원을 단색으로 출력하지만, 제목의 미지원 기호 뒤 전진이 0.5em으로 남아 있다. 원본 KoPub Dotum Bold(967efe18…)의 cmap에 U+1D372가 없고, 독립 PDF는 Haansoft Batang의 결측 글리프를 14.04pt(1em)로 놓은 뒤 제목을 시작한다. 기존에는 18.7px 글자에서 9.3px만 전진했다.

일반 원 기호의 실제 원본 KoPub Dotum Light(018a0f18…)도 U+26AA를 포함하지 않는다. 독립 PDF의 HCR Batang 공급자는 원점 70.68pt에서 82.32pt까지 11.64pt를 전진한다(12pt 기준 0.97em). 실제 설치 `HANBatang.ttf`(SHA-256 `c5d544769d832477d48b7318222b9c3c2eced25455f7ba9acb23060dcecac104`)의 cmap 및 hmtx에서 U+26AA=970/1000을 확인했다. Unicode 원문과 명시적인 실제 glyph 프로그램이 있는 경우의 우선권을 유지한다. 원본이 확인된 결측 기호에서는 같은 공급자와 전진을 측정·그리기에 전달한다.

최소 글꼴 환경의 신규 회귀검사는 실제 문서의 제목 1em 및 흰 원 6곳의 15.52px 전진을 검증해 통과했다. 최종 Native와 fresh WASM 원본 전쪽 비교와 확대 출력은 이후 증적에 추가한다.
