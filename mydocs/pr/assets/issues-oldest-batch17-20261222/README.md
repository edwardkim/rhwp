# 17차 열린 이슈 및 미지정 PR 통합 검토

기준 `962a25fa1499cf9fce808042050c692f27bca713`, 검토 브랜치
`review/integration-20261222-batch17`. 최초 확인 시 리뷰어 미지정 기여자 PR 4개를
먼저 누적 적용했다. [체리픽 SHA](cherry-receipts.json).

## 원 PR 개별 검토

| PR | 기여자 | 검토 결과 | 증적 |
|---|---|---|---|
| #10637 | planet6897 | 메인터너 보정 후 승인 | [검토](../../archives/pr_10637_review.md) |
| #10638 | seo-rii | 메인터너 보정 후 승인 | [검토](../../archives/pr_10638_review.md) |
| #10640 | seo-rii | 승인 | [검토](../../archives/pr_10640_review.md) |
| #10641 | planet6897 | 승인 | [검토](../../archives/pr_10641_review.md) |

## 재현 및 개선

| 이슈 | 수정 및 검증 범위 | 개별 분석 |
|---|---|---|
| #8123 | HWP3 좁은 셀과 원본 기호 | [분석](8123-hwp3-cell-frame.md) |
| #8678 | 가로 막대 플롯 경계 | [분석](8678-horizontal-chart-frame.md) |
| #9172 | 한컴 클립보드 메모. 꼬리말 변환의 실제 자료 확보는 남음 | [분석](9172-hwpjson-memo.md) |
| #9662 | 문단 머리 미주 번호 보존 | [분석](9662-note-number.md) |
| #10180 | Direct PDF 가운데점 문자층 | [분석](10180-direct-pdf-text.md) |
| #10191 | 긴 병합 표의 반복 측정 | [분석](10191-table-measurement.md) |
| #10432 | 중첩 첨자, 이중 프라임, rm/it 경계 | [분석](10432-equation-layout.md) |
| #10515 | WMF 제외 클립과 차트 굵은 그림 글자 | [분석](10515-wmf-gradient.md) |

#10623은 원 PR #10637이 해결한다. #7858, #8582, #9145는 최신 기준에서
재현되지 않는 것을 실제 파일 및 한컴 대조로 확인해 증거 댓글과 종료를 완료했다.
이들은 신규 수정 건수에서 제외한다. #9172의 메모 수정은 범위가 입증됐으며
꼬리말 잔여 검증을 위해 이슈는 유지한다. #10179는 [전쪽 분석](10179-diagnosis/README.md)
결과 9쪽이 98% 미만이므로 실험 수정은 보존하고 이번 제품 코드에서 제외했다.
한컴 PDF의 기호 원본 형태가 제안과 다른 #10034도 일괄 벡터 치환을 적용하지 않았다.
실증 자료가 부족하거나 진행 중인 작업 및 의견 조정이 필요한 항목은 기존 이슈에서 추적한다.

## 공통 검증

- 최종 제품 코드 `ec85dfc6bf076959237f94653b9fd210abde3f17`. 정본 보호 Native 24종 2,632쪽은 공식값 상승·하락 0건이다. fresh WASM 24종 2,632쪽의 공식값 하락 1건(농업직업교육 보고서 211쪽 99.85% → 99.84%)은 고정 devel과 같은 64쪽 PNG·PDF raster·render tree가 모두 동일한 기존 환경 차이이다. 동일 환경 리뷰 하한 99.84%를 적용하며 공식 보호 기준 99.85%는 유지한다. [Native](protected-native-validation.json) · [WASM](protected-wasm-validation.json) · [211쪽 대조](protected/agri-p211/comparison.json) · [196개 공급 기록 감사](protected-font-audit.json).
- 원 PR 및 수정 문서 Native·fresh WASM 각각 132쪽을 마지막 제품 코드로 다시 산출했다. 직전 검증의 두 자리 raw 값과 전부 일치한다. [Native 재사용 근거](final-native-claim-reuse.json) · [WASM 재사용 근거](final-claim-reuse.json). #10432 수식·크기 2쪽은 최종 Native 99.54%·100.00%, fresh WASM 99.55%·100.00%이다.
- 최소 글꼴 Mac 전체 nextest 15,829건 중 15,826건 통과·3건 실패, 43건 건너뜀. 기존 소스 가드 위임 분류, 공개 신규 샘플의 실제 흰 글자 탐지와 기존 4건 본문 넘침을 증거에 맞춰 시험·신규 fixture 행만 정정했다. 동일 제품 코드의 해당 회귀와 보안 검사·16개 본문 넘침 partition 포함 35건을 재검증해 모두 통과했다. 제품 코드 이전 전체 테스트 결과와 정정한 테스트의 재실행 결과를 합쳐 판단한다. CI에서는 최종 head 전부를 검증한다.
- Studio 실제 final WASM 응답 해시는 `9d153a427682233fb2decac3712e0232f898fd0355fda198c5cc6055f5dcde97`이며 #10640 브라우저 4건, #9172 메모 브라우저와 HWP/HWPX 왕복을 다시 검증했다.
- #10641 추가 원본 26개 135쪽 Print SVG를 전수 비교했다. 116쪽은 기준과 일치, 변경 19쪽 중 17쪽은 #10637 원 head와 일치한다. 나머지 2쪽의 바닥글 0.106667px x 좌표 차이는 한컴 2020 PDF와 재대조하여 Native 최저 99.65% 및 기준·후보 PNG 동일, fresh WASM 최저 99.66%를 확인했다. [전쪽 해시](10641/svg-integration-audit.json) · [시각 대조](10641/footer/comparison.json).
- Rust fmt, Native/WASM Clippy, workspace 빌드와 workspace Clippy는 통과했다. Native Skia 라이브러리 4,037건(11 ignored)과 CI의 21개 통합 모듈 220건은 모두 통과했다.

최종 기준 `02f7c52404c486d5f1e96bf14dac6257ca424ff4`로 리베이스했다. 사전 병합 시뮬레이션과 실제 tree가 동일하고 29개 커밋의 patch가 전부 일치한다. #10626·#10649로 들어온 변경은 CI npm 캐시와 기록이며, 제품·렌더·Rust 회귀 소스가 동일하므로 앞선 실행 결과를 재사용한다. 최신 CI 계약 검사 87건을 통과했다. [커밋 매핑과 검증](final-rebase-validation.json).

코드 head `a9fb3965bf5370032d2f4f4f4d0c15efe452e31f`의 GitHub 전체 CI 및 최종 CI Impact Policy 성공, 성공 34·생략 7·실패 0. [CI 전체 기록](code-ci.json).
