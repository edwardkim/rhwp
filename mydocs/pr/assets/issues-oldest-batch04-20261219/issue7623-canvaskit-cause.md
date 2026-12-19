# #7623 CanvasKit의 실제 화면 글꼴 공급 누락

첫 보정 코드 `a4342269cf`를 포함한 fresh WASM `443e03cb73d2108f14b938177014201394c50ebb3ee6406a5e6ab45f60fd6638`에서 Chrome Studio의 실제 Canvas2D와 CanvasKit 화면을 각각 재현했다. 실제 브라우저 응답 WASM 해시, 요청/실제 backend, 1쪽 원본과 로컬 글꼴 감지를 확인했다. Canvas2D Print의 100%와 별개로 CanvasKit 화면에서 흰 원 U+26AA 여섯 개가 네모 결측 글리프로 그려졌다.

원본 KoPub돋움체 Light의 결측 U+26AA를 공통 측정이 이미 HCR Batang(함초롬바탕)으로 선택해 15.52px 전진을 제공한다. Native Skia와 Canvas2D는 이 측정 공급자를 개별 글리프 paint에서 소비하지만, LayerTextRun JSON에는 원본 글꼴 이름만 전달됐고 CanvasKit 사전 준비 목록도 공급자를 포함하지 않았다. 실제 CanvasKit은 그 원의 미정의 글리프를 그렸으며, 글꼴 프로그램이 Mac에 설치되어 있다는 사실만으로 자동 공급되지 않았다.

공통 측정의 기존 `measured_glyph_supplier` 결과를 표시 문자열의 scalar index와 준비용 패밀리명으로 LayerTextRun에 전달한다. 원본 text, style, positions는 기존 값으로 유지한다. 사전 준비 및 host 글꼴 공급 경로도 같은 패밀리를 수집한다. CanvasKit은 실제 cmap에서 선택된 글리프가 존재할 때 그 scalar를 해당 face로 재생하며 나머지 글자는 기존 원본 및 정상 폴백 경로에 맡긴다. 원본과 다른 위치에 있는 글자나 PUA 호환 변환에 동일 인덱스를 억지로 적용하지 않는다.

최종 코드를 새로 빌드해 Native/fresh WASM Print 및 실제 Studio 두 화면 경로를 재확인한다. 신규 회귀는 원본 Unicode·글자 폭·문서 준비 글꼴·해당 문자 paint 공급자의 일치를 검사한다. 오차 허용 값과 비교 PDF는 유지한다.

공통 공급자 전달을 보정한 뒤 Native와 Canvas2D의 이전 원형 위치를 유지하면서 실제 CanvasKit이 `KoPub돋움체 Light`의 여섯 원을 `HCR Batang`으로 그리는 진단을 확인했다. 이어 확대 판독에서 제목 첫 글자 U+1D372 때문에 남은 제목 전체가 `scriptTextRequiresShaping`으로 생략된 별도 소비 조건을 확인했다. Unicode의 U+1D360–U+1D378 숫자·새김표는 단독 수치 기호(`Other_Number`)이며 인접 한글에 복합 조합을 적용할 필요가 없다. Rust preflight와 TypeScript 명목 재생의 동일 범위를 열고 결합부호·변형 선택자·연결자 제한은 유지한다. 실제 Studio 명목 재생 보정 뒤 여섯 원 및 「행사개요」 제목 잉크가 모두 표시됐다.
