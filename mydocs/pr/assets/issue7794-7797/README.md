# #7794·#7797 한컴 2024 인쇄 대조

[전쪽 실루엣 수치](pages.tsv)는 한컴 2024 13.0.0.4225에서 한 장씩 인쇄한 PDF를 기준으로 96 DPI에서 측정했다. Native Skia와 fresh WASM Canvas를 직접 출력하고 색상 경계 보정 전 2px 내용 실루엣을 비교했다. 다섯 입력과 인쇄본은 각각 1쪽이다.

## #7794 다단 사이의 안내 문단

2단 머리표, 1단 안내, 2단 본문 순으로 이어지는 공개 재현 문서를 만들었다. 머리표는 글자처럼 취급했고, 두 입력의 표 배치 속성만 글 뒤와 자리차지로 달리했다. 저장된 단 사이 간격은 1,134 HWPUNIT이다. 안내 시작은 수정 전 290.5px, 수정 후 248.4px이고 한컴 인쇄본의 대응 위치는 248.3px이다. 안내 끝 뒤에 두 번째 다단 영역의 본문이 같은 쪽에 이어짐을 확인했다.

- 글 뒤 [HWPX](../../../../samples/issue7794/multicol-heading-behind.hwpx) · [한컴 Print PDF](../../../../pdf/issue7794/multicol-heading-behind-2024.pdf)
- 자리차지 [HWPX](../../../../samples/issue7794/multicol-heading-topbottom.hwpx) · [한컴 Print PDF](../../../../pdf/issue7794/multicol-heading-topbottom-2024.pdf) · [Native 비교](multicol-heading-topbottom-native-review.png) · [WASM 비교](multicol-heading-topbottom-wasm-review.png)

## #7797 그림과 아래 설명의 세로 정렬

제보에 기록된 문단 구조를 사용해 왼쪽에 대조 문구, 오른쪽에 자리차지 그림·빈 문단·설명 문단을 넣었다. 그림은 단색으로 직접 만들었다. 그림에 붙은 개체 캡션 없이 독립 문단에 `Figure 1`이 있다. 셀 정렬만 위·가운데·아래로 바꿨다. 가운데·아래의 그림 시작 위치는 수정 전 206.3·288.3px, 수정 후 182.1·237.9px이고 한컴은 181.9·237.7px이다. 그림과 설명이 같은 양만큼 움직이고, 표 뒤 본문 시작은 유지된다.

- 위 [HWPX](../../../../samples/issue7797/figure-top.hwpx) · [한컴 Print PDF](../../../../pdf/issue7797/figure-top-2024.pdf)
- 가운데 [HWPX](../../../../samples/issue7797/figure-center.hwpx) · [한컴 Print PDF](../../../../pdf/issue7797/figure-center-2024.pdf) · [Native 비교](figure-center-native-review.png) · [WASM 비교](figure-center-wasm-review.png)
- 아래 [HWPX](../../../../samples/issue7797/figure-bottom.hwpx) · [한컴 Print PDF](../../../../pdf/issue7797/figure-bottom-2024.pdf)

### 위 캡션과 저장 출처 줄

위 캡션 1,400 HWPUNIT과 간격 566 HWPUNIT, 그림 3,704 HWPUNIT을 합한 5,670 HWPUNIT에서 다음 저장 줄이 시작한다. 그림과 아래 출처는 기존 빌드에서 32.4px 겹쳤고 수정 빌드에서 29.8px 분리됐다. 한컴 인쇄본과의 전쪽 비교는 Native 99.97%, fresh WASM 99.97%였다. [HWPX](../../../../samples/issue7797/figure-stored-top-caption.hwpx) · [한컴 Print PDF](../../../../pdf/issue7797/figure-stored-top-caption-2024.pdf) · [Native 비교](figure-stored-top-caption-native-review.png) · [WASM 비교](figure-stored-top-caption-wasm-review.png)
