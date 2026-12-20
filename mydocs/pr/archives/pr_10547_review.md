# PR #10547 검토 — 1×1 중첩 표 바깥 셀 테두리 복원

[원 PR #10547](https://github.com/edwardkim/rhwp/pull/10547), 요청 head `47cc0ff9f1094f556ca67384b1c68e2ab76cc929`, 통합 base `4834687802133464f826036681cbf48dc55bcab1`. 기존 원 PR의 두 커밋을 충돌 없이 적용했다.

## 주장 검증

원 작성자가 제공한 `tests/fixtures/single-cell-frames/single-cell-frames.hwp`와 데스크톱 한컴 2020 Hancom PDF 인쇄본 `pdf/single-cell-frames/single-cell-frames-2020.pdf`를 96dpi 및 2022 호환 조판으로 전쪽 대조했다.

| 검증 경로 | 통합 base | 통합 후보 | 원 PR 최종값 |
| --- | ---: | ---: | ---: |
| Native 1쪽 | 77.50% | 100.00% | 100.00% |
| fresh WASM 1쪽 | 77.45% | 100.00% | 100.00% |

실제 Chromium에서 HWP를 열고 내부 셀의 `Inner` 뒤에 `X`를 삽입했다. 화면·인쇄 SVG 모두 바깥 선 13개 및 안쪽 선 20개였다. 두 저장 형식 각각 두 차례 재저장·재열기 뒤 1쪽, `InnerX`, 바깥과 안쪽 선 개수가 유지됐다. [브라우저 증적](../assets/issues-oldest-batch08-20261220/10547-browser.json).

[Native TSV](../assets/issues-oldest-batch08-20261220/final-claims/10547/native/single-cell/silhouette.tsv) · [WASM TSV](../assets/issues-oldest-batch08-20261220/final-claims/10547/wasm/single-cell/silhouette.tsv).

![Native review](../assets/issues-oldest-batch08-20261220/final-claims/10547/native/single-cell/review/review_001.png)
![Native overlay](../assets/issues-oldest-batch08-20261220/final-claims/10547/native/single-cell/overlay/overlay_001.png)
![WASM review](../assets/issues-oldest-batch08-20261220/final-claims/10547/wasm/single-cell/review/review_001.png)
![WASM overlay](../assets/issues-oldest-batch08-20261220/final-claims/10547/wasm/single-cell/overlay/overlay_001.png)

원 PR의 공통 대조군 네 종(angle-2400, pic-crop-01, re-03-latin-only-hancom, shape-group-02)도 Native/WASM 모두 100.00%로 일치했다. [보호 전쪽 검사](../assets/issues-oldest-batch08-20261220/protected-validation.json)는 전체 48조건 5,264쪽 무하락이다.

**개별 판정 — 승인.** 원 PR의 주장 범위에서 제품 메인터너 보정은 필요하지 않았다. 통합 후보 전체 회귀와 CI를 확인한 뒤 병합한다.
