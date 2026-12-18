# PR #10510 리뷰 — 저장 줄의 인라인 표 간격 중복과 HWP5 9.x 한양신명조 기호 폭 수정

## 최종 판정

**승인 — 원 PR의 조판 보정과 동일 환경 전쪽 비교 충족.**

## 접수 정보

- 원 PR [#10510](https://github.com/edwardkim/rhwp/pull/10510), @planet6897, devel, reviewer jangster77.
- 원 head `5af5b7a59119423e77415686b29c8a6a31f87209`, 통합 기준 `0aff2078838df9bcac115b68f3d9997b5fe1884f`, 렌더러 빌드 `c5747177cc4cead3b305d25d86a717aa27966d77` (전쪽 비교별 빌드 SHA는 증적에 기록).
- 체리픽 `6d2cd7f117`, `b447c5f278`, `b5f4071a4a`.

## 변경 범위

한글 2024 저장 줄의 인라인 표 간격 중복과 HWP5 9.x 한양신명조 기호 전진을 수정한다. 5G 주파수 공급 보도자료 5쪽과 제출한 재대조 문서를 검사한다.

## 원 주장 대조

한컴 2024 Print PDF를 동일하게 사용한 96dpi raw 출력에서 전체 5쪽 Native와 fresh WASM 모두 최저 99.82%다. Native 1쪽 56.47% → 99.93%, 2쪽 97.70% → 99.82%. WASM 1쪽 56.63% → 99.94%, 2쪽 97.71% → 99.82%. Native 2쪽 원 제출값 99.84%와 0.02%p 차이는 원 head `5af5b7a59119423e77415686b29c8a6a31f87209`를 같은 Mac·동일 입력/PDF/글꼴로 직접 빌드·검사해 해소했다. 원 head 99.82%, 후보 99.82%이며 5쪽 전부 PNG 바이트와 TSV가 동일하다. [원 head 동일 환경 대조](../assets/integration-20261218-10501-10510-10512/original-10510-native-control.json). [전쪽 비교](../assets/integration-20261218-10501-10510-10512/claim-comparison.json).

- 1쪽 Native [raw](../assets/integration-20261218-10501-10510-10512/claims/spectrum/native/raw-001.png) · [PDF](../assets/integration-20261218-10501-10510-10512/claims/spectrum/native/pdf-001.png) · [review](../assets/integration-20261218-10501-10510-10512/claims/spectrum/native/review-001.png) · [overlay](../assets/integration-20261218-10501-10510-10512/claims/spectrum/native/overlay-001.png), WASM [review](../assets/integration-20261218-10501-10510-10512/claims/spectrum/wasm/review-001.png) · [overlay](../assets/integration-20261218-10501-10510-10512/claims/spectrum/wasm/overlay-001.png).
- 2쪽 Native [review](../assets/integration-20261218-10501-10510-10512/claims/spectrum/native/review-002.png) · [overlay](../assets/integration-20261218-10501-10510-10512/claims/spectrum/native/overlay-002.png), WASM [review](../assets/integration-20261218-10501-10510-10512/claims/spectrum/wasm/review-002.png) · [overlay](../assets/integration-20261218-10501-10510-10512/claims/spectrum/wasm/overlay-002.png).
- [Native 전쪽 TSV](../assets/integration-20261218-10501-10510-10512/claims/spectrum/native/silhouette.tsv) · [WASM 전쪽 TSV](../assets/integration-20261218-10501-10510-10512/claims/spectrum/wasm/silhouette.tsv).

## 공통 검사

최종 코드 검증 SHA `c5747177cc4cead3b305d25d86a717aa27966d77`. 최소 글꼴 격리 Mac의 전체 nextest 15,524 PASS, 0 FAIL, 43 skip. Native Skia 4,257 PASS, 0 FAIL. fmt·일반/WASM Clippy·workspace build/Clippy 및 생성 suite·unit tier 검사 통과. 최종 Native/fresh WASM 빌드와 이전 공식 릴리스 재열기, 실제 Studio 백엔드·편집 API 검사 완료. 새 인쇄본 반영 후 쪽수 검증 17건 통과. 보호문서 24종 × 2,632쪽의 Native·fresh WASM 총 5,264쪽 공식 두 자리 표시값 하락 0쪽·상승 0쪽으로 기록했다. 마지막 칸 나누기 변경은 편집 호출에만 적용하며 최종 바이너리의 대표 46쪽 PNG·TSV가 전쪽 동일했다. [공통 검증](../assets/integration-20261218-10501-10510-10512/validation.json) · [보호 전쪽](../assets/integration-20261218-10501-10510-10512/protected-validation.json) · [최종 바이너리 보호 재대조](../assets/integration-20261218-10501-10510-10512/protected-final-reuse.json). [통합 #10521 코드 head CI](https://github.com/edwardkim/rhwp/actions/runs/50338798955)와 [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/50344404321)를 포함한 34개 상태 성공, 6개 생략, 실패 0개. 정확한 원격 검증 SHA는 [코드 CI 증적](../assets/integration-20261218-10501-10510-10512/ci-code-head.json)에 고정했다. 문서 trailing head의 검사와 병합 확인을 이어간다.

## 병합 후 처리

통합 PR의 최종 병합 SHA에 고정된 개별 검토 및 실제 증적 링크를 원 PR 정식 리뷰로 게시한다. 연결된 해결 이슈와 원 PR의 리뷰 요청·종료 상태를 확인한다.
