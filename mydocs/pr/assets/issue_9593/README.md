# #9593 검증 증적

여러 문단 지우기(`deleteRange`, 시작 문단 ≠ 끝 문단) 뒤 저장한 문서, 같은 저장본의 한컴 인쇄본, Visual Sweep TSV·비교 그림입니다.

- base: devel `fa417fbb3`. candidate: 이 PR 의 고침 commit `9fa3b2ed8`.
- 저장본(`inputs/`)은 각 판의 rhwp WASM 으로 만들었습니다(`new HwpDocument(원본)` → `deleteRange(…)` → `exportHwp()`/`exportHwpx()`).
  같은 편집을 Rust(`delete_range_native` → `export_hwp_native`/`export_hwpx_native`)로 해도 바이트가 같습니다.
- 인쇄본(`pdf/`)은 한컴오피스 2022(12.0.0.535)의 Hancom PDF 프린터로 Print 했습니다. 공식 기준인 2020·2024 로는 확인하지 않았으므로
  참고용입니다. 개인 정보 때문에 PDF 작성자 메타데이터(Author, XMP `dc:creator`)만 지웠습니다.
- TSV(`tsv/`)·그림(`png/`)은 `scripts/visual_sweep.py --silhouette-only --compat 2022 --dpi 96`(Native, WASM 은 `--wasm-pkg`)
  결과입니다. 이름의 `native`·`wasm` 은 렌더 경로, `base`·`candidate` 는 저장본과 렌더한 판입니다.
- `SHA256SUMS` 로 내려받은 파일을 확인할 수 있습니다(`shasum -a 256 -c SHA256SUMS`).

| 저장본 | 원본(`samples/`) | 지운 범위: 구역, 시작 문단 첫머리 → 끝 문단·끝 글자 |
| --- | --- | --- |
| `hwp-multi-001-del12-13` | `hwp-multi-001.hwp` | 0, 문단 12 → 문단 13·2 |
| `issue_157-del5-6` | `hwpx/hancom-hwp/issue_157.hwp` | 0, 문단 5 → 문단 6·2 |
| `issue5701-slice-del5-6` | `issue5701/1270000-202200012_slice_p76_rewound_host.hwp` | 0, 문단 5 → 문단 6·2 |
| `issue9038-sme-del15-16` | `issue9038/sme_announcement_split_table_successor.hwpx` | 0, 문단 15 → 문단 16·2 |
| `issue6101-firefighter-s2-del40-41` | `issue6101/36361137_firefighter_training_plan.hwpx` | 2, 문단 40 → 문단 41·2 |
| `pic-in-head-02-del11-12` | `pic-in-head-02.hwp` | 0, 문단 11 → 문단 12·2 |

- `-base-candidate` 저장본은 base 와 candidate 가 쓴 바이트가 같습니다(쪽 리셋이 낀 지우기 — 이 PR 은 devel 과 같게 둠).
- `-orig` 인쇄본·TSV 는 고치기 전 원본(`samples/`)의 것입니다. 편집하지 않은 문서의 출력은 base·candidate 가 같습니다.
- `_pages1-46`·`_pages1-2` TSV 는 rhwp 와 한컴의 쪽 수가 달라 두 쪽 수 중 작은 쪽까지만 견준 것입니다
  (candidate `issue9038-sme-del15-16` 47쪽 / 한컴 46쪽, base `issue_157-del5-6` 3쪽 / 한컴 2쪽).
