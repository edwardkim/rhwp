# PR #10521 리뷰 — 조판·인쇄 설정·OLE·중첩 표 및 칸 나누기 원 PR 7건 통합

## 최종 판정

**메인터너 보정 후 수용 가능 — 원 PR 7건의 해결 범위 로컬 검증 완료.**

## 통합 대상

| 원 PR | 개별 판정 | 리뷰 |
| --- | --- | --- |
| #10501 | 메인터너 보정 후 수용 가능 | [리뷰](pr_10501_review.md) |
| #10510 | 승인 | [리뷰](pr_10510_review.md) |
| #10512 | 승인 | [리뷰](pr_10512_review.md) |
| #10513 | 승인 | [리뷰](pr_10513_review.md) |
| #10514 | 메인터너 보정 후 수용 가능 | [리뷰](pr_10514_review.md) |
| #10516 | 메인터너 보정 후 수용 가능 | [리뷰](pr_10516_review.md) |
| #10517 | 메인터너 보정 후 수용 가능 | [리뷰](pr_10517_review.md) |

## 검증

- 통합 기준 `0aff2078838df9bcac115b68f3d9997b5fe1884f`, 로컬 코드 검증 `c5747177cc4cead3b305d25d86a717aa27966d77`, 제출 head `9ddd6deff933be302ddece32e925cc1502096b93`.
- 전체 회귀 15,524 PASS·0 FAIL·43 skip, Native Skia 4,257 PASS, fmt·Clippy·workspace build/Clippy·suite manifest/unit tier 통과. 새 Print PDF의 쪽수 증거를 반영한 뒤 17건 재검증 통과.
- 보호문서 24종 × 2,632쪽의 Native/fresh WASM 총 5,264쪽 하락 0쪽, 상승 0쪽. 마지막 편집 전용 변경 후 대표 46쪽 PNG·TSV 동일.
- 원 #10510 native 5쪽, #10516 native/wasm 100쪽 원 head 동일 환경 직접 대조, PNG 전부 동일. 한컴 PDF 새 글꼴 인쇄본의 관련 네 PDF 갱신 및 근거 유지.
- 택시 전체 각 173쪽 중 147쪽 100.00%, 누락 원 글꼴 관련 73·74쪽 미달을 기록. 교원능력평가 글꼴 및 WMF 차이와 기존 CanvasKit 3쪽 경고는 원 head·반영 전 후보에서도 재현됐으며 최종 후보의 실제 Studio 4쪽 PNG와 원 head PNG가 동일하다. 요청된 실제 WASM 바이트 신원도 독립 확인했다.
- 새 WASM 사용 경로에서 칸 나누기 편집 13개 구조·HWP/HWPX 재열기, 공식 v0.9.2 이전 릴리스 저장본 재사용 및 PrintInfo/OLE의 저장 반복 보존 검증 완료.

[공통 검증·개별 증적](../assets/integration-20261218-10501-10510-10512/README.md).

## 원격 CI 및 병합 전 확인

코드 head `9ddd6deff933be302ddece32e925cc1502096b93`에서 총 40개 상태 중 34개 성공·6개 생략, 실패 0개. [CI](https://github.com/edwardkim/rhwp/actions/runs/50338798955) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/50338798981) · [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/50338798886) · [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/50338798874) · [Proptest roundtrip](https://github.com/edwardkim/rhwp/actions/runs/50338798954) · [Print receipt index](https://github.com/edwardkim/rhwp/actions/runs/50338798750) · [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/50344404321). 문서 trailing head의 CI와 병합 여부를 별도로 확인한다. [코드 head CI 증적](../assets/integration-20261218-10501-10510-10512/ci-code-head.json).

## 후속 처리

관련 이슈 #10486, #10423, #10424, #10506, #10462와 원 PR 7건을 통합 병합 후 증적과 함께 처리한다. #10507·#10515 및 외부 #1094의 별도 범위를 유지한다.
