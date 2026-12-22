# #10672 전각 공백 소유 경계 조사

기준 `cb4337d763f659aed1d6640db4c4916eab525c8d`에서 `samples/issue7957/resource-limit.pdf` 43쪽을 공개 WASM `HwpDocument.importPdf`로 선택 가져오기하고 HWPX로 저장했다. 쪽 수는 1이지만 `semanticTables=0`, `deferredTables=1`, `mixed Type3 paint requires per-character positional owner`가 기록되고, 전각 공백과 행정종합관찰관 글자가 서로 다른 위치 기반 편집 문단으로 나뉜다. 기존 #8120의 공개 WASM 검사가 실패한다.

#10154의 `7b85079aceffce68ed6cbbfa52cf9074071a212b` 및 후속 `d9a2c2fea9`는 실제 잉크가 없는 Type3 문자에서 host fallback 글자를 추가로 그리지 않도록 위치 기반 소유 경계를 유지한다. 현재 `has_type3_empty_character`는 사용된 빈 Type3 문자를 검사하지만, 별도 잉크가 없는 일반 공백도 같은 조건으로 처리한다.

같은 PDF의 실제 글꼴 자원과 text-show span을 `pdf_oxide::PdfDocument::extract_ordered_painted_spans_with_fonts(42)`로 조회했다. Type3 프로그램은 일부 문자만 빈 그림(`type3_metrics_only=false`)이며 빈 문자 집합은 U+0020, U+2027, U+3000이다. 43쪽에서 실제 사용된 빈 문자는 U+3000 182회뿐이다. U+2027처럼 잉크가 있을 수 있는 빈 문자는 이 쪽에서 사용되지 않는다.

현재 구조 복원은 공백의 원본 advance를 별도로 복원하며, 공백은 잉크 외곽선을 갖지 않는다는 기존 계약을 사용한다. 빈 Type3 문자의 위치 기반 보호가 필요한 조건을 공백이 아닌 실제 빈 글자에 한정하는 방안을 검증한다. #10154의 B/C 빈 글자와 원본 A 잉크 보호, 전각 공백의 실제 한 em 및 HWP/HWPX 왕복, 원본 43쪽의 Native/fresh WASM 비교가 확인되어야 한다.
