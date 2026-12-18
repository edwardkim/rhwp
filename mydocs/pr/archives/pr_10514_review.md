# PR #10514 리뷰 — 30바이트 OLE 레코드 읽기

## 최종 판정

**메인터너 보정 후 수용 가능 — #10424 해결 범위의 로컬 검증 완료.**

## 접수 정보

- 원 PR [#10514](https://github.com/edwardkim/rhwp/pull/10514), @anthem82, 원 head `7f4669ce11c3246ebc33581910ab89110e397cb4`, 통합 체리픽 `e1be8d08de`, 관련 이슈 #10424.

## 원 주장 및 메인터너 보정

30바이트 HWP OLE 레코드의 앞 26바이트에 있는 BinData ID·테두리를 올바르게 읽고 뒤 4바이트를 무편집 저장에서 보존한다. 원 PR은 파서만 수정했고 실제 OLE 바깥 선 렌더링은 26바이트 레코드로 제한돼 있었다. 한컴 2020의 독립 저장 HWPX에서 `ole1`, `#FF0000`, 283HU, `SOLID`를 확인했다. 한컴 2020 Hancom PDF Print의 1쪽에서 바깥 빨간 테두리를 실측해 기존 미리보기 외곽선 경로를 30바이트 레코드에도 적용했다. [원인 및 보정](../assets/integration-20261218-10501-10510-10512/ole-30byte-renderer-cause.md) · [MCP 독립 PDF/HWPX 기록](../assets/integration-20261218-10501-10510-10512/ole-30byte-mcp-receipts.json).

## 실제 시각 비교 및 저장

동일 PDF, 96dpi Visual Sweep Native 1쪽은 92.87%에서 100.00%로 개선했다. 기존 HWP 저장의 30바이트 원본 보존, HWPX BinData·테두리, 재열기, 기존 OLE 편집 후 저장 검사를 실행한다. 한컴 2020 독립 결과는 실제 인쇄본과 저장 필드 비교에 각각 사용했다.

fresh WASM 1쪽 100.00%. Native·WASM에서 HWP/HWPX 재열기·재저장 결과를 확인했다. 공식 v0.9.2 릴리스로 저장한 문서도 새 버전에서 열어 OLE 색상, 283 HU SOLID 선 및 BinData를 모두 보존했다. 15개 반복 저장 산출물은 직전 후보와 바이트 단위 일치. [이전 릴리스 재열기](../assets/integration-20261218-10501-10510-10512/previous-release-reopen-validation.json) · [반복 저장](../assets/integration-20261218-10501-10510-10512/final-repeated-save-identity.json).

- Native [raw](../assets/integration-20261218-10501-10510-10512/claims/ole/native/raw-001.png) · [PDF](../assets/integration-20261218-10501-10510-10512/claims/ole/native/pdf-001.png) · [review](../assets/integration-20261218-10501-10510-10512/claims/ole/native/review-001.png) · [overlay](../assets/integration-20261218-10501-10510-10512/claims/ole/native/overlay-001.png)
- WASM [raw](../assets/integration-20261218-10501-10510-10512/claims/ole/wasm/raw-001.png) · [PDF](../assets/integration-20261218-10501-10510-10512/claims/ole/wasm/pdf-001.png) · [review](../assets/integration-20261218-10501-10510-10512/claims/ole/wasm/review-001.png) · [overlay](../assets/integration-20261218-10501-10510-10512/claims/ole/wasm/overlay-001.png)

## 공통 검사

최종 코드 검증 SHA `c5747177cc4cead3b305d25d86a717aa27966d77`. 최소 글꼴 격리 Mac의 전체 nextest 15,524 PASS, 0 FAIL, 43 skip. Native Skia 4,257 PASS, 0 FAIL. fmt·일반/WASM Clippy·workspace build/Clippy 및 생성 suite·unit tier 검사 통과. 최종 Native/fresh WASM 빌드와 이전 공식 릴리스 재열기, 실제 Studio 백엔드·편집 API 검사 완료. 새 인쇄본 반영 후 쪽수 검증 17건 통과. 보호문서 24종 × 2,632쪽의 Native·fresh WASM 총 5,264쪽 공식 두 자리 표시값 하락 0쪽·상승 0쪽으로 기록했다. 마지막 칸 나누기 변경은 편집 호출에만 적용하며 최종 바이너리의 대표 46쪽 PNG·TSV가 전쪽 동일했다. [공통 검증](../assets/integration-20261218-10501-10510-10512/validation.json) · [보호 전쪽](../assets/integration-20261218-10501-10510-10512/protected-validation.json) · [최종 바이너리 보호 재대조](../assets/integration-20261218-10501-10510-10512/protected-final-reuse.json). [통합 #10521 코드 head CI](https://github.com/edwardkim/rhwp/actions/runs/50338798955)와 [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/50344404321)를 포함한 34개 상태 성공, 6개 생략, 실패 0개. 정확한 원격 검증 SHA는 [코드 CI 증적](../assets/integration-20261218-10501-10510-10512/ci-code-head.json)에 고정했다. 문서 trailing head의 검사와 병합 확인을 이어간다.

## 병합 후 처리

통합 PR의 최종 병합 SHA에 고정된 개별 검토 및 실제 증적 링크를 원 PR 정식 리뷰로 게시한다. 연결된 해결 이슈와 원 PR의 리뷰 요청·종료 상태를 확인한다.
