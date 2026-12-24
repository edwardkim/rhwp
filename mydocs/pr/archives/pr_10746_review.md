# PR #10746 리뷰 — HWP5 출처 HWPX의 좁은 셀 최소 줄 상자 보존

## 최종 판정

**승인.** 원 PR의 실제 재현 경계가 해결됐고 최종 후보 전쪽 100.00%, 보호문서 5,264쪽 유지, 전체 회귀 및 Native Skia 검사를 확인했다. 원 커밋 6개를 그대로 적용했다.

## 접수 및 변경 검토

- [원 PR #10746](https://github.com/edwardkim/rhwp/pull/10746), planet6897, 최종 head `c57f9e42ec2b188f828ac5cdc2f27c191d243711`. 리뷰어 `jangster77` 지정. 최신 devel `adede3b2e72041c49a80a5094a4b6f90fd89b4f8`, 6개 체리픽 최종 `a53627cd4df6f5032aef6902eb339f7225908a0b`. 사전 시뮬레이션 충돌 없음. 원 PR 최신 CI 성공 34개·skip 7개·실패 0개.
- HWP5에서 내보낸 HWPX의 저장 행 및 HWP3 원본에 대한 최소 저장 폭 정책을 `StoredGeometryPolicy`에 넣고 측정·배치 양쪽에서 `stored_minimum_cell_row_width`의 동일 판정을 사용한다. 편집된 저장 분할, 실제 들여쓰기, 재정렬, 도형 내부 및 일반 HWPX의 기존 경계를 코드와 테스트에서 확인한다.
- 원본 HWP 및 기존 HWPX, 다시 저장해 연 HWPX에 집중 회귀 2건을 실행했고 통과했다. 시간대 1–24의 각 칸 소유 및 그리기 경계, 보험 2쪽 ◀ 소유·출현 횟수·순서를 직접 검증한다.

## 독립 인쇄·글꼴 공급

원 PR의 HWPX Print PDF 두 건은 한컴 2020(11.0.0.9172), Producer Hancom PDF 1.3.0.550, one-up, 전처리 없음이며 MCP 영수증의 입력·출력 해시가 모두 일치한다. HWP의 인쇄에는 빈 스크립트 틀을 비활성화한 기록이 있고, HWP/HWPX PDF를 동일 96 DPI에서 raster한 실제 4쪽 PNG SHA-256이 각각 같다. [인쇄 전쪽 동일성](../assets/issues-oldest-batch30-20261224/print-equivalent-pages.json).

기록일지 1쪽 `～`(U+FF5E)는 현재 Mac 자동 선택이 CFF `HY Sinmyeongjo` 한양신명조를 사용해 원 PR보다 0.05~0.06%p 낮았다. PDF FontDescriptor의 실제 glyph 27과 사용자가 설치한 `H2MJSM.TTF`의 advance 1024/1024, 윤곽 경계(0.268,0.654,0.723,0.794 em)가 일치했다. CFF 후보의 y 경계는 0.301~0.426em으로 다르다. 원 PR의 TrueType 공급 조건에 맞춰 기록일지 한정 명시적 글꼴 환경으로 해당 프로그램을 선택했다. 최종 Native/fresh WASM 각 1쪽이 100.00%다. 제품의 글꼴 별칭 규칙은 수정하지 않았다. [원인 비교](../assets/issues-oldest-batch30-20261224/hour-tilde-font-analysis.json) · [검증 환경](../assets/issues-oldest-batch30-20261224/claim-hours-font-environment.json).

**검증 입력 커밋 확인: 충족.** 실제 사용한 HWP 2종·HWPX 2종·PDF 4종의 SHA-256과 검토 branch의 Git blob을 대조했다. [입력 경로·출처·해시·커밋](../assets/issues-oldest-batch30-20261224/input-commit-manifest.json).

## 원 PR 주장 직접 전쪽 확인

| 문서 | 쪽수 | 동일 조건 devel Native → 후보 | 동일 조건 devel WASM → 후보 | 원 PR 최종 |
| --- | ---: | ---: | ---: | ---: |
| 기록일지 HWP | 1 | 100.00 → 100.00% | 100.00 → 100.00% | 100.00% |
| 기록일지 HWPX | 1 | 98.48 → 100.00% | 98.51 → 100.00% | 100.00% |
| 보험 HWP | 3 | 100.00 → 100.00% | 100.00 → 100.00% | 100.00% |
| 보험 HWPX | 3 | 99.88 → 100.00% | 99.88 → 100.00% | 100.00% |

[전쪽 비교](../assets/issues-oldest-batch30-20261224/claim-page-comparison.json) · [실제 backend·입력·글꼴 영수증](../assets/issues-oldest-batch30-20261224/claim-run-receipts.json) · [기준 CI WASM 출처](../assets/issues-oldest-batch30-20261224/base-ci-wasm-identity.json). 두 경로의 전체 16쪽이 100.00%이며 원 PR보다 낮은 쪽은 0쪽이다.

![기록일지 HWPX Native](../assets/issues-oldest-batch30-20261224/claims/native/hours-hwpx/review_001.png)

![기록일지 HWPX WASM](../assets/issues-oldest-batch30-20261224/claims/wasm/hours-hwpx/review_001.png)

![보험 HWPX Native](../assets/issues-oldest-batch30-20261224/claims/native/insurance-hwpx/review_002.png)

![보험 HWPX WASM](../assets/issues-oldest-batch30-20261224/claims/wasm/insurance-hwpx/review_002.png)

## 공통 조판 원칙 검토

| 검토 항목 | 판정 및 직접 근거 |
| --- | --- |
| 제출 전 로컬 검증과 PR 상태 | 충족. 아래 로컬 검증, Open PR, base·code head와 독립 fresh WASM 산출물. |
| 기존 이슈·해결 PR의 선행 분석 | 충족. #8947 한 줄 입력 `a531e0f9ce`(#9033), #9709 최소 줄 상자 `4165520a01`(#9806), #8123 HWP3 원본 `b23101c5ea`(#10650)의 계약과 최신 devel 호출 경계를 대조했다. HWP5 출처 HWPX의 저장 상자가 빠진 현상을 이번 기준 2개 파일에서 재현했다. |
| 구현 근거와 일반성 | 충족. 한컴 실제 저장 폭 1440HU, 문단 여백 500/1500HU, 좌우·열 시작 0의 조건을 공통 출처 정책에 반영한다. 재정렬·편집된 줄·일반 HWPX와 실제 들여쓰기 경계는 기존 조건으로 제한하며 샘플 전용 분기가 없다. |
| 측정·배치 일관성 | 충족. `reflow_helpers`와 `paragraph_layout`이 `stored_minimum_cell_row_width`의 동일한 `StoredGeometryPolicy`를 소비하며 측정·최종 셀 좌표에 반영한다. |
| 리베이스 반영 PR의 기능 보존 | 비해당. 최신 base 위에서 직접 체리픽했고 별도 리베이스를 수행하지 않았다. |
| 최종 출력 소비 계약 | 충족. 실제 Native Skia PNG 및 fresh WASM Canvas2D PNG 전쪽과 SVG 문자 소유·출현 focused 검사 2건, Ubuntu Skia 279건. |
| 분할·이어받기 계약 | 비해당. 표 분할 예산 변경 없이 셀 최소 줄 상자의 측정·배치 정책을 변경했다. 전체 코퍼스의 기존 분할 관계 검사는 통과했다. |
| 줄 소속과 점유 높이 | 충족. 실제 저장 LineSeg 폭과 문단 속성, HWP5 출처·HWP3 정책, 편집성 및 셀 경계 검사, 보험 1~3쪽 순서 확인. |
| 사례와 증거의 독립성 | 충족. 공식 한컴 2020 Print, HWP/HWPX 4종 실제 파일과 전쪽, 원 PR의 기준 실패 및 자체 devel의 직접 재현. |
| 기준값 변경 | 충족. 새 보험 HWP/HWPX의 기존 본문 하단 초과 각 1건과 새 네 입력 쪽수 1/1/3/3만 등록. 기존 제한 변경 없음. 3쪽 표 하단 좌표와 Print 일치 증거는 아래 참조. |
| 회귀 추가·변경의 선행 조건 | 충족. 원 PR의 포함·순서·소유 관계 검증이며 네 문서의 두 backend 전쪽 100.00% 직접 확인. |
| 90% 통과 후 확대 판독 | 충족. 시간대 10~24의 셀 끝 숫자·보험 2쪽 ◀·기록일지 U+FF5E를 비교했다. 글꼴 공급 조건을 바로잡은 뒤 전쪽 raw 100.00%. |
| 주장과 검증 범위 | 충족. 실제 입력·코드 SHA, 전쪽 TSV, 대표 PNG, font receipt, 빌드 및 검사 로그 해시를 기록했다. |

보험 신청서 3쪽의 기존 본문 하단 초과 baseline 각 1건, 한컴 쪽수 네 행은 원 PR에 포함돼 있다. 본문 바닥 755.92px, 표 하단 761.05px가 devel과 후보에서 같고 한컴 Print 테두리와 일치한다. 3쪽은 양쪽 backend 모두 전후 100.00%다. 기존 baseline 수치를 완화하지 않았다. [기존 초과 좌표·진단 대조](../assets/issues-oldest-batch30-20261224/insurance-existing-overflow.json).

## 보호문서

Native 24종 2,632쪽 및 fresh WASM 24종 2,632쪽의 공식 raw 표시값이 정본과 전부 일치했다. 하락 0쪽, 상승 0쪽, 누락 0쪽. sample10의 외부 그림 3개 공급 조건도 일치한다. 편람 HWP·HWPX는 이 전쪽 검사에 포함됐다. 보호 기준·manifest 변경 없음. [전쪽 검증 및 48개 TSV](../assets/issues-oldest-batch30-20261224/protected-validation.json) · [글꼴·입력·환경 영수증](../assets/issues-oldest-batch30-20261224/protected-font-receipts.json).

## 로컬 검증

- Mac 최소 글꼴 격리 전체 nextest 15,958/15,958 통과, 43 skip, focused 2/2 통과. 시스템 글꼴 232개, 공개 번들 5종, 기존 HappinessSansVF 회귀 fixture 예외와 개인 설치 글꼴 파일 접근 차단을 사용했다. 실제 후보 libtest에서 격리 preflight 1건 통과.
- Ubuntu Native Skia CI와 동일한 harness·lib 검사 279/279 통과. Minimal font 격리 환경에서 실행했다.
- Visual Sweep 도구 회귀 292/292 통과. Mac host fresh WASM SHA-256 `f744331a8754050560543b949ca3dc0437c4ddb96d673539747f2c954f0f6d58`.
- fmt, suite/tier, Native/WASM Clippy, workspace build/all-targets Clippy 결과 및 명령·로그 해시는 [로컬 검증](../assets/issues-oldest-batch30-20261224/local-validation.json)에 기록한다.

## 통합 CI

통합 PR [#10751](https://github.com/edwardkim/rhwp/pull/10751). 제출 code head `d59c9a94e9ec7bd85932c76be7c427cd12a607b8`의 CI 성공 34개, skip 7개, 실패 0개, merge 상태 CLEAN. [CI](https://github.com/edwardkim/rhwp/actions/runs/51484619116) · [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/51484618787) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/51484618828) · [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/51484618869) · [Proptest](https://github.com/edwardkim/rhwp/actions/runs/51484618805) · [Print receipt](https://github.com/edwardkim/rhwp/actions/runs/51484618719) · [최종 정책](https://github.com/edwardkim/rhwp/actions/runs/51490597379). [검사 영수증](../assets/issues-oldest-batch30-20261224/code-ci.json). 초기 정책 Controller의 startup failure는 후속 완료 이벤트의 최종 정책 성공으로 해소됐다.

## 원 PR 종료 Comment 계획

원 PR head `c57f9e42ec2b188f828ac5cdc2f27c191d243711`에 대한 판정은 **승인**이다. 병합된 #10751의 merge SHA에서 아래 증적을 조회해 정식 Comment 리뷰로 전달한다.

- 기록일지 HWPX 1쪽 및 보험 HWPX 1~3쪽 Native·fresh WASM 전체 raw 100.00%. 기록일지 HWPX Native 98.48 → 100.00%, WASM 98.51 → 100.00%; 보험 HWPX 두 경로 99.88 → 100.00%. 원 PR 대비 하락 0쪽.
- [기록일지 1쪽 Native review](../assets/issues-oldest-batch30-20261224/claims/native/hours-hwpx/review_001.png) · [overlay](../assets/issues-oldest-batch30-20261224/claims/native/hours-hwpx/overlay_001.png) · [WASM review](../assets/issues-oldest-batch30-20261224/claims/wasm/hours-hwpx/review_001.png) · [overlay](../assets/issues-oldest-batch30-20261224/claims/wasm/hours-hwpx/overlay_001.png).
- [보험 2쪽 Native review](../assets/issues-oldest-batch30-20261224/claims/native/insurance-hwpx/review_002.png) · [overlay](../assets/issues-oldest-batch30-20261224/claims/native/insurance-hwpx/overlay_002.png) · [WASM review](../assets/issues-oldest-batch30-20261224/claims/wasm/insurance-hwpx/review_002.png) · [overlay](../assets/issues-oldest-batch30-20261224/claims/wasm/insurance-hwpx/overlay_002.png).
- [전쪽 TSV 원본](../assets/issues-oldest-batch30-20261224/claim-page-comparison.json)과 [보호문서 전체 5,264쪽](../assets/issues-oldest-batch30-20261224/protected-validation.json), 회귀 15,958건/Skia 279건 및 코드 CI 결과를 연결한다.

문서-only trailing 검사와 최종 merge SHA를 확인한 뒤 원 PR을 종료한다. 연결된 문서 이슈 #1293은 원 기여자의 별도 저장소이므로 edwardkim/rhwp의 동일 번호 이슈를 종료하지 않는다.
