# PR #10195 셀프 리뷰

2026년 12월 11일에 코드 커밋 `c0998f8269333999a8378b22008357e78b39d9b0`을 검토했다. 코드 CI의 기준은 `b18356dd5ff226e9a4f4fa746cf19d6a03c58b8c`였다. 검토 중 `devel`에 #10186과 #10196이 병합되어 기준이 `792e0a4fc7b5da7f9cfbc241ef154b4c234e28d6`으로 전진했다. 이 두 PR의 변경은 검증 스크립트, workflow와 문서에 있으며 Studio와 문서 엔진 소스는 같다. 최신 기준과의 로컬 병합 시뮬레이션에서 충돌이 없었다. [PR #10195](https://github.com/edwardkim/rhwp/pull/10195) · [#10186 검토](https://github.com/edwardkim/rhwp/blob/792e0a4fc7b5da7f9cfbc241ef154b4c234e28d6/mydocs/pr/archives/pr_10186_review.md)

## 동작과 코드

- 일반 편집기는 현재 보이는 쪽에 걸친 본문 문단을 수정하면 두 캔버스를 갱신한다. WASM이 돌려준 변이에서 영향 쪽과 문단 주소를 전달한다. 문단이 한 쪽에 들어가지 않으면 보이는 쪽을 갱신하고, 조판 이후의 논리 위치로 캐럿을 계산한다. 클릭으로 구한 좌표는 실제 hit 이동에서 사용한다.
- 짧은 본문 편집의 줄이 다음 쪽으로 넘어가도 문단 주소를 유지한다. 이미 준비한 글자 폭이 현재 글꼴 공급 세대와 일치하고 해당 문단을 모두 지원할 때 재사용한다. 편집 결과와 주소가 불명확하거나 새 글꼴 측정이 필요한 경우 기존 갱신 경로를 따른다.
- 부분 조판 편집기는 편집 응답을 기다리는 사이에 화면으로 들어온 다음 쪽의 조판 revision을 대조하고 필요할 때 새 결과를 요청한다. 이미 계산된 결과의 표시와 입력 위치가 검토 범위다. 회귀는 줄의 내용·쪽 소속, 캐럿과 현재 조판 위치의 관계 및 편집 전후 캔버스 복원을 검사한다. [구현·브라우저 대조](../../report/task_m100_10041_report.md#두-쪽을-동시에-표시할-때의-캐럿-이동)

## 로컬 검증

| 검사 | 결과 |
| --- | --- |
| TypeScript와 Studio·공용 편집기 | 2,920개 통과, 기존 건너뜀 2개. 개발용과 최적화 WASM을 사용한 Studio 배포 빌드 통과 |
| 일반 편집기의 입력·조합·삭제 | Windows Chrome 159에서 609쪽 농업직업교육 보고서의 물리 22·23쪽(인쇄 번호 6·7)을 같이 표시했다. `이` 앞에 `가나`를 넣자 본문과 둘째 글자의 캐럿이 다음 쪽으로 이동했고, Backspace 뒤 처음 쪽과 다음 쪽의 본문·캐럿 위치 및 다음 쪽의 초기 캔버스를 복원했다. 이전 보정본 `46ff8a835f`에서는 캐럿이 앞 쪽에 남아 같은 검사가 실패했다. 메인테이너도 미리보기로 동작을 확인했다. |
| 부분 조판 편집 | 글꼴·이미지 공급 지연과 편집 중 새로 보인 다음 쪽을 검사했다. 부분 조판에서 저장한 HWP·HWPX를 다시 열어 편람 383쪽과 그림 문서 11쪽을 확인했다. Delete 후 자동 저장 복구와 실제 편집을 반영한 11쪽 인쇄를 확인했다. |
| 계약과 문서 | 렌더러·CanvasKit 글꼴 계약, E2E 목록 217개, 변경 문서 링크와 공백 검사 통과 |

보고서 입력 SHA-256은 `de0e41d50fda20cee6f3b20ab5fd093b4017ea89ed13f68dc3453515599a9887`이다. 고정한 제출 커밋의 원격 원본도 이 값과 같았다. 위의 최종 브라우저 검사에서 새로 빌드한 `--release` WASM의 응답 바이트 SHA-256 `c391e6284283fab581d9812c7d95d776a3a34365a249ca303096cae2179e43c2`를 직접 확인했다. 문서는 대체 글꼴 선택을 완료한 뒤 첫 화면을 기다렸다. [보고서 원본](../../../samples/issue9833/agri_vocational_education_report.hwp) · [캐럿 회귀](../../../rhwp-studio/e2e/standard-next-page-issue10041.test.mjs)

개발용 WASM으로 609쪽 보고서를 연 검사 한 번은 첫 화면 대기 90초에서 종료됐다. 같은 코드의 최적화 빌드에서 일반 입력과 IME 회귀가 모두 통과했다. 별도로 확인한 #2214 셀 높이 검사는 동일 최적화 WASM에서 현재 `devel`과 후보 모두 첫 편집 전 938.2px로 측정되어 기존 기대값 945.9px와 달랐다. 링크 UI 보조 검사도 수정 전후 모두 표시되는 `연결 대상`과 기대값 `웹 주소`가 달라 같은 단계에서 종료됐다.

## 코드 커밋의 GitHub 검사

- Frontend 패키지와 브라우저 Canvas를 포함한 필수 `Build & Test`가 성공했다. [CI 실행](https://github.com/edwardkim/rhwp/actions/runs/48708901886)
- Canvas·PDF 비교와 CanvasKit 확인이 성공했다. #10186이 추가한 공개 보호 문서 측정의 조건은 Rust 렌더·시험 입력 변경 또는 보수적 전체 검증으로, 이 Studio 변경은 기존 frontend·render 경로에 해당한다. [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/48708901739)
- 변경 범위의 JavaScript·TypeScript CodeQL 분석, Adapter와 Proptest가 성공했다. 코드 스캐닝의 PR 비교 표시는 선택 실행에 포함되지 않은 Actions·Python·Rust 구성 3종 때문에 `neutral`이었다. [CodeQL 실행](https://github.com/edwardkim/rhwp/actions/runs/48708901781) · [코드 스캐닝 검사](https://github.com/edwardkim/rhwp/runs/149730512206) · [Adapter](https://github.com/edwardkim/rhwp/actions/runs/48708901724) · [Proptest](https://github.com/edwardkim/rhwp/actions/runs/48708901702)
- 초기 정책 컨트롤러는 job 생성 전 `startup_failure`로 종료됐다. 같은 코드 head에서 검사가 끝난 뒤 자동 실행된 최종 정책 감사가 성공했다. [최초 정책 실행](https://github.com/edwardkim/rhwp/actions/runs/48708901712) · [최종 정책 감사](https://github.com/edwardkim/rhwp/actions/runs/48713717683)

검토 판정은 **승인**이다. 이 기록을 추가한 head의 필수 검사와 병합 승인이 남아 있다.
