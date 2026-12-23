# #10687 한컴에서 기존 차트 종류를 바꾼 결과

Issue: #10687

2026-12-23 · [구현 계획](../plans/task_m100_10687_impl.md) · 기준 `44ca27a941c2c864b3744ca65fbc48c113aa1ced`

## 독립 관측

Windows의 한컴 2020 11.0.0.9172에서 한컴 2022로 만든 원본 6개의 차트 앵커를 선택했다. [한컴의 자동화 안내](https://forum.developer.hancom.com/t/topic/1529)를 참고해 `ChangeChart`의 기본값을 각 원본에서 읽었다. `ChartGroup`은 가로 막대 0, 세로 막대 1, 꺾은선 2이고 이 세 표본의 `ChartIndex`는 0이었다. 형식마다 여섯 방향으로 변환하고 종류를 유지한 대조군 셋도 함께 저장했다. 다시 열어 읽은 18개의 종류가 모두 기대와 일치했다.

한컴의 Print 동작에 Hancom PDF, PrintMethod 0을 지정해 18개 모두 1쪽으로 인쇄했다. PDF 생성기는 Hancom PDF 1.3.0.550이다. PyMuPDF 144 dpi RGB 래스터의 SHA-256 앞 12자리는 변환 전 종류와 파일 형식에 관계없이 가로 막대 `24f039a6f1ac`, 세로 막대 `f51e482078e4`, 꺾은선 `99758b40bd4e`였다. MCP 첫 출력은 `scripts_disabled` 전처리로 영수증 검사를 통과하지 못해 비교에서 제외했다. 데이터 편집기 셀 직접 관측은 이 결과에 포함하지 않는다.

## 변경 범위

- ISO/IEC 29500-1 초판 §21.2.2.16, §21.2.2.97 및 부록 A.5.1의 [도표 구성](https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.drawing.charts.plotarea)과 §21.2.2.25·226의 [축 위치](https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.drawing.charts.axisposition)를 대조했다. 막대는 같은 요소의 방향과 축을 함께 바꾼다. 꺾은선은 도표·계열의 종류별 요소와 묶음 방식도 바뀐다.
- 세로 막대에서 꺾은선으로 바꾸면 계열별 음수 반전 요소 대신 표식 없음과 크기 7, 부드러운 선 끔이 기록된다. 도표에는 표식 1, 부드러운 선 0이 쓰인다. 반대 방향에서는 음수 반전 0과 간격 150, 겹침 0을 확인했다. 한컴의 기본 스타일 번호는 0에서 -1로 바뀌었다.
- 가로 막대를 오가는 HWPX 네 건에서 외부 XML의 축 위치는 원래 값으로 남고 OLE 안쪽만 새 방향을 따랐다. 인쇄는 모두 목표 방향과 같다. 두 표현 모두 축 연결과 역할을 보존하며 새 방향으로 설정한 뒤 한컴 반복 인쇄로 판정한다.
- `Contents`와 `OlePres000`도 한컴에서 변경됐다. 기존 [OLE 처리 순서](../tech/chart_ole_v1_boundary.md)를 유지하고 OOXML만 갱신한 결과의 한컴 출력과 원본 보존을 별도로 검증한다. 미리보기만 읽는 프로그램의 표시는 확인 전까지 보장하지 않는다.
