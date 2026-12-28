# #11046 0단계 — 기준 고정

Issue: #11046 · 2026-12-28 · [수행계획서](../plans/task_m100_11046_impl.md) · 브랜치 `task/11046-layout-giant-fn-split`

코드 기준은 `9e96b23e11`(최신 `upstream/devel`, #11018 병합 포함)이다. 기준 출력 생성에 쓴
release 바이너리는 `6e079f39b5` 빌드이며, 두 커밋의 `src`·`crates`·`Cargo.*` diff가 비어
소스 동일함을 확인했다(#11018은 `mydocs/` 전용).

## 1. 측정 기준 수치

측정 스크립트는 `output/pr-review/11046/measure_giants.py`(중괄호 추적 근사), 결과 원본은
`output/pr-review/11046/baseline/giants_base.tsv`·`dup_base.txt`다.

| 함수 | 파일 | 시작 줄 | 길이(줄) |
| --- | --- | ---: | ---: |
| `layout_partial_table_cells` | `layout/table_partial.rs` | 1101 | 6,244 |
| `cell_units_uncached` | `layout/table_layout.rs` | 18024 | 4,332 |
| `layout_horizontal_cell_paragraphs` | `layout/table_layout.rs` | 8610 | 3,915 |
| `layout_partial_table_resolved` | `layout/table_partial.rs` | 7540 | 2,810 |
| `layout_table_with_wrapper_margin` | `layout/table_layout.rs` | 4381 | 1,318 |
| `layout_table_cells` | `layout/table_layout.rs` | 12528 | 1,202 |

- `table_layout.rs` 1,843,773바이트 37,059줄 · `table_partial.rs` 기준 40자 이상 비주석
  동일 줄 **287개**(각 6,259 / 1,850줄 중).
- 보조 관찰: `advance_row_cut_inner` 783줄, `nested_table_mixed_fragment_heights` 657줄,
  `resolve_row_heights_with_common_fit` 556줄도 후속 후보다(이번 범위는 위 6개).

## 2. 소비 경로 추적

여섯 함수 모두 호출 지점이 같은 파일 안 1~2곳뿐이어서 분해의 외부 파급이 없다.

```
전체 표:  layout_table (L4314)
           └─ layout_table_with_wrapper_margin (L4381; L4658에서 자기 재귀)
               └─ layout_table_cells (호출 L5373)
                   └─ layout_horizontal_cell_paragraphs (호출 L13607)
셀 단위:  cell_units_for_row_cut (L16851, 캐시 래퍼)
           └─ cell_units_uncached (호출 L16896)
부분 표:  layout_partial_table (L7398)
           └─ layout_partial_table_resolved (호출 L7488)
               └─ layout_partial_table_cells (호출 L9496)
                   └─ layout_partial_table_resolved (호출 L6342) ← 상호 재귀
```

- **상호 재귀**: `layout_partial_table_cells` ↔ `layout_partial_table_resolved`가 서로를
  호출한다(중첩 표의 부분 배치로 추정). 3단계 분해 시 재귀 진입점을 보존하는 경계를 먼저
  확정해야 한다.
- **자기 재귀**: `layout_table_with_wrapper_margin`이 L4658에서 자신을 호출한다. 1단계
  파일럿에서 이 재귀 조건(중첩/재시도 여부)을 판별해 기록한다.
- **인자 과다**: 여섯 함수 모두 인자 13개 이상이다. 단계 함수 추출 전에 호출 문맥
  구조체(표 배치 컨텍스트)를 도입하는 편이 시그니처 폭발을 막는다.
- 분해 경계 후보: 행 높이 해석 → 컷(분할 위치) 결정 → 셀 내부 문단 배치 → 이월/이어받기
  처리의 단계 추출. 구체 경계와 명명은 1단계 파일럿에서 확정해 본 문서 후속 단계에 기록한다.

## 3. 동등성 비교 기준 출력

`output/pr-review/11046/baseline/`에 고정했다. corpus는 표 중심 7종, SVG 총 785쪽이다.

| 문서 | 쪽수 | 비고 |
| --- | ---: | --- |
| `samples/2025 행정업무운영 편람(최종).hwpx` | 383 | 정본 보호 게이트 문서, 부분 표 다수 |
| `samples/2025 행정업무운영 편람(최종).hwp` | 383 | 같은 내용의 HWP5 경로 |
| `samples/21868765_별표2_보건소_분장사무.hwp` | 13 | 여러 쪽 표(이어받기), PDF 정답지 보유 |
| `samples/hwp_table_test.hwp` | 3 | 기본 표 |
| `samples/hwp3-table-caption.hwp` 외 hwp3 표 3종 | 3 | HWP3 경로 |

- 해시 원장: `baseline/baseline-hashes.tsv` (785행, 쪽별 SVG SHA-256).
- 환경 기록: `baseline/environment.txt` (바이너리 SHA-256, `RHWP_FONT_PATH` 미설정,
  fc-list 해시). 동등성 비교는 같은 머신·같은 글꼴 환경에서만 유효하다.
- **결정성 확인**: `hwp_table_test.hwp`를 두 번 렌더해 쪽별 해시가 전부 일치했다.
- 재현: `rhwp export-svg <문서> -o <폴더>` 후
  `find . -name '*.svg' -print0 | sort -z | xargs -0 sha256sum`.
- 한계: 이 해시 비교는 리팩토링 중 빠른 동등성 판정용 일회성 증거다. 회귀 테스트로
  고정하지 않으며, 제출 시에는 수행계획서의 Visual Sweep·전쪽 TSV·편람 383쪽 게이트를
  별도로 완료한다.

## 4. 다음 단계 조건

- 1단계(파일럿: `layout_table_with_wrapper_margin`·`layout_table_cells`) 착수 전에 열린
  PR의 변경 파일을 재대조한다. 2026-12-28 10:03 기준 렌더링 겹침 PR은 이슈 본문에 기록했다.
- 완료 기준 충족: 기준 수치(§1)·경로 추적(§2)·기준 출력(§3)이 `output/pr-review/11046/`과
  본 문서에 남았다.
