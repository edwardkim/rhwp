# 독립 Print의 원뿔형 채우기 색 측정

중심에서 같은 거리의 여덟 방향을 읽으면 원형과 각도에 따라 달라지는 채우기를 구분할 수 있다. 오른쪽을 0°로 잡고 시계 방향으로 45°마다 두 반경에서 측정한다. 반경은 셀 짧은 변의 1/8과 1/4이다. 가장자리에 중심이 있는 셀은 셀 내부 방향만 읽으며 중심은 테두리에서 안쪽 3픽셀 이상 떨어진 지점을 쓴다. 각 RGB는 3×3픽셀의 채널별 중앙값이다.

한컴에서 인쇄한 6쪽 원뿔형 PDF와 같은 문서에서 얻은 쪽별 96 DPI PNG를 다음과 같이 대조한다. 저장소의 visual sweep과 같은 PDFium 래스터 경로를 사용한다. Python 3.11+, Pillow와 CI에서 고정한 `pypdfium2`가 필요하다.

```sh
python3 scripts/measure_conical_print.py conical-hancom-print.pdf \
  --candidate page1.png page2.png page3.png page4.png page5.png page6.png > comparison.tsv
```

PNG를 생략하면 Print의 좌표와 색만 기록한다. TSV에는 PDF SHA-256과 각 위치의 최대 채널 차이도 포함된다. 대조할 HWPX와 한컴 Print 작업의 대응은 기존 Print 영수증에서 확인한다. 저장소의 `radial-corner-print-contract-2020.pdf`는 측정 절차를 재현할 수 있는 원형 대조군이다. 원뿔형의 회전 방향·색 기준에는 해당 원뿔형 문서에서 만든 Print가 필요하다.

[서울시 일일굴착복구공사현황보고](https://opengov.seoul.go.kr/sanction/36392900) 원문 HWPX는 저장소의 `samples/hwpx/opengov/36392900_결재문서본문_일일굴착복구공사현황보고.hwpx`와 SHA-256이 같다(`7fd5a81ab23da7e21ca24b277c497e3ad35d944ab83a71ac8089f33d180f2319`). 이 문서의 표 셀은 중심 (0%, 0%), 각도 90°, #CCFFFF에서 흰색으로 변하는 CONICAL 채우기(borderFill 7)를 사용한다. 공개 첨부는 HWPX 한 개이며 사이트 미리보기는 Hancom Document Viewer HTML이다. 위 측정 좌표는 [6쪽 원뿔형 fixture](https://github.com/edwardkim/rhwp/pull/9777)에 맞춰져 있다.
