# 연결선 새로고침 재현 입력

`samples/semanticist21-20261124-rework/`의 공개 HWPX 두 건에서
`Contents/section0.xml`의 연결선 `hp:pos`만 수정했다. `horzOffset`을
11000에서 11300으로, `vertOffset`을 7250에서 7725로 변경했다. 연결 대상
도형, 연결 지점, 선 종류와 다른 ZIP 항목은 공개 원본과 동일하다.

연결선 재계산 뒤에는 변경한 위치가 해소되고 공개 원본의 연결 지점과 일치해야 한다.
기준 인쇄 결과는 `pdf/semanticist21-20261124-rework/`의 각 `*-hwpx-2020.pdf`다.
