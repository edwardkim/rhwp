---
kind: reference
status: active
canonical: mydocs/tech/direct_pdf_preflight.md
last_verified: 2026-12-24
---

# Direct PDF의 정적 사전검사 계약

Issue: #536, P80. `native-skia`를 활성화한 Native 빌드의
`renderer::pdf::preflight_direct_pdf`는 선택한 `PageLayerTree`들의 정적 거부 사유를
폰트 관리자나 PDF canvas를 생성하기 전에 조회한다. 실제 앱의 내보내기 UI는 이 API를
소비할 수 있지만 이 변경에는 앱 구현을 포함하지 않는다.

```rust
use rhwp::renderer::pdf::{
    preflight_direct_pdf, DirectPdfExportOptions, DirectPdfPreflightLimits,
};

let report = preflight_direct_pdf(
    pages,
    &DirectPdfExportOptions::default(),
    DirectPdfPreflightLimits::default(),
);
if report.is_admitted() {
    // 모든 정적 검사를 통과했다. 실제 export의 Result도 반드시 처리한다.
}
for issue in &report.issues {
    // 분류는 issue.reason으로 하고 message는 표시용으로 사용한다.
    let _ = (&issue.location, issue.reason, &issue.message);
}
```

## 수집 범위와 순서

문서·옵션 검사 다음에 선택한 페이지 순서로 검사한다. 각 페이지에서는 layer를
깊이 우선 전위 순회하고 leaf의 PaintOp를 원래 순서대로 검사한 뒤 페이지 크기를
검사한다. `location.page_index`는 입력 slice 기준 0부터 시작한다.
`node_index`는 각 페이지의 전위 순회 번호, `op_index`는 그 페이지 전체의 PaintOp
번호다. 페이지 크기에는 node와 op 번호가 없고, layer·clip에는 op 번호가 없다.
문서·옵션 오류는 모든 위치 필드가 `None`이다. `operation`은 `rectangle`, `image`,
`pageBackground`와 같은 PaintOp 이름이다.

한 위치의 같은 `DirectPdfPreflightReason`은 한 번만 수집한다. 서로 다른 위치의
같은 사유는 모두 유지한다. 동일 op의 회전·모서리·채우기·불투명도·획 두께처럼
독립적인 잘못된 필드는 각각 수집한다. 잘못된 색상 수·stop·상자에서 파생 shader를
생성하거나 잘못된 shaft에서 화살촉을 도출하지 않는다. 이 경우 파생 검사 대신
선행 조건의 거부 사유를 남긴다.

공개 reason enum으로 분류하며 오류 문자열을 분석하지 않는다. 기존 export도 같은
검사를 사용해 첫 번째 거부 메시지를 종전 형식 그대로 반환한다. `use the svg backend`
안내나 잘못된 좌표 때문에 전체 선택 문서의 export가 실패하는 정책을 유지한다.

## 음수 크기의 상자 (#10361)

상자의 네 값은 유한하고 f32로 옮길 수 있어야 한다. 변의 길이는 원칙적으로 0 이상이어야
하지만 아무것도 그리지 않는 상자 때문에 문서 전체를 거부하지는 않는다.

| 상자 | 음수 변 | 이유 |
| --- | --- | --- |
| 문단 좌우 여백보다 좁은 칸·단의 줄과 런 | `LayerBuilder`가 폭 0으로 올리고, 줄은 자식 글자까지 감싼다 | 조판의 남은 폭이 음수여도 재생은 글자를 상자의 원점부터 놓는다. 보이는 글자의 런도 같으며 조판 값은 바꾸지 않는다. |
| layer 묶음 | 허용 | 재생이 묶음의 상자를 읽지 않는다. 여백이 용지보다 큰 구역의 빈 머리말·꼬리말에 나타난다. |
| 보이는 글자가 없는 `TextRun`과 그런 런만 든 leaf | 허용 | 글자의 잉크가 없다. |
| 다른 경로로 만든 레이어의 보이는 글자, 그리고 그림, 도형, clip과 그 밖의 op | 거부 | 뒤집힌 상자를 어떻게 그려야 하는지 정해져 있지 않다. |

## 상한과 잘림

`DirectPdfPreflightLimits`는 다음 범위로 보정한다. 0은 각 최솟값으로 올린다.

| 필드 | 기본값 | 허용 범위 | 의미 |
| --- | ---: | ---: | --- |
| `max_issues` | 256 | 1~4096 | 저장하는 거부 사유 수 |
| `max_work_items` | 100000 | 1~1000000 | 방문한 페이지·layer·op 수의 합 |

`rhwp export-pdf --backend direct --preflight`는 `max_work_items`를 최댓값인 1000000으로
지정한다. 거부 사유 없이 작업 상한에 도달하면 지원하지 않는 문서(종료 코드 1)와 구분해
종료 코드 5를 반환한다.

실효값은 `report.limits`, 실제 방문 수는 `work_items_checked`로 확인한다.
결과 수가 정확히 상한이고 이후 오류가 없으면 `truncated`는 `false`다. 추가 오류를
발견했는데 저장하지 못하면 `limit_reached == Some(Issues)`가 된다. 다음 방문이 작업
상한을 넘으면 `Some(WorkItems)`가 된다. 두 경우 모두 `truncated`는 `true`이며
`is_admitted()`는 `false`다. 따라서 오류 배열이 비어 있어도 잘린 보고서를 통과로
판정할 수 없다. 완전한 목록이 필요하면 명시적인 상한 안에서 페이지 선택을 나누어
호출하고 각 선택의 페이지 번호를 대응시킨다.

반복자는 한 번에 모든 형제 노드를 복사하지 않으며 재귀 호출 대신 방문 깊이에
따른 stack을 사용한다. 위 상한은 보고서와 방문 수를 제한한다. 이미 메모리에 있는
단일 PaintOp의 path·text 등 전체 입력 바이트나 실행 시간의 전역 상한은 아니다.
기존 export에는 이 진단용 방문·결과 상한을 적용하지 않는다.

## 정적 통과와 실제 성공의 구분

정적 검사에는 좌표·도형 스타일·채우기·clip·지원 이미지 형식·페이지 크기와
`raster_dpi`를 포함한다. 이미지 형식은 signature로 확인하고 실제 decode는 export에
남긴다. 예를 들어 PNG signature만 있는 잘린 payload는 정적 통과 뒤 실제 export에서
`cannot decode image payload`로 실패한다. 사전검사 결과를 성공한 PDF의 증거로 쓰지 않는다.
페이지 크기는 PDF point로 변환한 실제 f32 값도 양수여야 한다. 양의 f64 값이 f32에서
0으로 사라지면 사전검사와 실제 export 모두 `InvalidPageWidth` 또는 `InvalidPageHeight`로
거부한다. 표현 가능한 작은 페이지에는 별도의 임의 최솟값을 두지 않는다.

실제 이미지 decode, 폰트 탐색·생성, 정확한 글리프 face 준비, text alternative 계약,
RawSvg 준비와 PDF recording은 기존의 strict export 경로에서 별도로 검증된다.
호출자는 `layer_trees_to_pdf*`의 `Result`를 계속 처리해야 한다. 링크·named destination
목록은 이 API의 입력에 포함되지 않는다.

검사 계약은 `tests/render_p37_direct_pdf_export.rs`의
`direct_pdf_preflight_contract`에서 합성 입력으로 보호한다. 이 검사는 실물 문서의
절대 조판 좌표나 한컴 시각 일치율을 주장하지 않는다. 최종 한컴 자료 대조, 전체 corpus,
실제 OS·GPU의 검증은 별도 후속 작업으로 남는다.

## 그림 효과와 벡터 선택 (#10361)

정적 검사는 디코더 호출 전에 허용할 입력을 좁힌다. 이미 효과 처리된
대체 데이터에는 같은 효과를 두 번 적용하지 않는다.

| 입력 | 추가로 허용하는 범위 | 실제 출력 |
| --- | --- | --- |
| 흑백 PNG | 밝기·대비 중 한쪽만 0이 아닌 경우 | 회색조와 색조를 처리한 뒤 원본 픽셀에서 임계값을 적용한다. |
| Pattern8x8 PNG | 무조정 | 크기를 바꾸기 전에 원본 격자에서 이진화한다. |
| RealPic JPEG | 자르지 않은 FitToSize 채움, 밝기 70과 대비 -50, 별도 투명도 없음 | SVG와 같은 색조로 변환하고 채움 불투명도 0.15를 한 번 적용한다. |
| PCX | 무조정 RealPic 쪽 배경 | 공통 PCX 변환을 사용한다. 손상되거나 한도를 넘는 입력은 디코드 시 실패한다. |

이진 처리의 상한은 한 변 8,192 픽셀 및 RGBA 64 MiB다. Direct PDF에서는
승인한 보정·격자 처리가 실패하면 내보내기를 중단한다. 화면용 호스트
surface는 엄격한 디코드와 별도로 기존 효과 폴백을 유지한다.

`DirectPdfExportOptions.vector_svg`의 기본값은 `false`다. `true`이면
정적 SVG 그림과 RawSvg 조각을 #10350의 벡터 기록기로 먼저 처리한다.
지원 범위 밖의 노드가 있으면 SVG 전체를 래스터로 처리한다.
RawSvg 조각은 `raster_dpi / 96`을 사용한다. 배치한 SVG 그림은 PDF 캔버스의
변환을 반영한다. 장치 격자에 맞출 수 있으면 그 픽셀 창을 쓰고, 그 밖의
경우에는 최대 확대율을 1~4배로 제한해 목적지 크기에 적용한다.
두 방식이 모두 실패하면 내보내기 오류를 반환한다. 이 옵션은 사전 검사
한도나 쪽 크기, 글꼴 선택을 바꾸지 않는다.

## 배치 그림의 원본 표본

`raster_dpi`는 PDF 캔버스가 벡터로 기록하지 못하는 효과와 RawSvg 조각의 해상도다.
배치한 그림은 여기에 해당하지 않으므로 그 격자로 다시 표본화하지 않고 원본 화소를
싣는다. 화면과 프린터에 맞춘 표본화는 PDF 뷰어가 맡는다. 한컴 Print PDF도 전송한
JPEG와 비트맵을 원래 화소 수로 싣는다. `pdf/hwpx/math-001.pdf`의 그림은 852ppi,
`pdf/hwpx/hy-001.pdf`의 그림은 100·150·838ppi의 JPEG다.

| 입력 | PDF에 싣는 데이터 |
| --- | --- |
| 색조·효과가 없는 YCbCr·회색 JPEG | JPEG 압축 바이트(`DCTDecode`) |
| 자른 YCbCr·회색 JPEG | JPEG 압축 바이트 전체. 그림 틀로 클립한다. |
| EXIF 방향이 있는 YCbCr JPEG 중 회전하지 않고 줄여 놓는 것과 회색 JPEG | 방향 값만 1로 바꾼 JPEG 압축 바이트 전체. 자른 그림도 그림 틀로 클립한다. |
| 색조·회색조 필터를 쓴 JPEG, RGB·4성분으로 부호화한 JPEG, 그 밖의 EXIF 방향이 있는 JPEG | 보이는 창의 화소를 같은 화소 수로 다시 압축한 JPEG. 회색 결과는 휘도 한 성분만 싣는다. |
| PNG와 무손실로 변환하는 그림 | 원본 화소. 색조·회색조 필터는 원본 해상도에서 한 번 적용한다. 연속 알파는 같은 크기의 `SMask`로 싣는다. |
| 흑백·Pattern8x8 | 원본 격자에서 이진화한 화소 |
| 바둑판식 채우기, 메타파일, SVG 폴백 | 종전 경로 |

- 압축 바이트를 그대로 싣는 JPEG는 자르더라도 가려진 부분이 파일에 남는다. EXIF 방향 값만 바꾼
  JPEG도 같다. 화소로 싣거나 다시 압축하는 그림은 창에 걸치는 화소만 남는다. 인쇄 전송용으로 다시
  압축하지 않은 JPEG는 메타데이터도 남는다. 내용을 지워야 하면 문서에서 그림을 먼저 고친다.
- EXIF 방향은 한컴과 인쇄 profile의 래스터 쪽이 읽는 대로 싣는다. 회전하거나 뒤집지 않은 배치에서
  자르지 않은 그림은 두 축을 모두 줄일 때, 자른 그림은 두 축을 줄이면서 한 축을 두 배 넘게 줄일 때
  저장된 순서를 쓴다. 배치가 이보다 크거나 문서가 그림을 회전하면 방향을 적용한 화소를 다시
  압축한다. 어느 profile의 PDF에도 이 인쇄 규칙을 쓰므로, 화면 profile(`screen`·`fast-preview`)의
  래스터 쪽이 돌려 그리는 사진도 PDF에서는 돌지 않는다. 자른 사진은 `high-quality`의 래스터 쪽도
  돌린다. 회색 JPEG는 모든 래스터 쪽이 방향을 읽지 않으므로 배치 크기와 관계없이 저장된 순서를 쓴다.
- 다시 압축하는 JPEG는 인쇄 profile이 전체 JPEG 채움에 쓰는 부호화와 품질(배치 폭에 따라 35~75)을
  따른다. 색이 32가지보다 적거나, 투명한 화소가 있거나, 1,334화소에 못 미치는 그림은 무손실로
  싣는다.
- 래스터 쪽은 회색 JPEG를 PNG로 정규화한다. PDF는 화소가 같은 원본 JPEG를 싣는다. Photoshop 표식이나
  ICC 프로파일이 있는 회색 JPEG는 정규화가 색을 고칠 수 있고, 끝이 잘린 회색 JPEG는 뷰어마다 다르게
  읽을 수 있으므로 정규화한 화소를 다시 압축한다.
- 여기서 원본은 PDF에 넘어온 그림이다. 인쇄 profile은 한컴과 같이 불투명한 고색수 PNG·BMP와
  JPEG를 화소 수를 유지한 JPEG로 다시 압축하고, 2024 조판은 투명 PNG에 원본 화소 크기의
  이진 마스크를 쓴다. PDF도 이 결과를 그대로 싣는다.
- 인쇄 전송의 단위는 PDF에 쓰지 않는다. 한컴 Print는 1 Mi 화소가 넘는 그림을 JPEG 띠로
  나누는데, 띠를 소수 위치에 이어 놓으면 PDF.js와 Cairo 계열 뷰어가 띠마다 가장자리를
  다듬어 경계에 바탕이 비친다. 배치마다 다른 600dpi 이진 마스크도 원본 알파로 대신한다.
  다만 한컴 Print가 투명 그림의 왼쪽과 위에서 비우는 원본 한 픽셀 미만의 띠는 클립으로
  지킨다. 1×1 반투명 PNG를 펼친 `samples/issue7535/g3_0927.hwpx`에서 눈에 띄는 차이다.
  `DocumentCore::build_page_layer_tree_for_direct_pdf`가 이 tree를 만들며, 일반 Print
  tree를 `layer_trees_to_pdf`에 넘기면 띠가 그대로 기록된다.
- 같은 그림은 쪽과 위치가 달라도 그림 캐시에 남아 있는 동안에는 한 번만 싣는다. 색 필터가 있는
  그림과 화소로 싣는 자른 그림도 필터와 창이 같으면 한 번이다. 압축 바이트로 싣는 JPEG는 창이
  달라도 같다. 배치 폭에 따라 품질이 달라진 인쇄 JPEG와 다시 압축한 JPEG는 서로 다른 그림이다.
  인쇄용 JPEG에 붙인 배치 프레임은 장치 표본화에만 쓰므로 뗀다.
- 그림 캐시는 64개, 32MiB다. 기록 중에는 화소를 펼친 결과를 보관하지 않으므로 압축 크기로 셈한다.
  필터를 쓰거나 화소로 싣는 그림은 원본과 결과가 한 자리씩 쓴다. EXIF 방향 값만 바꾼 사진은 그
  사본이 한 자리를 더 쓴다. 캐시에서 밀려난 그림을 다시 놓으면 한 번 더 싣는다. 서로 다른 회색조
  JPEG 40장을 차례로 두 번 놓으면 그림 객체가 80개, 필터가 없는 JPEG 80장이면 160개다. 144ppi로
  줄여 싣던 때에는 그림 수와 관계없이 배치마다 한 번씩 실었다.
- 144ppi 무손실 화소로 싣던 때보다 사진이 많은 문서는 작아지고, 그보다 촘촘한 그림이 많은 문서는
  커진다. `samples/` 문서 401건의 앞 30쪽을 내보내면 합계는 115.1MB에서 98.2MB로 줄지만
  18건은 10% 넘게 커진다. 가장 많이 커지는 `samples/issue6174/156661338_police_press_release.hwpx`는
  0.32MB에서 0.73MB가 된다. 커지는 그림은 다음과 같다.
  - 투명 PNG. 원본 화소와 알파를 무손실로 싣는다. 위 문서의 595×842 그림은 1262ppi다.
  - 인쇄 profile이 JPEG로 바꾸지 않는 불투명 PNG·BMP. 원본 화소를 무손실로 싣는다.
    `samples/hwpx/math-001.hwpx`의 852ppi PNG가 여기에 든다.
  - 144ppi보다 촘촘한 JPEG와 인쇄 profile이 PNG·BMP로 만든 JPEG. `samples/exam-kor-2p.hwp`는
    603ppi 회색 스캔 때문에 0.32MB에서 0.56MB가 된다. 색조·회색조 필터를 쓴 JPEG도 원본 화소 수를
    지키므로 144ppi로 줄인 화소보다 클 수 있다.
  - 자른 JPEG. 압축 바이트를 그대로 실으면 가려진 부분의 크기까지 더한다.
  - 흑백·Pattern8x8. 이진화한 원본 격자를 무손실로 싣는다.
  - 색조를 적용한 쪽 배경 그림. 배치 전에 PNG로 바뀌므로 JPEG 사진도 무손실로 싣는다.

원본 바이트·화소 수·클립은 `tests/cases/direct_pdf_original_pictures.rs`가 합성 그림과
한컴 출력 두 건으로 보호한다.

## Type 4 사각형 그라디언트

Direct PDF는 불투명한 사각형과 타원의 사각형 그라디언트 중 2~100개의
연속된 단색 띠로 표현된 입력을 허용한다. 기존 `square_gradient_geometry`의
중심, 회전축과 반변을 공유한다. 도형 경계에서 클립한 바깥색 위에 크기가
작아지는 사각형을 순서대로 칠해, 각 띠를 PDF 벡터 경로로 기록한다.

연속 보간 색, 투명 채우기, 쪽 배경과 path는 기존 거부를 유지한다.
중심은 가로·세로 각각 0~100%이고, 띠의 모서리가 f32에서 접히거나 앞 띠와
구분되지 않으면 거부한다. 타원의 경계는 타원 클립으로 보존한다.

한컴 2020 Print로 확인한 `samples/hwp3-sample11-hwpx.hwpx`의 물리 140쪽에는
50단계 모니터 화면과 100단계 표시등이 있다. Print의 독립 벡터 경로는
같은 중심에서 회전한 사각 띠를 기록한다. 도형 안쪽 색과 PDF 클립 경계는
각각의 조건을 확인하고, 사각 띠 사이의 안티앨리어싱 차이는 별도로 판독한다.

## 1픽셀보다 짧은 그라디언트 (#10361)

선형 축의 길이와 원형의 반지름은 Skia가 그라디언트를 마지막 색 하나로 바꾸는 길이인
1/32768px보다 길어야 한다. 가는 선 모양의 path나 작은 점처럼 1px보다 짧은 축도 Native
raster와 같은 shader를 PDF 셰이딩으로 기록한다. 유한성, f32에서 접힌 축과 원, 색상 수와
stop의 검사는 길이와 관계없이 유지한다.

## P81: 원형 gradient의 벡터 admission

Type 1 선형에 이어 type 2 원형을 Direct PDF에 허용했다. 배경·사각형·타원·path 모두
Native의 `gradient_paint`가 만드는 Skia radial shader를 PDF canvas에 그대로 기록한다.
결과에는 표준 PDF의 `/ShadingType 3`과 동심 시작·끝 원이 있어야 하며, 단색 대체나
전체 면의 이미지 기록은 이 계약에 포함되지 않는다. Type 4의 SkSL 사각 shader는
허용하지 않는다.

원형의 물리 중심·반경은 Native와 동일한 `gradient_geometry::radial_circle`을
소비한다. 반경은 중심에서 상자의 가장 먼 모서리까지의 거리다. 가로·세로로 각각
정규화한 타원이나 긴 축의 절반을 반경으로 사용하는 해석은 허용하지 않는다.
기존 한컴 원형 대조군의 근거는
[`verified_radial_print_geometry.rs`](../../tests/cases/verified_radial_print_geometry.rs)에서
확인할 수 있다. 이번 admission은 그 기하를 다른 PDF canvas에 기록하는 제한된 확장이다.

| 항목 | 허용 조건 |
| --- | --- |
| 중심 | 가로·세로 각각 0~100% |
| 상자 | 실제 f32 replay 사각형의 좌표·변·크기가 유한하고 비어 있지 않음 |
| 반경 | 공통 f64 기하와 f32 중심·반경이 유한하며 f32 반경이 1/32768px보다 크고 제곱이 유한함 |
| 원의 경계 | f32 중심±반경이 두 축 모두 유한하고 중심 양쪽에서 서로 구별됨 |
| 색상 | 2~4096개 |
| stop | 빈 목록의 균등 배치 또는 색상 수와 같은 유한·단조·0~1 위치 |
| f32 stop | 서로 다른 원본 위치가 같은 f32 위치로 합쳐지지 않음; 의도한 동일 위치의 hard stop은 유지 |
| opacity | 일반 도형의 기존 0~1 유한 값 계약을 유지 |
| clip | 기존 layer clip 사각형·text clip 검사를 유지 |

잘못된 중심은 `InvalidRadialGradientCenter`, 잘못된 원은
`InvalidRadialGradientCircle`로 보고한다. f32에서 사라지는 색상 구간은
`InvalidExpandedGradientStops`로 거부한다. 좌표·stop·opacity를 clamp해서 admission을
통과시키지 않는다. 그라디언트와 무늬의 혼합 및 그림자는 계속 거부한다. 단독 해치는 별도 조건을 사용한다.

`direct_pdf_radial_gradient_contract`는 PDF의 radial shading·동심 원·이미지 부재,
중심·가로세로비·hard stop·최대 색상 수·잘못된 입력·clip·opacity를 검사한다.
Native의 같은 원형 shader는 독립적인 모서리 거리 규칙의 색상과 같은 거리의 등색선,
clip 밖의 투명도와 clip 안의 alpha로 대조한다. 이 합성 계약을 실물 문서나 실제 GPU의
최종 시각 검증으로 확대해서 해석하지 않는다.

## Type 3 원뿔형 그라디언트

Direct PDF는 [한컴 2020 Print에서 실측한 범위](../../tests/fixtures/gradient/conical-print-measurement.md)의
`0°` 및 [회전 대조](../../tests/fixtures/gradient/conical-center-angle90-diagnostic.hwpx)의
`90°` 원뿔형 그라디언트를 허용한다. 두 경우 모두 두 색, `step=50`,
`stepCenter=50` 계약을 사용한다.
Native replay와 동일한 `gradient_geometry::conical_center`로 50단계의 색과 stop을
확인한다. Skia는 같은 방향별 색을 PDF의 함수 기반 셰이딩으로 기록한다.
Type 4 상수는 소수 네 자리로 기록되므로 각 RGB 채널을 원래 8비트 값에 해당하는
구간의 첫 표현값으로 공급한다. 이렇게 하면 상수를 8비트로 되돌릴 때 아래 구간의
색으로 변하는 것을 막는다.

회전 각도, 단계 수, 중간점 또는 색 배치가 해당 범위를 벗어나면
`UnsupportedGradientType`으로 보고한다. 중심이 f32로 표현되지 않거나 중심에서
시작하는 단위 선분이 한 점으로 합쳐지면 `InvalidConicalGradientCenter`로
보고한다. 이 선분은 Skia가 PDF sweep shader의 좌표계를 만들 때 사용한다.

`six_conical_print_cells_use_physical_angles_and_export_a_pdf_sweep_shader`는
기존 6쪽 HWPX의 Native 색, PDF 벡터 셰이딩 구조와 RGB 띠의 8비트 보존을
검사한다.

## 리소스 확인과 출력 옵션 (#10362)

빠른 정적 검사는 작업 수와 쪽 수 예산 안에서 진단한다. 실제 글꼴 준비,
이미지 디코드와 링크 누락까지 확인하려면 Native Skia에서
`preflight_direct_pdf_resources(&trees, &links, &destinations, &options)`를
호출한다. 선택한 쪽마다 링크 벡터가 필요하다. 목적지 배열은 비어 있거나
선택한 쪽 수와 같아야 한다. 이 검사는 일반 내보내기가 생략할 주석이나
해결할 수 없는 목적지도 거부한다. 실제 기록을 거치므로 전체 내보내기와
비슷한 작업량이 들며 파일은 남기지 않는다. 원본 글꼴과 대체 글꼴의
시각적 일치 여부, 완성된 PDF의 적합성은 별도로 확인한다.

`DirectPdfExportOptions`의 기본값은 아래 기능을 모두 끈다.

- `tagged_content`는 제목 목차가 없을 때 대응 관계를 확인한 가로 문단,
  완전한 사각 표와 그림에 구조 태그를 추가한다. 문서 코어를 거치는 경우에만
  본문의 그림 설명을 확인한다. 레이어 트리 단독 입력에서 대체 설명을
  생성하지 않는다. 제목 목차가 있는 문서는 기존 제목 태그와 책갈피를 유지한다.
- `created_at`과 `modified_at`은 각각 UTC 1년부터 9999년까지의
  초 단위 시각이다. 누락한 값은 시스템 시각으로 채우지 않는다.
- `pdf_a_metadata`는 Skia의 PDF/A-2b XMP와 sRGB 출력 조건을 요청한다.
  새 UUID가 생성되므로 고정 날짜를 주더라도 결과 바이트가 달라질 수 있다.
  PDF/A 또는 PDF/UA 적합성 판정에는 독립된 검사 도구가 필요하다.

합성 굵기에서 보이는 글리프 윤곽선을 유지하고 글자층에는 원문을 한 번
기록한다. 일반적인 CFF와 가변 글꼴은 Skia의 글꼴 기록 경로를 유지한다.

## Direct PDF와 한컴 Print 전쪽 대조

`export-pdf --backend direct --profile print`는 호환 세대를 생략하면 2022로
동작한다. 2024 인쇄본과 비교할 때는 같은 세대를 지정한다. 세대에 따라
용지와 그림의 장치 좌표뿐 아니라 조판도 달라질 수 있다.

[전쪽 대조 도구](../../scripts/visual_sweep_direct_pdf.py)는
[보호 목록](../pr/assets/visual-protected-baseline/manifest.json)에 등록된
원본과 독립 PDF의 SHA-256 쌍을 찾는다. 두 백엔드의 인쇄 조건이 일치하면
그 세대로 Direct PDF를 생성한다. 실행에는 `native-skia` 빌드의 CLI,
Visual Sweep의 Pillow·pypdfium2 및 Poppler의 `pdftotext`가 필요하다.
다음 예시는 저장소 루트에서 실행한다. `RHWP_BIN`은 검사할 실행 파일의 경로로
설정하고, 매번 새 출력 디렉터리를 지정한다.

```bash
python3 scripts/visual_sweep_direct_pdf.py --rhwp-bin "$RHWP_BIN" \
  --hwp 'samples/2025 행정업무운영 편람(최종).hwp' \
  --pdf 'pdf/2025 행정업무운영 편람(최종)-hwp-kopub-2024.pdf' \
  --out output/direct-handbook
```

- `export.json`에 CLI 응답과 글꼴 정보를 남긴다. 원본과 출력의 쪽 수,
  쪽 순서, 내보내기 완료 여부를 확인한 뒤 전쪽을 비교한다.
- `direct_pdf.json`은 실행 명령과 해시, 호환 세대, 효과·RawSvg의 래스터 해상도
  144dpi, 양쪽 PDF를 읽은 PDFium의 신원과 비교 해상도 96dpi를 기록한다.
- `silhouette.tsv`의 `silhouette_raw_match_percent`와 `direct.txt`를
  같은 입력·글꼴·세대·도구로 생성한 기준판과 비교한다. 쪽 번호는 1부터 센다.
  인쇄본과의 차이를 조사하는 보조 진단이며 Native·fresh WASM 제출 검증은
  별도로 수행한다. [편람 사례](../report/task_m100_10461_report.md)를 참고한다.
