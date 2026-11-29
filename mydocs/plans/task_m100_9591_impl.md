# WinUI IME와 Skia 표시 지연 개선

- 이슈 [#9591](https://github.com/edwardkim/rhwp/issues/9591)
- 기준 `da166daca6031c7ee6f3f939cdb61bcbd504d7fd`
- 브랜치 `task/9591-winui-skia-input-latency`

## 기준값과 선행 분석

Windows의 동일 Native DLL에서 중첩 표 셀 조합 반영은 중앙값 216.79 ms, 화면 버퍼 생성은
360.88 ms였다. 조합이 바뀔 때마다 타일 4개를 재생했고 같은 revision의 재요청은 4개가
적중했다. `continue_ime_edit`의 문서 복원과 `did_mutate`의 캐시 무효화가 연결되어 있다.
WinUI에서 완료 문자열을 중복 적용하지 않도록 보완한 [#9502](https://github.com/edwardkim/rhwp/pull/9502)의
이벤트 순서, 이전 접미사 검증과 저장 시점의 조합 완료를 보존한다. Studio의 로컬 치환
[#3248](https://github.com/edwardkim/rhwp/issues/3248), [#3254](https://github.com/edwardkim/rhwp/issues/3254)와
재개형 조판 [#2424](https://github.com/edwardkim/rhwp/issues/2424)의 소비 경로를 검토한다.

## 구현 순서와 검증

1. WinUI의 미확정 조합을 별도 표시로 옮긴다. 조합 중 문서 revision과 Skia 화면을 그대로 재사용한다.
   OS가 준 최종 입력만 기존의 순서화된 편집 경로에 넣고 최신 화면 게시까지 표시 수명을 추적한다.
2. 확정 편집이 Skia 자원과 타일을 무효화시키는 범위를 줄인다. extent, 장치 변환, 그리기 순서와
   참조 자원이 일치하는 경우만 재사용한다. 렌더 시간이 입력 처리에 미치는 영향을 분리한다.
3. 실제 Windows IME와 이슈의 공개 중첩 표·장문 대조군에서 조합, 확정·취소, 실행 취소, 저장·재열기,
   타일 수와 픽셀, 화면 반영 시간 및 입력 순서를 비교한다. Native 저장과 조판에 영향이 있는
   단계는 Native Skia 회귀와 출력 검증을 추가한다.

실제 표시 목표는 60 Hz에서 조합 피드백 p95 33 ms 이내, 배치가 안정적인 확정 입력의 프레임
p95 50 ms 이내다. 대형 표 분할처럼 새 조판이 필요한 경우에는 어절 입력과 정확한 배치까지의 시간을
별도로 측정한다. Windows D3D12 표시는 기존 Ganesh 경로의 픽셀·수명 계약과 실측 효과를 근거로 판단한다.

## CPU 타일의 실제 clip 소비

최신 기준 `fa417fbb3275912083a169f9d3facced9df16dd6`의 #9590을 병합했다.
`cell_clip_core`가 정한 셀과 본문의 논리 clip은 Skia의 `clip_rect`·`clip_path`가 소비한다.
기존 단순 도형 culling은 글리프·그림자 등 콘텐츠 경계를 증명할 수 없는 자식을 다시 방문했다.
타일용 Screen 래스터가 받은 **실제 Skia clip**이 비었다면 해당 범위의 픽셀 기여는 없다.
타일 격자의 여유분, 변환, 여러 clip이 만나 생기는 최종 clip까지 Skia 자신의 결과로 확인한다.
텍스트의 사전 검증은 같은 불변 페이지의 타일 요청마다 한 번 수행한다.

기존 방식으로 그리는 `with_viewport_culling(false)`와 비교해 전체 타일 픽셀이 같아야 한다.
다른 타일에 있는 셀과 타일 경계를 걸치는 셀, clip 옵션을 끈 경우와 분수 배율을 확인한다.
타일 캐시를 revision 사이에서 보존하는 계약은 이 결과와 별도로 입증한다.
