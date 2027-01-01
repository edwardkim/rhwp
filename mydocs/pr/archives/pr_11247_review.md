# PR #11247 리뷰 — 첫 문단에 개체가 있는 여러 문단 붙여넣기와 마지막 캐럿 위치

## 최종 판정

**메인터너 보정 후 수용 가능 — #11240 해결 범위의 로컬 검증 완료.** 마지막 문단의 개체까지 반영한 논리 위치에 캐럿을 두도록 보완했습니다. 문서 내부 붙여넣기와 실행 취소·다시 실행을 검사했습니다.

통합 PR의 원격 CI와 병합 결과는 별도로 기록합니다.

## 접수 정보

| 항목 | 기록 |
| --- | --- |
| 원 PR·작성자·대상 | [#11247](https://github.com/edwardkim/rhwp/pull/11247) · @anthem82 · devel · 일반 PR |
| 검토 head의 원 PR 규모 | 1커밋 · 변경 파일 6개 · +318 / −3줄 |
| 원격 기록 | 2027-01-01 00:02:10 KST · OPEN · 병합 상태 `clean` · 리뷰어 @jangster77 |
| 원 PR의 당시 검사 | 성공 33 · 건너뜀 7 · 실패 0 |
| 원 base → 검토 head | [`d30c1f2120`](https://github.com/edwardkim/rhwp/commit/d30c1f2120f82746d8bc52e6a9ee5d5eec6c6d76) → [`a0d7398aa4`](https://github.com/edwardkim/rhwp/commit/a0d7398aa40cc2344eaff6a011b6dd017f9462ac) |
| 누적 체리픽 직후 | 11건 중 9번째 · [`a1ada52c88`](https://github.com/edwardkim/rhwp/commit/a1ada52c88f9681b0439f877cbd45e61ab93d872) |
| 비교 기준 devel | [`43babb2e50`](https://github.com/edwardkim/rhwp/commit/43babb2e501b1eccf084cdfd49b014925fb36baa) |
| 제품 보정 → 회귀·입력 추가 | [`a41f53562a`](https://github.com/edwardkim/rhwp/commit/a41f53562a7feb8d7c42f528d42a88f3d1be908f) → [`d726da6ad8`](https://github.com/edwardkim/rhwp/commit/d726da6ad8c780cd4dc954d932379546e9041f8c) |
| 통합 검증 대상 | [`433d1be0f7`](https://github.com/edwardkim/rhwp/commit/433d1be0f729e59726faaa54cb5aa686b4f6418a) · 회귀 [`93681000e5`](https://github.com/edwardkim/rhwp/commit/93681000e53e1a7d37466c907396353ed6e7bb0f) · Native 수식 [`cafec37dfc`](https://github.com/edwardkim/rhwp/commit/cafec37dfcc13e31e1951c28c0c5687dfd09f0fc) |
| 관련 이슈 | 통합 PR에서 종료 · [#11240](https://github.com/edwardkim/rhwp/issues/11240) |

## 변경과 검토 범위

여러 문단을 복사했는데 첫 문단에 개체가 있으면 뒤 문단이 빠지는 문제를 원 PR이 해결합니다. 기여자가 남겨 주신 마지막 문단의 개체 조건에서는 이어 쓰는 위치가 어긋나므로, 기존 글자 위치와 개체를 포함한 캐럿 위치를 함께 반환하도록 보완했습니다.

`paste_control_native`는 복사한 문단이 여러 개일 때 `paste_internal_logical_native`에 전체 범위를 전달합니다. 한 문단의 개체만 붙일 때는 별도 문단과 `controlIdx`를 돌려주는 기존 처리를 유지합니다. [Rust 검사](../../../tests/cases/paste_paragraphs_with_object.rs)는 표·그림·인라인 도형·떠 있는 도형의 위치와 본문 순서를 HWP·HWPX 재열기 전후로 대조합니다. [Studio 검사](../../../rhwp-studio/e2e/paste-paragraphs-with-object.test.mjs)는 복사 양 끝이 본문인지 확인한 뒤 붙여넣기, 실행 취소와 다시 실행, 이어 쓰기를 구분합니다.

## 통합 보정과 이유

관련 조정 커밋 · [`afb02cc1a6`](https://github.com/edwardkim/rhwp/commit/afb02cc1a64f452d4e0b7ab620233d3b2ad24c76)

마지막 문단에서 ‘셋’과 ‘째’ 사이에 인라인 표를 넣으면 글자 수는 2이지만 개체를 포함한 논리 길이는 3입니다. 기존에는 붙인 뒤 `x`를 입력하면 ‘셋x째곳’이 됐습니다. `afb02cc1a6`은 원래 받는 문단의 오른쪽 조각을 합치기 직전에 논리 길이를 구해 `charOffset=2`와 `logicalCharOffset=3`을 함께 돌려줍니다. Studio는 논리 위치가 있을 때 우선 사용해 ‘셋째x곳’이 되도록 했습니다. 셀 안 붙여넣기와 외부 HTML 반환 규약은 유지합니다. [재현과 선택 범위](../assets/open_20261231/11247-analysis.md)

후속 검사 커밋은 [기존 Studio 복사·붙여넣기 검사](../../../rhwp-studio/e2e/copy-paste.test.mjs)도 포함합니다. 이 파일과 원 PR의 개체 포함 붙여넣기 검사를 함께 보되, 실제로 실행한 검사명과 개수를 별도로 기록합니다.

## 검증 입력과 결과

[통합 검증과 재사용 범위](../assets/open_20261231/README.md) · [쪽별 결과](../assets/open_20261231/pages.tsv) · [원 PR 동일 조건 대조](../assets/open_20261231/originals.tsv) · [확대 판독 자료](../assets/open_20261231/details.tsv)

관련 보정 커밋은 [`afb02cc1a6`](https://github.com/edwardkim/rhwp/commit/afb02cc1a64f452d4e0b7ab620233d3b2ad24c76)입니다.

마지막 문단의 개체 뒤에 다시 입력할 때 텍스트 중간으로 이동하는 경우를 보완했습니다. Chrome의 paste-paragraphs-with-object 검사를 실행했습니다. 같은 DataTransfer를 사용한 이벤트와 실제 운영체제 간 클립보드 교환은 구분하며, 후자는 확인 범위 밖입니다.

## 조판 원칙 준수 검토

**비해당.** 이 PR의 변경은 클립보드 분기와 편집 명령의 반환 위치에 한정된다. 조판·그리기 규칙과 기준 인쇄본은 바뀌지 않는다. 본문·개체 수와 논리 위치, 이어 쓰기와 저장·재열기 결과는 기능 검증에서 별도로 다룬다.

| 검토 항목 | 범위와 검토 근거 | 판정 |
| --- | --- | --- |
| 제출 전 로컬 검증과 PR 상태 | 검토 head의 공개 API·Studio 실행 로그와 최종 상태 | 충족 |
| 기존 이슈·해결 PR의 선행 분석 | #11240의 첫 개체 누락과 마지막 개체의 이어 쓰기 위치 | 충족 |
| 구현 근거와 일반성 | 클립보드에 든 문단 수와 단일 개체 반환 형식 | 충족 |
| 측정·배치 일관성 | 개체의 측정·배치식은 변경하지 않음 | 비해당 |
| 리베이스 반영 PR의 기능 보존 | #11258 뒤 Studio 이벤트와 공통 로그 모듈 동작 | 충족 |
| 최종 출력 소비 계약 | 편집 반환 위치를 Studio와 공개 API가 같은 의미로 사용 | 충족 |
| 분할·이어받기 계약 | 쪽 분할과 표 조각을 변경하지 않음 | 비해당 |
| 줄 소속과 점유 높이 | 기존 조판기를 그대로 사용하며 붙여넣기 범위는 별도 확인 | 비해당 |
| 사례와 증거의 독립성 | 공개 API와 실제 Studio 이벤트에서 복사 범위 확인 | 충족 |
| 기준값 변경 | 시각 기준이나 허용치를 조정하지 않음 | 비해당 |
| 회귀 추가·변경의 선행 조건 | 텍스트·개체·캐럿과 저장·재열기의 보정 전후 대조 | 충족 |
| 90% 통과 후 확대 판독 | 인쇄 결과를 변경하는 조판·그림 코드가 없음 | 비해당 |
| 주장과 검증 범위 | 본문, 셀 경계, OS 간 실물 클립보드 범위를 구분 | 충족 |

## 시각 증적과 남은 차이

### 검토한 항목과 판정 기준

- 개체 없는 문단, 표·그림·인라인 및 떠 있는 도형, 첫 문단·끝 문단·양 끝 문단에 개체가 있는 경우를 구분합니다. 문서 첫머리 복사 시 구역 설정 중복 및 불필요한 쪽 추가도 확인합니다.
- 편집 결과와 저장·재열기에서 문단 순서·텍스트·개체 수를 대조합니다. Studio 13건은 선택 양 끝이 본문인 상태에서 실행 취소·다시 실행과 이어 쓰기 위치를 확인합니다.
- 한 문단 개체, 셀 안, 외부 HTML의 기존 반환 규약을 유지해야 합니다. Mac 헤드리스의 동일 DataTransfer 경로와 운영체제 간 클립보드는 별도입니다.

클립보드의 문단 선택과 캐럿 위치는 인쇄 유사도로 판정할 수 없습니다. 한컴 PDF나 전쪽 점수를 이 PR의 근거로 사용하지 않습니다. 문단·개체 수, 붙여넣기 결과와 이어 쓴 텍스트, 실행 취소·다시 실행, 저장·재열기를 별도로 검사했습니다.

## Merge 후 contributor PR comment 계획

병합하면 검토한 원 head에 한국어 존댓말로 정식 COMMENT 리뷰를 남깁니다. 통합 PR, 병합 SHA와 CI URL, 보정 사유와 검사 결과를 연결합니다. 게시 후 API로 본문과 표시 상태를 확인하고 개인·팀 리뷰 요청과 원 PR 상태를 정리합니다. 연결 이슈는 각각의 해결 근거를 확인한 뒤 결과를 남깁니다.

> 첫 문단에 개체가 있으면 뒤 문단이 사라지는 문제를 고쳐 주시고, 마지막 문단의 캐럿 문제도 알려 주셔서 감사합니다. 말씀하신 조건대로 마지막 문단에 표를 넣어 보니 이어 쓴 글자가 ‘셋째’ 중간에 들어갔습니다. 기존 글자 위치를 유지하면서 표를 포함한 논리 위치도 전달해 붙인 내용 바로 뒤에서 입력하도록 보완했습니다.
