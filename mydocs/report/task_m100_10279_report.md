# #10279 Native Skia 타일의 쪽 그림 기록과 병렬 재생

#536 · #8701의 후속으로 쪽별 세대가 있는 #10269 위에 쌓았다. 기준은
`e29333e7e3c4fb2d00b15a9a7a5610e9a20e93c4`, 구현은 `82dd63a5900b0f35a23c2adcae20f605d34e00ed`이다. 제출 SHA와 별도 작업 트리의
검증 결과는 PR에 기록한다.

## 작업량과 픽셀

고정 격자의 512픽셀 타일과 최대 2픽셀 여유를 유지했다. 쪽 트리를 공간 인덱스가
있는 그림으로 기록하고 필요한 부분을 타일에 그린다. 기존 직접 타일 API와 같은
창에서 RGBA 바이트를 비교했다. 매번 캐시를 비운 뒤 한 쪽 전체를 요청했다.

Linux x86_64, Rust 1.93.1, skia-safe 0.158.0의 개발 빌드에서 1배와 1.25배로
공개 문서 32쪽을 그렸다. 아래 측정은 부모의 조판 코드 충돌 보정 전 구현
`53ad85ef6f9`에서 수행했다. 재배치 전후 부모에 대해 이 묶음의 변경이 같은지
바이너리 패치로 대조했다. 직접 타일 API는 타일마다 트리를 한 번씩 재생한다.

| 공개 입력 | 쪽 × 배율 수 | 타일 | 그림 기록 | 병렬 쌍 | 기존 타일과 다른 픽셀 | 전체 쪽과 다른 픽셀 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 방송통신위원회 회의 결과 HWPX | 2 × 2 | 24 | 4 | 12 | 0 | 1,201 |
| 국립수산과학원 HWP | 4 × 2 | 48 | 8 | 24 | 0 | 25,189 |
| 서울남부 프로그램 서식 HWP | 3 × 2 | 36 | 6 | 18 | 0 | 31,455 |
| 서울서부 위임전결 HWP | 6 × 2 | 72 | 12 | 36 | 0 | 65 |
| 중첩 표 #2007 HWP | 17 × 2 | 204 | 34 | 102 | 0 | 78,995 |
| 합계 | 32 × 2 | 384 | 64 | 192 | 0 | 136,905 |

64개 화면의 총 73,146,688픽셀이 직접 타일과 일치했다. 전체 쪽에서 자른 결과와는
31개 화면에서 차이가 있었다. 기기 원점 이동과 안티앨리어싱에 따른 차이를 허용하는
[고정 격자 계약](../tech/native_skia_region.md)을 유지한다. 개별 차이의 원인은
분리 측정하지 않았다. 정확한 `RenderRegion`은 캐시가 비면 여전히 전체 쪽을 그린다.
작은 편집 창은 `RenderPatch`에서 여유를 포함한 창 크기로 처리한다.

## 제약과 판단

- [기록과 직접 대조](../working/task_m100_10279_stage1.md)에서 도형 경계와 혼합 글꼴을
  검사했다. [보관량](../working/task_m100_10279_stage2.md)은 래스터를 우선한다.
  그림 한 개와 쪽·타일을 합쳐 기본 8 MiB, 최대 64 MiB다. 큰 이미지의 예상 비용이
  기록 한도를 넘으면 직접 타일을 유지한다. 공유 자원 및 Skia 내부 할당 때문에
  이 한도는 실제 RSS와 다르다.
- [병렬 처리](../working/task_m100_10279_stage3.md)는 소유 스레드 외에 최대 한 스레드를
  사용한다. 두 번째 타일이 적중하거나 비트맵 작업량 한도 128 MiB를 넘으면 순서대로
  그린다. 스레드를 만들 수 없어도 동일한 순차 경로를 쓴다.
- [배율 전환](../working/task_m100_10279_stage4.md)은 일반 본문에서 1.25배, 0.75배,
  1배로 바꿔도 트리 재생이 누적 1회였다. 그림, 외곽선 문자와 인쇄 등은 배율을
  구분한다. 리뷰 보정에서 합성 굵기의 최소 획을 보존하려고 굵은 글자가 있는 쪽도
  배율별로 기록했다. 굵기 합성 여부는 글꼴 선택 뒤 결정되므로 실제 굵은 글꼴도
  배율 간 재사용을 포기한다. 0.75배와 2배를 양방향으로 전환해 각 배율의 첫 요청과
  재요청이 직접 타일과 일치함을 확인했다.
  낮은 배율의 미리보기는 Rust 세션에서 완성된 격자만 돌려준다.
- [취소](../working/task_m100_10279_stage5.md)는 동기 호출 사이에서 처리한다.
  [가시 쪽 탐색](../working/task_m100_10279_stage6.md)은 10,000쪽의 마지막 화면에서
  이분 탐색 비교 15회, 사각형 교차 계산 1회였다. 이전 순회는 교차 계산 10,000회였다.
- 물리 GPU, WinUI의 입력부터 표시까지 시간, 처리 시간 개선율과 프로세스 RSS는 미측정이다.
  래스터 저장 형식, 앱의 배율 선택과 GPU 표시 경로는 변경하지 않았다.

## 공개 입력 재현

별도 작업 트리에서 독립적인 `CARGO_TARGET_DIR`을 사용한다. 아래 명령은 비교 프로그램을
임시 경로에서 빌드한다. 출력 열은 문서, 쪽, 배율, 타일 수, 트리 재생 수, 병렬 쌍,
직접 타일과 다른 픽셀 수, 직접 타일과 전체 쪽 사이의 다른 픽셀 수, 전체 픽셀 수 순이다.

```bash
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0
cargo build --locked --lib --features native-skia -p rhwp
work=$(mktemp -d)
cat > "$work/probe_tiles.rs" <<'RUST'
use rhwp::{
    native_host::{NativeDocumentSession, MAX_FRAME_PIXELS},
    paint::RenderProfile,
    renderer::{
        layer_renderer::RasterRenderOptions, raster_pixels::RasterRegion, skia::SkiaLayerRenderer,
    },
    DocumentCore,
};

fn differences(a: &[u8], b: &[u8]) -> usize {
    assert_eq!(a.len(), b.len());
    a.chunks_exact(4)
        .zip(b.chunks_exact(4))
        .filter(|(p, q)| p != q)
        .count()
}

#[test]
fn sample_tiles() {
    let samples = std::path::PathBuf::from(std::env::var_os("SAMPLES").unwrap());
    let mut bad = 0;
    for name in [
        "hwpx/korean-public-institutions/kmcc-meeting-results-2026.hwpx",
        "hwp/korean-public-institutions/nifs-fisheries-climate-2024-script-free.hwp",
        "hwp/korean-public-institutions/seoul-south-program-form-2026-script-free.hwp",
        "hwp/korean-public-institutions/seoul-west-delegation-rules-2023-script-free.hwp",
        "basic/issue2007_nested_cell_pagination_42065.hwp",
    ] {
        let bytes = std::fs::read(samples.join(name)).unwrap();
        let session = NativeDocumentSession::from_core(DocumentCore::from_bytes(&bytes).unwrap());
        let direct = SkiaLayerRenderer::new().with_cache_limits(0, 0);
        for p in 0..session.document().page_count() {
            let tree = session
                .document()
                .build_page_layer_tree_shared_with_profile(p, RenderProfile::Screen)
                .unwrap();
            let view = RasterRegion {
                x: 0.,
                y: 0.,
                width: tree.page_width,
                height: tree.page_height,
            };
            for scale in [1., 1.25] {
                let options = RasterRenderOptions {
                    scale,
                    max_pixels: MAX_FRAME_PIXELS,
                    transparent: false,
                    ..Default::default()
                };
                let a = direct
                    .render_tiled_region_pixels_with_options(&tree, view, options)
                    .unwrap();
                session.clear_caches();
                let start = session.region_cache_stats();
                let b = session.render_tiled_region(p, view, scale).unwrap();
                let end = session.region_cache_stats();
                let c = session.render_region(p, view, scale).unwrap();
                let delta = differences(&a.pixels.bytes, &b.pixels.bytes);
                bad += delta;
                println!(
                    "PAGE {name} {} {scale} {} {} {} {delta} {} {}",
                    p + 1,
                    end.tile_replays - start.tile_replays,
                    end.tile_tree_replays - start.tile_tree_replays,
                    end.parallel_tile_pairs - start.parallel_tile_pairs,
                    differences(&a.pixels.bytes, &c.pixels.bytes),
                    a.pixels.bytes.len() / 4
                );
            }
        }
    }
    assert_eq!(bad, 0);
}
RUST
rustc --edition=2021 --test "$work/probe_tiles.rs" \
  -L "dependency=$CARGO_TARGET_DIR/debug/deps" \
  --extern "rhwp=$CARGO_TARGET_DIR/debug/librhwp.rlib" -o "$work/probe_tiles"
SAMPLES="$PWD/samples" "$work/probe_tiles" --test-threads 1 --nocapture
```
