# #10077 한컴 수식의 다섯 가지 간격·전진 차이

작성자 측 2022 자료와 같은 스크립트 및 글꼴을 가진 합성 HWPX를 만들고 MCP 한컴 2020으로 인쇄했다. 독립 PDF 글리프 원점에서 `sin x`/백틱은 다음 x 원점이 +1.4392pt, `OVERLINE`/`BAR`는 장식과 모든 글리프 상대 좌표가 동일하다. CDOTS는 HYhwpEQ, LDOTS는 Haansoft Batang으로 인쇄되며 LDOTS 기준선은 변수보다 3.8358pt 아래이다. CAP/CUP은 HYhwpEQ의 같은 전진을 소비한다. HancomEQN `a b`/백틱은 다음 b 원점이 +1.4392pt, 10pt LEFT/RIGHT 수직선은 한컴 저장본의 1650HU 상자 소속이다.

설치 원본 HYHWPEQ.TTF UPM 1024에서 U+22EF·U+2229·U+222A의 전진 1024를, HBATANG.TTF UPM 1024에서 U+2026 전진 850을 확인했다. 문서 함수 뒤 공백, BAR와 동등한 OVERLINE, 점열의 명시적 글꼴 및 기하, HancomEQN의 Thin, 1000HU의 구분자 슬롯을 보정한다.
