---
kind: reference
status: active
canonical: mydocs/tech/native_skia_culling.md
last_verified: 2026-12-07
---

# Native Skia의 보수적 viewport culling

Native raster replay는 실제 op 기하를 증명할 수 있는 단색 사각형·타원과 그 하위 트리만
현재 canvas clip 밖에서 건너뛴다. cold 고정 타일에도 같은 replay가 사용된다.
기존 `visual_bounds`는 추정값이므로 이 판정에 사용하지 않는다. 논리 node bounds가
잘못되거나 작아도 실제 도형 op에서 bounds를 다시 구한다.

회전·대칭 도형, picture pen, gradient, pattern, shadow, text, SVG 및
알 수 없는 op는 증명 범위 밖이다. 알 수 없는 자식이 하나라도 있으면 부모 전체를
건너뛰지 않는다. 그 부모 안에서 독립적으로 증명된 다른 자식은 판정할 수 있다.
그룹 자체의 affine transform은 부모 proof를 닫으며 자식은 현재 local clip을 사용한다.
skew·rotation·perspective·퇴화 CTM에서는 판정을 생략한다. clip은 bounds를 줄이는
근거로 사용하지 않아 효과나 글리프의 논리 bbox 밖 잉크를 추측해 버리지 않는다.

Screen 고정 타일과 편집 패치는 단순한 내장 PNG·JPEG 그림에도 실제 op 사각형을 사용한다.
원본 헤더를 제한된 범위만 읽으며, 자르기가 없거나 전체 원본을 명시한 경우만
허용한다. 부분 자르기, 배치 변환, 효과, 그림 채우기, 누락·외부 자원, 변환된
payload 및 자체 장치 위치를 가진 JPEG는 그대로 재생한다. 헤더가 유효해도
디코딩이 실패할 수 있으므로 대체 사각형의 획 여유를 포함한다. 단순 그림은 그 표면
밖에서 replay 중 형식 확인과 이미지 캐시 조회를 피한다. 기존 레이어 트리 생성,
일반 raster 및 Print, Direct PDF, 정적 Picture 기록의 이미지 재생은 변경하지 않는다.

f32 draw 기하와 현재 장치 배율을 기준으로 획의 한 장치 픽셀 하한, join, AA 및
인쇄 fill snapping 여유를 넉넉히 포함한다. 비유한 값이나 축약된 f32 기하는 재생한다.
증명 index는 재생마다 반복형 순회로 만들며 node/op 합산 65,536개를 넘으면 그 호출의
culling을 생략한다. 영구 캐시나 새 font/resource 소유권은 추가하지 않는다.

`SkiaLayerRenderer::with_viewport_culling(false)`는 픽셀·재생 수 대조용 탈출구다.
기본 raster 경로는 켜져 있고 Direct PDF 등 strict replay는 항상 전체를 검사·재생한다.
`LayerRenderDiagnostics::layer_nodes_culled`는 건너뛴 subtree root의 호출 수이며
후손을 방문하거나 합산하지 않는다. 기존 replay 수와 마찬가지로 paint plane별 호출이다.

Native region cache case는 off-clip subtree, 작은 배율의 최소 획과 AA,
알 수 없는 shadow, cold tile 출력 및 이미지 재생량을 대조한다. 이 계약은 최종 한컴·실물 OS/GPU
검증이나 wall-clock 개선률을 뜻하지 않는다. 실제 앱 UI는 포함하지 않는다.
