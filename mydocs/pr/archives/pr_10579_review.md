# PR #10579 리뷰 — 자기모순 저장 표 줄과 과제 차별성 검토보고서

## 최종 판정

**메인터너 보정 후 승인.** 검증 TSV 줄 끝 정규화, 원본 평가결과서의 공식 2024 Print·글꼴 공급 및 기존 동작을 기록한 신규 원장 두 종을 보완했다.

## 접수 정보

| 항목 | 값 |
| --- | --- |
| 원 PR·작성자·base | [#10579](https://github.com/edwardkim/rhwp/pull/10579) / planet6897 / devel |
| 원 head | `fe0d8a790058d54602815dfc18b0b47098e6fcc9` |
| 통합 기준 | `f6b98eddf30265ef308cd05471065ca655442e9b` |
| 통합 제품 후보 | `0002ca6849018a194b892136a215c3c28455ee46` |
| reviewer | jangster77 |

## 변경과 검토 범위

같은 쪽의 앞 줄 점유 안에서 시작한 저장 원점을 적합한 물리 frame으로 간주하지 않고 앞 간격을 정확한 소유자에게 전달한다. 원 PR의 97.58% 제목 페이지는 공식 글꼴 공급으로 보정 검증한다. TSV 줄 끝만 정규화했다.

## 검증 입력과 결과

평가결과서는 동일 원본을 MCP 2024 Hancom PDF로 재인쇄했다. 2쪽 반각 U+2219의 실제 PDF 공급은 Haansoft Batang이다. 현재 설치 글꼴과 공급 기록을 사용하여 원본 그림·표·문자 위치를 비교한다.

대상: differentiation-review, evaluation-result. 입력·PDF SHA 및 페이지의 실제 판정값은 [직접 검증 기록](../assets/issues-oldest-batch13-20261221/direct-validation.json)에 기록했다.

| 문서 | 출력 | 전쪽 | devel 최저 | 후보 최저 | 전쪽 증적 |
| --- | --- | ---: | ---: | ---: | --- |
| differentiation-review | native | 2 | 쪽수 불일치 | 100.00% | [TSV](../assets/issues-oldest-batch13-20261221/pr10579/final/native/differentiation-review/silhouette.tsv) · [raw](../assets/issues-oldest-batch13-20261221/pr10579/final/native/differentiation-review/raw-001.png) · [review](../assets/issues-oldest-batch13-20261221/pr10579/final/native/differentiation-review/review-001.png) · [overlay](../assets/issues-oldest-batch13-20261221/pr10579/final/native/differentiation-review/overlay-001.png) |
| evaluation-result | native | 2 | 79.47 | 99.85% | [TSV](../assets/issues-oldest-batch13-20261221/pr10579/final/native/evaluation-result/silhouette.tsv) · [raw](../assets/issues-oldest-batch13-20261221/pr10579/final/native/evaluation-result/raw-002.png) · [review](../assets/issues-oldest-batch13-20261221/pr10579/final/native/evaluation-result/review-002.png) · [overlay](../assets/issues-oldest-batch13-20261221/pr10579/final/native/evaluation-result/overlay-002.png) |
| differentiation-review | wasm | 2 | 쪽수 불일치 | 100.00% | [TSV](../assets/issues-oldest-batch13-20261221/pr10579/final/wasm/differentiation-review/silhouette.tsv) · [raw](../assets/issues-oldest-batch13-20261221/pr10579/final/wasm/differentiation-review/raw-001.png) · [review](../assets/issues-oldest-batch13-20261221/pr10579/final/wasm/differentiation-review/review-001.png) · [overlay](../assets/issues-oldest-batch13-20261221/pr10579/final/wasm/differentiation-review/overlay-001.png) |
| evaluation-result | wasm | 2 | 79.59 | 99.80% | [TSV](../assets/issues-oldest-batch13-20261221/pr10579/final/wasm/evaluation-result/silhouette.tsv) · [raw](../assets/issues-oldest-batch13-20261221/pr10579/final/wasm/evaluation-result/raw-002.png) · [review](../assets/issues-oldest-batch13-20261221/pr10579/final/wasm/evaluation-result/review-002.png) · [overlay](../assets/issues-oldest-batch13-20261221/pr10579/final/wasm/evaluation-result/overlay-002.png) |

[원 PR 대비 페이지별 확인](../assets/issues-oldest-batch13-20261221/intake/source-claim-comparison.json).

## 시각 증적과 남은 차이

최종 Native·fresh WASM 전쪽 raw 실루엣(96 DPI, 2px 이웃)에서 98.00% 미만은 0쪽이다. 실제 결과와 같은 쪽의 raw·review·overlay를 위 표에 연결했다. 최종 전체 회귀 15,752건은 원장 보완 후 동일 실행 파일로 재실행한 2건을 포함해 통과했다. 보호문서 Native·fresh WASM 합계 5,264쪽에서 하락 및 누락 0쪽을 확인했다. [전쪽 검증](../assets/issues-oldest-batch13-20261221/protected-validation.json).

신규 원본이 기존 `body_overflow_baseline` 검사에 들어오면서 평가결과서 2쪽 1건이 검출됐다. 기준 devel과 후보의 `Page/Body/Column0/Table0`은 동일한 35.23px 넘침을 기록한다. 한컴 2024 Print와 양 렌더러의 표 아래 괘선은 y=1042~1043px로 일치한다. 해당 원본의 의도된 1건을 원장에 등록했으며 동일 최소 글꼴 환경에서 실패한 partition 13을 재실행해 통과했다. [좌표와 원장 근거](../assets/issues-oldest-batch13-20261221/intake/pr10579-body-overflow-baseline.json).

동일 입력의 실제 HWP 편집·재저장에서도 `raw_ctrl_extra.len` 두 표현은 0→10으로 기존 devel 및 후보가 동일했다. 저장기의 기존 빈 구역 확장 정보 기본값 공급이므로 새 원본 2개 경로를 IR 래칫에 기록했다. [IR 필드 근거](../assets/issues-oldest-batch13-20261221/intake/pr10579-ir-normalization.json).

## Merge 후 contributor PR comment 계획

병합 SHA 고정 Native/fresh WASM raw·review·overlay 이미지와 원 PR 주장 보존 여부, 메인터너 보정 근거가 있는 경우 그 근거를 한국어 존댓말로 게시한다. 실제 CI의 성공 여부 및 최신 devel 반영을 확인한다.
