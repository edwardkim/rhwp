# PR #9616 리뷰 · WinUI 한글 조합과 연속 삭제

## 최종 판정

**승인**

작성자 셀프 리뷰에서 제출 코드 `c3efc114ce63ee709ca0e9c0160010ffde0cac95`의 로컬 검증과 GitHub CI를 확인했다. 병합 판단에는 이 기록을 포함한 최신 커밋의 필수 검사와 병합 가능 상태를 사용한다.

## 접수와 범위

- PR [#9616](https://github.com/edwardkim/rhwp/pull/9616), 작성자 `edwardkim`, 대상 `devel`.
- 비교 기준 `fa417fbb3275912083a169f9d3facced9df16dd6`. 검증한 코드의 병합 시뮬레이션을 통과했다.
- [작성자 셀프 리뷰](../../manual/pr_review/collaborator_self_merge.md)에 따라 [접수](../../manual/pr_review/intake_and_review.md), [로컬 검증](../../manual/pr_review/local_validation.md), [시각 증거](../../manual/pr_review/visual_fixture_evidence.md), [검토 기록의 CI](../../manual/pr_review/review_only_fast_pass.md)를 적용했다.
- 조합 글자와 캐럿을 먼저 표시하고 확정 입력을 순서대로 Native에 전달한다. 준비된 한 줄은 Skia 픽셀을 옮겨 입력 폭을 확보하거나 연속 Delete를 표시한다. 여러 줄이 다시 배치되는 경우에는 상태줄에서 조합을 표시한다.

## 코드와 출력 검토

| 확인 사항 | 판정 | 근거 |
| --- | --- | --- |
| 글자 모양과 저장 보존 | 충족 | Native의 캐럿 서식과 문단의 실제 삽입이 앞 글자 모양을 사용한다. 문단 시작은 구역·단 정의 뒤의 첫 글자 모양을 유지한다. 본문과 표 셀의 여섯 위치에서 HWP·HWPX 두 차례 저장·재열기를 확인했다. |
| 조합 표시의 원점과 내용 보존 | 충족 | WinUI가 현재 페이지의 캐럿과 프레임을 함께 확인해 오른쪽 글자 픽셀을 이동한다. 확정 화면이 들어오면 임시 표시를 교체한다. 실제 Windows 검토에서 문단 중간 입력, 조합 취소, 연속 입력·Delete, 실행 취소와 두 형식 저장을 확인했다. |
| Skia 타일과 Print 소비 | 충족 | 현재 쪽과 렌더 요청 안에서 타일이 준비 정보를 공유한다. Screen 타일은 Skia의 적용된 clip이 빈 경우 재생을 건너뛴다. [타일 회귀 40건](../../../tests/cases/issue_536_native_region_cache.rs)과 Native·WASM Print 전체 대조를 확인했다. |
| 페이지 분할과 저장 줄 정보 | 비해당 | 코드 검토 범위는 입력 글자 모양, WinUI 표시와 Skia의 타일 처리다. 페이지 분할·이어받기 규칙과 저장 줄 정보의 수용 조건을 변경하지 않는다. |

## 로컬 검증

- 전체 Rust 회귀 14,326건이 통과했다. 첫 실행에서 체크아웃에 없던 파일 때문에 수행하지 못한 82건은 해당 파일을 보완하고 같은 코드 커밋에서 모두 다시 통과했다.
- Native Skia 라이브러리 4,036건과 CI와 같은 통합 모듈 21개의 195건이 통과했다. Rust 형식 검사, Native·WASM32·workspace Clippy, workspace 빌드와 테스트 목록 검사도 통과했다.
- 후보의 최적화 WASM에서 문단 시작·중간·끝의 입력 글자 모양과 HWP·HWPX 두 차례 저장·재열기를 확인했다. 공용 캐시가 처음 반환한 `devel` 바이너리는 검증에서 제외했다. 후보 소스의 실제 재컴파일과 별도 WASM 해시를 확인하고 이 패키지로 다시 검사했다.
- 독립 한컴 Print와 동일한 글꼴 공급 조건에서 Native·최적화 WASM 각각 보호 문서 2,023쪽을 검증했다. 두 소스 간 4,046행 모두 쪽별 점수와 PNG가 같고 새 하락·누락이 0건이다. 정본 하한보다 낮은 Native 175행·WASM 23행은 모두 `devel`에서 같은 결과를 확인했고 이 PR에 한해 수용했다.
- 공개 공통 보호 문서 4종의 Native·WASM 8개 결과를 통과했다. 좁은 셀의 줄 나눔과 그림 자르기 비교도 직접 확인했다.

Windows 검토본의 구성과 실측은 [#9591 작업 보고서](../../report/archives/task_m100_9591_report.md)에 기록했다. 두 실제 입력기의 기기 계측과 확정 화면 게시 p95 50 ms 목표는 [#9591](https://github.com/edwardkim/rhwp/issues/9591)에서 계속 추적한다.

## 제출 코드의 GitHub 검증

| 검사 | 결과 |
| --- | --- |
| [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/46268907305) | 성공 |
| [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/46268907319) | 성공 |
| [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/46268907320) | 성공 |
| [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/46268907343) | 성공 |
| [Proptest](https://github.com/edwardkim/rhwp/actions/runs/46268907274) | 성공 |
| [최종 CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/46271664428) | 성공 |
