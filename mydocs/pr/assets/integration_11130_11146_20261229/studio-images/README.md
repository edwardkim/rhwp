# Studio에서 파일을 열었을 때의 그림과 글꼴

## 일반 편집기로 연 22개 사례

`4af8a0df90`에서 같은 fresh WASM을 사용했다. 브라우저 세션에만 로컬 글꼴 권한을 허용하고 Studio에서 글꼴을 감지했다. Chrome이 1,650개 face를 열거했다. `openSampleInStandardEditor`로 파일 입력을 거쳐 초기화가 끝난 뒤 각 쪽을 Canvas2D, CanvasKit 기본 및 호환 모드로 요청했다. 두 CanvasKit 모드는 소프트웨어 표면을 사용했다. [전쪽 Visual Sweep](../claims.tsv)과 같은 입력 해시와 한컴 PDF의 96 DPI 래스터에서 2px 이웃 raw 실루엣을 측정했다.

- [인쇄 프로필](editor-print.tsv) 66건의 최저는 99.32%다. 실제 렌더러 분포는 canvas2d 28건 · canvaskit-compat 19건 · canvaskit-default 19건이다.
- [편집 화면](editor-screen.tsv) 66건의 실제 렌더러 분포는 canvas2d 28건 · canvaskit-compat 19건 · canvaskit-default 19건이다. 편집용 네 모서리 안내선도 함께 채점하면 머리말·사각 숫자·재열기 예제 각 1쪽의 9건이 98% 미만이다. [같은 9건의 인쇄 프로필](guide-differences.tsv)은 모두 100.00%였다. 사각 숫자의 CanvasKit 화면 두 건에는 안내선 외에도 글자 경계의 기준 전용 픽셀이 2개씩 있었으며 인쇄 프로필에서는 사라졌다. 안내선을 인위적으로 지우거나 영역을 잘라 채점하지 않았다.
- [글꼴 접근 차단 대조](permission-denied.json)는 다른 세션의 7개 사례 21건이다. 해당 세션은 권한과 대체 처리만 검사했다. 글꼴을 허용한 환경의 판정과 구분했다.

`loadHwpFile`로 문서를 직접 넣는 브라우저 도우미는 일반 편집기가 수행하는 `prepareDeclaredFontEnvironment`를 건너뛴다. [도우미의 화면](screen.tsv)과 [인쇄](print.tsv)는 중간 진단 기록이다. `helper_raw`에는 같은 쪽과 요청에서 이 도우미가 얻은 값을 남겼다. 로컬 글꼴에 따른 배치를 검증하려면 표준 파일 입력으로 열고 문서 글꼴 환경과 실제 렌더러를 함께 확인해야 한다.

[연금 보도자료](pension.tsv)는 도우미로 열면 휴먼명조의 굵은 글자 전진폭이 21.013px였다. 일반 편집기에서 자동으로 선택한 휴먼명조로 20px가 됐다. 같은 글꼴과 빌드에서 세 모드 모두 인쇄 프로필 2쪽 99.96%, 6쪽 100.00%였다. 조판 코드나 공급 글꼴을 이 수치에 맞춰 변경하지 않았다.

## 과업지시서와 구형 차트

[메인터너 보정 전후](comparison.tsv)는 `2815038c83`과 `4af8a0df90`을 같은 도우미로 비교했다. 과업지시서의 변환 그림을 원본 비율로 그렸다. 8쪽의 복합 그림은 직접 재생할 수 없어 두 CanvasKit 요청 모두 문서 전체를 Canvas2D로 전환한다. 도우미로 연 7쪽은 화면에서 99.75%로 종전 호환 모드보다 0.01%p 낮다. 8쪽은 호환 모드에서 1.24%였고 전환 후 99.13%다. 도우미의 인쇄 프로필은 각각 99.92%, 99.21%다. 일반 편집기의 실제 파일 열기로 다시 측정한 7·8쪽은 화면 99.84%·99.23%, 인쇄 프로필 100.00%·99.32%다.

[이전 8쪽](order-before.png) · [보정한 8쪽](order-after.png) · [구형 차트](../chart-studio)

구형 차트 역시 복합 SVG를 직접 재생하지 못한다. [요청과 선택 기록](../studio.json)의 `runtimeBackendMismatch`와 `runtimeDiagnosticsUnavailable`은 과업지시서 두 쪽과 차트 한 쪽의 두 모드에서 발생했다. 진단 도구가 반환한 실패를 CanvasKit 직접 재생 성공으로 집계하지 않았다. 전환 뒤 실제 Canvas2D 출력을 별도로 확인했다.

## 그림 7·8번의 밝기와 대비

[Canvas2D 보정 전](tone-canvas-before.png) · [보정 후](tone-canvas-after.png) · [CanvasKit 보정 전](tone-before.png) · [보정 후](tone-after.png)

검은색 표본이 Studio의 그림 레이어에서는 64, CanvasKit에서는 242였다. 두 경로 모두 한컴 인쇄본과 같은 197로 맞았다. HWP·HWPX를 세 렌더러로 그린 [화면](tone-screen.tsv)과 [인쇄](tone-print.tsv)에서 7·8행 여섯 칸의 RGB는 인쇄본과 일치하고, 전체 9행에서는 채널별 차이가 최대 1이다. 편집 화면 99.71%의 [잔여 217픽셀](tone-residual.json)은 네 모서리의 안내선이며 인쇄는 100.00%다.

[화면 표본 324개](screen-color.tsv) · [인쇄 표본 324개](print-color.tsv)
