# PR #10675 검토

- 원 PR [#10675](https://github.com/edwardkim/rhwp/pull/10675), 기여자 `planet6897`
- 원 head `447e93ec2799599cb0adae4f5917ec33140860c1`, 통합 기준 `d62f4a30a45eb3a36263fe81c2942aa5f441260a`
- 통합 코드 head `d4e71f050f` (원 커밋 네 개를 순차 체리픽, 충돌 없음)
- 판정: **승인** (원 PR의 코드 그대로 통합).

## 변경 및 검토

공개 법령 별표 HWP `17560425`에는 일반 본문과 과거 ViewText의 개정 내용이 다르게 남아 있다. DocInfo 글자 모양 21개 중 ViewText는 등록되지 않은 ID 21·22·23을 참조한다. 동일 기준판의 `export-hwpx --verify --verify-pages`는 `charPrIDRef: [23, 21, 22]` 미등록 참조로 실패했다. 후보는 실제 `BodyText/Section0`을 읽어 2023. 12. 26. 개정일, 4,173자의 본문 및 제26조의2제2항제6호를 보존했고 저장 검증의 diff는 0, 쪽 수는 4→4였다.

`src/parser/mod.rs`의 변경은 두 CFB 읽기 경로에서 동일한 일반 문서 스트림 선택을 사용한다. 변경 추적 플래그·DocInfo 변경 기록·문단 범위 표식이 있거나 ViewText가 유효하면 기존 표시 투영을 사용한다. 미등록 참조가 있는 일반 ViewText와 유효한 BodyText의 관계를 확인한 경우에만 본문을 선택한다. 읽기·압축 해제의 기존 총량 상한을 양쪽 비교에 적용한다. 실제 HWP의 상태와 레코드에서 판정하며 문서명과 특정 시각 좌표에 의존하지 않는다.

다섯 원본으로 Native CLI와 fresh WASM의 문자를 편집하고 HWP/HWPX로 각각 두 차례 저장·재열기했다. 양쪽 각각 20건에서 저장 전후 본문을 대조해 모두 일치했다. [Native 실측](../assets/issues-oldest-batch23-20261223/pr10675/native-edit-save-results.json), [WASM 실측](../assets/issues-oldest-batch23-20261223/pr10675/wasm-edit-save-results.json). 원 PR의 실제 변경 추적 문서 및 BodyText 전용 대조군을 포함한다.

## 시각 및 보호 문서 판정

원 PR이 포함한 독립 한컴 2024 PDF 두 개의 Creator `Hwp 2024 13.0.0.564`, Producer `Hancom PDF 1.3.0.404` 및 원본과 출력 receipt를 확인했다. 96 DPI·raw 2px에서 실제 전쪽을 같은 기준 PDF에 대조했다.

| 원본 / backend | 기준 최저 | 후보 최저 | 원 PR 대비 반올림 페이지 하락 |
| --- | ---: | ---: | ---: |
| 17560425 Native | 40.50586% | 100.00000% | 0쪽 |
| 17560425 fresh WASM | 40.53611% | 100.00000% | 0쪽 |
| 17443009 Native | 99.99525% | 99.99525% | 0쪽 |
| 17443009 fresh WASM | 99.99525% | 99.99525% | 0쪽 |

[원 PR·기준판·후보의 전쪽 TSV](../assets/issues-oldest-batch23-20261223/pr10675/page-comparison.tsv). 17560425의 1·4쪽 [Native 1쪽](../assets/issues-oldest-batch23-20261223/pr10675/17560425-candidate-native-001.png), [Native 4쪽](../assets/issues-oldest-batch23-20261223/pr10675/17560425-candidate-native-004.png), [WASM 1쪽](../assets/issues-oldest-batch23-20261223/pr10675/17560425-candidate-wasm-001.png), [WASM 4쪽](../assets/issues-oldest-batch23-20261223/pr10675/17560425-candidate-wasm-004.png)을 직접 확인했다.

WASM Visual Sweep에서는 설치된 원본 글꼴 중 해당 문서의 공급 파일을 고정했다. 소형 `HGSMJ-small.otf`에서 낫표가 누락되어 기준판 2·3쪽이 99.94%와 99.97%였고, 같은 한양신명조의 전체판 `HGSMJ.otf`를 사용하자 기준판 2·3쪽도 100%를 회복했다. 최종 기준판과 후보에 [같은 공급 파일·SHA-256](../assets/issues-oldest-batch23-20261223/pr10675/wasm-font-supply.json)을 사용했다. 제품 글꼴 선택이나 공식 보호 매니페스트 변경은 없다.

대조군 17443009의 `layout-anomaly --overflow-tolerance 2 --json`은 기준·후보 결과가 바이트 단위로 동일했다. 1쪽 기존 표 상자 넘침 4.76px 한 건, 다른 겹침·문자 겹침·off-canvas 0건이다. 신규 입력의 기존 결과를 기록한 baseline 한 줄만 추가됐으며 기존 문서 기준은 유지된다. [실제 기하 검사](../assets/issues-oldest-batch23-20261223/pr10675/17443009-anomaly-2px.json) 및 한컴 독립 출력 [후보 1쪽](../assets/issues-oldest-batch23-20261223/pr10675/17443009-candidate-native-001.png)을 확인했다.

정본 24종·2,632쪽의 입력 SHA-256과 CFB 스트림을 대조했다. [영향 경계 확인](../assets/issues-oldest-batch23-20261223/pr10675/protected-viewtext-audit.json)에서 일반 ViewText 선택이 가능한 문서는 0종이다. 사양서 `spec13`은 배포용 플래그가 켜져 기존 분기를 사용하며, 기준·후보 모두 71쪽이고 69개 SVG 바이트가 동일하다. SVG를 생략한 2·4쪽의 Native PNG도 픽셀 단위로 동일하다. [SVG 대조](../assets/issues-oldest-batch23-20261223/pr10675/spec13-svg-equality.json), [PNG 대조](../assets/issues-oldest-batch23-20261223/pr10675/spec13-blank-png-equality.json). 다른 보호 입력은 ViewText가 없거나 HWP5 일반 스트림 선택과 무관한 형식이며 이전 #10673의 Native/fresh WASM 5,264쪽 증적을 유지한다.

## 최종 사전 검증

원 PR exact head CI 성공 32개·생략 7개. 새 devel에 #10672 product 변경이 있으므로 통합 code head에서 최소 글꼴 사전 검사, 집중 29건, 전체 nextest 15,904 PASS/43 SKIP/0 FAIL, fmt·Native/WASM/workspace Clippy·workspace build·suite manifest·doc test를 모두 실제 확인했다. 새 HWP 5건을 보안 검사 환경에 지정했다. [로컬 결과](../assets/issues-oldest-batch23-20261223/pr10675/local-validation.json) 및 [원 PR CI](../assets/issues-oldest-batch23-20261223/pr10675/original-ci.json).

## Merge 후 contributor PR comment 계획

최종 통합 PR 병합 SHA에서 원 PR의 개정일과 저장 실패 해결, Native/fresh WASM 전쪽 비교·원 PR 대비 하락 0쪽, 기록한 기존 표 넘침 경계, 실제 반복 저장 및 CI 결과를 연결하고 1·4쪽 Native/WASM 증적을 댓글에 포함한다. 원 PR의 reviewer 요청을 해제한 뒤 원 PR을 닫고 게시 여부와 종료 상태를 확인한다. 관련 문서 이슈 [#1270](https://github.com/planet6897/rhwp-issue-docs/issues/1270)은 별도 저장소의 문서 추적이다.
