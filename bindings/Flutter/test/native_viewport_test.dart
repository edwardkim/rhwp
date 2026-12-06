import 'dart:ui';

import 'package:flutter_test/flutter_test.dart';
import 'package:rhwp_native_reference/rhwp_native.dart';
import 'package:rhwp_native_reference/src/native_viewport.dart';

void main() {
  test(
    'same transform maps DPR-independent pointer and native caret geometry',
    () {
      final viewport = NativePageViewport.fit(
        const NativePageSize(600, 900),
        const Size(900, 700),
      );
      expect(viewport.zoom, 1);
      expect(viewport.origin, const Offset(150, 0));
      expect(viewport.toNative(const Offset(160, 20)), const Offset(10, 20));
      expect(
        viewport.caret({'x': 10, 'y': 20, 'height': 12}),
        const Rect.fromLTWH(160, 20, 1, 12),
      );
      final narrow = NativePageViewport.fit(
        const NativePageSize(600, 900),
        const Size(300, 400),
      );
      expect(narrow.toNative(const Offset(20, 30)), const Offset(40, 60));
      expect(
        narrow.rectangle({'x': 40, 'y': 60, 'width': 20, 'height': 10}),
        const Rect.fromLTWH(20, 30, 10, 5),
      );
    },
  );
  test('invalid viewport is rejected before geometry or worker input', () {
    expect(
      () =>
          NativePageViewport.fit(const NativePageSize(0, 1), const Size(1, 1)),
      throwsArgumentError,
    );
    expect(
      () => NativePageViewport.fit(
        const NativePageSize(1, 1),
        const Size(double.infinity, 1),
      ),
      throwsArgumentError,
    );
  });

  test('sparse layout jumps beyond legacy bounds using only exact regions', () {
    const estimate = NativePageSize(400, 600);
    final dimensions = NativePageDimensions(
      pageCount: 50000,
      estimate: estimate,
    );
    final initial = NativeDocumentViewport.lazy(
      dimensions: dimensions,
      viewport: const Size(400, 500),
    );
    expect(initial.missingPageSizes, [0]);
    expect(initial.visiblePages, isEmpty);
    expect(initial.pageTop(49999), greaterThan(16777216));

    dimensions.setPage(49998, const NativePageSize(400, 1000));
    expect(initial.hasExactPageSize(49998), isFalse);
    expect(initial.pages[49998], same(estimate));
    final tail = NativeDocumentViewport.lazy(
      dimensions: dimensions,
      viewport: const Size(400, 500),
      anchor: const NativeViewportAnchor.pageStart(49998),
    );
    expect(tail.pages, hasLength(50000));
    expect(tail.anchor.page, 49998);
    expect(tail.visiblePages.keys, [49998]);
    expect(tail.regionFor(49998), const Rect.fromLTWH(0, 0, 400, 500));
    expect(tail.missingPageSizes, isEmpty);
    expect(
      tail.repositioned(scrollOffset: tail.pageTop(49999)).missingPageSizes,
      [49999],
    );
  });

  test('rebase keeps mixed page anchors, focal positions and visual gaps', () {
    final dimensions = NativePageDimensions(
      pageCount: 383,
      estimate: const NativePageSize(400, 600),
    );
    dimensions.setPage(280, const NativePageSize(400, 700));
    final jump = NativeDocumentViewport.lazy(
      dimensions: dimensions,
      viewport: const Size(400, 500),
      anchor: const NativeViewportAnchor.pageStart(280),
    );
    final reading = jump.repositioned(scrollOffset: jump.scrollOffset + 250);
    final focal = reading.anchorAt(reading.scrollOffset + 185);
    final gap = reading.anchorAt(reading.pageTop(281) - 5);

    dimensions.setPage(20, const NativePageSize(800, 900));
    dimensions.setPage(280, const NativePageSize(400, 650));
    final moved = NativeDocumentViewport.lazy(
      dimensions: dimensions,
      viewport: reading.viewport,
      anchor: reading.anchor,
    );
    expect(moved.anchor.page, 280);
    expect(moved.scale, .5);
    expect(moved.scrollOffset - moved.pageTop(280), 125);
    expect(moved.offsetForAnchor(focal) - moved.pageTop(280), 217.5);
    expect(moved.offsetForAnchor(gap), moved.pageTop(281) - 5);

    final atBottom = moved.repositioned(scrollOffset: moved.maxScrollExtent);
    final footer = atBottom.anchorAt(atBottom.scrollOffset + 200);
    expect(atBottom.offsetForAnchor(footer), atBottom.scrollOffset + 200);
  });

  test('CPU fallback retains the sparse geometry and bounds raster bytes', () {
    final dimensions = NativePageDimensions(
      pageCount: 383,
      estimate: const NativePageSize(600, 1200),
    );
    dimensions.setPage(370, dimensions.estimate);
    final layout = NativeDocumentViewport.lazy(
      dimensions: dimensions,
      viewport: const Size(600, 525),
      deviceScale: 4,
      anchor: const NativeViewportAnchor.pageStart(370),
      rasterPolicy: NativeViewportRasterPolicy.gpuTiled,
    );
    final fallback = layout.boundedCpuFallback();
    expect(fallback.pages, same(layout.pages));
    expect(fallback.anchor.page, 370);
    expect(fallback.visiblePages.keys, [370]);
    expect(fallback.regionFor(370), layout.regionFor(370));
    expect(fallback.deviceScale, 2);
    expect(fallback.rasterBytes, lessThanOrEqualTo(maxReferenceBytes));
  });
}
