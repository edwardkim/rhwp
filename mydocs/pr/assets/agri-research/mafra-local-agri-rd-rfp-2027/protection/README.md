# 보호 문서 검증

행정 편람 Native Skia 383쪽이 정본 기준을 통과했다. 최저 raw 실루엣 99.97%.
[편람 전쪽 TSV](handbook-native.tsv) · [편람 manifest](handbook-native-manifest.json) · [실행 소스와 산출물 SHA-256](results.json)

기여자 공통 문서 4종의 Native Skia와 새 최적화 WASM 전쪽을 확인했다.

| 원본 | 렌더링 | 2px raw | 산출물 |
| --- | --- | ---: | --- |
| `samples/re-03-latin-only-hancom.hwp` | native | 100.00% | [TSV](contributor/52ee61fe7201e36b/native/silhouette.tsv) · [manifest](contributor/52ee61fe7201e36b/native/silhouette_manifest.json) · [대조](contributor/52ee61fe7201e36b/native/review.png) · [overlay](contributor/52ee61fe7201e36b/native/overlay.png) |
| `samples/re-03-latin-only-hancom.hwp` | wasm | 100.00% | [TSV](contributor/52ee61fe7201e36b/wasm/silhouette.tsv) · [manifest](contributor/52ee61fe7201e36b/wasm/silhouette_manifest.json) · [대조](contributor/52ee61fe7201e36b/wasm/review.png) · [overlay](contributor/52ee61fe7201e36b/wasm/overlay.png) |
| `mydocs/pr/assets/issue_8371/angle-narrow/angle-2400.hwpx` | native | 100.00% | [TSV](contributor/59f6ab1155623bda/native/silhouette.tsv) · [manifest](contributor/59f6ab1155623bda/native/silhouette_manifest.json) · [대조](contributor/59f6ab1155623bda/native/review.png) · [overlay](contributor/59f6ab1155623bda/native/overlay.png) |
| `mydocs/pr/assets/issue_8371/angle-narrow/angle-2400.hwpx` | wasm | 100.00% | [TSV](contributor/59f6ab1155623bda/wasm/silhouette.tsv) · [manifest](contributor/59f6ab1155623bda/wasm/silhouette_manifest.json) · [대조](contributor/59f6ab1155623bda/wasm/review.png) · [overlay](contributor/59f6ab1155623bda/wasm/overlay.png) |
| `samples/pic-crop-01.hwp` | native | 100.00% | [TSV](contributor/cdacd874b6e6ac66/native/silhouette.tsv) · [manifest](contributor/cdacd874b6e6ac66/native/silhouette_manifest.json) · [대조](contributor/cdacd874b6e6ac66/native/review.png) · [overlay](contributor/cdacd874b6e6ac66/native/overlay.png) |
| `samples/pic-crop-01.hwp` | wasm | 100.00% | [TSV](contributor/cdacd874b6e6ac66/wasm/silhouette.tsv) · [manifest](contributor/cdacd874b6e6ac66/wasm/silhouette_manifest.json) · [대조](contributor/cdacd874b6e6ac66/wasm/review.png) · [overlay](contributor/cdacd874b6e6ac66/wasm/overlay.png) |
| `samples/shape-group-02.hwp` | native | 100.00% | [TSV](contributor/d03a9dde3d5dc7ac/native/silhouette.tsv) · [manifest](contributor/d03a9dde3d5dc7ac/native/silhouette_manifest.json) · [대조](contributor/d03a9dde3d5dc7ac/native/review.png) · [overlay](contributor/d03a9dde3d5dc7ac/native/overlay.png) |
| `samples/shape-group-02.hwp` | wasm | 100.00% | [TSV](contributor/d03a9dde3d5dc7ac/wasm/silhouette.tsv) · [manifest](contributor/d03a9dde3d5dc7ac/wasm/silhouette_manifest.json) · [대조](contributor/d03a9dde3d5dc7ac/wasm/review.png) · [overlay](contributor/d03a9dde3d5dc7ac/wasm/overlay.png) |

같은 원본과 한컴 PDF의 기준판별 점수 변화다.

- 기준 `65f4039b15` native [29쪽 점수 변화](original-base-native-delta.tsv)
- 기준 `65f4039b15` wasm [29쪽 점수 변화](original-base-wasm-delta.tsv)
- 기준 `9b7f5f7401` native [29쪽 점수 변화](devel-9b7-native-delta.tsv)
- 기준 `9b7f5f7401` wasm [29쪽 점수 변화](devel-9b7-wasm-delta.tsv)

9쪽의 실루엣 차이는 셀에서 요청한 돋움체의 대체 글꼴에 집중된다. 한컴 PDF의 DotumChe·HCRDotum 사용과 실제 렌더링 글꼴을 기록했다.

- native-skia 97.77% [글꼴 기록](font-review/native-009.json) · [대조](font-review/native-009-review.png) · [overlay](font-review/native-009-overlay.png)
- wasm-canvas2d 97.37% [글꼴 기록](font-review/wasm-009.json) · [대조](font-review/wasm-009-review.png) · [overlay](font-review/wasm-009-overlay.png)
