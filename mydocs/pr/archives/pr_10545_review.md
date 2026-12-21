# PR #10545 리뷰 — 오래된 이슈 10건 통합 개선

## 검토 대상과 판정

[통합 PR #10545](https://github.com/edwardkim/rhwp/pull/10545), 코드 head `ebcbc308addd0a19c1d61a9a1941322ead7ed43a`, devel base `25f767ea957fdde6e2382047da45d35b8a596ccb`.

**승인**. #8137·#8139·#8140·#8143·#8146·#8162·#8320·#8322·#8323·#8342에서 현재 결함을 재현하여 수정하고 개별 검증을 완료했다.

[개별 검토·원인·증적 색인](../assets/issues-oldest-batch07-20261220/README.md) · [분석 기록](../assets/issues-oldest-batch07-20261220/analysis.md) · [전체 로컬 검증](../assets/issues-oldest-batch07-20261220/local-validation.json).

## 조판·편집·성능 검증

독립 데스크톱 한컴 2024 Hancom PDF Print를 기준으로 Native/fresh WASM 각각 네 문서 전쪽 100.00%. 실제 Studio의 최소 표시값은 #8320 Canvas2D 99.55%, CanvasKit 98.75%, SVG 98.67%이며 나머지 세 문서는 모두 100.00%. 원본 ArialMT·나눔스퀘어·한컴바탕 프로그램의 동일 공급 조건 및 새 원본/PDF 해시를 기록했다.

[전쪽 시각 검증](../assets/issues-oldest-batch07-20261220/claim-results.json) · [실제 Studio 화면](../assets/issues-oldest-batch07-20261220/actual-backends/comparison.json) · [실제 SVG](../assets/issues-oldest-batch07-20261220/actual-backends/svg-comparison.json). 독립 SVG 진단 exporter의 글꼴 준비 제한은 분석에 기록했다.

실제 Chrome F5 셀 블록 복사, 보호 칸, 언어별 글꼴 슬롯 및 IME 조합에서 HWP/HWPX 각각 두 차례 저장·재열기를 확인했다. 실제 CLI HWPX 쪽 발췌는 1구역·1쪽과 BinData 4→2를 보존했다. #8162 동일 메트릭 요청의 wall 중앙값 115.49→73.05ms, CPU 중앙값 108.39→64.08ms를 확인했다.

## 최종 로컬 검증

- macOS 최소 글꼴 집중 28건, 전체 회귀 15,612건 전부 통과, 실패 0건, 43 skipped. 최초 전체 회귀에서 세션 상태 분류 누락 1건을 발견하고 실제 복사 함수의 원본 불변 조건을 확인해 수정한 뒤 재검증했다.
- Native Skia 라이브러리·CI 지정 통합 모듈 21개 합계 4,257건 통과. Rust fmt·Native/WASM Clippy·workspace build·all-targets Clippy·suite manifest 통과.
- 새 샘플 네 개를 보안·코퍼스·쪽수 검사에 전달하여 집중 23건 통과. 독립 인쇄 쪽수 원장 일치.
- Studio TypeScript 및 전체 Node 3,000건 통과, 2 skipped. 실제 브라우저와 반복 저장 통과. fresh WASM은 macOS locked wrapper `--no-opt` 산출물이다.
- [정본 보호 48조건 5,264쪽](../assets/issues-oldest-batch07-20261220/protected-validation.json) 하락·상승·누락 0쪽. [기여자 공통 보호 8조건](../assets/issues-oldest-batch07-20261220/contributor-gate.json) 통과.

## GitHub CI

코드 head의 40개 검사 상태에서 성공 34개, 생략 6개, 실패 0개를 확인했다. [CI](https://github.com/edwardkim/rhwp/actions/runs/50536991473) · [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/50536989366) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/50536989417) · [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/50536989431) · [Proptest](https://github.com/edwardkim/rhwp/actions/runs/50536989577) · [Print receipt](https://github.com/edwardkim/rhwp/actions/runs/50536989576) · [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/50540014536). 초기 controller startup_failure 뒤 같은 코드 head에서 최종 정책이 성공으로 게시됐다. [CI 실행 기록](../assets/issues-oldest-batch07-20261220/code-ci.json).

## 후속 처리

위 10건의 병합 뒤 개별 검증 댓글·종료를 확인한다. #7898·#8119는 이미 해결 확인 및 종료했다. #7991·#8086·#8087·#8117·#8158·#8199·#8200·#8313·#8314·#8324·#8325는 기준판에서 신고 증상 해소가 확인되어 이번 개선 10건과 별도로 증적 댓글과 종료를 처리한다. #8200은 신고된 1쪽 그림 원점에 한해 판정하고 F05 2쪽의 기존 차이를 기록했다. 재현 근거가 불확실하거나 실제 한컴 결과와 신고 기대값이 다른 항목의 변경은 보류했다.

남은 조건은 review-only trailing head의 CI 성공, 병합 및 증적 게시·종료 확인, 최신 devel 동기화와 작업 전용 산출물 정리다.
