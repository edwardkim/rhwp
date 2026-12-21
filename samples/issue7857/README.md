# #7857 일부 저장 줄이 빠진 HWPX

[원 이슈](https://github.com/edwardkim/rhwp/issues/7857)의 합성 재현 ZIP에서 원본과 세 변형을 확보했다. 제보자가 더미 글자로 익명화한 문서들이다. 원본은 데스크톱 한컴에서 열기 거부되므로 `repacked-base.hwpx`는 기준판으로 별도 `export-hwpx --verify --verify-pages`한 사본이다. 기준판은 원본과 사본 모두 6쪽이며 한컴 2024 Hancom PDF는 사본을 5쪽으로 인쇄했다.

`hancom-origin-mixed-lines.hwpx`는 위 재패키지본을 한컴 2024에서 HWP 및 HWPX로 재저장한 뒤 첫 0~3번 문단과 5번 표 host의 저장 줄을 삭제하고 나머지 첫 쪽 저장 원점에 10310 HU의 이전 흐름 차이를 둔 독립 대조 입력이다. 이 입력은 한컴 2024에서 직접 열어 Hancom PDF로 전 5쪽 인쇄할 수 있다. 원본 ZIP과 재패키지본은 별도의 재현 근거로 보존한다.
