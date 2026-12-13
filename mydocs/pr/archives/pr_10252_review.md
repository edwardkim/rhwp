# PR #10252 리뷰

## 최종 판정

**승인**

[통합 PR #10285](https://github.com/edwardkim/rhwp/pull/10285)의 코드 후보 `9890971b6b2e45b6560fa5b9b81daf4d7066464b`에서 [CI](https://github.com/edwardkim/rhwp/actions/runs/49132380335)와 필요한 원격 검사를 통과했습니다. 문서 기록을 포함한 최신 head의 검사를 확인한 뒤 일반 병합합니다.

## 접수 정보

| 항목 | 값 |
| --- | --- |
| 원 PR·작성자 | [#10252](https://github.com/edwardkim/rhwp/pull/10252) · `seo-rii` |
| 원 head | `e30b35f9b1a1b1540396deb970a51499a87d0e70` |
| 고정 `upstream/devel` | `4c254ee93fe4cd28c96742464eab5288fca3aaaa` |
| 마지막 체리픽 | `4bb372621bf606f9c53e18c926d2060ed3e06a30` |
| 최종 검증 코드 | `4459c8b62a5f4aae6cf3a7a91b1709bcb2c1bf55` |
| 관련 이슈 | Refs #10231, #536, #8701 |
| 원 PR 리뷰어 | `jangster77` |
| 원 head 상태 | 병합 가능 · 게시 검사 43개 조회 |

PR 번호 순서로 누적 체리픽했습니다. [적용 순서 및 최종 검증](../assets/integration_render_repair_20261213/README.md).

## 변경과 검토 범위

KMCC 2쪽 문서를 `rhwp bench --iters 2 --json`으로 실행해 레이아웃·렌더·Direct PDF를 포함한 11개 시간 항목과 두 회차의 작업량을 확인했습니다. 참여 문서 네 건의 양 백엔드 전쪽을 대조했습니다.

## 검증 입력

- `samples/hwpx/korean-public-institutions/kmcc-meeting-results-2026.hwpx`의 1쪽을 확대 판독 대상으로 지정했습니다. 기준 PDF는 `pdf/hwpx/korean-public-institutions/kmcc-meeting-results-2026-hwpx-2020.pdf`이며 SHA-256은 `279f409767d8ac562aaa20818364501d46e67b18eeec97194c6214bdad07b25d`입니다.
- `samples/hwp/korean-public-institutions/nifs-fisheries-climate-2024-script-free.hwp`의 1쪽을 확대 판독 대상으로 지정했습니다. 기준 PDF는 `pdf/hwp/korean-public-institutions/nifs-fisheries-climate-2024-script-free-hwp-2020.pdf`이며 SHA-256은 `c4417d9eea9674bafdf379e6ecb1341e475b8999f89bd43a3ab9b87ec194c4d5`입니다.
- `samples/hwp/korean-public-institutions/seoul-south-program-form-2026-script-free.hwp`의 1쪽을 확대 판독 대상으로 지정했습니다. 기준 PDF는 `pdf/hwp/korean-public-institutions/seoul-south-program-form-2026-script-free-hwp-2020.pdf`이며 SHA-256은 `bd881e18f5b158759413eb93af91463499355c6c1bffb57b1b3809a1e36cdbea`입니다.
- `samples/hwp/korean-public-institutions/seoul-west-delegation-rules-2023-script-free.hwp`의 1·2쪽을 확대 판독 대상으로 지정했습니다. 기준 PDF는 `pdf/hwp/korean-public-institutions/seoul-west-delegation-rules-2023-script-free-hwp-2020.pdf`이며 SHA-256은 `2309d7eb854a5e4451d4065771ad88f32aeb50cf64a929e7c5acbb07315f5b7e`입니다.

기준은 데스크톱 한컴 2020·2024의 `Hancom PDF` Print 인쇄본입니다. Native Skia와 새로 빌드한 WASM Canvas2D에서 96dpi raw 실루엣을 측정했습니다.

| 문서 | 출력 | 총 쪽 | 후보 최저 | 원 PR 동등 조건 하락 |
| --- | --- | ---: | ---: | ---: |
| [kmcc](../assets/integration_render_repair_20261213/claims/pr-10252/kmcc/native/silhouette.tsv) | native | 2 | 99.96% (2쪽) | 0쪽 |
| [kmcc](../assets/integration_render_repair_20261213/claims/pr-10252/kmcc/wasm/silhouette.tsv) | wasm | 2 | 99.96% (2쪽) | 0쪽 |
| [nifs](../assets/integration_render_repair_20261213/claims/pr-10252/nifs/native/silhouette.tsv) | native | 4 | 99.97% (4쪽) | 0쪽 |
| [nifs](../assets/integration_render_repair_20261213/claims/pr-10252/nifs/wasm/silhouette.tsv) | wasm | 4 | 99.97% (4쪽) | 0쪽 |
| [south](../assets/integration_render_repair_20261213/claims/pr-10252/south/native/silhouette.tsv) | native | 3 | 99.99% (3쪽) | 0쪽 |
| [south](../assets/integration_render_repair_20261213/claims/pr-10252/south/wasm/silhouette.tsv) | wasm | 3 | 99.99% (3쪽) | 0쪽 |
| [west](../assets/integration_render_repair_20261213/claims/pr-10252/west/native/silhouette.tsv) | native | 6 | 99.86% (2쪽) | 0쪽 |
| [west](../assets/integration_render_repair_20261213/claims/pr-10252/west/wasm/silhouette.tsv) | wasm | 6 | 99.86% (2쪽) | 0쪽 |

[원 PR 제출값·기준판·최종 후보 전쪽 대조](../assets/integration_render_repair_20261213/claims/pr-10252/page-comparison.json).

벤치는 메모리에서 편집·직렬화 작업량을 측정합니다. 제품의 파일 저장 진입점은 기존 경로를 소비합니다. [실제 CLI JSON 요약](../assets/integration_render_repair_20261213/claims/pr-10252/cli-bench.json).

stdio MCP `hwp_bench`의 실제 경로 호출에서 같은 11개 계측 항목과 회차별 작업량을 확인했습니다. 존재하지 않는 입력은 오류로 반환했습니다. [MCP 실행 증거](../assets/integration_render_repair_20261213/claims/pr-10252/bench-mcp.json).

## 직접 비교 이미지

- kmcc native 1쪽 · [raw](../assets/integration_render_repair_20261213/claims/pr-10252/kmcc/native/p001/raw-001.png) · [한컴 PDF](../assets/integration_render_repair_20261213/claims/pr-10252/kmcc/native/p001/pdf-001.png) · [review](../assets/integration_render_repair_20261213/claims/pr-10252/kmcc/native/p001/review-001.png) · [overlay](../assets/integration_render_repair_20261213/claims/pr-10252/kmcc/native/p001/overlay-001.png)
- kmcc wasm 1쪽 · [raw](../assets/integration_render_repair_20261213/claims/pr-10252/kmcc/wasm/p001/raw-001.png) · [한컴 PDF](../assets/integration_render_repair_20261213/claims/pr-10252/kmcc/wasm/p001/pdf-001.png) · [review](../assets/integration_render_repair_20261213/claims/pr-10252/kmcc/wasm/p001/review-001.png) · [overlay](../assets/integration_render_repair_20261213/claims/pr-10252/kmcc/wasm/p001/overlay-001.png)
- nifs native 1쪽 · [raw](../assets/integration_render_repair_20261213/claims/pr-10252/nifs/native/p001/raw-001.png) · [한컴 PDF](../assets/integration_render_repair_20261213/claims/pr-10252/nifs/native/p001/pdf-001.png) · [review](../assets/integration_render_repair_20261213/claims/pr-10252/nifs/native/p001/review-001.png) · [overlay](../assets/integration_render_repair_20261213/claims/pr-10252/nifs/native/p001/overlay-001.png)
- nifs wasm 1쪽 · [raw](../assets/integration_render_repair_20261213/claims/pr-10252/nifs/wasm/p001/raw-001.png) · [한컴 PDF](../assets/integration_render_repair_20261213/claims/pr-10252/nifs/wasm/p001/pdf-001.png) · [review](../assets/integration_render_repair_20261213/claims/pr-10252/nifs/wasm/p001/review-001.png) · [overlay](../assets/integration_render_repair_20261213/claims/pr-10252/nifs/wasm/p001/overlay-001.png)
- south native 1쪽 · [raw](../assets/integration_render_repair_20261213/claims/pr-10252/south/native/p001/raw-001.png) · [한컴 PDF](../assets/integration_render_repair_20261213/claims/pr-10252/south/native/p001/pdf-001.png) · [review](../assets/integration_render_repair_20261213/claims/pr-10252/south/native/p001/review-001.png) · [overlay](../assets/integration_render_repair_20261213/claims/pr-10252/south/native/p001/overlay-001.png)
- south wasm 1쪽 · [raw](../assets/integration_render_repair_20261213/claims/pr-10252/south/wasm/p001/raw-001.png) · [한컴 PDF](../assets/integration_render_repair_20261213/claims/pr-10252/south/wasm/p001/pdf-001.png) · [review](../assets/integration_render_repair_20261213/claims/pr-10252/south/wasm/p001/review-001.png) · [overlay](../assets/integration_render_repair_20261213/claims/pr-10252/south/wasm/p001/overlay-001.png)
- west native 1쪽 · [raw](../assets/integration_render_repair_20261213/claims/pr-10252/west/native/p001/raw-001.png) · [한컴 PDF](../assets/integration_render_repair_20261213/claims/pr-10252/west/native/p001/pdf-001.png) · [review](../assets/integration_render_repair_20261213/claims/pr-10252/west/native/p001/review-001.png) · [overlay](../assets/integration_render_repair_20261213/claims/pr-10252/west/native/p001/overlay-001.png)
- west native 2쪽 · [raw](../assets/integration_render_repair_20261213/claims/pr-10252/west/native/p002/raw-002.png) · [한컴 PDF](../assets/integration_render_repair_20261213/claims/pr-10252/west/native/p002/pdf-002.png) · [review](../assets/integration_render_repair_20261213/claims/pr-10252/west/native/p002/review-002.png) · [overlay](../assets/integration_render_repair_20261213/claims/pr-10252/west/native/p002/overlay-002.png)
- west wasm 1쪽 · [raw](../assets/integration_render_repair_20261213/claims/pr-10252/west/wasm/p001/raw-001.png) · [한컴 PDF](../assets/integration_render_repair_20261213/claims/pr-10252/west/wasm/p001/pdf-001.png) · [review](../assets/integration_render_repair_20261213/claims/pr-10252/west/wasm/p001/review-001.png) · [overlay](../assets/integration_render_repair_20261213/claims/pr-10252/west/wasm/p001/overlay-001.png)
- west wasm 2쪽 · [raw](../assets/integration_render_repair_20261213/claims/pr-10252/west/wasm/p002/raw-002.png) · [한컴 PDF](../assets/integration_render_repair_20261213/claims/pr-10252/west/wasm/p002/pdf-002.png) · [review](../assets/integration_render_repair_20261213/claims/pr-10252/west/wasm/p002/review-002.png) · [overlay](../assets/integration_render_repair_20261213/claims/pr-10252/west/wasm/p002/overlay-002.png)

## 보호 문서 확인

최종 후보의 Native·fresh WASM 보호 문서 5,264쪽에서 공식 두 자리 표시값 미달과 누락은 각각 0쪽입니다. [전쪽 검증 기록](../assets/integration_render_repair_20261213/protected-validation.json).

## Merge 후 contributor PR comment 계획

병합 SHA를 고정해 아래 review·overlay를 함께 표시합니다. 확인한 원 head, 수용 범위, 실제 CI, 메인터너 보정 이유와 개별 전쪽 검토를 연결한 뒤 원 PR에서 Comment 리뷰로 게시합니다.

- kmcc wasm 1쪽 · [review](../assets/integration_render_repair_20261213/claims/pr-10252/kmcc/wasm/p001/review-001.png) · [overlay](../assets/integration_render_repair_20261213/claims/pr-10252/kmcc/wasm/p001/overlay-001.png)
