# 2026-12-17 통합 검토 (#10470, #10472)

기준 `f06c703b0a8085b3ed5cd7ebf84b884f74160a7f`, 검증한 제품 코드 `7e4e5514cfa2d55f781b5d593f5096e9b5ceb552`. 기존 두 PR을 번호순으로 충돌 없이 반영했습니다. [체리픽 대응표](cherry-pick-map.json) · [기준 빌드](base-build.json) · [후보 빌드](candidate-build.json).

| 원 PR | 최종 판정 | 독립 검증 |
|---|---|---|
| [#10470](../../archives/pr_10470_review.md) | 승인 | imgDim 없는 그림 자르기 2문서 4쪽, Native/fresh WASM 최저 99.83% |
| [#10472](../../archives/pr_10472_review.md) | 승인 | 10607 한컴 2024·2020 대조군 각 40쪽, Native 최저 98.03%, fresh WASM 최저 98.25% |

## 전쪽 시각 검사

- 직접 재현 범위 4개 입력·Print PDF 조합 × 2 backend, 총 168쪽. 기준판 대비 표시값 하락 0쪽. 원 PR 제출 값보다 낮은 #10472의 측정은 동일 조건에서 원 head와 후보를 별도 fresh 빌드로 비교하여 Native 80쪽 및 WASM 80쪽의 PNG 픽셀과 표시값 모두 동일함을 확인했습니다. [Native](10472/source-identity/native-comparison.json) · [WASM](10472/source-identity/wasm-comparison.json).
- 두 원 PR의 제품 코드와 회귀 검사를 그대로 적용했습니다. #10470의 제출 글꼴 차이는 Mac의 Arial Black 공급으로 1쪽 Native 99.85%·WASM 99.83%를 확인했습니다. #10472의 기존 제목 글꼴 차이 역시 최저 98% 이상이며 통합 전후에 변하지 않았습니다. Git에는 검증용 글꼴 파일이 포함되지 않습니다.
- [보호 전쪽 결과](protected-validation.json) 48 데이터셋 5,264쪽. Native·fresh WASM 각 2,632쪽. 공식 보호값 및 직전 검증 대비 하락·누락·상승 0쪽입니다. 편람 HWP·HWPX 각각 383쪽을 포함합니다. 보호 기준표 변경은 없습니다.
- [기여자 공통 공개 웹폰트 검사](contributor-gate/contributor-gate.json) 4문서 8개 실행이 모두 통과했습니다. 공식 두 자리 표시값은 전부 100.00% (pic-crop-01 raw 99.99756%)입니다.

## Rust 검사

- 최소 글꼴 환경 전체 nextest 15,444건 통과, 46건 skipped. Native Skia 라이브러리와 관련 crate 4,037건 통과, 12건 ignored. CI 지정 통합 모듈 21개 220건 통과.
- Rust fmt, suite 및 unit-tier 검사, 최소 글꼴 CoreText 사전 검사, Native 및 wasm32 Clippy 통과. Workspace build 및 workspace 전체 타깃 Clippy 통과.

[검증 상세](validation.json). 입수한 PDF는 원 PR에 제출된 데스크톱 한컴 2020/2024 Hancom PDF Print로 확인했으며 공통 및 보호 대상은 기존 검증 정본을 사용했습니다.
