# PR #10512 리뷰 — fix(hwpx): HWP 를 HWPX 로 저장할 때 인쇄 설정(PrintInfo)을 옮긴다 (#10423)

## 최종 판정

**승인 — #10423의 독립 저장 구조와 반복 저장 보존 검증 완료.**

## 접수 정보

- 원 PR [#10512](https://github.com/edwardkim/rhwp/pull/10512), @anthem82, devel, reviewer jangster77.
- 원 head `2bbb57252fd1205e56df2b12d6c58f65ea6e4d45`, 통합 기준 `0aff2078838df9bcac115b68f3d9997b5fe1884f`, 렌더러 빌드 `c5747177cc4cead3b305d25d86a717aa27966d77` (전쪽 비교별 빌드 SHA는 증적에 기록).
- 관련 이슈 #10423. 체리픽 `1c95ffb438`.

## 변경 범위

HWP PrintInfo를 HWPX settings.xml에 보존한다. 인쇄 설정은 저장 포맷 경계이며 이번 PR 자체의 렌더 좌표 영향은 없다.

## 독립 검증, 반복 저장

원본 HWP를 한컴 2020 MCP로 실제 HWPX 저장한 독립 기준(`tests/fixtures/issue_10423/print_info-2020.hwpx`)과 비교했다. 기존 devel은 PrintCropMark 1항목만 보존했다. 후보는 PrintAutoFootNote, PrintAutoHeadNote, PrintMethod, OverlapSize, PrintCropMark, BinderHoleType, ZoomX, ZoomY 8항목 모두 일치한다. 한컴 2020 독립 기준과 원 PR의 한컴 2022 저장 XML도 값이 같다. 실제 RHWP CLI 저장 후 재열기·재저장을 두 차례 반복했으며 3개 후보 settings.xml SHA-256이 동일하다. [독립 저장과 전항목 비교](../assets/integration-20261218-10501-10510-10512/hwpx-print-info-save-comparison.json).

공식 이전 릴리스 v0.9.2로 저장한 문서도 새 Native와 WASM에서 편집·저장·재열기했다. PrintInfo 8항목을 보존했고 최종 후보와 직전 후보의 반복 저장 파일도 바이트 단위로 일치했다. [이전 릴리스 재열기](../assets/integration-20261218-10501-10510-10512/previous-release-reopen-validation.json) · [실제 반복 저장](../assets/integration-20261218-10501-10510-10512/final-repeated-save-identity.json).

## 공통 검사

최종 코드 검증 SHA `c5747177cc4cead3b305d25d86a717aa27966d77`. 최소 글꼴 격리 Mac의 전체 nextest 15,524 PASS, 0 FAIL, 43 skip. Native Skia 4,257 PASS, 0 FAIL. fmt·일반/WASM Clippy·workspace build/Clippy 및 생성 suite·unit tier 검사 통과. 최종 Native/fresh WASM 빌드와 이전 공식 릴리스 재열기, 실제 Studio 백엔드·편집 API 검사 완료. 새 인쇄본 반영 후 쪽수 검증 17건 통과. 보호문서 24종 × 2,632쪽의 Native·fresh WASM 총 5,264쪽 공식 두 자리 표시값 하락 0쪽·상승 0쪽으로 기록했다. 마지막 칸 나누기 변경은 편집 호출에만 적용하며 최종 바이너리의 대표 46쪽 PNG·TSV가 전쪽 동일했다. [공통 검증](../assets/integration-20261218-10501-10510-10512/validation.json) · [보호 전쪽](../assets/integration-20261218-10501-10510-10512/protected-validation.json) · [최종 바이너리 보호 재대조](../assets/integration-20261218-10501-10510-10512/protected-final-reuse.json). [통합 #10521 코드 head CI](https://github.com/edwardkim/rhwp/actions/runs/50338798955)와 [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/50344404321)를 포함한 34개 상태 성공, 6개 생략, 실패 0개. 정확한 원격 검증 SHA는 [코드 CI 증적](../assets/integration-20261218-10501-10510-10512/ci-code-head.json)에 고정했다. 문서 trailing head의 검사와 병합 확인을 이어간다.

## 병합 후 처리

통합 PR의 최종 병합 SHA에 고정된 개별 검토 및 실제 증적 링크를 원 PR 정식 리뷰로 게시한다. 연결된 해결 이슈와 원 PR의 리뷰 요청·종료 상태를 확인한다.
