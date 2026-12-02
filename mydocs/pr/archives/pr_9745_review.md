# PR #9745 검토 — 연결선의 즉시 갱신과 저장된 경로 보존

## 최종 판정

**메인터너 보정 후 승인.** 꺾은선과 곡선을 옮긴 뒤 두 저장 형식의 Native·fresh WASM 8개 비교가 모두 한컴 인쇄본과 100.00% 일치했다. 프레임 안에서 명시된 끝점만 앵커를 벗어난 경우도 확인했다.

[통합 검증 기록](../assets/turbobit-20261202/validation.json) · [보호문서 전쪽 비교](../assets/turbobit-20261202/protected-comparison.tsv)

## 접수 정보

turbobit님의 원 PR head는 `1d49fddf4e489c60ab12e7a8a6f468f53a0fe9e5`이고, 검토자는 `jangster77`입니다. 비교 기준은 `devel`의 `ca27cfa3a9faaed2829e69e8178f4fe43239fe2a`입니다. 원 PR 필수 검사인 Build & Test와 Native Skia가 모두 성공했습니다. [원 PR](https://github.com/edwardkim/rhwp/pull/9745) · [이슈 #9692](https://github.com/edwardkim/rhwp/issues/9692)

## 원 PR과 메인터너 보정

원 PR은 연결선 경로가 바뀌면 페이지 렌더 캐시를 갱신합니다. 도형 두 개와 연결선을 함께 이동했을 때는 양쪽 앵커와 여전히 맞는 꺾임점과 곡선 제어점을 보존합니다. 기준 빌드에서 꺾은선 시작점은 갱신 후에도 (150.7, 103.0)px였고 HWP·HWPX로 저장하고 다시 열어야 (146.7, 96.7)px로 돌아왔습니다.

postmelee님이 지적한 경우는 프레임·크기는 같고 명시된 끝점만 앵커와 어긋난 문서입니다. PR head의 조건은 제어점이 하나라도 있으면 검사를 건너뛰었습니다. 메인터너 커밋 `ead55c8cb9`는 명시된 양 끝 표식의 좌표를 각각 확인해 경로를 다시 계산합니다. 끝 좌표를 생략한 곡선의 안쪽 제어점은 그대로 사용합니다. [원 코드 리뷰](https://github.com/edwardkim/rhwp/pull/9745#pullrequestreview-6151061783)

## 입력과 판정 기준

공개 원본에서 연결선 위치를 바꾼 꺾은선·곡선 HWPX를 Chrome에서 열어 먼저 배치·SVG·Canvas를 읽고 갱신했습니다. 같은 호출을 반복한 뒤 HWP와 HWPX로 각각 두 차례 저장·재열기했습니다. 두 종류의 저장본은 각각 대응하는 데스크톱 한글 2020 Hancom PDF 인쇄본과 96 DPI에서 비교합니다. 판정 지표는 Visual Sweep의 2px 이웃 raw 실루엣입니다. [꺾은선 입력](../../../tests/fixtures/issue_9692/connector-stroke.hwpx) · [곡선 입력](../../../tests/fixtures/issue_9692/connector-arc.hwpx) · [원 PR의 비교 자료](../assets/issue_9692_connector_preview/README.md)

갱신 직후 꺾은선과 곡선 양 끝이 모두 (146.7, 96.7)px와 (400, 323.3)px로 돌아왔습니다. 명시적 표식만 어긋난 두 입력과 묵시적 끝점·표식만 있는 두 곡선까지 총 6개 입력에서 HWP·HWPX 두 번 저장한 제어점 검사 24건을 통과했습니다. 실제 Studio에서 곡선 1쪽을 열었을 때 기준과 후보의 화면 차이는 연결선 영역에 모였습니다. Canvas2D 1,071픽셀, CanvasKit 1,183픽셀이 달라졌습니다. [Studio 화면과 실제 렌더러](../assets/turbobit-20261202/pr-9745/studio/results.json)

고정 devel에서 꺾은선을 갱신하고 저장한 문서는 두 형식·두 백엔드에서 70.57%, 곡선은 77.48%였습니다. 오버레이에서 양 끝을 제외한 곡선의 굽는 위치가 한컴 PDF와 달랐습니다. 원 PR의 제출 수치는 여덟 조건 모두 100.00%였습니다.

## 통합 후보의 전쪽 비교

| HWP·HWPX 각 1쪽 | 기준 Native / WASM | 원 PR Native / WASM | 후보 Native / fresh WASM |
| --- | ---: | ---: | ---: |
| 꺾은선 | 70.57% | 100.00% | 100.00% |
| 곡선 | 77.48% | 100.00% | 100.00% |

코드 `b12c034fd2672ab42ad126d146db52b31b2045f1`의 Native Skia와 fresh WASM Canvas2D로 측정했다. PDF 오버레이에서 꺾은선의 가로·세로 구간 및 곡선이 휘는 위치가 일치했다. 위쪽 사각형의 오른쪽 변부터 가운데 사각형의 왼쪽 변까지 선이 이어졌다. 아래쪽 독립 사각형은 같은 위치에 남았다. [8개 비교 행](../assets/turbobit-20261202/pr-9745/comparison.tsv) · [측정에 사용한 저장본](../assets/turbobit-20261202/pr-9745/inputs)

| 곡선 HWPX 1쪽 | Native Skia | fresh WASM |
| --- | --- | --- |
| 한컴 Print와 나란히 비교 | ![Native 곡선 비교](../assets/turbobit-20261202/pr-9745/native/connector-arc-hwpx/review.png) | ![WASM 곡선 비교](../assets/turbobit-20261202/pr-9745/wasm/connector-arc-hwpx/review.png) |
| 오버레이 | ![Native 곡선 오버레이](../assets/turbobit-20261202/pr-9745/native/connector-arc-hwpx/overlay.png) | ![WASM 곡선 오버레이](../assets/turbobit-20261202/pr-9745/wasm/connector-arc-hwpx/overlay.png) |

원 PR은 기여자 공통 검사의 좁은 셀 문서 1쪽에 대해 macOS에서 99.63%, Debian에서 100.00%를 보고했다. 이번 Mac에서 같은 입력을 최종 실행 파일로 검사한 결과 Native와 fresh WASM 모두 100.00%였다.

## Merge 후 contributor PR comment 계획

병합 뒤 원 PR과 이슈 #9692에 원 기여의 미리보기 수정과 메인터너가 보완한 양 끝 표식의 판정 조건을 설명한다. 꺾은선과 곡선의 HWP·HWPX 1쪽별 Native·fresh WASM 값을 위 표와 대조한다. 실제 병합 SHA에서 각 경로의 raw·PDF·review·overlay 이미지를 인라인으로 게시하고 CI 실행, 저장 후 제어점 및 화면 검증 기록을 연결한다.
