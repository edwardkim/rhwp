# PR #10525 리뷰 — 오래된 열린 이슈 10건 검토 및 쪽수 회귀 원장 정비

## 최종 판정

**승인**

## 검토 범위

열린 이슈를 최초 등록 일시 오름차순으로 정렬한 10건(#536, #3202, #3683, #4279, #4599, #5447, #5585, #5852, #5890, #5959)을 현행 `devel@11078aa600ff34219c5c9b3894cec379f3f91f62`에서 확인했습니다. 이 중 #5585의 독립 쪽수 기준과 이미 일치하는 네 원본에 남아 있던 이전 rhwp 쪽수 값을 실제 쪽수 162·8·17·48로 갱신했습니다. 장기 추적 이슈의 개별 미해결 범위 및 두 온새미로 변환본의 공식 기준은 유지합니다.

[10건별 검토 결과, 독립 쪽수 대조 및 Native 증적](../assets/issues-oldest-batch01-20261219/README.md).

## 검증

- Mac 최소 글꼴 환경에서 집중 27건과 후보의 쪽수 원장 검사 17건을 두 차례 실행했습니다. 모두 통과했습니다.
- `148776468_search_ad_terms_press_release.hwp`의 독립 PDF와 Native 17쪽이 일치하고 전쪽 raw 최저 99.62%, 실제 주장 경계 14~16쪽은 각각 100.00%였습니다.
- 변경 대상은 기존 쪽수 회귀 원장과 검토 증적입니다. 제품 조판·렌더링 및 회귀 테스트 소스가 동일하므로 보호문서 전쪽 재출력과 fresh WASM 생산 변경은 해당하지 않습니다.
- 코드 head `cafb08d43b4b093675da12ab94b5c54d2a7dfdd4`의 38개 상태 중 성공 32개, 생략 6개, 실패 0개를 확인했습니다. [CI](https://github.com/edwardkim/rhwp/actions/runs/50390139442) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/50390139443) · [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/50390139441) · [Proptest roundtrip](https://github.com/edwardkim/rhwp/actions/runs/50390139479) · [Print receipt index](https://github.com/edwardkim/rhwp/actions/runs/50390139462) · [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/50394432401). [코드 head 상태 기록](../assets/issues-oldest-batch01-20261219/code-ci.json).

## 병합 및 후속 처리 조건

문서 trailing head의 CI 성공과 최신 병합 가능 여부를 확인합니다. 병합 뒤 #5585에 네 원본의 재검증 결과와 15쪽 시각 증적을 게시합니다. 전체 462문서 추적의 범위를 고려하여 이슈를 열린 상태로 유지합니다.
