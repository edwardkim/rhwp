# 오래된 이슈 16차 및 원 PR 5건 통합 검증

기준 `71722cf49610aae079d1627923949af8961f3d46`, 원 PR 적용 완료 `92be02431fe1e6f2ee27d40e6a820840e2927403`, 최종 렌더링·편집 코드 `38543250c748cc4aaa5a243961418637cce1f11b`.

## 원 PR

| 원 PR | 최종 판정 | 실제 독립 검증 |
|---|---|---|
| [#10628](../../archives/pr_10628_review.md) | 메인터너 보정 후 승인 | `imageAssets` 검증 충돌 해소, 종료 코드 3 → 0 |
| [#10630](../../archives/pr_10630_review.md) | 승인 | 네 원본에서 HWP ↔ HWPX 번호 계승 및 편집·반복 저장 |
| [#10631](../../archives/pr_10631_review.md) | 승인 | 두 원본의 그룹 링크·글상자 설정 반복 저장 |
| [#10634](../../archives/pr_10634_review.md) | 승인 | [WASM 구역 나누기 6개 경계, HWP/HWPX 재열기 24건](pr10634-section-wasm.json) |
| [#10635](../../archives/pr_10635_review.md) | 승인 | 두 원본의 셀 13개 metatag 반복 저장 |

[최종 Native 34단계 및 편집·재열기 18단계, WASM 8원본 반복 저장 16단계](original-pr-claims.json).

## 개별 이슈 및 공식 한컴 PDF 전쪽 판정

| 이슈 | 원인·보정 | 입력 / 비교 쪽수 | Native 최저 | WASM 최저 |
|---|---|---:|---:|---:|
| #9094 | [저장 줄 없는 그림/표 본문 슬롯 및 쪽 흐름](computed-object-rows.md) | 1 / 30 | 98.49% | 98.49% |
| #9275 | [원본 글꼴 미설치 시 굵은 표시용 대체](heavy-display-fallback.md) | 1 / 9 | 99.78% | 99.78% |
| #9312 | [단 영역 전환의 표 배제 및 간격](column-zone.md) | 4 / 8 | 100.00% | 100.00% |
| #9320 | [수식 FROM/TO 위치](equation-from-to.md) | 1 / 1 | 100.00% | 100.00% |
| #9356 | [그림 아래 캡션의 저장 줄 간격](caption-and-deferred-table.md) | 1 / 2 | 100.00% | 100.00% |
| #9357 | [새 쪽 위 캡션과 떠 있는 표의 전체 예약](caption-and-deferred-table.md) | 2 / 5 | 100.00% | 100.00% |
| #9382 | [이어받은 저장 문단의 물리 쪽 원점](continued-paragraph.md) | 1 / 4 | 100.00% | 100.00% |
| #9387 | [쪽 끝에서 전체 떠 있는 표 이월](caption-and-deferred-table.md) | 4 / 8 | 100.00% | 100.00% |
| #10507 | [저장 리더 탭, 슬래시 전진과 원본 문자 매핑](teacher-survey.md) | 1 / 40 | 98.80% | 98.02% |
| #10544 | [그림 뒤 공백 소유](trailing-picture.md) | 1 / 3 | 99.76% | 99.76% |

전체 17개 입력, Native·fresh WASM 각각 110쪽, 98% 미만 0쪽. 소수 둘째 자리 raw 실루엣 판정값을 사용했다. [Native 전체 검증](claims-native.json) · [WASM 전체 검증](claims-wasm.json) · [원본·한컴 PDF 해시·MCP 인쇄 근거](print-terminal-pairs.json).

### 입력별 전쪽 TSV와 대표 시각 증적

| 입력 | Native 전쪽 | WASM 전쪽 | 대표 review 및 overlay |
|---|---|---|---|
| 9094 (30쪽) | [98.49%](cases/9094/native/silhouette.tsv) | [98.49%](cases/9094/wasm/silhouette.tsv) | [Native review](cases/9094/native/review_018.png) · [overlay](cases/9094/native/overlay_018.png) · [WASM review](cases/9094/wasm/review_018.png) · [overlay](cases/9094/wasm/overlay_018.png) |
| 9275 (9쪽) | [99.78%](cases/9275/native/silhouette.tsv) | [99.78%](cases/9275/wasm/silhouette.tsv) | [Native review](cases/9275/native/review_009.png) · [overlay](cases/9275/native/overlay_009.png) · [WASM review](cases/9275/wasm/review_009.png) · [overlay](cases/9275/wasm/overlay_009.png) |
| 9312-zone (2쪽) | [100.00%](cases/9312-zone/native/silhouette.tsv) | [100.00%](cases/9312-zone/wasm/silhouette.tsv) | [Native review](cases/9312-zone/native/review_001.png) · [overlay](cases/9312-zone/native/overlay_001.png) · [WASM review](cases/9312-zone/wasm/review_001.png) · [overlay](cases/9312-zone/wasm/overlay_001.png) |
| 9312-tac (2쪽) | [100.00%](cases/9312-tac/native/silhouette.tsv) | [100.00%](cases/9312-tac/wasm/silhouette.tsv) | [Native review](cases/9312-tac/native/review_001.png) · [overlay](cases/9312-tac/native/overlay_001.png) · [WASM review](cases/9312-tac/wasm/review_001.png) · [overlay](cases/9312-tac/wasm/overlay_001.png) |
| 9312-gap (2쪽) | [100.00%](cases/9312-gap/native/silhouette.tsv) | [100.00%](cases/9312-gap/wasm/silhouette.tsv) | [Native review](cases/9312-gap/native/review_001.png) · [overlay](cases/9312-gap/native/overlay_001.png) · [WASM review](cases/9312-gap/wasm/review_001.png) · [overlay](cases/9312-gap/wasm/overlay_001.png) |
| 9312-space (2쪽) | [100.00%](cases/9312-space/native/silhouette.tsv) | [100.00%](cases/9312-space/wasm/silhouette.tsv) | [Native review](cases/9312-space/native/review_001.png) · [overlay](cases/9312-space/native/overlay_001.png) · [WASM review](cases/9312-space/wasm/review_001.png) · [overlay](cases/9312-space/wasm/overlay_001.png) |
| 9320 (1쪽) | [100.00%](cases/9320/native/silhouette.tsv) | [100.00%](cases/9320/wasm/silhouette.tsv) | [Native review](cases/9320/native/review_001.png) · [overlay](cases/9320/native/overlay_001.png) · [WASM review](cases/9320/wasm/review_001.png) · [overlay](cases/9320/wasm/overlay_001.png) |
| 9356 (2쪽) | [100.00%](cases/9356/native/silhouette.tsv) | [100.00%](cases/9356/wasm/silhouette.tsv) | [Native review](cases/9356/native/review_001.png) · [overlay](cases/9356/native/overlay_001.png) · [WASM review](cases/9356/wasm/review_001.png) · [overlay](cases/9356/wasm/overlay_001.png) |
| 9357-after-top (2쪽) | [100.00%](cases/9357-after-top/native/silhouette.tsv) | [100.00%](cases/9357-after-top/wasm/silhouette.tsv) | [Native review](cases/9357-after-top/native/review_001.png) · [overlay](cases/9357-after-top/native/overlay_001.png) · [WASM review](cases/9357-after-top/wasm/review_001.png) · [overlay](cases/9357-after-top/wasm/overlay_001.png) |
| 9357-page-end (3쪽) | [100.00%](cases/9357-page-end/native/silhouette.tsv) | [100.00%](cases/9357-page-end/wasm/silhouette.tsv) | [Native review](cases/9357-page-end/native/review_001.png) · [overlay](cases/9357-page-end/native/overlay_001.png) · [WASM review](cases/9357-page-end/wasm/review_001.png) · [overlay](cases/9357-page-end/wasm/overlay_001.png) |
| 9382 (4쪽) | [100.00%](cases/9382/native/silhouette.tsv) | [100.00%](cases/9382/wasm/silhouette.tsv) | [Native review](cases/9382/native/review_001.png) · [overlay](cases/9382/native/overlay_001.png) · [WASM review](cases/9382/wasm/review_001.png) · [overlay](cases/9382/wasm/overlay_001.png) |
| 9387-repro30-hwp (2쪽) | [100.00%](cases/9387-repro30-hwp/native/silhouette.tsv) | [100.00%](cases/9387-repro30-hwp/wasm/silhouette.tsv) | [Native review](cases/9387-repro30-hwp/native/review_001.png) · [overlay](cases/9387-repro30-hwp/native/overlay_001.png) · [WASM review](cases/9387-repro30-hwp/wasm/review_001.png) · [overlay](cases/9387-repro30-hwp/wasm/overlay_001.png) |
| 9387-repro30-hwpx (2쪽) | [100.00%](cases/9387-repro30-hwpx/native/silhouette.tsv) | [100.00%](cases/9387-repro30-hwpx/wasm/silhouette.tsv) | [Native review](cases/9387-repro30-hwpx/native/review_001.png) · [overlay](cases/9387-repro30-hwpx/native/overlay_001.png) · [WASM review](cases/9387-repro30-hwpx/wasm/review_001.png) · [overlay](cases/9387-repro30-hwpx/wasm/overlay_001.png) |
| 9387-repro33-hwp (2쪽) | [100.00%](cases/9387-repro33-hwp/native/silhouette.tsv) | [100.00%](cases/9387-repro33-hwp/wasm/silhouette.tsv) | [Native review](cases/9387-repro33-hwp/native/review_001.png) · [overlay](cases/9387-repro33-hwp/native/overlay_001.png) · [WASM review](cases/9387-repro33-hwp/wasm/review_001.png) · [overlay](cases/9387-repro33-hwp/wasm/overlay_001.png) |
| 9387-repro33-hwpx (2쪽) | [100.00%](cases/9387-repro33-hwpx/native/silhouette.tsv) | [100.00%](cases/9387-repro33-hwpx/wasm/silhouette.tsv) | [Native review](cases/9387-repro33-hwpx/native/review_001.png) · [overlay](cases/9387-repro33-hwpx/native/overlay_001.png) · [WASM review](cases/9387-repro33-hwpx/wasm/review_001.png) · [overlay](cases/9387-repro33-hwpx/wasm/overlay_001.png) |
| 10507 (40쪽) | [98.80%](cases/10507/native/silhouette.tsv) | [98.02%](cases/10507/wasm/silhouette.tsv) | [Native review](cases/10507/native/review_012.png) · [overlay](cases/10507/native/overlay_012.png) · [WASM review](cases/10507/wasm/review_012.png) · [overlay](cases/10507/wasm/overlay_012.png) |
| 10544 (3쪽) | [99.76%](cases/10544/native/silhouette.tsv) | [99.76%](cases/10544/wasm/silhouette.tsv) | [Native review](cases/10544/native/review_002.png) · [overlay](cases/10544/native/overlay_002.png) · [WASM review](cases/10544/wasm/review_002.png) · [overlay](cases/10544/wasm/overlay_002.png) |

Native와 WASM의 대표 PNG에서 실제 전체 배치 및 판정 라벨을 판독했다. R12의 전쪽 검증 이후 기존 단축키·운문산·HCI Poppy 회귀를 보정했다. 최종 R14의 43종 구조 비교는 모두 일치했다. 수정 조건을 소비하는 9개 입력 56쪽은 양쪽 backend에서 최종 코드로 재검증하고 같은 결과를 재사용했다. [최종 배치 및 재사용 근거](final-routing-identity.json). 차이가 집중된 #9094 그림 및 표의 RGB 경계 진단값과 공식 raw 점수를 분리하고, #10507 목차 2쪽과 선택지 38쪽, #9275 표제 1·2쪽, #9382 제2~4쪽 및 떠 있는 표가 이월되는 후속 쪽의 증적도 보존했다.

## 보호문서

Native 24종 2,632쪽은 초기 전수 검사와 슬래시 관련 대상의 재검사를 재사용했다. HCI Poppy 원본 선언을 조사해 나머지 입력이 새 규칙을 소비하지 않는 조건을 확인했다. `sample16` 세 저장본의 실제 38쪽 PNG가 마지막 후보와 재검사 결과에서 바이트 단위로 동일하며, 모두 100.00%이다. [Native 재사용 대조](protected-native-reuse.json) · [WASM 전쪽 검증](protected-wasm-validation.json). 24종 양쪽 합계 5,264쪽에서 공식 raw 보호값 하락·누락·상승은 모두 0건이다. 최종 Native와 fresh WASM에서 영향 가능 페이지 27쪽씩의 PNG와 판정값이 이전과 일치했다. sample10의 연결 그림 누락으로 발생한 첫 쪽 31.60%는 세 실제 파일을 공급해 99.96%로 복원했다. [1쪽 overlay](protected/sample10-linked/overlay_001.png) · [재사용 증거](protected/sample10-linked/audit.json).

## 기존 회귀 복원

기존 단축키 문서 7쪽(#702, #2299)과 운문산 21쪽(#9817)은 현재 기준 devel과 최종 후보의 모든 Native 및 fresh WASM PNG가 동일하다. 이관 기준은 동일 환경의 기준 출력이며, 과거 점수와 환경차를 구분한다. [최종 대조](final-routing-identity.json).

## 검증 환경과 회귀

- 전체 최소 글꼴 환경 일반 회귀 15,821건 전부 통과, 기존 skip 43건. 신규·변경 sample 15개를 보안 검사에 포함했다. 새 합성 검사의 표시 대체 조건을 정정한 뒤 전체 재실행으로 확인했다.
- CI 동일 Native Skia 라이브러리 57건 및 21그룹 220건 통과, 기여자 공개 글꼴 공통 검사 8개 통과, Studio TypeScript 및 JS 3,004건 통과(기존 skip 2건).
- Rust fmt, Native/WASM/workspace Clippy, workspace 및 release 빌드, release 라이브러리 테스트, doc test, suite 구성과 unit tier 검사 성공. 신선한 로컬 WASM 빌드는 Mac의 `--no-opt` 대체 경로를 사용했다.

[최종 로컬 검사 및 실행 근거](local-validation.json).
