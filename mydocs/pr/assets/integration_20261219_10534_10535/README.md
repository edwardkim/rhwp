# #10534·#10535 통합 검토 증적

검토 기준은 upstream/devel의 `b30feff5b3c7ffaef22ae8ac99fffd17171d5a76`이다. #10518은 #10538에 반영되는 범위이므로 작업지시에 따라 통합에서 제외했다.

| 원 PR | 판정 | 주장 검증 |
| --- | --- | --- |
| [#10534](https://github.com/edwardkim/rhwp/pull/10534) | 승인 | 실제 Studio 붙여넣기, HWP/HWPX 반복 재열기 12개 XML 검사, 8종 제어문자 보존 |
| [#10535](https://github.com/edwardkim/rhwp/pull/10535) | 메인터너 보정 후 수용 가능 | 자영업 보고서 69·113·114쪽 Native/WASM 100.00%, 원 PR 동일 조건 1,422쪽 하락 0쪽 |

- [개별 #10534 검토](../../archives/pr_10534_review.md) · [#10535 검토](../../archives/pr_10535_review.md).
- [체리픽 및 실행 산출물 신원](cherry-pick-map.json) · [MCP Print 영수증](mcp-print-receipts.json).
- [#10534 실제 저장본 및 반복 재열기 검사](pr10534/) · [같은 입력의 Native/WASM 비교](pr10534/same-input-visual-comparison.json) · [원래부터 존재하는 차이](pr10534/existing-behavior.json).
- [#10535 중점 공급 원인](pr10535/middle-dot-cause.md) · [이어받기 일반 칸 정렬 원인](pr10535/continued-row-center-cause.md) · [Studio 실제 화면과 CanvasKit 준비 결과](pr10535/studio-screen-validation.json).
- 원 PR 원 head의 동일 입력·PDF·글꼴 공급·현행 Visual Sweep 재측정 [Native](pr10535/original-head-comparison-native.json) · [fresh WASM](pr10535/original-head-comparison-wasm.json). 기존 제출 TSV에서 수치가 낮은 곳도 같은 조건의 원 head에는 하락이 없었다. sample1 Native 준비 경로에는 로드 불가능한 0바이트 임시 파일 1개가 함께 열거됐으나 유효 글꼴 공급은 같고 출력 비교 결과도 동일했다.
- [보호문서 전쪽 검증](protected-validation.json): 48조건 5,264쪽, 기존 TSV와 48개 모두 동일. [기여자 공통 검사](contributor-gate.json): 8조건 통과.
- [최종 로컬 검증](local-validation.json).

현재 HWPX 변환 범위에서 변경 없는 기존 인쇄 문제와 보조 원본의 기존 98% 미달, 실제 전체 원본을 확보하지 못한 청년고용 실태조사에 대해서는 개별 리뷰에 근거를 명시했다. 자영업 보고서의 원본 및 독립 PDF는 130쪽 전체의 양 backend 98% 이상 대응을 확인한 뒤 논리 쪽수 기준에 추가했다.

최신 devel에 #10538을 반영한 뒤 실제 표 크기 조절·붙여넣기 경계와 현재 조판 집중 회귀 25건, Native/WASM 대표 14쪽 PNG 동일성, Studio 3,000건을 다시 확인했다. [충돌 및 기능 보존 검증](rebase-10538.md). 최종의 후속 문서 변경만 있는 devel에도 검증 자료를 재사용한다.
