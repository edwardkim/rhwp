# PR #10382 검토

[원 PR](https://github.com/edwardkim/rhwp/pull/10382)의 head `d38089072c06b54ec0dce0ab919a2ebde0281691`를 고정했습니다.
통합 순서는 2번째입니다.

## 제출 변경과 검증 범위

네이티브 바인딩의 PDF 가져오기는 기본 제공되며 기본 기능을 끈 빌드에도 비PDF 기능이 남는다.

- 확인 대상은 기본·기능 제외 라이브러리의 PDF 진입점과 세션, 공통 인쇄 대조군입니다.
- 누적 체리픽 충돌은 0건입니다.

## 적용 커밋

- `44112ffac3d0` → `880440d5c0ba`
- `e9f9cc03ced8` → `b9a9000458b6`
- `873fcf81aa38` → `ae068f5b70ad`
- `d38089072c06` → `d2bd5139e7c9`

## 확인한 통합판 산출물

기준 `devel`은 `5f84083f1ebb7e243411576c63543c8a8c3460e6`이고 검증한 통합판은 `a7c5e280b5ee2b39eddd06d05e5f277b3446a270`입니다.

## 판정

**승인**

Mac에서 기본 기능으로 빌드한 Native FFI가 기준 PDF를 문서로 열었습니다. Linux의 같은 제품 소스에서 PDF 기능을 뺀 라이브러리는 같은 PDF에 PDF_IMPORT_DISABLED를 반환했고 세션 핸들을 만들지 않았습니다.

[공개 공통 인쇄 대조군의 제출 TSV 대조](../assets/integration_20261217_unassigned/shared-original-tsv-identity.json) · [4종 15쪽 통합판 증적](pr_10375_review.md#페이지별-증적)

[기본 및 가져오기 기능 제외 FFI 검사](../assets/integration_20261217_unassigned/native-pdf-import.json)

[공통 검증 기록](../assets/integration_20261217_unassigned/README.md)

## Merge 후 contributor PR comment 계획

- 원 head `d38089072c06b54ec0dce0ab919a2ebde0281691`의 판정과 실제 확인 범위를 남깁니다.
- 병합한 [통합 PR #10440](https://github.com/edwardkim/rhwp/pull/10440)와 [제출 head CI](https://github.com/edwardkim/rhwp/actions/runs/49896522631)를 연결합니다.
- 위 대조에 사용한 같은 입력·쪽·출력의 비교와 오버레이를 병합 커밋의 고정 URL로 표시합니다.
- 지정 리뷰어의 Comment 리뷰가 남고 리뷰 요청이 해소됐는지 확인한 뒤 원 PR을 종료합니다.
