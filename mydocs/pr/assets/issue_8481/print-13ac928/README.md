# 한글 2024 Print 검증 자료

코드 13ac928fe63df0543f03b76ac907c025df84ab8c · 96 DPI · 2px 실루엣

Native Skia SHA-256 `591554e797cafa4638984ba99cd493abef4d70a98a511c2077a36b3268cedf66`

fresh WASM SHA-256 `eee0400d22da11cd6e794def0651cd1ce8b2e1258a35db3682595480ce76fb7b`

| 파일 | 바이트 | SHA-256 |
|---|---:|---|
| native/628.tsv | 4224 | `6fb8607a018c20a508765d2356c8a7eca605bb48505001475ac34310a7a1fc16` |
| 628 check83-628.hwp | 808448 | `bde80abc635f46e8af68ff9a962229379d17f32bf7939398617774bb40635f66` |
| 628 check83-628-2024.pdf | 1733136 | `39267e60ad607323db27b76b5c275598c2203c535f82775f5acfe8aac31cf903` |
| wasm/628.tsv | 4206 | `72461b8ea983221bcdbd3b2dc2361d2adee297feada2d8d51766618b6bb58184` |
| native/813.tsv | 9401 | `aafcf591c659b7b8ab59d11165f9d5818a26af82c65dd1d2dbe5b735756578ac` |
| 813 1051000-201000050_mode4_final_report.hwp | 5101568 | `aa7a5eeec9398e262d4233c83fc3bcadc474936c6a125822b01722f2b9687abd` |
| 813 1051000-201000050_mode4_final_report-2024.pdf | 3621217 | `b9b9d88aa103f7333c4727d7c2c78eaffee7bd777dfa4fac7f9cee709da12a03` |
| wasm/813.tsv | 9379 | `3f2c2c89117d50b7a7cb4d248cb6aba9f62ee967b070bd3af8b4dd863114b4a2` |
| native/572.tsv | 3881 | `738e19e3a7ec4b8c0b042914bfcebd54c74edfbeb83f77c8a56c5e8d4617b1cb` |
| 572 1490000-201900079_univ_career_infra_report.hwp | 1026048 | `4d926c8b535c37c56843b172d23affdc4daaefc8cddadaa82c7aa1d73137801d` |
| 572 1490000-201900079_univ_career_infra_report-2024.pdf | 1807094 | `63e0d0a97a5d637f4f4925dd1704484325c51c66872b9c34657d34de480b4ff7` |
| wasm/572.tsv | 3881 | `a2380c422be6392c24c59ba204e4136a700528db7e03adff316123ea6185bcb6` |
| native/664.tsv | 3336 | `1955c451331748bcc5d441a8ddec76e9912e4104ee9035c03fcbdedf5e8f4c6b` |
| 664 1613000-202500122_urban_mixed_use_report.hwp | 317440 | `02ecb94d00f7b4c0052e66e82352ffff0cebe21006cce0fa3d4f4a34141b876a` |
| 664 1613000-202500122_urban_mixed_use_report-2024.pdf | 1085089 | `6ef8aab73b3ca9aff6cbf5ecb091fd6e464dfa9c3a3252bb20410da2977a90f3` |
| wasm/664.tsv | 3290 | `f9c5db53c20a60e66feefb97b2cb1d17bafdf7648580f482e6e7e3a9c1f37f0a` |
| native/10189.tsv | 898 | `809632fe16c31d5cd2f28428aaf32a45dd22d1dd6127eba3e6eaf0aa4e9c7cef` |
| 10189 pps_design_eval_guideline_comparison.hwp | 312320 | `aff729105ff2141575ccdc33ef2916149a523250d3e65bd1cf08ac5b5e4b59c5` |
| 10189 pps_design_eval_guideline_comparison-2024.pdf | 526732 | `d5131a5ccaddba21015455dc1b464c70de0014a2aef2240020648f50b0528770` |
| wasm/10189.tsv | 892 | `5256a193126915d8620a27cf3ffd72449ac304626b1ce3d087bddd3d98470b9d` |

## 글꼴 공급과 비교 조건

한컴 2024 Print와 같은 96 DPI에서 Native Skia와 fresh WASM Canvas2D를 비교했다. 표의 628 입력은 저장소의 `mydocs/pr/assets/planet6897_20261106/pr8642/report-628-original.hwp`와 같은 파일이다. 기준은 `pdf/issue8481/report-628-original-2024.pdf`다. 이슈에 처음 기록된 한컴 2020 측정과 직접 증감 비교하지 않는다.

- 628은 [굴림체 공급 설정](628-font-environment.json)을 썼다. 2쪽의 양재 튼튼B를 확보하지 못해 대체 웹폰트로 측정했다. 일반 PNG 검사에서 90% 기준을 통과했으며, 98% 미달은 예외 검토를 요청한다.
- 664는 KoPubWorld 돋움체와 [한컴바탕 공급 설정](664-font-environment.json)을 썼다. 144쪽의 낫표는 Print의 Haansoft Batang 전각 전진을 확인했다.
- 813은 [#10127에서 확인한 인쇄 환경](../../issue_10127/mode4-hwp2024-print-environment.json)을 사용했다.
- 572와 10189는 별도 문서 대체 선언 없이 공급했다.

## 회귀 검증

최소 글꼴 환경은 Ubuntu WSL에서 bubblewrap으로 시스템과 사용자 글꼴을 격리했다. 저장소 공개 글꼴 5개만 노출했다. Native Skia 라이브러리 4,038건, CI 통합 모듈 21개의 221건이 통과했다. 전체 nextest에서 15,453건이 통과했고 46건을 건너뛰었다.

| Native Skia 통합 모듈 | 통과 건수 |
|---|---:|
| `cli_exit_codes_native` | 3 |
| `issue_1144_native` | 1 |
| `issue_2225_missing_picture_placeholder` | 2 |
| `render_p37_direct_pdf_export` | 51 |
| `issue_7950_pdf_paint` | 4 |
| `issue_2083_hide_fill_page_background` | 1 |
| `issue_2292_chart_png_clip` | 1 |
| `issue_2293_chart_png_text` | 2 |
| `issue_7820_sixel_contract` | 7 |
| `issue_8150_kitty_contract` | 8 |
| `issue_4961_font_decision_trace` | 12 |
| `issue_7902_original_frame_and_content` | 7 |
| `issue_8160_hwp2022_paragraph_relations` | 4 |
| `native_fractional_glyph_origin` | 7 |
| `skia_native_glyph_replay` | 27 |
| `issue_8153_opaque_mixed_axis_image_sampling` | 2 |
| `issue_8153_print_glyph_geometry` | 9 |
| `issue_8153_symbol_fallback` | 2 |
| `issue_536_native_region_cache` | 48 |
| `skia_region_plan` | 10 |
| `skia_host_surface` | 13 |
