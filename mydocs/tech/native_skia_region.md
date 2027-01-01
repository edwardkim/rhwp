---
kind: reference
status: active
canonical: mydocs/tech/native_skia_region.md
last_verified: 2026-11-29
---

# Native Skia region rendering

With `native-skia`, `SkiaRegionPlan::new(page_width, page_height, region,
options)` validates a request without constructing a renderer, allocating a
bitmap, discovering fonts, or replaying a page. Page and region coordinates are
logical CSS pixels; `options.scale` maps them to the device-pixel grid.

```rust,ignore
use rhwp::renderer::skia::SkiaRegionPlan;

let plan = SkiaRegionPlan::new(tree.page_width, tree.page_height, region, options)?;
let origin = (plan.origin_x(), plan.origin_y());
let output_bytes = plan.output_bytes();
let simultaneous_bitmap_bytes = plan.peak_bitmap_bytes();
let output = renderer.render_region_pixels_with_options(&tree, region, options)?;
assert_eq!((output.origin_x, output.origin_y), origin);
assert_eq!(output.pixels.bytes.len(), output_bytes);
```

The output encloses the request: left/top use floor and right/bottom use ceil
after scaling. `intersection()` returns exclusive page-pixel copy bounds or
`None` for a wholly off-page request. Output pixels outside the page retain the
requested transparent, white, or explicit opaque background.

Exact requests retain the page's device origin and transform. Even an integer
translation can change Skia antialiasing. A one-shot Screen replay may omit
trailing rows and columns when the renderer can preserve every clip or ink
extent that reaches the guarded window. The proof uses the actual rectangular
clips and conservative bounds of supported untransformed shapes. Solid paper
fills are local. Estimated text boxes cannot establish visibility.

Unbounded drawing outside these clips, unsupported transforms, a request
reaching the bottom-right corner, and other profiles use a complete raster.
The allocation-free plan always budgets the full page. Neither its resource
limits nor the pixel windows change.

Limits apply independently:

| Quantity | Limit |
| --- | --- |
| Output dimensions/pixels | `options.max_dimension` / `options.max_pixels` |
| Working page dimensions | 16,384 per axis |
| Working page pixels | 16,777,216 |
| Working N32 + output RGBA | 128 MiB |
| Scaled page extent and absolute window endpoints | 2²⁴ pixels |

A wholly off-page request has zero working bytes; output and coordinate limits
still apply. Output geometry/limits are checked before working-raster limits.
The bitmap accounting excludes Skia intermediates, renderer caches, caller-owned
buffers, and total process memory. Preflight success is not an allocation or
render-success guarantee.

`tests/cases/skia_region_plan.rs` covers the allocation-free boundaries and
agreement with real output buffers. `tests/cases/issue_536_native_viewport.rs`
checks exact crop pixels for antialiasing, groups, clips, gradients, and effects.
These synthetic contracts do not replace independent Hancom visual comparison.

## Repeated regions from an immutable page

`SkiaLayerRenderer::prepare_page_for_region(&tree, region, options)` returns the
first region and `Option<PreparedSkiaPage>`. An intersecting request rasterizes
once at the original full-page device origin; the returned snapshot owns an
immutable N32 image independently of the renderer/tree. The mutable surface is
released before returning, so later reads cannot trigger its copy-on-write.
There is no additional full-page RGBA copy. A wholly off-page first request
returns its clear output without a snapshot or replay.

`PreparedSkiaPage::render_region(region)` validates each window using the same
options and region plan, then copies its exact pixels without replay or
resampling. `retained_bytes()` reports the N32 image storage. Retained N32 plus
each new output RGBA must fit 128 MiB, including wholly off-page requests.
Existing caller-owned output buffers and Skia intermediates remain outside this
bitmap accounting. The snapshot does not establish a cross-thread/GPU contract.

## 선택적 고정 격자 타일 경로

`SkiaLayerRenderer::render_tiled_region_pixels_with_options`와
`NativeDocumentSession::render_tiled_region`은 전체 페이지 working raster 한도를
넘는 페이지에서 작은 영역을 렌더링합니다. `SkiaTilePlan::new`는 bitmap을 할당하지
않고 영역·출력·메모리를 검증하며, 필요한 타일 수를 보고합니다.

페이지를 장치 픽셀 512칸의 고정 격자로 나누고, 요청 영역과 만나는 타일마다 전체 paint
순서를 재생합니다. 각 타일은 두 픽셀 guard를 포함하며, scaled page의 정수 경계로만
잘립니다. 타일의 원점·변환·크기는 요청 창과 독립적이므로 겹치는 창은 같은 타일 픽셀을
읽습니다. 음수·페이지 밖 padding에는 기존 투명·흰색·지정 배경 정책을 적용합니다.

한 번에 expanded N32 working 타일 하나만 할당합니다. 최종 RGBA 출력과 최대
`516 × 516 × 4` bytes의 보수적인 working 한도를 합산해 128 MiB를 검사합니다.
Native session은 기존 전체 페이지 snapshot도 합산하며 필요할 때 LRU 항목을 먼저
제거합니다. 완전히 페이지 밖인 요청은 타일 할당·replay를 하지 않습니다. 이 수치는
renderer 자원·Skia 중간 surface·호출자가 보관하는 이전 출력을 제외합니다.

이 API의 타일 픽셀 계약은 별도입니다. Skia의 장치 원점 이동에 따라 AA·부동소수점
반올림이 달라질 수 있으므로 전체 페이지 crop과의 무조건적인 일치를 보장하지 않습니다.
두 픽셀 guard도 임의 filter 범위를 보장하지 않습니다. 기존 exact-crop API와 snapshot
cache는 전체 페이지 계약을 유지합니다. 캐시가 없는 타일은 전체 tree를 재생하므로
subtree culling이나 처리 속도·GPU·프로세스 RSS 개선을 완료한 것으로 해석하지 않습니다.
Native 세션의 재방문 타일 보존은 아래 공유 캐시 계약을 따릅니다.

```rust,ignore
let plan = SkiaTilePlan::new(tree.page_width, tree.page_height, region, options)?;
let pixels = renderer.render_tiled_region_pixels_with_options(&tree, region, options)?;
assert_eq!(pixels.pixels.bytes.len(), plan.output_bytes());
```

집중 회귀는 단일 타일과 전체 페이지의 일치, 분수 배율의 AA·gradient·clip 경계에서
겹치는 창의 일치, 마지막 페이지 픽셀·배경·padding, 실제 picture cache hit와 비활성
경로의 일치, 큰 페이지·고배율 Native frame을 검사합니다. region plan case는 메모리
할당 전에 큰 페이지 허용·타일 수·출력과 working 합산 한도의 거부를 검사합니다.

## 편집 직후 한 줄 표시

`renderPatch`를 제공하는 Native 세션은 커서 주변의 좁은 영역을 현재 표시 배율로
그린다. Worker 요청은 `renderRegion`과 같은 문서 ID, 리비전, 글꼴 세대, 쪽, 논리 좌표와
배율을 받는다. 반환한 RGBA는 `originX`와 `originY`가 가리키는 장치 픽셀 위치에 겹쳐 그린다.
호스트는 응답이 도착했을 때 문서와 표시 세대를 다시 확인한다.

같은 쪽·리비전·배율의 전체 래스터가 캐시에 있으면 그 안에서 잘라 낸다. 없으면 요청 영역과
2픽셀 여백만 담는 Skia 표면에 화면용 페인트를 한 번 재생한다. 요청 한도는 장치 픽셀 기준
한 축당 4,096, 총 1,048,576픽셀이며 `maxPatchDimension`과 `maxPatchPixels`로 조회한다.
글자와 그림의 품질 설정은 기존 화면 렌더링과 같다. 작은 표면으로 좌표를 옮기면서
가장자리 안티앨리어싱 값이 달라질 수 있다. 호스트가 편집한 줄을 먼저 표시하고
현재 리비전의 주변 타일을 준비하면 그 타일로 교체한다.

패치 재생은 고정 타일과 같은 건너뛰기 규칙과 재생 색인을 쓴다. 장치 클립 밖에 있다고 증명된
단순 사각형·타원과 자르기·효과·변환·투명도가 없는 PNG·JPEG, 빈 클립 아래의 내용은 그리지
않는다. 범위를 증명하지 못한 내용은 표면 밖에 있어도 재생한다. 같은 쪽 트리의 타일이나 전체
쪽을 이어서 그리면 패치가 만든 색인을 다시 쓴다. `tests/cases/issue_536_patch_culling.rs`는
건너뛰기를 끈 재생과의 픽셀 일치, 그림 조회 수, 색인 생성 수를 검사한다.

## Native session retention

`NativeDocumentSession::render_region` retains up to four prepared page/scale
snapshots in a least-recently-used (LRU) cache. The 8 MiB default and 64 MiB
maximum limits apply to **combined page and tile** N32 storage. The four-page cap also
bounds metadata for very small rasters. Until the host sets a limit, tiled
requests can raise the default (P73). `set_region_cache_limit(bytes)` accepts
zero to disable retention. Changing the limit evicts all entries; an invalid
limit leaves the cache, recency order, and counters unchanged.

The key includes page generation, font generation, page index, and the exact
scale bits. A matching warm request skips page-tree construction and paint
replay and marks the entry most recently used. For example, `page 0 → page 1 →
page 0` performs two replays when both rasters fit. Different scales are separate
entries. Invalid requests do not promote an entry or evict another page.
An edit removes rasters of changed or removed pages. Cached pages retain their
original keys across a local edit elsewhere. Every returned frame carries the
current document revision, even on a cache hit. Repagination or snapshot restore
can invalidate all pages. A font change or `clear_caches` evicts all rasters.
Rejected and no-op font updates preserve them.

Before a cacheable miss allocates its surface, the least recently used entries
are released until the new raster fits both the combined byte limit and the
four-entry cap. The planner also checks all remaining images plus the new
working raster and output against the 128 MiB bitmap limit. Cacheable misses
still create complete snapshots to serve future windows. When the full page
exceeds the retention limit, including a disabled cache, all retained images
are released and the one-shot rule above applies. A smaller temporary raster
never enters the cache, even if it fits.

Cold-key off-page requests do not replay and preserve useful cached pages when
all retained images plus output fit the bitmap limit. A warm read counts all
retained images too, including off-page reads; the session can evict first to
preserve the direct API's clear-only allowance. At the current native 64 MiB
frame and total cache caps, their sum is already at most 128 MiB. These limits
exclude earlier output buffers still owned by callers and Skia intermediates.

`region_cache_stats()` exposes current entries/retained bytes and lifetime hit,
miss, replay, eviction, invalidation, oversized-bypass, and cold-key off-page
counters. Replay counts successful exact rasterizations. `exact_replay_pixels`
accumulates their actual N32 surface area in pixels, including complete draws
whose readback was cancelled. A warm snapshot read adds a hit and no working
pixels. Clearing the cache preserves the lifetime counters.

`tests/cases/issue_536_native_region_cache.rs` compares cold/warm AA, gradient,
clip, fractional scale, and padding pixels with independently rendered full
pages. It also covers snapshot ownership, bounds, replay counts, retention
disable/bypass, failed requests, edit/IME/font invalidation, page/scale reuse,
LRU eviction under entry/byte limits, and off-page reads. It makes no wall-clock
speed, subtree-culling, presentation,
GPU acceleration, or final Hancom fidelity claim.

## P73: Native 세션의 타일 재사용

`render_tiled_region`은 완성된 immutable N32 타일을 전체 페이지 snapshot과 같은 LRU에
보관합니다. 기본 8 MiB·최대 64 MiB는 두 종류를 합친 한도이며,
`set_region_cache_limit(0)`은 둘 다 끕니다.
호스트가 한도를 정하지 않은 세션은 타일 요청마다 그 창의 타일과 다음에 들어올 한 행·한 열이
함께 들어가도록 한도를 64 MiB 안에서 늘립니다. 고밀도 화면에서 보이는 타일이 8 MiB를 넘어
스크롤할 때마다 서로 밀어내는 일을 막기 위해서입니다. 더 작은 요청으로는 줄이지 않으며
`clear_caches`나 글꼴 변경 뒤에는 8 MiB에서 다시 시작합니다. `set_region_cache_limit`으로 정한
값은 0이나 8 MiB라도 그대로 지킵니다. 늘어난 한도는 보존 상한일 뿐이며, 쪽 녹화를 받아들이는
기준은 창 크기와 상관없이 8 MiB입니다.
전체 페이지는 최대 4개, 타일은 최대 64개로
metadata도 제한합니다. 한도 변경은 둘 다 비우고 잘못된 한도는 기존 상태를 보존합니다.

키에는 쪽 내용 세대와 글꼴 세대, 쪽 번호, 배율의 정확한 비트와 고정 격자 타일 원점이 들어갑니다.
같은 타일을 다시 요청하면 paint replay 없이 보존된 image에서 RGBA를 읽습니다.
타일 image와 직접 재생은 같은 격자·guard·변환·복사 코드를 쓰며 픽셀 계약이 같습니다.
tree 생성과 layout을 생략하는 캐시는 아닙니다. 화면 구현이나 C ABI·wire 확장은 추가하지 않습니다.

타일을 처음 그릴 때 쪽 전체를 한 번 기록해 두고 같은 쪽의 다른 타일에 재생합니다. 기록은 쪽마다
하나씩 최근 16쪽까지 보관합니다. 위 바이트 한도에 남는 자리를 쓰고, 타일과 쪽 화면이 한도를 채우면
한도의 절반을 따로 더 씁니다. 따라서 요청 사이에 보관하는 양은 한도의 1.5배까지 갈 수 있습니다.
기록의 크기는 추정치라 실제 메모리는 더 클 수 있고, 통계에서는 `retained_bytes`가 아니라
`picture_retained_bytes`에 따로 나옵니다. 타일과 자리를 다투게 하지 않는 까닭은 둘 다 필요하기
때문입니다.

- 창이 넓어 타일이 한도를 넘으면 전에 그린 타일은 다시 쓰이기 전에 밀려납니다. 이때는 기록이 없으면
  타일마다 쪽 전체를 다시 기록해야 합니다.
- 타일이 한도 안에 들면 편집한 뒤 바뀌지 않은 쪽을 다시 요청하거나 배율을 되돌릴 때, 영역을 통째로
  다시 요청할 때 그대로 쓰입니다. 기록을 두려고 타일을 지우면 이때마다 다시 그려야 합니다.

자리가 모자라면 가장 오래 쓰지 않은 기록부터 지우고, 들어갈 수 없는 큰 기록은 다른 기록을 지우지
않고 버립니다. 이런 쪽은 타일마다 쪽 전체를 다시 그립니다. 쪽 내용이 바뀌면 그 쪽의 기록도 버리고, 배율이 바뀌면 일반 글자만 있는 쪽의 기록만
이어서 씁니다.

출력을 할당하기 전과 새 타일을 그리기 전에 보존 page+tile, 출력, working N32의 합을
128 MiB 한도와 대조합니다. 기록은 이 합에 넣지 않습니다. 저장 한도·종류별 개수 한도를 초과하면 해당 종류의 가장 오래된
항목 또는 전체 LRU를 먼저 제거합니다. 한 타일조차 보존 한도를 넘으면 기존 이미지를
비우고 그린 뒤 보존하지 않습니다. mutable surface는 snapshot 반환 전에 해제되며 image
clone은 같은 immutable 픽셀을 공유합니다. 총 프로세스 RSS의 상한을 뜻하지 않습니다.

편집하거나 IME 조합을 갱신하면 쪽 내용 세대가 바뀐 쪽과 삭제된 쪽의 두 종류를 함께 지웁니다.
쪽 나눔을 다시 계산하거나 실행 취소로 스냅샷을 복원하면 모든 쪽을 무효화할 수 있습니다.
글꼴 변경과 `clear_caches`는 전체를 비웁니다. 캐시에서 가져온 프레임에도 현재 문서 revision을 씁니다.
잘못된 페이지·배율·영역은 cache lookup 전에 거부합니다. 중간 replay가 실패한 요청은
그 전에 완성한 타일만 남을 수 있으며 실패한 타일을 저장하지 않습니다.

`region_cache_stats()`의 `entries`와 기존 hit/miss/replay/eviction은 전체 페이지용입니다.
`retained_bytes`는 page+tile 합계이며 `tile_entries`·`tile_retained_bytes`는 그중 타일 양입니다.
`tile_hits`/`tile_misses`는 타일 lookup, `tile_replays`는 완료한 타일 재생,
`tile_evictions`/`tile_bypassed_oversized`는 타일 제거/보존 생략을 셉니다.
요청 중간 실패 전의 완료된 lookup/replay도 누적되며 clear로 누적값을 초기화하지 않습니다.

회귀는 기존 Native cache case 안에서 자동 실행합니다. cold/warm 및 겹치는 영역의 픽셀·재생 수,
page/tile 공유 예산과 LRU, 비활성화·큰 타일 우회, 잘못된 입력 보존, page/scale 분리 및
편집·IME·font·clear 무효화를 검사합니다. 최종 한컴·전체 코퍼스·실물 OS/GPU 검증은 사용자
후속 범위이며 아래 2026-10-30 실물 증거를 P73에서 새로 실행한 검증으로 해석하지 않습니다.

## 메인테이너 실물 검증

2026-10-30 네 실제 HWP 입력에서 scale 0.75/1/1.25의 full/prepared/host 출력,
고정 타일의 겹치는 viewport, 캐시 왕복과 무효화 계약을 검증했다. 독립 Print와의 타일
시각 비교는 scale 1(96 dpi)에서 수행했고 전쪽 최저는 99.66%였다. 두 페이지로 복제한
진단 입력의 0→1→0 요청은 base replay 3/hit 0에서 후보 replay 2/hit 1로 바뀌었고,
모든 frame은 해당 페이지의 full-page crop와 같았다. 전체 프로세스 메모리나 OS 표시 속도의
개선률은 측정하지 않았다. [입력·코드·결과](../pr/assets/seo_rii_20261030/README.md)를 참고한다.
