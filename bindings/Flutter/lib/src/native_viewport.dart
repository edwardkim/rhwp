import 'dart:collection';
import 'dart:math' as math;
import 'dart:ui';

import 'native_document.dart';
import 'native_ffi.dart';
import 'native_gpu_tiles.dart';

/// A page placement in viewport logical pixels. The same transform is used by
/// CPU images, native hit testing, selection overlays and IME candidate bounds.
class NativePageViewport {
  NativePageViewport.fit(this.page, this.viewport) {
    if (![
      page.width,
      page.height,
      viewport.width,
      viewport.height,
    ].every((value) => value.isFinite && value > 0)) {
      throw ArgumentError(
        'Page and viewport require finite positive dimensions.',
      );
    }
    zoom = math.min(1, viewport.width / page.width);
    origin = Offset((viewport.width - page.width * zoom) / 2, 0);
  }
  NativePageViewport.placed(
    this.page,
    this.viewport, {
    required this.zoom,
    required this.origin,
  }) {
    if (![
          page.width,
          page.height,
          viewport.width,
          viewport.height,
          zoom,
        ].every((value) => value.isFinite && value > 0) ||
        !origin.dx.isFinite ||
        !origin.dy.isFinite) {
      throw ArgumentError(
        'Page placement requires finite positive dimensions and scale.',
      );
    }
  }
  Rect get pageBounds => origin & Size(page.width * zoom, page.height * zoom);
  final NativePageSize page;
  final Size viewport;
  late final double zoom;
  late final Offset origin;
  Offset toNative(Offset local) => (local - origin) / zoom;
  Rect rectangle(Map bounds) => Rect.fromLTWH(
    origin.dx + (bounds['x']! as num) * zoom,
    origin.dy + (bounds['y']! as num) * zoom,
    (bounds['width']! as num) * zoom,
    (bounds['height']! as num) * zoom,
  );
  Rect caret(Map caret) => Rect.fromLTWH(
    origin.dx + (caret['x']! as num) * zoom,
    origin.dy + (caret['y']! as num) * zoom,
    1,
    (caret['height']! as num) * zoom,
  );
}

/// Native page sizes can arrive individually. Unmeasured pages contribute only
/// estimated extents for navigation, never interactive or raster geometry.
class NativePageDimensions {
  NativePageDimensions({
    required this.pageCount,
    this.estimate = const NativePageSize(794, 1123),
  }) {
    if (pageCount < 1 || pageCount > 0xffffffff) {
      throw ArgumentError.value(pageCount, 'pageCount');
    }
    _validatePageSize(estimate);
  }

  final int pageCount;
  final NativePageSize estimate;
  final _known = <int, NativePageSize>{};
  _PageMetrics? _snapshot;

  bool isKnown(int page) => _known.containsKey(page);

  NativePageDimensions resized(int count) {
    if (count == pageCount) return this;
    final resized = NativePageDimensions(pageCount: count, estimate: estimate);
    for (final entry in _known.entries) {
      if (entry.key < count) resized._known[entry.key] = entry.value;
    }
    return resized;
  }

  void setPage(int page, NativePageSize size) {
    RangeError.checkValueInInterval(page, 0, pageCount - 1, 'page');
    _validatePageSize(size);
    final previous = _known[page];
    if (previous?.width == size.width && previous?.height == size.height) {
      return;
    }
    _known[page] = size;
    _snapshot = null;
  }

  _PageMetrics get _metrics =>
      _snapshot ??= _PageMetrics.sparse(pageCount, estimate, _known);
}

class _SparsePages extends ListBase<NativePageSize> {
  _SparsePages(this._length, this._estimate, this._known);
  final int _length;
  final NativePageSize _estimate;
  final Map<int, NativePageSize> _known;

  @override
  int get length => _length;
  @override
  set length(int value) => throw UnsupportedError('Page sizes are read-only.');

  @override
  NativePageSize operator [](int index) {
    RangeError.checkValidIndex(index, this);
    return _known[index] ?? _estimate;
  }

  @override
  void operator []=(int index, NativePageSize value) {
    throw UnsupportedError('Page sizes are read-only.');
  }
}

void _validatePageSize(NativePageSize page) {
  if (![
    page.width,
    page.height,
  ].every((value) => value.isFinite && value > 0 && value <= 16777216)) {
    throw ArgumentError('Invalid native page extent.');
  }
}

/// Reused while the viewport moves. Sparse snapshots store only measurements
/// and their cumulative difference from the estimate, even for very long files.
class _PageMetrics {
  _PageMetrics._(
    this.pages,
    this.widest,
    this._prefixHeights, {
    this._indices = const [],
    this._sparsePages,
    this._estimateHeight = 0,
  });

  factory _PageMetrics.exact(List<NativePageSize> source) {
    if (source.isEmpty || source.length > 256) {
      throw ArgumentError('Invalid bounded document viewport.');
    }
    final pages = List<NativePageSize>.unmodifiable(source);
    final prefix = [0.0];
    var widest = 0.0;
    for (final page in pages) {
      _validatePageSize(page);
      widest = math.max(widest, page.width);
      prefix.add(prefix.last + page.height);
    }
    return _PageMetrics._(pages, widest, prefix);
  }

  factory _PageMetrics.sparse(
    int count,
    NativePageSize estimate,
    Map<int, NativePageSize> known,
  ) {
    final measured = Map<int, NativePageSize>.unmodifiable(known);
    final pages = _SparsePages(count, estimate, measured);
    final indices = measured.keys.toList()..sort();
    final prefix = [0.0];
    var widest = indices.length < count ? estimate.width : 0.0;
    for (final index in indices) {
      final size = measured[index]!;
      prefix.add(prefix.last + (size.height - estimate.height));
      widest = math.max(widest, size.width);
    }
    return _PageMetrics._(
      pages,
      widest,
      prefix,
      indices: indices,
      sparsePages: pages,
      estimateHeight: estimate.height,
    );
  }

  final List<NativePageSize> pages;
  final double widest;
  final List<double> _prefixHeights;
  final List<int> _indices;
  final _SparsePages? _sparsePages;
  final double _estimateHeight;

  bool get lazy => _sparsePages != null;
  bool isKnown(int page) => _sparsePages?._known.containsKey(page) ?? true;

  double heightBefore(int index) {
    if (!lazy) return _prefixHeights[index];
    var low = 0;
    var high = _indices.length;
    while (low < high) {
      final mid = (low + high) ~/ 2;
      if (_indices[mid] < index) {
        low = mid + 1;
      } else {
        high = mid;
      }
    }
    return _estimateHeight * index + _prefixHeights[low];
  }
}

/// Position within a page in Native units, or within its following visual gap.
/// It can be applied to a new layout without moving the reader to another page
/// when estimated size or zoom changes.
class NativeViewportAnchor {
  const NativeViewportAnchor.pageStart(this.page)
    : _pageOffset = 0,
      _gapOffset = null;

  const NativeViewportAnchor._(this.page, this._pageOffset, this._gapOffset);

  final int page;
  final double _pageOffset;
  final double? _gapOffset;
}

/// One bounded layout plan for the visible pages, in viewport logical pixels.
enum NativeViewportRasterPolicy { cpuBounded, gpuTiled }

class NativeDocumentViewport {
  NativeDocumentViewport({
    required List<NativePageSize> pages,
    required Size viewport,
    double scrollOffset = 0,
    double horizontalOffset = 0,
    double zoom = 1,
    double deviceScale = 1,
    double pageGap = 16,
    int maxVisiblePages = 4,
    NativeViewportRasterPolicy rasterPolicy =
        NativeViewportRasterPolicy.cpuBounded,
  }) : this._(
         _PageMetrics.exact(pages),
         viewport: viewport,
         scrollOffset: scrollOffset,
         horizontalOffset: horizontalOffset,
         zoom: zoom,
         deviceScale: deviceScale,
         pageGap: pageGap,
         maxVisiblePages: maxVisiblePages,
         rasterPolicy: rasterPolicy,
       );

  NativeDocumentViewport.lazy({
    required NativePageDimensions dimensions,
    required Size viewport,
    double scrollOffset = 0,
    double horizontalOffset = 0,
    double zoom = 1,
    double deviceScale = 1,
    double pageGap = 16,
    int maxVisiblePages = 4,
    NativeViewportRasterPolicy rasterPolicy =
        NativeViewportRasterPolicy.cpuBounded,
    NativeViewportAnchor? anchor,
    bool fitEstimatedWidth = false,
  }) : this._(
         dimensions._metrics,
         viewport: viewport,
         scrollOffset: scrollOffset,
         horizontalOffset: horizontalOffset,
         zoom: zoom,
         deviceScale: deviceScale,
         pageGap: pageGap,
         maxVisiblePages: maxVisiblePages,
         rasterPolicy: rasterPolicy,
         anchor: anchor,
         fitPageWidth: fitEstimatedWidth ? dimensions.estimate.width : null,
       );

  NativeDocumentViewport._(
    this._metrics, {
    required this.viewport,
    required double scrollOffset,
    required this.horizontalOffset,
    required this.zoom,
    required this.deviceScale,
    required this.pageGap,
    required this.maxVisiblePages,
    required this.rasterPolicy,
    NativeViewportAnchor? anchor,
    this._fitPageWidth,
  }) {
    final maxCandidates =
        _metrics.lazy && rasterPolicy == NativeViewportRasterPolicy.cpuBounded
        ? 16
        : 4;
    if (![
          viewport.width,
          viewport.height,
          zoom,
          deviceScale,
        ].every((value) => value.isFinite && value > 0) ||
        ![
          scrollOffset,
          horizontalOffset,
          pageGap,
        ].every((value) => value.isFinite && value >= 0) ||
        zoom < .25 ||
        zoom > 4 ||
        deviceScale > 8 ||
        maxVisiblePages < 1 ||
        maxVisiblePages > maxCandidates) {
      throw ArgumentError('Invalid bounded document viewport.');
    }
    if (rasterPolicy == NativeViewportRasterPolicy.gpuTiled) {
      NativeGpuTilePlan(
        width: (viewport.width * deviceScale).ceil(),
        height: (viewport.height * deviceScale).ceil(),
      );
    }

    final widest = _metrics.widest;
    scale = math.min(1, viewport.width / (_fitPageWidth ?? widest)) * zoom;
    contentWidth = math.max(viewport.width, widest * scale);
    final fullExtent = _top(pages.length);
    // Only viewport-local coordinates are sent to Native in the sparse mode.
    // Absolute navigation coordinates can span many more pages without
    // increasing either the metadata allocations or any individual raster.
    final maxExtent = _metrics.lazy ? 9007199254740991 : 16777216;
    if (!fullExtent.isFinite || fullExtent > maxExtent) {
      throw ArgumentError('Document viewport extent exceeds its limit.');
    }
    contentHeight = fullExtent - pageGap;
    maxScrollExtent = math.max(0, contentHeight - viewport.height);
    maxHorizontalExtent = math.max(0, contentWidth - viewport.width);
    this.scrollOffset = anchor == null
        ? scrollOffset
        : math.min(offsetForAnchor(anchor), maxScrollExtent);
    final scrollY = math.min(this.scrollOffset, maxScrollExtent);
    final clip = Offset.zero & viewport;
    final placements = <int, NativePageViewport>{};
    final missing = <int>[];
    var candidates = 0;
    var bytes = 0;
    final first = _pageAt(scrollY);
    final leading =
        first + 1 < pages.length &&
            _top(first) + pages[first].height * scale <= scrollY
        ? first + 1
        : first;
    currentPage = maxScrollExtent > 0 && scrollY == maxScrollExtent
        ? pages.length - 1
        : leading;
    for (var index = leading; index < pages.length; index++) {
      final top = _top(index) - scrollY;
      if (top >= viewport.height) break;
      if (top + pages[index].height * scale <= 0) continue;
      if (_metrics.lazy && candidates >= maxVisiblePages) break;
      candidates++;
      if (!_metrics.isKnown(index)) {
        missing.add(index);
        continue;
      }
      final geometry = geometryFor(index);
      final visible = geometry.pageBounds.intersect(clip);
      if (visible.isEmpty) continue;
      if (placements.length >= maxVisiblePages) {
        throw const NativeCallException(
          'visiblePageLimit',
          'At most four page regions can be visible; increase zoom.',
        );
      }
      final region = _region(geometry, visible);
      final rasterScale = scale * deviceScale;
      final width =
          (region.right * rasterScale).ceil() -
          (region.left * rasterScale).floor();
      final height =
          (region.bottom * rasterScale).ceil() -
          (region.top * rasterScale).floor();
      bytes += width * height * 4;
      if (rasterPolicy == NativeViewportRasterPolicy.cpuBounded &&
          (width > 4096 || height > 4096 || bytes > maxReferenceBytes)) {
        throw const NativeCallException(
          'viewportLimit',
          'Visible page regions exceed the 16 MiB reference raster budget.',
        );
      }
      placements[index] = geometry;
    }
    visiblePages = Map.unmodifiable(placements);
    missingPageSizes = List.unmodifiable(missing);
    rasterBytes = bytes;
  }

  final _PageMetrics _metrics;
  final double? _fitPageWidth;
  List<NativePageSize> get pages => _metrics.pages;
  final Size viewport;
  late final double scrollOffset;
  final double horizontalOffset, zoom, deviceScale, pageGap;
  final int maxVisiblePages;
  final NativeViewportRasterPolicy rasterPolicy;
  late final double scale, contentWidth, contentHeight;
  late final double maxScrollExtent, maxHorizontalExtent;

  /// Leading sheet, including unmeasured pages. At the end of a scrollable
  /// document the final sheet is current even when the previous one still fits.
  late final int currentPage;
  late final Map<int, NativePageViewport> visiblePages;
  late final List<int> missingPageSizes;
  late final int rasterBytes;

  bool hasExactPageSize(int page) {
    RangeError.checkValidIndex(page, pages);
    return _metrics.isKnown(page);
  }

  NativeViewportAnchor get anchor =>
      anchorAt(math.min(scrollOffset, maxScrollExtent));

  /// Captures a position in document coordinates, including the viewport's
  /// focal point when that lies below its top scroll offset.
  NativeViewportAnchor anchorAt(double offset) {
    if (!offset.isFinite) throw ArgumentError.value(offset, 'offset');
    final y = offset.clamp(0.0, contentHeight);
    final page = _pageAt(y);
    final relative = y - _top(page);
    final height = pages[page].height * scale;
    if (relative > height) {
      return NativeViewportAnchor._(page, 0, relative - height);
    }
    return NativeViewportAnchor._(page, relative / scale, null);
  }

  /// Resolves an anchor to an unclamped document offset. Callers can subtract
  /// the viewport focal position before applying their scroll bounds.
  double offsetForAnchor(NativeViewportAnchor anchor) {
    final index = anchor.page.clamp(0, pages.length - 1);
    final height = pages[index].height;
    final gap = anchor._gapOffset;
    final relative = gap == null
        ? math.min(anchor._pageOffset, height) * scale
        : height * scale + math.min(gap, pageGap);
    return _top(index) + relative;
  }

  /// Applies a scroll/zoom change without re-reading page metrics. An anchor
  /// takes precedence over the supplied scroll offset.
  NativeDocumentViewport repositioned({
    Size? viewport,
    double? scrollOffset,
    double? horizontalOffset,
    double? zoom,
    double? deviceScale,
    NativeViewportAnchor? anchor,
    NativeViewportRasterPolicy? rasterPolicy,
  }) => NativeDocumentViewport._(
    _metrics,
    viewport: viewport ?? this.viewport,
    scrollOffset: scrollOffset ?? this.scrollOffset,
    horizontalOffset: horizontalOffset ?? this.horizontalOffset,
    zoom: zoom ?? this.zoom,
    deviceScale: deviceScale ?? this.deviceScale,
    pageGap: pageGap,
    maxVisiblePages: maxVisiblePages,
    rasterPolicy: rasterPolicy ?? this.rasterPolicy,
    anchor: anchor,
    fitPageWidth: _fitPageWidth,
  );

  /// Keeps the logical page positions while reducing only raster resolution.
  NativeDocumentViewport boundedCpuFallback() {
    var dpr = deviceScale;
    for (var attempt = 0; attempt < 16; ++attempt) {
      try {
        return repositioned(
          deviceScale: dpr,
          rasterPolicy: NativeViewportRasterPolicy.cpuBounded,
        );
      } on NativeCallException catch (error) {
        if (error.code != 'viewportLimit') rethrow;
        dpr /= 2;
      }
    }
    throw const NativeCallException(
      'viewportLimit',
      'The complete viewport cannot fit the CPU raster budget.',
    );
  }

  int _pageAt(double y) {
    var low = 0;
    var high = pages.length;
    while (low + 1 < high) {
      final middle = (low + high) ~/ 2;
      if (_top(middle) <= y) {
        low = middle;
      } else {
        high = middle;
      }
    }
    return low;
  }

  double _top(int index) =>
      _metrics.heightBefore(index) * scale + index * pageGap;

  double pageTop(int page) {
    RangeError.checkValidIndex(page, pages);
    return _top(page);
  }

  /// Translation after scaling a previously displayed viewport about its origin.
  /// Page gaps keep their logical size, so each page has its own translation.
  Offset translationFrom(NativeDocumentViewport source, int page) =>
      geometryFor(page).origin -
      source.geometryFor(page).origin * (scale / source.scale);

  /// Off-screen positions are available for scrolling and prefetch. Check
  /// [hasExactPageSize] before using any off-screen position as a raster target.
  NativePageViewport geometryFor(int page) {
    final size = pages[page];
    return NativePageViewport.placed(
      size,
      viewport,
      zoom: scale,
      origin: Offset(
        (contentWidth - size.width * scale) / 2 -
            math.min(horizontalOffset, maxHorizontalExtent),
        _top(page) - math.min(scrollOffset, maxScrollExtent),
      ),
    );
  }

  Rect _region(NativePageViewport geometry, Rect visible) => Rect.fromPoints(
    geometry.toNative(visible.topLeft),
    geometry.toNative(visible.bottomRight),
  );

  Rect regionFor(int page) {
    final geometry = visiblePages[page];
    if (geometry == null) throw ArgumentError('Page is not visible.');
    return _region(
      geometry,
      geometry.pageBounds.intersect(Offset.zero & viewport),
    );
  }
}
