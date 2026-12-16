# PR #10433 검토

[원 PR](https://github.com/edwardkim/rhwp/pull/10433)의 head `6f56a1df7d747dfd74f68f636d54139c49a0d971`를 고정했습니다.
통합 순서는 29번째입니다.

## 제출 변경과 검증 범위

Direct PDF의 흑백·격자 그림과 PCX 배경, 허용된 SVG 벡터를 재생한다.

- 확인 대상은 그림 픽셀, Direct PDF 편람 383쪽, SVG·WMF·OLE 및 폴백 대조입니다.
- 누적 체리픽 충돌은 0건입니다.

## 적용 커밋

- `e02fc1a96d98` → `e70e15169752`
- `746f146f6175` → `8c65c6703174`
- `451c12a2c218` → `66526d4a8237`
- `5fbecfde9b87` → `c1972853f322`
- `e59c3e382972` → `4aa0cdd04396`
- `36347e6e44c1` → `744be015943f`
- `67301f184313` → `60df4d87a351`
- `6f56a1df7d74` → `ee5356c289bf`

## 확인한 통합판 산출물

기준 `devel`은 `5f84083f1ebb7e243411576c63543c8a8c3460e6`이고 검증한 통합판은 `a7c5e280b5ee2b39eddd06d05e5f277b3446a270`입니다.

## 판정

**승인**

흑백·격자 그림, PCX 배경, 선택형 SVG 벡터 및 폴백 조건을 실제 Native Skia와 공통 인쇄 입력에서 확인했습니다. 편람 Direct PDF에서 원 PR과 통합판의 383쪽 추출 본문이 같았고, 원 PR 단독과 해당 기준판의 PDF는 바이트까지 일치했습니다. 통합판에는 표 배치 PR의 인쇄용 그림 표본화 보정이 함께 들어갔습니다. 같은 독립 한컴 Print에 대한 Direct PDF 진단은 22쪽 상승과 9쪽 하락을 보였으며 하락폭의 최댓값은 0.15%p입니다. 144쪽의 입력 화면 캡처와 배경선 픽셀 차이를 아래에 남겼습니다. 공통 공개 문서와 공식 보호 문서의 Native·fresh WASM 기준으로는 하락이 없었습니다.

### 확인한 Rust 검사

- `tests/cases/issue_10350_vector_replay.rs`의 2건이 통과했다.

[편람 Direct PDF 전쪽 판정](../assets/integration_20261217_unassigned/10433/direct-handbook/comparison.json) · [원 PR TSV](../assets/integration_20261217_unassigned/10433/direct-handbook/original.tsv) · [후보 TSV](../assets/integration_20261217_unassigned/10433/direct-handbook/candidate.tsv)

[144쪽 원 PR·통합판·한컴 Print와 차이 영역](../assets/integration_20261217_unassigned/10433/direct-handbook/p144-source-candidate-print-delta.png)

[273쪽 원 PR·통합판·한컴 Print와 차이 영역](../assets/integration_20261217_unassigned/10433/direct-handbook/p273-source-candidate-print-delta.png)

[공개 공통 인쇄 대조군의 제출 TSV 대조](../assets/integration_20261217_unassigned/shared-original-tsv-identity.json) · [4종 15쪽 통합판 증적](pr_10375_review.md#페이지별-증적)

[공통 검증 기록](../assets/integration_20261217_unassigned/README.md)

## Merge 후 contributor PR comment 계획

- 원 head `6f56a1df7d747dfd74f68f636d54139c49a0d971`의 판정과 실제 확인 범위를 남깁니다.
- 병합한 [통합 PR #10440](https://github.com/edwardkim/rhwp/pull/10440)와 [제출 head CI](https://github.com/edwardkim/rhwp/actions/runs/49896522631)를 연결합니다.
- 위 대조에 사용한 같은 입력·쪽·출력의 비교와 오버레이를 병합 커밋의 고정 URL로 표시합니다.
- 지정 리뷰어의 Comment 리뷰가 남고 리뷰 요청이 해소됐는지 확인한 뒤 원 PR을 종료합니다.
