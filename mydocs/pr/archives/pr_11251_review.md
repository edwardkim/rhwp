# PR #11251 self-review — 그림 쪽 유예 분리 시도와 기각(#11238 2라운드)

## 최종 판정

**기각·기록 전용 전환(작업지시자 선택)** — 자동 코드 검토(high)가 유예 설계의
수명 구멍 5건(전부 타당)을 검출해 계획 §4 중단 조건이 성립했다. 코드는 base로
되돌렸고(`b09d9f728f`) 이 PR은 수행계획·실측·기각 판정 기록만 반영한다.
문서-only 최종 head의 required check와 mergeability 확인 후 병합한다.

## 경위 요약

- 구현(X1·X1a)과 자격 테스트(X2)로 효과를 실측까지 했다: 그림 쪽 재방문 visible
  재그리기 1→0, 스킵-스크롤 유예 ≤상한·잔존 0.
- 자동 검토가 중요 지적 5건을 검출: 유예 항목 누수 / 픽셀 회계 이탈(§4 중단 조건) /
  마감 벽시계 미강제 / 재방문 키 미검증(편집 전 픽셀 위험) / 유예 중 편집의 전면
  소거 역행. 상세와 판정은 [기록 §6](../working/task_m100_11238_stage2.md).
- 이득 대비 보수 비용 과대로 기각 — 1라운드의 "미완성 보호 유지" 판정 재확인.
  ⓑ 재개 조건은 소유권 이전형 지연 put+회계 통합으로 상향.

## 검증(기록 전용 head)

- 코드 되돌림 후 `tsc --noEmit` 통과, `npm test` 3,143/3,143(base 동일 수준).
- 변경 파일: mydocs 2건(수행계획·기록)뿐 — Rust/WASM/Studio 코드 비접촉.
- 실측 수확(§5): visible/prefetch 분리 계측 필요성, rawSvg 쪽 픽셀 비결정(base 동일),
  gotoPage의 scroll 이벤트 전달 — 향후 라운드의 측정 설계에 재사용.

### 정확한 code head의 GitHub Actions

기록 전환 head `72f37350c9`(코드 변경 없음). check-run 집계: 성공 10, 범위 외
skip 24, 실패 0.

| 실행 | 확인 결과 |
| --- | --- |
| [CI 52949229522](https://github.com/edwardkim/rhwp/actions/runs/52949229522) · [CodeQL 52949229300](https://github.com/edwardkim/rhwp/actions/runs/52949229300) · [Proptest 52949229411](https://github.com/edwardkim/rhwp/actions/runs/52949229411) · [Adapter inter-diff 52949229338](https://github.com/edwardkim/rhwp/actions/runs/52949229338) | 완료 success(문서 전용 — 대부분 범위 외 skip). |
| CI Impact Policy Controller 52949224895 외 startup_failure 2건 | push 시각 이벤트 경합(비필수, 동명 성공 run 별도, 기지 현상). |

### 코드 검토 결과

자동 검토(high) 중요 지적 5건 — 본 PR의 결론 그 자체이며 §6에 전문 수록.
코드 기각으로 해소(지적 대상 코드가 최종 head에 없음).

## 병합 전 남은 조건

문서-only head의 required check 성공과 병합 지시 후 head·mergeable 재확인.
병합 뒤 이슈 #11238에 기각 결산을 남기고 post_merge 순서를 따른다.
