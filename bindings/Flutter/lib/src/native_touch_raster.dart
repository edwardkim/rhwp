part of 'native_multipage_view.dart';

const _touchCacheBytes = 44 * 1024 * 1024;
const _touchDetailBudget = 40 * 1024 * 1024;
const _maximumTouchPreviewPixels = 224 * 1024;
const _touchTilePixels = 512;
const _editingPageCacheBytes = 32 * 1024 * 1024;
const _defaultNativeRasterCacheBytes = 8 * 1024 * 1024;

typedef _TouchCaret = ({int page, Rect rect});

typedef _TouchRasterKey = (int page, (int, int)? tile, double scale);

bool _encloses(Rect outer, Rect inner) =>
    outer.left <= inner.left &&
    outer.top <= inner.top &&
    outer.right >= inner.right &&
    outer.bottom >= inner.bottom;

class _TouchRasterTarget {
  const _TouchRasterTarget(this.page, this.region, this.scale, this.tile);

  final int page;
  final Rect region;
  final double scale;
  final (int, int)? tile;
  bool get preview => tile == null;
  bool get isTypingPatch => tile == (-1, -1);
  _TouchRasterKey get key => (page, tile, scale);

  bool canCachePage(NativePageSize size) {
    final width = (size.width * scale).ceil();
    final height = (size.height * scale).ceil();
    // Native's direct Skia region plan also limits each working dimension.
    return width <= 16384 &&
        height <= 16384 &&
        width * height * 4 <= _editingPageCacheBytes;
  }

  bool underCaret(_TouchCaret? caret) =>
      caret != null &&
      caret.page == page &&
      tile ==
          (
            (caret.rect.left * scale / _touchTilePixels).floor(),
            (caret.rect.top * scale / _touchTilePixels).floor(),
          );

  factory _TouchRasterTarget.page(NativeDocumentViewport layout, int page) {
    final size = layout.pages[page];
    final bounds = Rect.fromLTWH(0, 0, size.width, size.height);
    final areaScale =
        math.sqrt(_maximumTouchPreviewPixels / (bounds.width * bounds.height)) *
        .95;
    final scale = math.min(
      math.min(layout.scale / layout.zoom, 1.0),
      math.min(areaScale, 1534 / math.max(bounds.width, bounds.height)),
    );
    return _TouchRasterTarget(page, bounds, scale, null);
  }

  static _TouchRasterTarget? typingLine(
    NativeDocumentViewport layout,
    double dpr,
    NativeTypingPreview typing,
    _TouchCaret? caret,
  ) {
    final source = _lineAt(
      layout,
      dpr,
      typing.page,
      typing.x,
      typing.y,
      typing.height,
    );
    // Once Native reports the new caret, a wrap can put the inserted ink on
    // another line or page. Retain the first crop and request only the new
    // line if the original crop did not already include it.
    if (caret == null ||
        (source != null &&
            source.page == caret.page &&
            _encloses(source.region, caret.rect))) {
      return source;
    }
    return _lineAt(
      layout,
      dpr,
      caret.page,
      caret.rect.left,
      caret.rect.top,
      caret.rect.height,
    );
  }

  static _TouchRasterTarget? _lineAt(
    NativeDocumentViewport layout,
    double dpr,
    int page,
    double x,
    double y,
    double height,
  ) {
    if (page >= layout.pages.length ||
        height <= 0 ||
        !layout.hasExactPageSize(page)) {
      return null;
    }
    final geometry = layout.geometryFor(page);
    final visible = geometry.pageBounds.intersect(
      Offset.zero & layout.viewport,
    );
    if (visible.isEmpty) return null;
    final local = Rect.fromPoints(
      geometry.toNative(visible.topLeft),
      geometry.toNative(visible.bottomRight),
    );
    final scale = math.min(64.0, layout.scale * dpr);
    if (x < local.left - 1 / scale ||
        x > local.right ||
        y + height < local.top ||
        y >= local.bottom) {
      return null;
    }
    final left = math.max(local.left, x - 512 / scale);
    final right = math.min(local.right, left + 1534 / scale);
    final top = math.max(0.0, y - height * .25);
    final bottom = math.min(
      geometry.page.height,
      math.min(top + 192 / scale, y + height * 1.5),
    );
    if (right <= left || bottom <= top) return null;
    return _TouchRasterTarget(
      page,
      Rect.fromLTRB(left, top, right, bottom),
      scale,
      (-1, -1),
    );
  }

  static List<_TouchRasterTarget> details(
    NativeDocumentViewport layout,
    double dpr,
    _TouchCaret? caret,
  ) {
    final viewportCenter = layout.viewport.center(Offset.zero);
    for (var attempt = 0; attempt < 8; attempt++) {
      final scale = math.min(64.0, layout.scale * dpr);
      final targets = <({double priority, _TouchRasterTarget target})>[];
      var budget = 0;
      for (final entry in layout.visiblePages.entries) {
        final page = entry.key;
        final visible = layout.regionFor(page);
        final sheet = entry.value.page;
        final maxX = (sheet.width * scale).ceil();
        final maxY = (sheet.height * scale).ceil();
        final firstColumn = (visible.left * scale / _touchTilePixels).floor();
        final firstRow = (visible.top * scale / _touchTilePixels).floor();
        final columns = (visible.right * scale / _touchTilePixels).ceil();
        final rows = (visible.bottom * scale / _touchTilePixels).ceil();
        for (var row = firstRow; row < rows; row++) {
          for (var column = firstColumn; column < columns; column++) {
            final left = column * _touchTilePixels;
            final top = row * _touchTilePixels;
            final right = math.min(maxX, left + _touchTilePixels);
            final bottom = math.min(maxY, top + _touchTilePixels);
            if (right <= left || bottom <= top) continue;
            final bytes = (right - left) * (bottom - top) * 4;
            budget += bytes;
            if (budget > _touchDetailBudget || targets.length >= 64) break;
            // Native rounds the enclosing pixel edges outward. The inset
            // avoids a one-pixel seam when fractional scale crosses JSON.
            final region = Rect.fromLTRB(
              (left + .25) / scale,
              (top + .25) / scale,
              (right - .25) / scale,
              (bottom - .25) / scale,
            );
            final local = entry.value.origin + region.center * entry.value.zoom;
            final target = _TouchRasterTarget(page, region, scale, (
              column,
              row,
            ));
            targets.add((
              priority: target.underCaret(caret)
                  ? -1
                  : (local - viewportCenter).distanceSquared,
              target: target,
            ));
          }
          if (budget > _touchDetailBudget || targets.length >= 64) break;
        }
        if (budget > _touchDetailBudget || targets.length >= 64) break;
      }
      if (budget <= _touchDetailBudget && targets.length < 64) {
        targets.sort((a, b) => a.priority.compareTo(b.priority));
        return [for (final entry in targets) entry.target];
      }
      dpr *= .8;
    }
    return const [];
  }
}

class _TouchRaster {
  _TouchRaster(_TouchRasterTarget target, NativeRasterFrame frame, this.image)
    : key = target.key,
      stamp = frame.stamp,
      nativeTileId = frame.nativeTileId,
      _releaseNativeTile = frame.releaseNativeTile,
      bytes = frame.stride * frame.height,
      region = Rect.fromLTWH(
        frame.originX / target.scale,
        frame.originY / target.scale,
        frame.width / target.scale,
        frame.height / target.scale,
      );

  final _TouchRasterKey key;
  final NativeFrameStamp stamp;
  final int bytes;
  final Rect region;
  final ui.Image? image;
  final int? nativeTileId;
  final void Function()? _releaseNativeTile;
  int _surfaceHolds = 0;
  bool _retired = false;

  // Keep the full destination so partially visible bitmaps retain their source
  // mapping and filtering at tile edges. The canvas still clips to the page.
  Rect? visibleDestination(NativePageViewport geometry, Rect clip) {
    final destination = Rect.fromLTWH(
      geometry.origin.dx + region.left * geometry.zoom,
      geometry.origin.dy + region.top * geometry.zoom,
      region.width * geometry.zoom,
      region.height * geometry.zoom,
    );
    return destination.overlaps(clip) ? destination : null;
  }

  void retainForSurface() => _surfaceHolds++;
  void releaseFromSurface() {
    --_surfaceHolds;
    if (_retired && _surfaceHolds == 0) _releaseNativeTile?.call();
  }

  void dispose() {
    if (_retired) return;
    _retired = true;
    image?.dispose();
    if (_surfaceHolds == 0) _releaseNativeTile?.call();
  }

  int get page => key.$1;
  bool get preview => key.$2 == null;
  bool get isTypingPatch => key.$2 == (-1, -1);

  bool coveredByDetails(Set<_TouchRasterKey> details) {
    // Frame edges originate at integer device pixels. Round back before
    // computing the inclusive tile indices at the right and bottom edges.
    final scale = key.$3;
    final left = (region.left * scale).round() ~/ _touchTilePixels;
    final right = ((region.right * scale).round() - 1) ~/ _touchTilePixels;
    final top = (region.top * scale).round() ~/ _touchTilePixels;
    final bottom = ((region.bottom * scale).round() - 1) ~/ _touchTilePixels;
    for (var y = top; y <= bottom; ++y) {
      for (var x = left; x <= right; ++x) {
        if (!details.contains((page, (x, y), scale))) return false;
      }
    }
    return true;
  }

  bool isFresh(NativeDocumentInfo info) =>
      stamp.documentId == info.documentId &&
      stamp.revision == info.revision &&
      stamp.fontGeneration == info.fontGeneration;
}

class _TouchPagesPainter extends CustomPainter {
  const _TouchPagesPainter(this.layout, this.rasters);

  final NativeDocumentViewport? layout;
  final List<_TouchRaster> rasters;

  @override
  void paint(Canvas canvas, Size size) {
    final viewport = layout;
    if (viewport == null) return;
    final clip = Offset.zero & size;
    canvas.clipRect(clip);
    final paper = Paint()..color = const Color(0xffffffff);
    final imagePaint = Paint()..filterQuality = FilterQuality.low;
    final pages = {
      for (final page in viewport.missingPageSizes)
        page: viewport.geometryFor(page),
      ...viewport.visiblePages,
    };
    for (final entry in pages.entries) {
      final geometry = entry.value;
      final bounds = geometry.pageBounds;
      final pageClip = bounds.intersect(clip);
      if (pageClip.isEmpty) continue;
      canvas.drawRect(bounds, paper);
      canvas.save();
      canvas.clipRect(bounds);
      for (final raster in rasters.where(
        (raster) => raster.page == entry.key,
      )) {
        final image = raster.image;
        if (image == null) continue;
        final destination = raster.visibleDestination(geometry, pageClip);
        if (destination == null) continue;
        canvas.drawImageRect(
          image,
          Rect.fromLTWH(0, 0, image.width.toDouble(), image.height.toDouble()),
          destination,
          imagePaint,
        );
      }
      canvas.restore();
    }
  }

  @override
  bool shouldRepaint(_TouchPagesPainter oldDelegate) =>
      layout != oldDelegate.layout || !listEquals(rasters, oldDelegate.rasters);
}
