# #9860·#9861 통합 검증

| 항목 | 검증에 사용한 값 |
| --- | --- |
| 정책 기준 | `upstream/devel` `dbabf7f88a3161c46f7c15c1af9150705ada4dfe` |
| 후보 코드 | `62a500a295afa78f64a8497e1e4bb2812b7c6a3f` |
| Native Skia 실행 파일 SHA-256 | `6d750aad79aabb9c0fb1168e6c785611fa5bb97bbb587290b39e1ef711c9e16c` |
| fresh WASM 파일 SHA-256 | `6d4c441f01a30532184d516a4bc3b7d95104618a9069b04bb76ea33811a50f04` |
| 출력 프로필과 측정 | macOS, 96 DPI, Print, 호환 2022, Visual Sweep `--silhouette-only`, raw 실루엣 소수 둘째 자리 |

`--compat 2022`는 rhwp의 조판 호환 프로필이다. 비교 PDF의 출처는 아래 한컴 2020·2024 Print에 따른다.

## #9860 자리차지 표

[검토 문서](../../archives/pr_9860_review.md) · [HWP 원본](../../../../samples/issue8481/1613000-202500122_urban_mixed_use_report.hwp) · [한컴 2024 Print](../../../../pdf/issue8481/1613000-202500122_urban_mixed_use_report-2024.pdf)

기준 PDF는 데스크톱 한컴 2024 `13.0.0.4225`와 `Hancom PDF 1.3.0.550`로 출력한 145쪽이다. PDF SHA-256은 `6ef8aab73b3ca9aff6cbf5ecb091fd6e464dfa9c3a3252bb20410da2977a90f3`이다.

| 출력 경로 | 전쪽 후보 TSV | 최저 | 원 PR 제출값 대조 |
| --- | --- | --- | --- |
| Native | [145행](urban/native/urban-silhouette.tsv) | 80쪽 99.30% | 80·115쪽은 [원 head의 동일 Mac 재측정](urban/native/original-head-same-mac-p080-p115.tsv)과 원시 PNG까지 일치 |
| fresh WASM | [145행](urban/wasm/urban-silhouette.tsv) | 80쪽 99.30% | 하락 0쪽, 100.00% 133쪽 |

WASM 검증의 글꼴 경로에는 `명조`·`한양신명조`의 전체판과 소형판이 함께 있던 후보를 정리해 같은 스크립트별로 한 판을 공급했다. 검증 초기에 두 판이 공급된 목록은 WASM의 패밀리별 64 MiB 상한을 넘겼다. 이 목록으로 13~24쪽을 먼저 확인한 뒤 같은 설정으로 145쪽을 측정했다.

## #9861 PDF 편집 가져오기와 1단 저장

[검토 문서](../../archives/pr_9861_review.md) · [입력, 2020·2024 기준 Print, 원 PR 결과](../issue_8406/README.md)

여섯 원본을 다시 가져온 HWP 모두 원 PR 첨부와 바이트 단위로 일치했다. 각 HWP를 한컴 2020 원본 Print와 한컴 2024 재인쇄본에 대조했다.

| 입력 | Native 2020 · 2024 | fresh WASM 2020 · 2024 | 판정값 |
| --- | --- | --- | --- |
| compound | [2020](editable/native/compound-source2020-silhouette.tsv) · [2024](editable/native/compound-hancom2024-silhouette.tsv) | [2020](editable/wasm/compound-source2020-silhouette.tsv) · [2024](editable/wasm/compound-hancom2024-silhouette.tsv) | 100.00% |
| shapegroup | [2020](editable/native/shapegroup-source2020-silhouette.tsv) · [2024](editable/native/shapegroup-hancom2024-silhouette.tsv) | [2020](editable/wasm/shapegroup-source2020-silhouette.tsv) · [2024](editable/wasm/shapegroup-hancom2024-silhouette.tsv) | 100.00% |
| short | [2020](editable/native/short-source2020-silhouette.tsv) · [2024](editable/native/short-hancom2024-silhouette.tsv) | [2020](editable/wasm/short-source2020-silhouette.tsv) · [2024](editable/wasm/short-hancom2024-silhouette.tsv) | 100.00% |
| sizes1 | [2020](editable/native/sizes1-source2020-silhouette.tsv) · [2024](editable/native/sizes1-hancom2024-silhouette.tsv) | [2020](editable/wasm/sizes1-source2020-silhouette.tsv) · [2024](editable/wasm/sizes1-hancom2024-silhouette.tsv) | 100.00% |
| sizes2 | [2020](editable/native/sizes2-source2020-silhouette.tsv) · [2024](editable/native/sizes2-hancom2024-silhouette.tsv) | [2020](editable/wasm/sizes2-source2020-silhouette.tsv) · [2024](editable/wasm/sizes2-hancom2024-silhouette.tsv) | 100.00% |
| widths | [2020](editable/native/widths-source2020-silhouette.tsv) · [2024](editable/native/widths-hancom2024-silhouette.tsv) | [2020](editable/wasm/widths-source2020-silhouette.tsv) · [2024](editable/wasm/widths-hancom2024-silhouette.tsv) | 100.00% |

## 실제 Studio 화면과 인쇄

| 경로 | 실제 동작 | 15쪽 증적 |
| --- | --- | --- |
| 기본 Canvas2D | 로컬 글꼴 감지 후 145쪽을 열고 13·15·24쪽을 표시 | [화면](studio/default-screen-p15.png) |
| 명시적 CanvasKit | 로컬 글꼴 감지 후 145쪽을 열고 13·15·24쪽을 표시 | [화면](studio/canvaskit-screen-p15.png) |
| 인쇄 미리보기 | 145쪽 준비 완료, 15쪽 표시 | [미리보기](studio/print-preview-p15.png) |

브라우저가 받은 WASM의 SHA-256, 실측 쪽수, 글꼴 준비 시간과 용량 한도 관측값은 [검증 영수증](studio/verification.json)에 있다.
