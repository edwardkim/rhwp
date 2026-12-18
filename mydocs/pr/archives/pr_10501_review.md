# PR #10501 리뷰 — fix: 머리말 문단 기준 음수 오프셋 표·글상자를 저장 원점과 앵커 줄에 둔다 (#10486)

## 최종 판정

**메인터너 보정 후 수용 가능 — #10486 해결 범위의 로컬 검증 완료.**

## 접수 정보

- 원 PR [#10501](https://github.com/edwardkim/rhwp/pull/10501), @planet6897, devel, reviewer jangster77.
- 원 head `eed992a4945c27d76c3b514f63aee8ff7bfc4e2f`, 통합 기준 `0aff2078838df9bcac115b68f3d9997b5fe1884f`, 렌더러 빌드 `c5747177cc4cead3b305d25d86a717aa27966d77` (전쪽 비교별 빌드 SHA는 증적에 기록).
- 관련 이슈 #10486. 체리픽 `980d55a401`, `3aecfb66fc`, `0081394853`. 원 PR 요청에 전체 173쪽 원본이 추가된 최신 head를 검토했다.

## 변경 범위 및 메인터너 보정

머리말의 문단 기준 음수 세로 오프셋 표와 글상자가 저장한 문단 원점·앵커 줄을 소비하도록 복원한다. 원 PR의 줄 거리 합산이 독립 쪽·종이 기준과 아래 정렬까지 전파될 수 있어 문단 기준 위 정렬로 범위를 한정하고 checked_add를 적용했다. 두 독립 기준 도형 검사를 추가했으며 머리말의 확장 bbox가 아닌 저장 원점을 검사한다. [보정 원인과 회귀](../assets/integration-20261218-10501-10510-10512/header-anchor-scope-repair.md).

## 원 주장 대조

원 제출 PDF 기준의 최초 전쪽 비교 및 새 Print 기준의 최종 검증을 분리해 기록했다. 아래 표는 이전 제출 기준을 유지한 대조다.

| 대상 | 경로 | devel 최저 | 원 PR 최저 | 통합 최저 |
| --- | --- | ---: | ---: | ---: |
| 택시 발췌본 3쪽 | Native | 84.66 | 99.03 | 100.00 |
| 택시 발췌본 3쪽 | WASM | 84.67 | 99.02 | 100.00 |
| exam_science 4쪽 | Native | 99.40 | 98.89 | 99.40 |
| exam_science 4쪽 | WASM | 99.40 | 98.95 | 99.40 |
| 택시 전체 173쪽 | Native | 37.00 | 68.59 | 90.96 |
| 택시 전체 173쪽 | WASM | 36.82 | 69.57 | 91.15 |

기존 제출 PDF 기준 비교에서 두 경로 각각 150쪽 100.00%, 기존 devel 및 원 PR 대비 하락 0쪽이었다. 이후 가는각진제목체 원본이 Mac과 MCP 인쇄 환경에 설치되어 발췌본 2쪽과 전체 77쪽의 PDF 픽셀이 달라졌다. 새 PDF를 공식 기준으로 반영한 최종 Native·WASM 전체 각 147쪽 100.00%, 최저 90.96%·91.15%다. 가는각진제목체의 프로그램이 인쇄본에 실제 임베딩됐으며, Native 장 번호는 PDF Type3가 사용하는 ENGMJ.otf 직립 글꼴 및 합성 기울임 조건을 동일하게 공급했다. [새 공식 PDF 비교](../assets/integration-20261218-10501-10510-10512/reference-reprint-validation.json) · [MCP 영수증](../assets/integration-20261218-10501-10510-10512/font-reprint-mcp-receipts.json). 73·74쪽은 원 글꼴 가는둥근제목체가 없고 PDF는 Haansoft Batang을 사용한다. 실제 저장 문서의 대체 관계와 전쪽 출력 영향(전역 전진 치환 시 기존 정상 쪽이 하락)을 확인했다. 원본 글꼴 차이로 두 쪽의 수치가 남는다. 다른 모든 쪽은 98% 이상이다. 원 제출 PDF와 같은 한컴 2020 Hancom PDF Print 제품의 새 공식 인쇄본을 저장소에 보관했다. 이전 비교 기준과 새 비교 기준의 SHA-256을 각각 기록했다. [출력 영수증](../assets/integration-20261218-10501-10510-10512/taxi-full-print-diagnostic-receipt.json) · [글꼴 근거](../assets/integration-20261218-10501-10510-10512/claim-font-supply.json) · [전쪽 대조](../assets/integration-20261218-10501-10510-10512/claim-comparison.json).

- 택시 발췌 3쪽 Native [raw](../assets/integration-20261218-10501-10510-10512/claims/taxi/native/raw-003.png) · [PDF](../assets/integration-20261218-10501-10510-10512/claims/taxi/native/pdf-003.png) · [review](../assets/integration-20261218-10501-10510-10512/claims/taxi/native/review-003.png) · [overlay](../assets/integration-20261218-10501-10510-10512/claims/taxi/native/overlay-003.png), WASM [review](../assets/integration-20261218-10501-10510-10512/claims/taxi/wasm/review-003.png) · [overlay](../assets/integration-20261218-10501-10510-10512/claims/taxi/wasm/overlay-003.png).
- 시험지 2쪽 Native [review](../assets/integration-20261218-10501-10510-10512/claims/exam-science/native/review-002.png) · [overlay](../assets/integration-20261218-10501-10510-10512/claims/exam-science/native/overlay-002.png), WASM [review](../assets/integration-20261218-10501-10510-10512/claims/exam-science/wasm/review-002.png) · [overlay](../assets/integration-20261218-10501-10510-10512/claims/exam-science/wasm/overlay-002.png).
- 전체 173쪽 [Native TSV](../assets/integration-20261218-10501-10510-10512/claims/taxi-full/native/silhouette.tsv) · [WASM TSV](../assets/integration-20261218-10501-10510-10512/claims/taxi-full/wasm/silhouette.tsv), 73쪽 [Native review](../assets/integration-20261218-10501-10510-10512/claims/taxi-full/native/review-073.png) · [overlay](../assets/integration-20261218-10501-10510-10512/claims/taxi-full/native/overlay-073.png), 74쪽 [Native review](../assets/integration-20261218-10501-10510-10512/claims/taxi-full/native/review-074.png) · [overlay](../assets/integration-20261218-10501-10510-10512/claims/taxi-full/native/overlay-074.png).

## 공통 검사

최종 코드 검증 SHA `c5747177cc4cead3b305d25d86a717aa27966d77`. 최소 글꼴 격리 Mac의 전체 nextest 15,524 PASS, 0 FAIL, 43 skip. Native Skia 4,257 PASS, 0 FAIL. fmt·일반/WASM Clippy·workspace build/Clippy 및 생성 suite·unit tier 검사 통과. 최종 Native/fresh WASM 빌드와 이전 공식 릴리스 재열기, 실제 Studio 백엔드·편집 API 검사 완료. 새 인쇄본 반영 후 쪽수 검증 17건 통과. 보호문서 24종 × 2,632쪽의 Native·fresh WASM 총 5,264쪽 공식 두 자리 표시값 하락 0쪽·상승 0쪽으로 기록했다. 마지막 칸 나누기 변경은 편집 호출에만 적용하며 최종 바이너리의 대표 46쪽 PNG·TSV가 전쪽 동일했다. [공통 검증](../assets/integration-20261218-10501-10510-10512/validation.json) · [보호 전쪽](../assets/integration-20261218-10501-10510-10512/protected-validation.json) · [최종 바이너리 보호 재대조](../assets/integration-20261218-10501-10510-10512/protected-final-reuse.json). [통합 #10521 코드 head CI](https://github.com/edwardkim/rhwp/actions/runs/50338798955)와 [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/50344404321)를 포함한 34개 상태 성공, 6개 생략, 실패 0개. 정확한 원격 검증 SHA는 [코드 CI 증적](../assets/integration-20261218-10501-10510-10512/ci-code-head.json)에 고정했다. 문서 trailing head의 검사와 병합 확인을 이어간다.

## 병합 후 처리

통합 PR의 최종 병합 SHA에 고정된 개별 검토 및 실제 증적 링크를 원 PR 정식 리뷰로 게시한다. 연결된 해결 이슈와 원 PR의 리뷰 요청·종료 상태를 확인한다.
