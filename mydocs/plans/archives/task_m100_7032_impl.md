# #7032 구현계획서 — 빈 셀 문단의 가시 소유권과 줄 진행

- 이슈: https://github.com/edwardkim/rhwp/issues/7032
- 작성일: 2026-09-11 (KST)
- 브랜치: `task_m100_7032`
- 선행 조사: [Stage 1](../../working/archives/task_m100_7032_stage1.md), commit `1d70bbb18`
- 상태: **Stage 2 구현 및 Stage 3 전체 nextest 9,490 PASS / 0 FAIL / 46 skipped, lint·Native Skia·Docker WASM 완료. Stage 4 최종 보고·PR 준비 완료, 제출 승인 대기.** [결과보고서](../../report/archives/task_m100_7032_report.md)와 [Stage 4](../../working/archives/task_m100_7032_stage4.md)를 따른다. clipping 원본 부재·Docker 산출물 직접 시각 판정·통합 후 검증 경계는 유지하며 전체 작업 종료는 아니다.

## 1. 확정한 수정 원리

빈 문단의 존재와 현재 페이지에서의 소유권은 `ComposedLine` 벡터의 길이가 아니다.
파서가 보존한 실제 문단을 현재 셀이 소유하면 글자가 없어도 문단의 줄 진행을 소비한다.
실제로 다른 쪽에 속한 문단은 진행도 노드도 소비하지 않는다.

현재 HWPX가 정상인 이유는 빈 문단에 저장 줄 정보가 있어 기존 루프를 통과하기 때문이다.
HWP에도 줄 레코드를 임의 주입하지 않고 같은 문단 의미를 기존 fallback으로 배치한다.
확장자, 샘플 이름, `직렬`, 1416/18.88/254.2 고정값 분기는 만들지 않는다.

## 2. 파일별 최소 변경

| 파일 | 변경 내용 |
| --- | --- |
| `src/renderer/layout/table_partial.rs` | 실제 빈 문단의 소유 여부를 skip 이전에 판정. uncut 및 선택된 cut 문단을 기존 `layout_composed_paragraph` fallback으로 연결. visible-last, split 판정, 부분 콘텐츠 높이에서 같은 의미를 사용 |
| `src/renderer/layout/table_layout.rs` | 필요한 최소 가시성/빈 문단 메트릭 helper를 layout 내부로 제공. 기존 CellUnit 원장을 재사용하며 유닛 생성·page-break 정책을 전역 변경하지 않음 |
| `src/renderer/layout/paragraph_layout.rs` | 기존 빈 문단 fallback 재사용. focused 결과에서 셀 마지막 빈 문단이 trailing spacing을 중복 소비하면 cell context·마지막 가시 문단 조건에 한해 기존 측정 계약과 맞춤 |
| `tests/cases/issue_7032_cell_empty_paragraph_flow.rs` | 실제 HWP/HWPX 회귀와 소유 경계 반례. 새 source 내 unit test, generated suite/manifest 및 Cargo target 추가 없음 |

파서, serializer, style resolver, 전역 composer는 변경 대상이 아니다. Fixed /2 해석은 이미
올바르므로 유지한다. 세로쓰기와 HWP3 정책을 확장하거나 중첩 표/그림의 기존 특례를 수정하지 않는다.

### 소유권과 메트릭의 판정

1. 대상은 실제 문단이며 텍스트가 비거나 종료/공백뿐이고 controls가 없으며 저장 줄 정보가 없는
   경우다. `char_count=0` 등의 누락/무효 상태는 기존 의미와 구분한다. 실제 합성 줄이 이미 있는
   문단까지 별도 빈 줄을 하나 더 만들지 않는다.
2. `cut_units=None`: 온전한 셀의 해당 문단은 현재 조각 소유다.
3. `cut_units=Some`: 기존 CellUnit 창에 해당 빈 문단의 콘텐츠 atom이 있는지를 확인한다.
   줄 범위 `(0,0)` 또는 벡터 길이만으로 선택/미선택을 역추정하지 않는다. control/gap unit을
   빈 문단으로 오인하지 않는다. cut 유닛을 다시 생성하거나 임의의 경계로 나누지 않는다.
4. 선택된 빈 문단은 기존 문단 배치 함수에서 빈 TextLine/TextRun 및 캐럿을 생성한다.
   y만 가산하고 편집 노드를 누락시키는 구현은 하지 않는다.
5. 가시 콘텐츠 높이·마지막 문단·split 여부도 같은 소유권을 사용한다. 빈 atom `(0,1)`을
   물리 줄 수 0과 비교해 가짜 split으로 Top 정렬시키지 않는다.
6. 빈 줄의 메트릭은 기존 글꼴·해소된 줄간격·문단 전후 간격과 셀 마지막 줄 계약에서 가져온다.
   일반 셀과 partial 셀에 서로 다른 상수를 두지 않는다. helper 추출이 필요하면 기존 동작을
   먼저 보존한 뒤 이번 소비자만 연결한다.

## 3. 구현·검증 절편

### R1 — 실제 표와 반복 제목 셀

- 현재 코드에서 HWP 첫 셀의 빈 문단 노드 누락 및 글자 y 차이를 실패로 드러내는 테스트를 먼저 작성한다.
- HWPX의 저장 줄/정상 배치, HWP의 두 문단·스타일 보존을 별도로 검사한다.
- 온전한 셀의 소유권을 교정해 기존 fallback을 호출한다. 일반 셀 경로와 같은 메트릭인지 확인한다.
- 첫·후속·마지막 페이지의 빈 문단/`직렬` 상대 위치, 셀 높이, 6쪽, 반복 제목행과 대각선을 검사한다.
- HWP와 HWPX 동일 페이지의 SVG·한컴 PDF 비교 자료로 메인테이너 시각 판정을 요청한다.

### R2 — 실제 cut 및 반례

- cut 창 앞/뒤의 빈 문단, 창 안 빈 문단, 마지막 가시 빈 문단, 두 개 이상 연속 빈 문단을 검사한다.
- 미선택 문단은 y·캐럿·노드를 소비하지 않고, 선택된 문단은 정확히 한 번 소비해야 한다.
- 가운데/위/아래 정렬, 문단 전후 간격, Percent/Fixed 메트릭을 기존 계약에 맞춰 검사한다.
- control-only 표/그림, 저장 줄 정보, HWPX의 정상 형상은 변경되지 않아야 한다.
- 내부 IR 변형은 소유권 계약의 단위 검사로만 사용한다. 만든 파일을 한컴 정답지로 주장하거나,
  작은 용지에 억지 분할한 결과를 독립적인 실패 판정으로 삼지 않는다.

R1만 통과했다고 전체 구현 완료로 보고하지 않는다. R2에서 확인된 문제도 이번 승인 범위 안의
빈 문단 소유권 문제이면 처리한다. 표 페이지네이션 자체의 정책 변경이 필요하면 원인·영향을 보고하고
계획 변경 승인을 받는다.

## 4. 회귀·시각 검증 및 완료

focused 회귀는 #2146(선언 높이), #7028(대각선), #6110(control-only 그림), #6660(개체 높이
중복 가산 방지), #6035(셀 페이지 경계), #2279(셀 측정)를 우선 재사용한다. 실행 target은 review
worktree에서 현행 manifest로 확인하며 fixture 누락·0건 실행을 통과로 간주하지 않는다.

정답 근거는 메인테이너가 정상 판정한 HWPX와 기존 한컴 PDF, 원본 문단·해소 스타일다.
수정 HWP와 수정 전 HWPX는 상대 줄 진행 1416 HU에 해당하는 18.88px(96 DPI)가 일치해야 하되,
실제 테스트는 원본 값/독립 예상식으로 계산한다. 전체 HWP/HWPX 문서를 무조건 같은 IR·픽셀로
만들 것을 요구하지 않는다.

시각 검증 후 Stage 3에서 승인된 전체 로컬 회귀 및 AGENTS.md/local_validation.md §4.3의
순차 Rust lint·workspace 검증, Docker WASM 빌드를 수행한다. 동일 WASM으로 두 파일을
Studio에서 다시 판정한다. 준비된 review worktree에서만 suite를 생성하고 source PR에는
`tests/cases/` 원본만 포함한다. 전체 회귀·원격 push·PR·병합은 각 승인 게이트를 유지한다.
