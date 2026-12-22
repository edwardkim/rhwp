# #10672 전각 공백 소유 경계 조사

기준 `cb4337d763f659aed1d6640db4c4916eab525c8d`에서 `samples/issue7957/resource-limit.pdf` 43쪽을 공개 WASM `HwpDocument.importPdf`로 선택 가져오기하고 HWPX로 저장했다. 쪽 수는 1이지만 `semanticTables=0`, `deferredTables=1`, `mixed Type3 paint requires per-character positional owner`가 기록되고, 전각 공백과 행정종합관찰관 글자가 서로 다른 위치 기반 편집 문단으로 나뉜다. 기존 #8120의 공개 WASM 검사가 실패한다.

#10154의 `7b85079aceffce68ed6cbbfa52cf9074071a212b` 및 후속 `d9a2c2fea9`는 실제 잉크가 없는 Type3 문자에서 host fallback 글자를 추가로 그리지 않도록 위치 기반 소유 경계를 유지한다. 현재 `has_type3_empty_character`는 사용된 빈 Type3 문자를 검사하지만, 별도 잉크가 없는 일반 공백도 같은 조건으로 처리한다.

같은 PDF의 실제 글꼴 자원과 text-show span을 `pdf_oxide::PdfDocument::extract_ordered_painted_spans_with_fonts(42)`로 조회했다. Type3 프로그램은 일부 문자만 빈 그림(`type3_metrics_only=false`)이며 빈 문자 집합은 U+0020, U+2027, U+3000이다. 43쪽에서 실제 사용된 빈 문자는 U+3000 182회뿐이다. U+2027처럼 잉크가 있을 수 있는 빈 문자는 이 쪽에서 사용되지 않는다.

현재 구조 복원은 공백의 원본 advance를 별도로 복원하며, 공백은 잉크 외곽선을 갖지 않는다는 기존 계약을 사용한다. 빈 Type3 문자의 위치 기반 보호가 필요한 조건을 공백이 아닌 실제 빈 글자에 한정하는 방안을 검증한다. #10154의 B/C 빈 글자와 원본 A 잉크 보호, 전각 공백의 실제 한 em 및 HWP/HWPX 왕복, 원본 43쪽의 Native/fresh WASM 비교가 확인되어야 한다.

## 보정 및 실제 출력

`7bb587b0167a02bbc110e1d79813cad2de6e27e7`에서 사용된 빈 Type3 문자 중 `is_whitespace()`인 문자를 구조 복원 유보 조건에서 제외했다. 기존 문자별 원본 advance와 잉크 페인트 보호 경로를 유지한다. 특정 문서명·문자열이나 절대 좌표에 의존하지 않는다.

| 96 DPI, raw 실루엣 2px | 기준 Native | 보정 Native | 기준 fresh WASM | 보정 fresh WASM |
| --- | ---: | ---: | ---: | ---: |
| 원본 PDF 43쪽 | 99.77713% | 100.00000% | 99.77718% | 100.00000% |
| 독립 한컴 2020 Print 1쪽 | 99.29771% | 99.41853% | 99.29675% | 99.41849% |

원본은 `samples/issue7957/resource-limit.pdf` (SHA-256 `b5dd80e561c055c028b5297c7b5ad04c1c1de6de6b246282635b5915680e11e7`)의 43쪽이며 한컴 비교 자료는 [p43-selected-2020.pdf](../../../pr/assets/issue_7998/submission-20261021/p43-selected-2020.pdf) (SHA-256 `f6bcd7dba0255b66bbd059712d961eecff331250cadcf50d1c38a8f8aeaa8d73`, Creator Hwp 2020, Producer Hancom PDF)이다. 기준·후보는 동일한 1쪽에 대응한다. Native는 같은 Skia 출력기로 기준·후보의 가져오기 결과를 비교했으며, 후보 Native CLI `import-pdf`로 별도 가져오기한 HWPX의 `Contents/section0.xml`, `Contents/header.xml`이 후보 WASM 가져오기와 바이트 단위로 일치했다. 직접 Native 가져오기 및 한컴 Print 비교도 99.41853%로 일치한다.

증적 [쪽별 TSV](../../../pr/assets/issues-oldest-batch22-20261223/10672/comparison.tsv), [Native 기준](../../../pr/assets/issues-oldest-batch22-20261223/10672/base-native-hancom-overlay-001.png), [Native 후보](../../../pr/assets/issues-oldest-batch22-20261223/10672/candidate-native-hancom-overlay-001.png), [WASM 기준](../../../pr/assets/issues-oldest-batch22-20261223/10672/base-wasm-hancom-overlay-001.png), [WASM 후보](../../../pr/assets/issues-oldest-batch22-20261223/10672/candidate-wasm-hancom-overlay-001.png). 원본 비교에서는 양쪽 후보의 raw 미일치 픽셀이 0이며, 한컴 비교에서는 564이다. 표와 전각 공백이 포함된 셀의 실제 모습을 확인했다.

후보 가져오기 진단은 `semanticTables=1`, `deferredTables=0`이다. 기존 공개 브라우저 WASM PDF 검사에서 원본·HWP·HWPX의 공백/레이블 편집 소유자, 글자폭 비율과 저장 후 한 쪽 유지 조건을 포함한 271개 assertion과 17개 실제 Worker 경로가 모두 통과했다. 17개 경로에는 정상, 메모리 실패, trap 처리가 포함된다. 로컬 WASM은 `--no-opt` fresh build이며 SHA-256 `355df3e67e330f0310f1bb089c03994b47d8075fff7bf65244e4815f839f8e46`이다. Native Skia SHA-256은 `472863dda239b01b9e65e9386b1c398591871fec931d00d21606f8b34cb2835f`이다.

기존 HWP/HWPX 입력의 파싱, 조판, 렌더러, 글꼴 공급 로직은 변경되지 않았다. 이전 #10673 고정 기준에서 검증한 HWP/HWPX 보호 전쪽 5264개의 정본을 그대로 유지한다. 이번 변경의 직접 영향인 PDF 가져오기와 저장본에 대해 위의 독립 시각 비교를 실시한다.
