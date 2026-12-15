# #10361 1단계 · 공개 입력의 사전 검사

포크의 원뿔 dcad28a8026, 사각 d40c569d434, 해치 6d39e8df292와 현재
`validate_shape_style`, `gradient_geometry` 및 Skia 재생을 대조했다.
두 색 원뿔의 0°·90° 50단, 불투명 사각 그라데이션의 지원 띠, 해치 6종은
이미 들어 있다. 연속 사각 보간과 혼합 채움, 분리되지 않은 그림자,
ArcTo·닫힌 경로의 화살촉과 퇴화한 접선은 거절을 유지한다.
14,400pt를 넘는 페이지를 임의 축소하지 않는다.

## 편람과 그림

비교 커밋 b80736852fc와 #10350 및 #10357의 `src/renderer/pdf.rs` blob은
938aad7f97b로 같다. 비교 커밋 native-skia의 release-test에서 공개
`samples/2025 행정업무운영 편람(최종).hwp`의 전체 Direct PDF 생성은
성공했다. 단일 사전 검사는 100,000개 항목 상한에 걸렸다. 다음과 같이
한 문서를 열고 쪽별로 정적 검사를 했다. 원본 인덱스는 따로 기록한다.

```rust
use rhwp::paint::RenderProfile;
use rhwp::renderer::pdf::{preflight_direct_pdf_pages, DirectPdfExportOptions};

let options = DirectPdfExportOptions::default();
for page in 0..doc.page_count() {
    let report = preflight_direct_pdf_pages(1, &options, Default::default(), |_| {
        doc.build_page_layer_tree_shared_with_profile(page, RenderProfile::Print)
    }).unwrap();
    println!("{} {} {}", page + 1, report.work_items_checked, report.is_admitted());
}
```

전체 383쪽이 통과했다. 검사 항목 합계는 128,410개이고 최대는 1,280개다.
선택 전체의 제한과 개별 쪽의 결과를 구분한다. 실제 내보내기에서는
정적 검사 외에 디코딩·글꼴·최종 기록 실패도 확인해야 한다.

- `samples/복학원서.hwp`는 1쪽 406개 항목 모두 통과했다. 실제로 배치된
  그림의 변환과 원본 PCX를 쪽 배경에 넣는 시험은 별개다.
- `samples/253E164F57A1BC6934-empty.hwp`는 두 쪽 모두
  `UnsupportedImageWatermark`로 거절됐다. 원본은 253,078 및 107,371바이트
  JPEG이며 두 그림 모두 FitToSize, RealPic, 밝기 70, 대비 -50,
  추가 opacity 1, crop 없음, resolved 없음이다.
- 합성 PNG를 쓴 검사에서 밝기 10의 흑백과 색조 없는 Pattern8x8이 각각
  `UnsupportedBlackWhiteAdjustment`와 `UnsupportedPattern8x8`로 거절됐다.
