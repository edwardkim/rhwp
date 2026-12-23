# 26차 통합 검토 증적

원 PR #10708, #10713, #10717과 이슈 #10684, #8902, #10709, #10710을 최신 `devel` `319cbad521964140f0c910e7001fca81ef3b2e7f`에 통합한 후보의 실제 검증 자료다.

## 시각 검증

- [#10708 개별 검토](../../archives/pr_10708_review.md) 3쪽 Native 및 fresh WASM 모두 100.00%.
- [#10713 개별 검토](../../archives/pr_10713_review.md) 실제 WASM 표 생성 두 API·두 저장 형식의 고유 입력 각 2쪽 모두 100.00%.
- [#10717 개별 검토](../../archives/pr_10717_review.md) 17쪽 중 원 PR 주장 4·5쪽 모두 100.00%. 최신 devel과 원 PR 병합 tree의 Native 및 CI release WASM 모듈로 비교한 각각 17쪽의 PNG와 render tree 해시는 통합 후보와 모두 같았다. [Native 비교](10717/original-merge-native-page-comparison.json) · [실제 최종 release WASM 비교](10717/v4-release-page-comparison.json).
- [#10684](../../../tech/investigations/issue10684/analysis.md) 1쪽 Native·WASM 모두 100.00%.
- [#8902](../../../tech/investigations/issue8902/analysis.md) 일괄 처리의 실제 API 측정과 저장·재열기 출력 보존.
- [#10709](../../../tech/investigations/issue10709/analysis.md) · [#10710](../../../tech/investigations/issue10710/analysis.md) 원본 81쪽 Native·fresh WASM 모두 최저 99.74%. 마지막 release WASM의 81쪽도 기존 후보와 PNG 해시 모두 일치한다. HWP 및 HWPX 합성의 독립 한컴 Print 각 2쪽은 100.00%였다. [전쪽 release 재검증](10709-10710/v4-release-page-comparison.json).
- #7587 재검증에서 마지막 살아 있는 문단 형식과 표 전용 저장 프레임을 동시에 보존했다. [최종 실제 출력](7587-regression/actual-visual-comparison.json)의 8개 페이지 PNG는 기존 정상 출력과 일치하고 최저 99.79%다.

## 정본 보호와 공통 검사

| 경로 | 문서 | 쪽 | 최저 raw | 하락 | 상승 | 98% 미만 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Native Skia | 24 | 2,632 | 98.81% | 0 | 0 | 0 |
| WASM release no-opt | 24 | 2,632 | 98.82% | 0 | 0 | 0 |

[문서별 검증 영수증](protected-validation.json)은 모든 보호 입력/PDF/글꼴 목록의 실제 SHA-256과 전쪽 TSV hash, 선택된 공급 조건 및 원본 기준의 하락·상승 집계를 담았다. 정본 표시값 5,264행이 모두 유지되었으므로 보호 하한을 갱신할 필요가 없다. `sample10`에는 원 연결 그림 세 개를 공급했고 개발 WASM과 release no-opt WASM의 전 763쪽 PNG도 일치했다. [763쪽 직접 비교](protected-sample10-release-comparison.json). 기여자 공통 보호 검사 네 문서 양쪽 경로도 [8/8 통과](contributor/validation.json)했다.

정본 보호 산출물의 제품 source에서 마지막 HWP5 변경 추적 보정이 이뤄진 후 원본별로 실제 DocInfo 숨김 INSERT/DELETE 레코드를 조사했다. 보호 HWP5의 해당 레코드는 모두 0이며 HWP3 및 HWPX는 이 HWP5 경로를 호출하지 않는다. 따라서 이전 전쪽 결과는 같은 조건에서 재사용한다. [실제 원본 영향 검사](7587-regression/source-impact-inventory.json). 최종 Native 및 host release no-opt WASM에서 변경 경로 관련 HWP를 독립 인쇄본과 다시 비교했다. [합성 HWP](10709-10710/synthetic-v4-hwp/comparison.json). 최종 로컬 release WASM은 사용자의 macOS 호스트 빌드 조건에 맞춰 wasm-opt를 생략했다.
