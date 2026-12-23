# 27차 통합 검토 증적 (2026-12-24)

기준 `upstream/devel`은 `d480ff322e371b579ef9feec6a57df2887f316d5`이며 제품·회귀 테스트 소스 후보는 `5cdb896fdd85544c712d00372b253df9647da08c`이다. 원 PR 7건의 정확한 최종 head 및 체리픽을 개별 검토 문서에 기록한다.

## 표 병합 실제 편집·저장·재열기 검증

`generate-merge-cases.mjs`와 `generate-merge-cases.rs`가 실제 공개 WASM 및 Native 명령 API로 문서를 만든다. 4가지 조건마다 HWP와 HWPX로 저장해서 재열기한 결과의 문단 수, 글자 길이, 각 변 선 종류 및 배경을 확인한다. [기준 편집 결과](base-edit-results.json)와 [후보 편집 결과](candidate-edit-results.json)를 연결한다. 후보 Native와 fresh WASM의 저장 바이트가 8/8 문서에서 일치한다. 모든 입력은 `samples/issue10722` 및 `samples/issue10723`에 두고 대응 인쇄본은 `pdf/issue10722` 및 `pdf/issue10723`에 저장했다.

한컴 2024 데스크톱 13.0.0.4225의 Hancom PDF Print(one-up)로 각 문서의 전체 1쪽을 MCP 출력했다. [인쇄 영수증](print-receipt.json) 및 [입력·PDF 해시와 출처](input-identity.json). 원 PR의 2022 환경에서 확인한 병합 규칙은 동작 의미 확인에 사용했고, 공식 시각 비교는 2024 인쇄본을 사용했다.

| 검증 | Native 기준 → 후보 | WASM 기준 → 후보 |
| --- | ---: | ---: |
| 빈 첫 칸 HWP | 38.83% → 100.00% | 38.75% → 100.00% |
| 빈 첫 칸 HWPX | 38.83% → 100.00% | 38.85% → 100.00% |
| 모서리 선·첫/마지막 무테두리 총 6쪽 | 100.00% → 100.00% | 100.00% → 100.00% |

[전쪽 비교표](visual-comparison.tsv). 각 하위 디렉토리에는 두 경로의 기준·후보 전쪽 TSV, raw/엄격 색상 지표·PNG 해시, overlay 및 review PNG가 들어 있다. 96 DPI, 호환 모드 2024, raw 실루엣 2px 기준이다. 후보 16/16쪽 모두 raw 미대응 0픽셀이다. 얇은 선의 안티앨리어싱 및 공유 경계선의 일부 색 표현 차이는 확대 비교에서도 보인다. 문단/테두리 자체의 의미는 실제 재열기 속성 검사로 별도 확인했다.

기준 편집에는 선행 #10733 CI의 표준 최적화 WASM(실행 51415409150)을 사용했다. 그 코드 head와 기준 devel의 제품 소스가 동일함을 확인했다. Native 기준 출력은 기준 편집에서 저장한 파일을 후보 Native 렌더러로 재열어 산출했다. 이번 Rust 변경은 편집 명령만 변경하고 동일 입력의 읽기·렌더 트리는 변경하지 않는 범위다. 후보는 macOS의 Native Skia와 새로 컴파일한 host release no-opt WASM으로 검사했다.

## 브라우저와 보호 범위

[브라우저 검증 결과](browser/)에는 실제 fresh WASM을 공급한 Chrome headless E2E의 실행 기록과 HTML 보고서를 보존했다. `/@fs/`로 제공된 패키지의 실제 WASM SHA-256과 새 빌드 파일의 SHA-256이 일치했다.

정본 보호 문서의 읽기·조판·렌더러·폰트 공급 코드는 변경하지 않았다. 변경된 Rust 호출 경로는 `Table::merge_cells`와 이를 호출하는 편집 명령으로 한정된다. 저장된 원본을 여는 정본 보호 문서는 직전 통합 #10733의 [5,264쪽 검증 기록](../issues-oldest-batch26-20261224/protected-validation.json)을 활용하고, 새 표 편집 결과 8개 문서의 두 경로 전쪽 검증을 수행했다. 제품 코드와 정본 공급 조건은 해당 범위에서 유지된다.

외부 HTML 붙여넣기는 추가로 [HWP/HWPX 각 2회 저장·재열기](browser/paste-save-repeat.txt)에서 본문 색상 및 어두운/밝은 셀의 문자를 실제 비교했다. 4가지 문자·색 조합 모두 동일하게 유지됐다.

## 최종 로컬 검증

nextest 15,941/15,941 통과(43 skip), Native/WASM Clippy와 workspace build·all-targets Clippy, suite·tier, fmt 검사 통과. [검증 결과 및 소스·빌드 식별자](local-validation.json).
