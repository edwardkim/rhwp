# #7483 생성 명령 재검증

새 Rust 집중 회귀는 5개 수평·수직·대각선 사례에 대해 실제 생성 명령과 화살표 속성 적용 후 HWP 및 HWPX 재개방을 검증한다. 저장 크기(공통·원본·현재)가 양수이고 요청된 선 끝점과 방향을 유지한다. 집중 검사는 통과했다.

실제 새 CLI로 원료·생산물 흐름 문서에 0×2000HU 세로선 삽입과 화살표 속성 적용을 실행했다. 두 명령의 저장 검증 diffCount=0. 같은 제품 생성본의 데스크톱 한컴 2020 Hancom PDF 1쪽 인쇄가 성공했다. 저장 프레임만 바꾼 앞선 진단 인쇄와 96dpi raster 전체가 픽셀 단위로 동일하다. 영수증의 `input_preprocess=scripts_disabled`를 그대로 기록하고 진단 인쇄로 관리한다.

새 CLI 생성본의 실제 fresh WASM 1쪽 Visual Sweep 100.00%. [raw](wasm/raw-001.png), [한컴 PDF raster](wasm/pdf-001.png), [review](wasm/review-001.png), [overlay](wasm/overlay-001.png), [TSV](wasm/silhouette.tsv).

새 Native Skia CLI를 별도로 빌드해 동일 제품 생성 HWP와 동일 진단 Print PDF를 비교했다. Native raw 실루엣도 100.00%다. [raw](native/raw-001.png), [한컴 PDF raster](native/pdf-001.png), [review](native/review-001.png), [overlay](native/overlay-001.png), [TSV](native/silhouette.tsv).
