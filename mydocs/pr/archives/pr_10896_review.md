# PR #10896 검토 — 바탕쪽이 있는 문서의 HML 무손실 저장 사전 검사

## 최종 판정

**승인**. 바탕쪽이 남아 있으면 HML 저장을 거부하고 이유를 설명한다. 다른 형식으로 저장하거나 바탕쪽을 제거한 뒤 HML을 다시 열 수 있다.

원 head `1a87fcc072cd7906d068524a825442b83c211c65`를 고정했다. 기준 `ca070aaf74`에서 통합했고 제품 코드는 `6096e6082f93aadc783a1d126e02be64b4176329`로 검증했다. [통합 검증과 재사용 범위](../assets/integration_10879_10902_20261227/README.md)에서 1차 후보 `522adfc95f`의 측정과 구분했다. 원격 통합 CI와 병합은 이 문서 작성 이후에 확인한다.

## 접수 정보

| 항목 | 확인 내용 |
| --- | --- |
| 원 PR | [#10896](https://github.com/edwardkim/rhwp/pull/10896) · planet6897 · `task/10837-hml-master-page-save-blocker` → `devel` |
| 접수 상태 | OPEN · MERGEABLE · 리뷰어 jangster77 · 작성 2026-12-27 03:29 KST |
| 규모 | 1커밋, 2파일, +173/−0 |
| 원 기준 → 원 head | `71afaa4498939f0fa84e8373457c0fe80152f6c0` → `1a87fcc072cd7906d068524a825442b83c211c65` |
| 통합 기준 → 검토 후보 | `ca070aaf74a2d591e860f52517308f9d2e35627d` → `522adfc95ff05c14b349e5016c218e225236168a` |
| 접수 [원 CI](https://github.com/edwardkim/rhwp/actions/runs/51943726414) | NEUTRAL 1 · SKIPPED 9 · SUCCESS 28. 통합 후보 CI는 별도 확인한다. |
| 관련 이슈 | [Closes #10837](https://github.com/edwardkim/rhwp/issues/10837) |

## 변경과 검토 범위

기존 `src/serializer/hml/preflight.rs::validate_section`은 구역 플래그와 제본 방향만 봤다. 편집으로 추가한 바탕쪽이 있고 플래그가 0이면 읽기·쓰기에서 대응하지 않는 내용을 성공으로 돌려줄 수 있었다. 원 PR은 `section_def.master_pages`가 비어 있지 않은 구역에 공통 `push_if` 차단을 추가한다. `getHmlSaveState()`와 `exportHml()`은 같은 `hml_export_preflight`를 통과해야 한다. 한 구역에 여러 바탕쪽이 있어도 구역 단위로 한 항목을 기록한다. 예시 경로는 `/HWPML/BODY/SECTION[0]/P[0]/TEXT/SECDEF/MASTERPAGE`, 코드는 `HML_UNSUPPORTED_IR`, 보존 여부는 `false`다. 바탕쪽의 HML 직렬화·복원이 구현된 것은 아니다.

기존 #9031 `2401ff4560`의 매핑과 `f9175fbf91`의 수식 번호 범주 사전 검사는 보존 대상이다. 원 기준 뒤의 #10894는 PDF 가져오기 API, #10901은 선택·표 편집 및 인쇄 관련 변경이다. 두 병합은 해당 저장 전 검사 파일을 바꾸지 않았다. 함께 검토한 #10882는 메모 삭제 위치, #10884는 PDF 내보내기로 HML 차단을 직접 변경하지 않는다.

## 검증 입력과 결과

다음 HML 4건은 기준과 원 head에서 각각 같은 바이트를 가진다. 저장 전 검사의 관계형 대조로 한컴 Print 입력에 해당하지 않는다.

| 원본 경로 | SHA-256 |
|---|---|
| `fuzz/corpus/parse_hml/aligns.hml` | `c0f05b2ff380ce2f64fce41c8c318d1c94b6d5caf395ac6ff2a7681adc8a1708` |
| `fuzz/corpus/parse_hml/exambank_math_equations_min.hml` | `b51be49cde780d39b92f42cfd1cbd58474900c46c12c4df971f79bd511c7045a` |
| `fuzz/corpus/parse_hml/formatting_table.hml` | `177b93de7c79462bef7850e15b018dbc8138fbe713b9c7e045b6125cc7527d35` |
| `fuzz/corpus/parse_hml/var_align_center.hml` | `06da4e24178723be78587a230c59e96e9c52e232438be51ff4efdd27ec72a329` |


제출자는 `tests/cases/issue_10837_hml_master_page_save_blocker.rs` 세 검사에서 변경 전 2건 실패, 변경 후 3건 통과, 전체 16,147건 통과·43건 제외를 보고했다. HWPX 대체 저장은 양쪽 모두 성공하는 대조군이다. 통합 후보의 Rust 검사와 fresh WASM 재현은 별도 단계다.

[기준 WASM](../assets/integration_10879_10902_20261227/mixed/10896/base.json) · [후보 WASM](../assets/integration_10879_10902_20261227/mixed/10896/candidate.json)에서 네 문서를 열어 원본 저장을 확인하고, `createMasterPage(0, {"applyTo":0})` 반환 대상에 `insertTextInHeaderFooter`로 ‘바탕글자’를 넣었다. 기준은 4건 모두 HML 저장 성공 뒤 다시 열었을 때 바탕쪽이 사라졌다. 후보는 4건 모두 사전 검사와 HML 저장에서 거절했다. 양쪽 모두 HWPX 저장본의 바탕쪽 XML에 해당 글자가 남았고 재개방 시 바탕쪽 1개였다. 삭제 후 HML 재저장·재개방 시 모든 구역의 본문 문단 텍스트가 원본과 일치했다.

[대상 Rust 회귀 3건](../assets/integration_10879_10902_20261227/mixed/10896/regression.tsv)이 통과했다. 바탕쪽이 있을 때의 차단 이유, 삭제 뒤 저장 허용, 바탕쪽이 남은 HWPX 저장을 각각 확인했다.

### 3차 후보 확인

위 표의 통합 후보는 1차 `522adfc95ff05c14b349e5016c218e225236168a`이다. [3차 확인](../assets/integration_10879_10902_20261227/mixed/10896/r3.json)에 사용한 코드는 `6096e6082f93aadc783a1d126e02be64b4176329`이다. 실제 web 대상 WASM에서 네 입력의 저장 차단 이유와 삭제 뒤 저장 허용, HWPX 바탕쪽 보존을 다시 확인했다.

### 공통 검토 13항목

| 항목 | 판정 | 근거와 남은 확인 |
| --- | --- | --- |
| 제출 전 로컬 검증과 PR 상태 | 충족 | 원 PR 접수 상태·CI와 해당 변경의 통합 후보 실측을 구분했다. 통합판 전체 검사는 공통 기록을 따른다. |
| 기존 이슈·해결 PR의 선행 분석 | 충족 | 기존 HML 매핑과 저장 차단 규칙, 플래그만 보던 공백을 확인했다. |
| 구현 근거와 일반성 | 충족 | 구역마다 바탕쪽 목록 유무만 검사하고 입력 이름·본문 내용은 참조하지 않는다. |
| 측정·배치 일관성 | 비해당 | 저장 전 검사에서 줄 구성·메트릭을 사용하지 않는다. |
| 리베이스 반영 PR의 기능 보존 | 비해당 | 원 기준 뒤 두 병합은 HML 사전 검사를 변경하지 않았다. 통합 공통 회귀는 별도다. |
| 최종 출력 소비 계약 | 충족 | HML 저장 가능 상태·오류, HWPX XML과 저장본 재개방을 대조했다. |
| 분할·이어받기 계약 | 비해당 | 페이지 예산·이월은 변경하지 않는다. |
| 줄 소속과 점유 높이 | 비해당 | 본문 줄 위치·점유 높이는 변경하지 않는다. |
| 사례와 증거의 독립성 | 충족 | 네 HML 문서와 바탕쪽 삭제·대체 저장을 독립 대조로 구성했다. |
| 기준값 변경 | 비해당 | 기존 기준과 실패 허용치가 같다. |
| 회귀 추가·변경의 선행 조건 | 비해당 | 문단·쪽 좌표를 고정하지 않는 비시각 저장 계약 검사다. |
| 90% 통과 후 확대 판독 | 비해당 | 렌더링에 관여하지 않는 사전 검사다. |
| 주장과 검증 범위 | 충족 | 저장 차단과 복귀만 확인했다. HML의 바탕쪽 직렬화는 지원 범위에서 제외했다. |

## 시각 증적과 남은 차이

HML 사전 검사는 저장 허용 여부와 차단 이유만 변경한다. 조판·그림·글꼴 및 PDF 렌더러에 변경이 없어 개별 Visual Sweep과 기준 PDF는 비해당이다. HWPX 저장본에 바탕쪽이 유지되는지와 HML 재개방 본문 보존을 직접 판정한다.

공식 정본은 `mydocs/pr/assets/visual-protected-baseline/final.tsv`(SHA-256 `ee6024fe67c8054d9e68d0156bb074f9e9d55ee2fa2c15cef32c2af77432172a`)의 24문서·48경로·5,264행이다. HML 사전 검사는 정본 문서의 Print 경로에서 실행되지 않는다. 통합 조판 변경은 공통 검증에서 다룬다.

## Merge 후 contributor PR comment 계획

> planet6897님, 바탕쪽을 조용히 버리던 HML 저장을 차단하고 차단 이유, 대체 저장 및 삭제 후 재저장까지 검사해 주셔서 감사합니다. 병합된 코드와 통합 CI 결과, 개별 검토 기록을 함께 안내드립니다.

병합 후 실제 병합 SHA에 고정한 개별 검토 문서와 증적 링크, CI URL, 메인터너 보정이 있었다면 그 사유와 보정 SHA를 반영한다. 원 head가 검토 시점과 같은지 다시 확인하고 `--body-file`로 게시한 뒤 API 응답에서 본문과 링크를 재확인한다. 확인한 범위의 원 PR만 통합 반영을 안내한 뒤 닫는다. #10837는 통합 PR 본문에 `Closes #10837`가 반영돼 있는지 확인한다. 자동 종료가 누락되면 병합본의 해결 증거를 남기고 이슈를 닫는다.

planet6897님께 원 기여의 효과와 최종 검증 결과를 설명하고, 병합 SHA·통합 PR·실제 CI 결과와 이 검토 문서를 연결한다.
