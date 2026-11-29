part of 'native_multipage_view.dart';

const _touchCacheBytes = 44 * 1024 * 1024;
const _touchDetailBudget = 40 * 1024 * 1024;
const _maximumTouchPreviewPixels = 224 * 1024;
const _touchTilePixels = 512;
const _editingPageCacheBytes = 32 * 1024 * 1024;
const _defaultNativeRasterCacheBytes = 8 * 1024 * 1024;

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

  bool underCaret((int, Offset)? caret) =>
      caret != null &&
      caret.$1 == page &&
      tile ==
          (
            (caret.$2.dx * scale / _touchTilePixels).floor(),
            (caret.$2.dy * scale / _touchTilePixels).floor(),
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
    (int, Offset)? caret,
  ) {
    if (typing.page >= layout.pages.length ||
        typing.height <= 0 ||
        !layout.hasExactPageSize(typing.page)) {
      return null;
    }
    final geometry = layout.geometryFor(typing.page);
    final visible = geometry.pageBounds.intersect(
      Offset.zero & layout.viewport,
    );
    if (visible.isEmpty) return null;
    final local = Rect.fromPoints(
      geometry.toNative(visible.topLeft),
      geometry.toNative(visible.bottomRight),
    );
    final scale = math.min(64.0, layout.scale * dpr);
    final inset = 1 / scale;
    if (typing.x < local.left - inset ||
        typing.x > local.right ||
        typing.y + typing.height < local.top ||
        typing.y >= local.bottom) {
      return null;
    }
    final x = math.max(local.left, typing.x - 512 / scale);
    final endX = math.min(local.right, x + 1534 / scale);
    final y = math.max(0.0, typing.y - typing.height * .25);
    final caretY = caret?.$1 == typing.page ? caret!.$2.dy : typing.y;
    final endY = math.min(
      geometry.page.height,
      math.min(
        y + 192 / scale,
        math.max(typing.y, caretY) + typing.height * 1.5,
      ),
    );
    if (endX <= x || endY <= y) return null;
    return _TouchRasterTarget(
      typing.page,
      Rect.fromLTRB(x, y, endX, endY),
      scale,
      (-1, -1),
    );
  }

  static List<_TouchRasterTarget> details(
    NativeDocumentViewport layout,
    double dpr,
    (int, Offset)? caret,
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
  final ui.Image image;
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
  const _TouchPagesPainter(this.layout, this.rasters, this.typing);

  final NativeDocumentViewport? layout;
  final List<_TouchRaster> rasters;
  final NativeTypingPreview? typing;

  @override
  void paint(Canvas canvas, Size size) {
    final viewport = layout;
    if (viewport == null) return;
    canvas.clipRect(Offset.zero & size);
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
      canvas.drawRect(bounds, paper);
      canvas.save();
      canvas.clipRect(bounds);
      for (final raster in rasters.where(
        (raster) => raster.page == entry.key,
      )) {
        final region = raster.region;
        canvas.drawImageRect(
          raster.image,
          Rect.fromLTWH(
            0,
            0,
            raster.image.width.toDouble(),
            raster.image.height.toDouble(),
          ),
          Rect.fromLTWH(
            geometry.origin.dx + region.left * geometry.zoom,
            geometry.origin.dy + region.top * geometry.zoom,
            region.width * geometry.zoom,
            region.height * geometry.zoom,
          ),
          imagePaint,
        );
      }
      final preview = typing;
      if (preview != null &&
          preview.text.isNotEmpty &&
          preview.page == entry.key) {
        _paintTyping(canvas, geometry, preview);
      }
      canvas.restore();
    }
  }

  static void _paintTyping(
    Canvas canvas,
    NativePageViewport geometry,
    NativeTypingPreview preview,
  ) {
    final origin =
        geometry.origin + Offset(preview.x, preview.y) * geometry.zoom;
    final available = geometry.pageBounds.right - origin.dx;
    if (available <= 0) return;
    final height = preview.height * geometry.zoom;
    final text = TextPainter(
      text: TextSpan(
        text: preview.text,
        style: TextStyle(
          fontSize: (height * .79).clamp(1, 150),
          height: 1,
          color: const Color(0xff202020),
          decoration: preview.composing ? TextDecoration.underline : null,
        ),
      ),
      textDirection: TextDirection.ltr,
      maxLines: 1,
    )..layout(maxWidth: available);
    text.paint(
      canvas,
      origin + Offset(0, math.max(0, (height - text.height) / 2)),
    );
    text.dispose();
  }

  @override
  bool shouldRepaint(_TouchPagesPainter oldDelegate) =>
      layout != oldDelegate.layout ||
      typing != oldDelegate.typing ||
      !listEquals(rasters, oldDelegate.rasters);
}
