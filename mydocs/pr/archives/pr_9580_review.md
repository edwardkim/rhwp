# PR #9580 검토 — Linux GTK 편집기와 문서 미리보기

## 최종 판정

**메인터너 보정 후 수용 가능 — GTK 편집·저장과 썸네일·미리보기 범위의 로컬 검증 완료.**

## 접수 정보

| 항목 | 확인값 |
| --- | --- |
| PR·작성자·base | [#9580](https://github.com/edwardkim/rhwp/pull/9580) · seo-rii · `devel` |
| 원 head | `7f868e9f19ff56a867a98cb8a4aabce93e82ed67` |
| 통합 기준 | `4b1fd7c080c90345c9d8de64bc00a434eb50f53c` |
| 검토 후보 | 원 커밋 31건 적용 후 `b9cd132551`에서 PNG 경로 보정 |
| 관련 이슈 | [#8701](https://github.com/edwardkim/rhwp/issues/8701) 참조 |

## 변경과 메인터너 보정

원 PR은 공통 Native Skia 라이브러리를 사용하는 GTK 편집기와 파일 관리자 썸네일·다쪽 미리보기를 추가한다.
Ubuntu 26.04.1의 Xvfb에서 `gvfs` 경고 유무와 관계없이 기존 썸네일 프로세스가 GdkPixbuf의 PNG 인코딩에서 대기했다.
두 기능이 공유하는 함수를 직접 PNG 인코딩으로 변경해 Native의 픽셀과 흰 배경 합성을 유지했다.
같은 경고가 나오는 기본 GIO 환경에서도 종료 코드 0과 PNG 생성을 확인했다.
경고가 없는 `GIO_USE_VFS=local`의 결과와 PNG 바이트가 모두 일치했다. [원인 기록](../assets/integration_20261208_gtk_canvas_ci/9580/thumbnail-cause.md)

## 검증 입력과 결과

- Ubuntu 26.04.1 x86_64, GTK 4.22.4, Xvfb X11, 소프트웨어 OpenGL로 실행했다.
  잠금 파일을 사용한 GTK 빌드와 Clippy, 포맷, 테스트 20건이 통과했다.
- [HWP](../../../samples/hwpx/hancom-hwp/blank_hwpx.hwp)와 [HWPX](../../../samples/hwpx/blank_hwpx.hwpx) 사본을 GTK에서 열어 실제 키 입력과
  Ctrl+S로 저장했다. 앱을 다시 실행해 다시 편집·저장했고, 두 파일 각각에서 처음과 다음 입력이 모두 보존됨을
  `rhwp export-text`로 확인했다.
- [중첩 표 HWP](../../../samples/basic/issue2007_nested_cell_pagination_42065.hwp)와
  [SVG 그림 HWPX](../../../samples/issue3460/svg_picture_repro.hwpx)의 첫 쪽은 각각 227×320px의 불투명한 PNG로 생성됐다.
  GJS로 Sushi에 연결해 17쪽 문서의 1→2→1쪽을 읽었고, 쪽마다 맞는 이미지와 쪽수가 전달됐다.
  닫기 중 취소한 요청은 화면 갱신을 알리지 않았다.
- Mac 최소 글꼴 환경의 공통 Rust 회귀는 14,816건 통과, 실패 0건, 건너뜀 45건이다.
  PNG 보정은 GTK 별도 Cargo 워크스페이스에 적용했다. GTK 클라이언트 화면과 파일 처리의 검증이며
  독립 한컴 PDF에 대한 조판 판정은 적용 범위 밖이다.

[실행값·SHA-256·체리픽 목록](../assets/integration_20261208_gtk_canvas_ci/9580/validation.json) ·
[HWP 재저장 화면](../assets/integration_20261208_gtk_canvas_ci/9580/gtk-hwp-pass2.png) ·
[HWPX 재저장 화면](../assets/integration_20261208_gtk_canvas_ci/9580/gtk-hwpx-pass2.png) ·
[중첩 표 썸네일](../assets/integration_20261208_gtk_canvas_ci/9580/nested-thumbnail.png) ·
[SVG 그림 썸네일](../assets/integration_20261208_gtk_canvas_ci/9580/svg-picture-thumbnail.png)

## Merge 후 contributor PR comment 계획

GTK 편집기와 파일 관리자 미리보기를 추가해 주셔서 감사합니다. Ubuntu에서 HWP·HWPX에 실제 키를 입력해
저장하고 다시 열어 두 번째로 저장한 뒤 두 입력이 모두 보존됨을 확인했습니다.
이번 통합 검증 중 GdkPixbuf의 PNG 인코딩에서 썸네일이 멈추는 현상을 재현해, 같은 Native 픽셀을 직접
PNG로 인코딩하도록 보정했습니다. 두 형식의 썸네일 생성과 Sushi의 쪽 이동을 재검증했습니다.
병합 커밋에 고정한 GTK 재저장 화면과 첫 쪽 썸네일을 첨부합니다.
