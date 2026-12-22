# #10638 Ubuntu Qt X11 및 장치 픽셀 검증

Ubuntu `ubuntu-ted`, Python 3.12.16, PySide6 6.10.2, Xvfb 1920×1280×24에서 기준 `962a25fa1499cf9fce808042050c692f27bca713`와 원 PR의 테스트를 같은 실행 환경으로 대조했다. 기준 xcb 1배의 빈 클립보드 검사만 실패했고 후보는 성공했다. 1.5배에서는 양쪽 모두 기존 `test_actual_widget_paint_accepts_owned_frame_and_page_rect`와 `test_tile_paint_uses_actual_origin_and_clips_to_canonical_grid`가 흰색을 읽어 실패했다. 첫 확인에서 QImage 샘플 좌표만 실제 DPR로 바꾸었으나 1.5배의 흰 화면이 유지됐다. Qt의 실제 화면 DPR 1.5가 resize에서 적용되지만 미리 만든 모의 Native view의 rasterScale과 타일은 1배여서 표시 타일 키를 다시 찾지 못했다. 화면 캡처는 1320×902, DPR 1.5, 캐시된 타일 약 1MiB인 상태에서 표시 프레임이 비어 있었다. 이 두 그리기 테스트에 한해 모의 view·tile의 deviceScale와 rasterScale을 실제 창 DPR에 맞추고, 원래 512 raster pixel 경계를 논리 단위로 변환했다. 실제 이미지의 devicePixelRatio로 빨간색 검증 샘플을 물리 픽셀로 환산했다. 다른 고정 1배 타일 계획 검사는 그대로 유지한다. Native 제품 코드와 원 PR의 클립보드 검증은 변경하지 않았다.

| 환경 | 기존 기준 실패 | 원 PR 실패 |
|---|---:|---:|
| offscreen 1 | 0 | 0 |
| offscreen 1.5 | 2 | 2 |
| xcb 1 | 1 | 0 |
| xcb 1.5 | 3 | 2 |

최종 보정 후 Ubuntu offscreen 및 xcb, 1배 및 1.5배의 네 환경 모두 78/78건 통과(합계 312건). X11 빈 클립보드의 기존 실패와 고해상도 환경의 기존 두 실패를 모두 재현한 뒤 해결했다.
