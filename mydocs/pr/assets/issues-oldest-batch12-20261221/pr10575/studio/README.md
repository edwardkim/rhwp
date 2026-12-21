# 실제 Chrome Studio 부록 첫 쪽

제품 코드 `2d5c0a40f4c089d01ba5b5df393399c813b5b37c`, fresh WASM `ffb17de77b431b46c16f71502abe00030edced45c327ae1515a9f645c60c4834`. 일반 편집기의 파일 선택 경로로 1057198.hwp를 열고 로컬 글꼴 감지 API에 실제 글꼴 프로그램을 공급하는 검증 브라우저를 사용했다. 전체 Mac 카탈로그의 중복과 접근 지연을 피하고자 이 실행의 Local Font Access 응답만 해당 실제 공급 목록으로 제어했다. 제품의 글꼴 감지·준비·실제 페이지 재생 경로를 사용했다. OS 글꼴 설치 상태나 제품의 기본 옵션은 변경하지 않았다. [글꼴 프로그램 식별 정보](font-inputs.json)와 [실행 진단](results.json)을 함께 보존한다.

CanvasKit 기본 및 호환 모드의 실제 백엔드는 모두 CanvasKit 소프트웨어 표면이며 이미지 실패 0건이다. Canvas2D도 별도로 확인했다. 페이지 0의 캔버스를 정확히 지정해 표지의 부록 제목과 학교 그림이 표시되는지 판독했다.

| CanvasKit 기본 | CanvasKit 호환 | Canvas2D |
|---|---|---|
| ![기본](canvaskit-default.png) | ![호환](canvaskit-compat.png) | ![Canvas2D](canvas2d-default.png) |

화면 검증에 추가한 실제 공개 서체는 LINE Seed Sans KR [배포처](https://seed.line.me/index_kr.html), 더잠실 [배포 파일 원본 및 해시](https://koreafonts.com/fonts/the-jamsil/)와 Linux의 Noto Sans CJK KR Regular TTC 1번 face다. 글꼴 파일은 검증 로컬 자료에만 보존했다.

최종 fresh WASM에서 세 가지 실제 화면을 재출력했다. 기존 표지 PNG 3개의 SHA-256과 모두 일치하여 그림은 재사용하고 최신 실행 진단으로 갱신했다. 초기 브라우저 준비 timeout은 재실행에서 정상 완료되었다.

#10581의 3개 커밋 반영 뒤 다시 빌드한 fresh WASM에서도 표지 PNG 3개, #9866 실제 편집·재저장 결과, #10020 반복 저장 결과와 페이지 소속은 기존 검증과 동일했다.
