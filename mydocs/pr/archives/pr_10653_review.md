# PR #10653 리뷰 — 납입고지서 OLE 미리보기 복원

## 최종 판정

**승인.** 검증 코드 `7760c34c69`, 패스스루 검사 분류 보완 `b9b0e156b2`의 통합 후보에서 적용 범위의 시각·기능 검증과 공통 회귀를 완료했다. 통합 [PR #10658](pr_10658_review.md)의 정확한 코드 head `b0b0e7d7eb1296b9854f97fcfa83abc33bcfb5c0` CI 성공 34·생략 7·실패 0을 확인했다. trailing head의 필수 검사를 확인한 뒤 병합한다.

## 접수 정보

- [원 PR #10653](https://github.com/edwardkim/rhwp/pull/10653), planet6897, 원 head `7ed759d2f34ea34c1fff6c964a42e75fbf0b31b7`, 리뷰어 `jangster77`.
- 검토 기준 `11cf24faa93b3f8b7ef897f5e5157afb69c86f7d`. 공개 저장소의 원 PR과 비공개 원본에 대한 별도 문서 이슈 475를 연결한다.

## 변경 및 검토

완전한 BI_RGB `EMR_STRETCHDIBITS`에서 검정 SRCPAINT와 흰색 SRCAND가 목적 색을 보존하는 조건을 확인한다. 이전의 검정 사각형 가림과 단어 사이 전진 위치 차이를 개선한다. 복사형 래스터 연산, 색이 섞인 원본, 불완전 데이터는 원래 처리 경로가 적용된다.

## 초기 검증

| 대조군 | Native | fresh WASM |
| --- | ---: | ---: |
| 공개 납입고지서 1쪽 | 99.02% | 99.05% |
| 실제 양양군 원본 1쪽 | 100.00% | 100.00% |

원 PR 공개 문서 99.02% / 98.97%와 비교해 초기 후보의 공개 출력은 이를 유지하거나 개선했다. 실제 원본은 MCP 한컴 2020 Hancom PDF로 인쇄해 동일 글꼴 조건에서 판정했다. 이 원본과 식별 가능한 그 화면은 로컬 검증 자료로 관리한다. [공개 대조군 비교](../assets/issues-oldest-batch19-20261222/10653/initial-claim-comparison.json).

Studio 실제 브라우저에서 자동과 Canvas2D의 첫 화면을 확인했다. 확대 125%와 복귀 후 비교에서 같은 크기로 돌아온 화면의 내용 픽셀은 일치했다. `auto`는 `formatConverted;unsupportedEncodedImage;effect=grayScale`의 호환 오버레이 필요성을 검출해 Canvas2D를 선택했다. 강제 CanvasKit은 이 대조군의 직접 raw SVG 재생을 지원하지 않아 별도 진단에서 내용이 표시되지 않는 기존 제약을 확인했다. 원 PR이 다룬 자동 선택의 첫 화면은 정상이다.

## 최종 후보의 시각 재검증

코드 `7760c34c69`의 Native 99.02%, fresh WASM 99.05%로 초기 후보의 공개 1쪽과 같다. 비공개 실제 원본은 두 경로 모두 소수 둘째 자리 표시값 100.00%를 재확인했다. 공개 출력은 원 PR의 99.02% / 98.97%를 유지 또는 개선했다. [공개 페이지별 대조](../assets/issues-oldest-batch19-20261222/10653/final-page-comparison.tsv) · [공개 출력 해시](../assets/issues-oldest-batch19-20261222/10653/final-comparison-receipt.json).

조판 원칙 검토는 EMF 비트맵 연산의 명시적 ROP와 저장된 문자 위치에 근거하는 변경으로 확인했으며, 일반 문서의 다른 글꼴을 강제하지 않는다.

## 통합 순서 및 공통 검증

체리픽 SHA `f4f2a94419`, `2e3fcf37ba`, `44abb14bfd`, `a55d4d6822`, `3deca9b870`, `ca7047dc0c`. 원 기여 코드의 별도 메인터너 보정은 없었다. 공통 보호 문서 24종×2,632쪽씩 Native·fresh WASM에서 정본 하락 0쪽, 최저 98.81%·98.82%였다. [쪽별 대조](../assets/issues-oldest-batch19-20261222/protected-pages.tsv) · [전체 회귀 및 분류 재검증](../assets/issues-oldest-batch19-20261222/full-nextest-receipt.json).

## Merge 후 contributor PR comment 계획

최종 병합 SHA의 공개 review 이미지·CI와 원본 검증 요약을 원 PR 댓글로 게시한다.

공개 납입고지서 1쪽의 Native·WASM review와 overlay를 고정 SHA로 게시하고 실제 원본은 문서 식별 정보 없이 100.00% 판정 요약만 제공한다.
