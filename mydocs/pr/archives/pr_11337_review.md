# [PR #11337](https://github.com/edwardkim/rhwp/pull/11337) 문자 조회·줄바꿈·표 셀 갱신과 커닝 캐시 검토

## 최종 판정

**승인**. [#11260](https://github.com/edwardkim/rhwp/issues/11260)의 네 가지 개선에 대해 코드 `ef380354233516437f5eeccce037bbd7c31ef7ca`의 로컬 검사와 GitHub Actions가 통과했다. 적중 조회와 클립 호출에서 확인한 효과를 문서 전체 실행 시간으로 확대하지 않는다. 병합·후속 처리 승인을 받았으며 이 기록과 오늘할일만 추가한 최종 커밋의 검사 결과와 병합 가능 여부를 확인한 뒤 병합한다.

## 접수 정보

- jangster77의 `task/11260-render-metrics`에서 `devel`의 `13600a8811f2bd4fad1d0a6ef35e5f8b137cbca0`로 제출했다. 작성 시점에 일반 공개 PR, 별도 리뷰어 없음, 병합 가능 상태였다. 협업자 자체 검토이며 이슈를 닫는 범위다.
- 2027-01-02 02:49:57 KST jangster77의 열린 PR은 Draft 포함 0건으로 리뷰어 지정 제외 0건, 추가 비교 대상 0건이다. 후보 `ef380354233516437f5eeccce037bbd7c31ef7ca`의 `git merge-tree --write-tree`가 종료 코드 0, 충돌 없이 트리 `0f27eb23c1140c77cde70fe52f1debc7571e4cb6`를 반환했다. 제출 직전 조회와 병합 계산은 검토 작업 폴더의 `logs/open.json`과 `logs/simulation.txt`에 남겼다.
- [자체 검토](../../manual/pr_review/collaborator_self_merge.md)에 따라 접수·검토 양식, 로컬 검증, 시각 증적, 문서 전용 검사와 병합 후 처리 절차를 적용했다.

## 변경과 검토 범위

1. 한양 PUA 표와 생성기의 매핑을 유지한다. 정적 색인은 범위 밖과 누락 칸을 거르며 원래 이진 탐색과 유효한 문자 전체에 대해 일치했다.
2. 부분 갱신은 화면의 같은 좌표계에서 클립과 패치가 한 장치 픽셀 넘게 떨어진 경우에 한정한다. 변환 그룹·경로 클립 안에서는 건너뛰지 않는다. 인쇄와 전체 그리기의 경로를 보존한다.
3. 가로 문단의 폭 조각을 순서대로 더한다. 배열 경계의 양 끝에 대응하지 않는 구간은 거절하고 원래 조합·복구 절차를 유지한다. #11333을 반영하면서 공백 다음 낱말 처리와 커닝 호출부를 분리해 대조했다. #520 관련 8건과 #7418 관련 11건이 통과했다. 좌표 하드코딩, 문서별 분기, 분할 규칙이나 저장 형식 변경은 없다.
4. 커닝 측정은 적중 시 입력을 빌리고 저장할 때 소유한다. 단일 서식 및 256바이트 묶음의 나머지 처리, 서식 ID, 부호가 다른 0과 NaN을 포함한 실수의 비트 비교를 확인했다. 기존 글리프·래스터 캐시의 수명은 유지했다. [4,096자 서식 ID 교차 측정](../assets/issue_11260/lookup.tsv)에서 1차 구현 대비 조회 시간이 Windows 56.9%, Node.js WASM 56.1% 줄었다.

## 검증 입력과 결과

- [실행 방법과 측정 범위](../../working/task_m100_11260_stage1.md)의 소스 `60d817e55eb38adbc91ea960a5cb3d1585f529c3`와 코드 제출 커밋은 문서와 증적만 다르다. [원본·인쇄본·전쪽 표](../assets/issue_11260/files.tsv)를 커밋의 파일과 대조했다. 게시된 다운로드 160건과 로컬 Git 원본의 바이트가 같고 본문에 이미지 8개가 표시됐다.
- Windows SSH 기본 cmd.exe에서 관련 통합 검사 172건 통과, 3건 제외. 문서 5종 첫 쪽의 기본 출력 20건, Native Skia 10건이 각각 기준과 일치했다. [Chrome 편집 12개 조건](../assets/issue_11260/canvas.tsv)에서 클립 호출은 1,284회에서 44회로 줄었고 기준 대비 각 경로의 픽셀이 같았다. 부분과 전체 그리기 사이의 5~1,263픽셀 차이는 기존에도 있었다.
- macOS 검토 worktree에서 manifest 48/48, unit tiers, fmt, 네이티브·WASM32·전체 대상 Clippy, workspace 빌드, 스크립트 36건과 집중 검사 10건을 확인했다. 최소 글꼴 환경의 nextest에서 SVG 스냅샷을 포함해 17,240건이 통과하고 43건을 건너뛰었다. Native Skia 라이브러리 4,038건 통과·11건 제외, CI 지정 21개 모듈 235건 통과. WASM은 호스트에서 잠금 파일과 `--no-opt`로 빌드했다.

## 시각 증적과 남은 차이

독립 한컴 인쇄본과 Native Skia 및 fresh WASM을 96 DPI로 비교했다. 보호 문서 24종, 경로별 2,632쪽의 전쪽 TSV가 기준과 각각 바이트 단위로 같았다. 기준값을 수정하지 않았다.

- [법령 2쪽 Native](../assets/issue_11260/native-issue7905-review.png)와 [WASM 겹침](../assets/issue_11260/wasm-issue7905-overlay.png)에서 제4조와 날짜 주위의 줄 끝과 간격 차이는 남았고 번호와 순서는 유지됐다. 최저 일치율은 각각 98.81%, 98.82%다.
- [sample10 1쪽](../assets/issue_11260/wasm-sample10-review.png)은 연결 그림을 공급하고 로고·도식·범례를 확인했다. 농업 직업교육 보고서 101쪽의 화살표 및 196쪽 분수의 배치는 유지됐고 작은 수식과 가로선의 가장자리 차이가 남았다. 점수 보존이 인쇄본과의 픽셀 일치를 의미하지 않는다.
- GitHub Render Diff에서 직접·호환 PDF 3쪽은 최대 1.060%, Canvas 비교 3쪽은 최대 0.011%로 허용 범위였다. 브라우저·호환 PDF 참고 경고 0/4쪽, CanvasKit 전환 8/8건 통과이며 GPU 사용은 확인되지 않았다.

## 코드 CI와 남은 조건

[CI Impact Policy Controller](https://github.com/edwardkim/rhwp/actions/runs/53175941441) · [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/53175941436) · [Proptest roundtrip](https://github.com/edwardkim/rhwp/actions/runs/53175941466) · [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/53175941468) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/53175941414) · [CI](https://github.com/edwardkim/rhwp/actions/runs/53175941609)

코드 커밋에서 여섯 워크플로가 모두 성공했다. 상태 검사 34건 성공, 조건부 7건 생략을 확인했다. 문서 전용 커밋에서 실제 재사용 판정 또는 전체 실행 결과를 확인한다. 병합 후 devel 동기화, 실행 시간 자료 게시 확인, #11260에 병합 커밋 기준 증적 게시와 종료 확인, 전용 작업공간 정리가 남았다. 별도 기여자 PR은 없다.
