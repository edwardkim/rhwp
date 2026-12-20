# PR #9580 GTK 썸네일과 미리보기의 PNG 인코딩 대기

원 PR의 썸네일 커밋 `bba3aa6cfa`를 적용한 코드로 Ubuntu 26.04에서
`issue2007_nested_cell_pagination_42065.hwp`의 320픽셀 썸네일을
실행했다. Native GL 라이브러리와 GTK 실행 파일은 빌드됐으나, 썸네일이
3분 넘게 생성되지 않아 프로세스를 종료했다.

별도 GTK 창에서 실제 HWP와 HWPX를 열고 편집한 뒤 두 차례씩 저장했다.
썸네일에는 `gvfs` 마운트 권한 경고가 있었고, 경고가 없는
`GIO_USE_VFS=local` 환경에서도 결과 파일 없이 60초 제한에 도달했다.
멈춘 프로세스의 호출 스택은 `gdk_pixbuf_save_to_bufferv`에서
`gly_creator_create`로 이어졌다.

`8d94ea01bb`에서 추가한 GNOME Files의 다쪽 미리보기도
`thumbnail::page_png`를 사용한다. 이 함수가 Native RGBA를 흰 배경에
합성한 뒤 GdkPixbuf에 PNG 인코딩을 요청하는 과정에서 대기가 발생한다.

두 기능이 공유하는 함수에서 RGBA를 직접 PNG로 인코딩한다. Native 렌더링,
요청한 크기로 제한하는 방식, 흰 배경 합성, 썸네일 파일의 임시 저장 후 교체는
유지한다. 같은 실행 환경에서 HWP/HWPX 파일의 썸네일과 미리보기 페이지
이동을 다시 검증한다.
