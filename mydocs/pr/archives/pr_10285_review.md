# 통합 PR #10285 리뷰

## 최종 판정

**승인**

각 원 PR의 검토에서 추가한 메인터너 보정과 원래 주장 범위를 검증했다. 최신 코드 후보의 CI를 확인했다. 이 기록을 추가한 head의 필수 검사를 확인한 뒤 일반 병합한다.

- [통합 PR #10285](https://github.com/edwardkim/rhwp/pull/10285) · 브랜치 `review/integration-20261213-render-repair`.
- GitHub에서 검증한 코드 후보 `9890971b6b2e45b6560fa5b9b81daf4d7066464b` · 로컬 제품 검증 SHA `4459c8b62a5f4aae6cf3a7a91b1709bcb2c1bf55`.
- 로컬 기준판 `4c254ee93fe4cd28c96742464eab5288fca3aaaa` · 코드 후보 CI 조회 시 기준판 `4c254ee93fe4cd28c96742464eab5288fca3aaaa`.
- [CI](https://github.com/edwardkim/rhwp/actions/runs/49132380335)에 연결된 GitHub 검사 집계는 성공 36건, 조건부 건너뜀 7건이다.

## 원 PR 개별 검토

| 원 PR | 기여자 | 원 head | 검토 |
| --- | --- | --- | --- |
| [#10240](https://github.com/edwardkim/rhwp/pull/10240) | planet6897 | `1d4143815f17` | [검토](pr_10240_review.md) |
| [#10246](https://github.com/edwardkim/rhwp/pull/10246) | planet6897 | `7b3b18072f1e` | [검토](pr_10246_review.md) |
| [#10248](https://github.com/edwardkim/rhwp/pull/10248) | planet6897 | `4dac1e63d16b` | [검토](pr_10248_review.md) |
| [#10252](https://github.com/edwardkim/rhwp/pull/10252) | seo-rii | `e30b35f9b1a1` | [검토](pr_10252_review.md) |
| [#10253](https://github.com/edwardkim/rhwp/pull/10253) | seo-rii | `25c408821ff1` | [검토](pr_10253_review.md) |
| [#10256](https://github.com/edwardkim/rhwp/pull/10256) | seo-rii | `29392fcb8e98` | [검토](pr_10256_review.md) |
| [#10258](https://github.com/edwardkim/rhwp/pull/10258) | seo-rii | `0624f3050585` | [검토](pr_10258_review.md) |
| [#10264](https://github.com/edwardkim/rhwp/pull/10264) | seo-rii | `8e95b06fd552` | [검토](pr_10264_review.md) |
| [#10265](https://github.com/edwardkim/rhwp/pull/10265) | planet6897 | `3c82a265ed33` | [검토](pr_10265_review.md) |

## 검증 결과

- `Summary [ 628.259s] 15078 tests run: 15078 passed (3 slow), 45 skipped`
- Native Skia 라이브러리 4,036건, CI 대상 21종과 관계 화살표 회귀 7건 통과. Native·WASM·워크스페이스 Clippy, Rust 문서 검사, 최소 글꼴 환경 SVG 검사를 통과했다.
- Skia를 포함해 빌드한 Native FFI에서 worker·검색·파일 저장·셀 문단 계약 4종을 확인했다. 후보 WASM으로 Studio 타입 검사와 단위 테스트를 실행해 2,923건이 통과했고 2건을 건너뛰었다.
- Native·fresh WASM 주장 문서 13종 200쪽을 대조했다. 원 PR #10240·#10248·#10258은 제출 head를 동일 조건으로 다시 빌드해 122쪽에서 하락이 없음을 확인했다.
- 보호 문서 5,264쪽의 공식 두 자리 표시값 하락과 누락은 0쪽이다. 농업직업교육 보고서 541쪽은 Native 99.87→100.00%, WASM 99.90→100.00%로 상승했다.
- 리베이스로 반영한 #10277은 관계 화살표·퍼센트의 Native·fresh WASM 268쪽 출력이 새 기준판과 같았다. 실제 Chrome에서도 원 글리프 제공 여부에 따른 선택을 확인했다.
- [원 PR별 증적과 조건](../assets/integration_render_repair_20261213/README.md) · [보호 문서 전쪽](../assets/integration_render_repair_20261213/protected-validation.json).

## 코드 후보 GitHub Actions

- [CI](https://github.com/edwardkim/rhwp/actions/runs/49132380335) 성공.
- [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/49132380296) 성공.
- [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/49132380505) 성공.
- [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/49132380327) 성공.
- [Proptest roundtrip](https://github.com/edwardkim/rhwp/actions/runs/49132380307) 성공.
- [Print receipt index](https://github.com/edwardkim/rhwp/actions/runs/49132380222) 성공.
- [Gym Benchmark Validation](https://github.com/edwardkim/rhwp/actions/runs/49132380295) 성공.
- [Skill router gate](https://github.com/edwardkim/rhwp/actions/runs/49132380270) 성공.
