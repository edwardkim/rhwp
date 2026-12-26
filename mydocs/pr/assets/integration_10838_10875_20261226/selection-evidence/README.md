# 선택 영역과 Studio 렌더러 검증

| 빌드 | 코드 SHA | rhwp_bg.wasm SHA-256 |
| --- | --- | --- |
| 최초 기준 | 87049403ba32bc0957f747955f3feed39730cb74 | 8d6cc2b677d892a8555de36d618b464a3346cbce2c5ddfc304600c3ca79187e3 |
| 통합 후보 | ea5ea3ba2784ec74f8772f3d6a2db9b094fb9148 | 5718ee17f16008fb81dbcab528261d63e3547468dd4b81f5308da8712b6412fb |

Node와 Chrome/159.0.8154.113에서 빌드별로 같은 WASM을 사용했다. Studio는 브라우저가 실제 수신한 WASM의 SHA-256을 대조했다.
기준 열은 최초 비교 시점에 고정한 빌드다.

## #10838 본문 선택과 복사

같은 HWPX 9종을 두 빌드로 열었다. Node는 동일한 문자 폭 함수를 적용했고 입력과 렌더 트리는 9종 모두 일치했다.
저장 줄 정보가 실제 줄보다 적은 문단에서 누락되던 선택 강조가 복원됐다.
[Node 검사](node.tsv)는 **54/63 → 63/63**, [Studio 정방향·역방향 드래그](studio-selection.tsv)는 **22/28 → 28/28**이었다.

| Node 문단 | 쪽별 본문 줄 수 | 기준 선택 사각형 | 후보 선택 사각형 |
| --- | --- | ---: | ---: |
| 저장 줄 1개 | 6 | 1 | 6 |
| 저장 줄 2개 | 6 | 2 | 6 |
| 8개 문단에 각각 저장 줄 1개 | 41·27·27·25 | 8 | 120 |

기준의 드래그 6건은 선택 방향과 복사 문자열이 맞아도 일부 줄에 강조 표시가 빠졌다.
후보의 드래그 28건은 시작과 끝, 선택 방향, 복사 문자열, 줄별 강조 영역과 양 끝 좌표 오차 1px 미만 조건을 모두 만족했다.
강제 줄바꿈과 표 안의 부분 선택은 양방향으로 확인했고 수식 경계는 Node에서 확인했다.
Node 표의 본문 줄 수는 각 쪽의 전체 줄 수라 부분 선택 범위와 다를 수 있다.

| Chrome Studio 선택 | 최초 기준 | 통합 후보 |
| --- | --- | --- |
| 저장 줄 1개 | [기준](images/selection-base-one.png) | [후보](images/selection-candidate-one.png) |
| 저장 줄 2개 | [기준](images/selection-base-two.png) | [후보](images/selection-candidate-two.png) |

## 실제 Studio에서 표 문서 3종 확인

두 빌드에서 같은 원본 3종의 6개 쪽을 Canvas2D와 CanvasKit으로 각각 열어 총 24개 화면을 확인했다.
Chrome에서 로컬 글꼴 권한을 허용하고 외부 웹폰트 요청을 막았다. 화면 배율 100%, DPR 1, CanvasKit 소프트웨어 표면을 사용했다.
모든 쪽에서 요청한 렌더러와 실제 렌더러가 일치했다. CanvasKit은 렌더링을 완료했고 숨은 Canvas2D 오버레이를 쓰지 않았다.
내보내기 전후에 문자 폭 측정 상태와 렌더 트리가 유지됐고 캡처한 쪽 전체가 화면 안에 있었다.

| 원 PR과 문서 | 확인한 쪽 | 대표 쪽 | 렌더러 | 전체 쪽 수 | 쪽 PNG | Studio 화면 |
| --- | --- | ---: | --- | --- | --- | --- |
| #10870 주간업무계획 | 1·2·4 | 4 | Canvas2D | 21 → 21 | [기준](images/wk-p004-canvas2d-base-page.png) · [후보](images/wk-p004-canvas2d-candidate-page.png) | [기준](images/wk-p004-canvas2d-base-studio.png) · [후보](images/wk-p004-canvas2d-candidate-studio.png) |
| #10871 음식판매자동차 영업장소 지정신청서 | 1 | 1 | Canvas2D | 2 → 2 | [기준](images/form-p001-canvas2d-base-page.png) · [후보](images/form-p001-canvas2d-candidate-page.png) | [기준](images/form-p001-canvas2d-base-studio.png) · [후보](images/form-p001-canvas2d-candidate-studio.png) |
| #10873 설계 등 용역 사업수행능력 평가 | 6·23 | 23 | Canvas2D | 26 → 26 | [기준](images/design-p023-canvas2d-base-page.png) · [후보](images/design-p023-canvas2d-candidate-page.png) | [기준](images/design-p023-canvas2d-base-studio.png) · [후보](images/design-p023-canvas2d-candidate-studio.png) |
| #10870 주간업무계획 | 1·2·4 | 4 | CanvasKit | 21 → 21 | [기준](images/wk-p004-canvaskit-base-page.png) · [후보](images/wk-p004-canvaskit-candidate-page.png) | [기준](images/wk-p004-canvaskit-base-studio.png) · [후보](images/wk-p004-canvaskit-candidate-studio.png) |
| #10871 음식판매자동차 영업장소 지정신청서 | 1 | 1 | CanvasKit | 2 → 2 | [기준](images/form-p001-canvaskit-base-page.png) · [후보](images/form-p001-canvaskit-candidate-page.png) | [기준](images/form-p001-canvaskit-base-studio.png) · [후보](images/form-p001-canvaskit-candidate-studio.png) |
| #10873 설계 등 용역 사업수행능력 평가 | 6·23 | 23 | CanvasKit | 26 → 26 | [기준](images/design-p023-canvaskit-base-page.png) · [후보](images/design-p023-canvaskit-candidate-page.png) | [기준](images/design-p023-canvaskit-base-studio.png) · [후보](images/design-p023-canvaskit-candidate-studio.png) |

[렌더러별 판정과 PNG 해시](studio-renderers.tsv) · [브라우저·로컬 글꼴 감지와 콘솔 집계](studio-environment.tsv)

`changed_rgb_pixels`는 같은 렌더러에서 최초 기준과 후보의 쪽 PNG를 대조해 RGB 값이 한 채널이라도 다른 픽셀을 센 값이다.
이 값만으로 개선이나 회귀를 판정하지 않는다. PDF 기준 일치율은 별도의 Native·fresh WASM 전쪽 Visual Sweep에서 검증한다.
신청서 화면은 원본 열기만 다룬다. 편집·저장·다시 열기 결과는 #10871 검토 자료에서 확인한다.
