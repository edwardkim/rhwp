# PR #10554 검토 — CFB v4 섹터와 root CLSID 읽기

## 최종 판정

**승인.** 최종 전체 회귀에서 CFB v4 일반·미니 스트림과 root CLSID 검사 2건이 실제 통과했다. 해당 원 PR을 위한 별도 메인터너 보정은 필요하지 않았다. 통합 전체 회귀 15,649건과 Native Skia 4,262건도 통과했다.

- [원 PR #10554](https://github.com/edwardkim/rhwp/pull/10554), 원 head `8bcebda837ed365766ae31569cdfcccdb433a31d`.
- 통합 기준 devel `98bac0608836f49db8719ac246f0b80b17f98f6c`, 체리픽 커밋 `effdda8632`.

## 원인과 검토

CFB v4에서는 헤더가 섹터 하나를 차지하므로 섹터 오프셋은 (SID + 1) × 섹터 크기다. 기존 512 + SID × 섹터 크기는 v3에서 맞지만 v4에서 읽기 위치를 앞당긴다. 느슨한 CFB 읽기와 root CLSID를 같은 원칙으로 계산하는 해당 PR을 반영했다. 기존 정상 v3 입력의 계산 결과는 동일하다.

## 검증

`tests/cases/cfb_v4_sector_offset.rs`는 cfb 크레이트가 작성한 독립 v4 컨테이너에서 일반 스트림, 미니 스트림, root CLSID를 검증한다. 이 PR 자체의 변경 범위는 읽기 경로이므로 별도 시각 비교·저장 roundtrip은 해당 변경의 직접 검증 범위가 아니다. 전체 통합 PR의 공통 보호 검증은 다른 렌더링 변경에 따라 수행한다.

## Merge 후 contributor PR comment 계획

원 PR의 수정 내용을 실제 v4 테스트 결과 및 최종 CI 링크와 함께 존댓말로 감사 인사를 남긴다. 통합 리뷰 문서와 merge SHA를 연결하고 원 PR 및 연결 이슈의 처리 상태를 확인한다.
