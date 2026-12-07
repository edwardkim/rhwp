# PR #9677 대조군에서 확인한 기존 셀 배치 차이

한 칸짜리 표에 글자처럼 취급하는 사각형을 넣었다. 오른쪽 여백을 2700으로 바꾸고 그림자를 오른쪽 아래에서 왼쪽 위로 바꿨다. 저장 후 HWP와 HWPX를 다시 열었을 때 일반 여백은 두 형식 모두 1500 / 2700 / 1500 / 1500 HWPUNIT였고 그림자 유형은 1이었다.

한컴 2024에서 두 형식의 인쇄 결과는 각각 1쪽이다. 변경한 표 셀의 일반 여백이 본체의 위치와 행의 높이에 반영된다. rhwp의 현재 조판에서는 표가 충분히 늘어나지 않는다. 96 DPI의 인쇄 페이지에서 표 아래 괘선은 316px, rhwp는 268px 부근이다. Native의 2px 실루엣은 22.18%였다. 같은 도형에서 그림자만 제거한 대조군도 39.48%이며 행 높이 차이가 남았다.

최신 `devel` `2a507e9b82`과 첫 메인테이너 보정 `d8515c2e21`에서 같은 HWPX를 레이어 SVG로 내보내고 동일한 래스터라이저로 변환했다. 두 PNG의 비교 차이는 0픽셀이었다. Native와 SVG 진단 수치를 구분했다. 실제 HWP·HWPX 여백의 저장 값과 셀 행 높이는 별도로 검증한다.

로컬 증거는 기본 저장소의 `output/pr-review/pr9677`에 보존했다. `cell-diagnostic-zoom.png`는 표 아래 괘선 차이, `cell-diagnostic-native/cell-controlled-hwpx/silhouette.tsv`와 `cell-no-shadow-native/no-shadow/silhouette.tsv`는 각 조건의 전쪽 결과다. `cell-base-svg/`에는 두 버전의 동일 입력 SVG·PNG가 있다.
