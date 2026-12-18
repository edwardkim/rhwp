# PR #10517 리뷰 — 합친 칸의 위치 기반 가로 나누기 (#10462)

## 최종 판정

**메인터너 보정 후 수용 가능 — #10462 해결 범위의 로컬 검증 완료.**

## 접수 정보

- 원 PR [#10517](https://github.com/edwardkim/rhwp/pull/10517), @anthem82, devel, reviewer jangster77.
- 원 head `e7f94829653ea6712229875ca0262a3f6676c874`, 통합 체리픽 `62b97bac69`, 통합 기준 `0aff2078838df9bcac115b68f3d9997b5fe1884f`. 관련 이슈 #10462.

## 원 주장과 독립 구조 대조

사용자가 표 칸을 가로로 분할할 때 자르는 자리마다 열 경계를 추가하고 기존 칸의 너비와 표 폭을 보존한다. 원 PR의 9개 합성 입력이 #10462의 공개 첨부 9개와 바이트 단위로 일치함을 확인했다. [첨부 SHA-256 및 입력 대조](../assets/integration-20261218-10501-10510-10512/table-split-fixture-provenance.json) · [한컴 2022 편집 후 저장 구조값](../assets/integration-20261218-10501-10510-10512/table-split-hancom2022-values.txt). 이 자료는 모델의 열 주소·span·너비를 확인하는 구조 비교에 사용한다.

## 메인터너 보정

원 PR에서 손상된 셀의 범위가 경계 검사에서 제외되면 `plan.map` 인덱싱이 패닉하거나 0폭 경계가 병합 span을 만들 수 있고, 셀 영역 주소를 새 열 격자로 이동하지 않아 서식의 물리적 경계가 바뀐다. 위치 기반 계획의 유효 범위와 엄격한 경계 증가를 검사한 뒤 기존 실패 경로를 사용하고 셀 영역을 같은 위치에 재매핑했다. 회귀는 손상 경계·셀 영역·반복 저장 때 표 폭 보존을 추가로 검사한다. [보정 원인](../assets/integration-20261218-10501-10510-10512/table-split-maintainer-correction.md).

## 실제 API·반복 저장 검증

이전 통합 WASM은 결재 양식 1단계에서 열 9, 표 폭 44406 HU로 바뀌고 2단계에서 `셀 (6,4)을 찾을 수 없습니다`로 멈췄다. 원 이슈에 기록된 증상과 일치한다.

최종 fresh WASM의 실제 공개 API로 13개 경우를 직접 실행했다. 결재 양식 3단계의 폭은 모두 41939 HU이며 열 수 10→12→13, 다른 칸의 너비·주소·span은 한컴 2022 독립 구조값과 일치했다. 모든 경우에서 원표 및 중첩 표의 셀 구조는 HWP·HWPX 저장·재열기 후에도 일치했다. 원 PR이 명시한 offset_1·2·3의 한컴 표 바깥 폭은 각각 12099·12098·12097 HU이며 RHWP는 저장된 12000 HU를 보존한다. 해당 3건도 셀 주소·span·칸 너비는 모두 일치했다. [실제 편집·저장 결과](../assets/integration-20261218-10501-10510-10512/table-split-actual-results.json).

## 보호문서 검사 범위

기존 문서를 읽고 그리는 조판 로직을 바꾸지 않으며 편집 호출 `split_cell_into`에서만 새 분할 로직과 보정이 실행된다. 이 통합의 기존 조판 검증은 직전 6개 PR 통합 빌드에서 수행한 결과에 최종 바이너리의 동일 출력 대조를 연결한다.

## 공통 검사

최종 코드 검증 SHA `c5747177cc4cead3b305d25d86a717aa27966d77`. 최소 글꼴 격리 Mac의 전체 nextest 15,524 PASS, 0 FAIL, 43 skip. Native Skia 4,257 PASS, 0 FAIL. fmt·일반/WASM Clippy·workspace build/Clippy 및 생성 suite·unit tier 검사 통과. 최종 Native/fresh WASM 빌드와 이전 공식 릴리스 재열기, 실제 Studio 백엔드·편집 API 검사 완료. 새 인쇄본 반영 후 쪽수 검증 17건 통과. 보호문서 24종 × 2,632쪽의 Native·fresh WASM 총 5,264쪽 공식 두 자리 표시값 하락 0쪽·상승 0쪽으로 기록했다. 마지막 칸 나누기 변경은 편집 호출에만 적용하며 최종 바이너리의 대표 46쪽 PNG·TSV가 전쪽 동일했다. [공통 검증](../assets/integration-20261218-10501-10510-10512/validation.json) · [보호 전쪽](../assets/integration-20261218-10501-10510-10512/protected-validation.json) · [최종 바이너리 보호 재대조](../assets/integration-20261218-10501-10510-10512/protected-final-reuse.json). [통합 #10521 코드 head CI](https://github.com/edwardkim/rhwp/actions/runs/50338798955)와 [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/50344404321)를 포함한 34개 상태 성공, 6개 생략, 실패 0개. 정확한 원격 검증 SHA는 [코드 CI 증적](../assets/integration-20261218-10501-10510-10512/ci-code-head.json)에 고정했다. 문서 trailing head의 검사와 병합 확인을 이어간다.

## 병합 후 처리

통합 PR의 최종 병합 SHA에 고정된 개별 검토 및 실제 증적 링크를 원 PR 정식 리뷰로 게시한다. 연결된 해결 이슈와 원 PR의 리뷰 요청·종료 상태를 확인한다.
