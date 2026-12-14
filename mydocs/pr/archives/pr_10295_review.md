# PR #10295 리뷰 — feat(edit): 표 안의 표 칸 줄 정보·줄 캐럿·스타일 경로 API (#9748)

## 접수와 적용

- [원 PR](https://github.com/edwardkim/rhwp/pull/10295) · 작성자 `anthem82` · reviewer `jangster77`
- 원 head `b81dc240c5c3cc8ebb74f74a3d6c4116de14e8e3`, 체리픽 순서 12/16, 적용 전 `44df47929bf982878d060f7201a5af2e04f96fb9`, 적용 후 `1dc17c3d5c127a76c63ee387ee7f0de2c35a68af`.
- 최종 보정의 시각 검증 코드 `0919eea10a4b8a259889ae7f88af006e17e0ea44`. [적용 커밋](../assets/integration_20261214_unassigned/10295/applied-commits.txt)

## 변경과 검토 범위

중첩 표 줄 조회·Home/End 캐럿·스타일에 전체 셀 경로를 사용합니다. 한 단계 셀은 평면 API 대조군이며, 문단과 글자 스타일이 바깥 칸을 바꾸지 않는지와 HWP·HWPX 저장 및 재열기 결과를 확인합니다.

## 검증

검사 항목은 `issue_9748_nested_cell_line_style_by_path`, `nested-cell-line-style-by-path.test.ts`, `composition-line-affinity.test.ts`, `mutation-routing-guard.test.ts`입니다.

- [실제 브라우저 편집·재저장](../assets/integration_20261214_unassigned/10295/verification/final-studio-review.log)

## 검토 상태

공통 검증과 남은 판정 조건을 기록했습니다. [통합 검토](../assets/integration_20261214_unassigned/README.md)
