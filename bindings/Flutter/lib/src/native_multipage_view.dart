import 'dart:async';
import 'dart:math' as math;
import 'dart:ui' as ui;

import 'package:flutter/foundation.dart'
    show listEquals, defaultTargetPlatform, kIsWeb;
import 'package:flutter/gestures.dart';
import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';
import 'package:flutter/services.dart';

import 'native_document.dart';
import 'native_document_view.dart';
import 'native_editor_controller.dart';
import 'native_editor_view.dart';
import 'native_ffi.dart';
import 'native_gpu_lifecycle.dart';
import 'native_page_semantics.dart';
import 'native_presentation.dart';
import 'native_raster_surface.dart';
import 'native_texture_view.dart';
import 'native_viewport.dart';

part 'native_touch_raster.dart';

/// Navigation state for one bounded Native document viewport.
class NativePagedViewportController extends ChangeNotifier {
  double _zoom = 1, _scroll = 0, _horizontal = 0;
  NativeDocumentViewport? _layout;
  NativeDocument? _documentOwner;
  _NativePagedDocumentViewState? _view;

  /// A snapshot of the active mobile renderer, including any CPU fallback.
  Map<String, Object?>? get rendererStatus => _view?._rendererStatus();

  /// A snapshot of the attached Android view's renderer and last published
  /// frame. Returns null when there is no open Android document view.
  Map<String, Object?>? get androidRendererStatus =>
      defaultTargetPlatform == TargetPlatform.android ? rendererStatus : null;
  int? _requestedPage;
  double get zoom => _zoom;
  double get scrollOffset => _scroll;
  double get horizontalOffset => _horizontal;
  int get pageCount => _layout?.pages.length ?? 0;
  int get currentPage => _layout?.currentPage ?? 0;
  double get maxScrollExtent => _layout?.maxScrollExtent ?? 0;
  void setZoom(double value) {
    if (!value.isFinite || value < .25 || value > 4) {
      throw ArgumentError('Reference zoom must be between .25 and 4.');
    }
    if (_zoom == value) return;
    _zoom = value;
    notifyListeners();
  }

  void scrollTo(double offset, {double? horizontal}) {
    if (!offset.isFinite || (horizontal != null && !horizontal.isFinite)) {
      throw ArgumentError('Scroll offsets must be finite.');
    }
    final next = math.max(
      0.0,
      math.min(offset, _layout?.maxScrollExtent ?? offset),
    );
    final nextX = math.max(
      0.0,
      math.min(
        horizontal ?? _horizontal,
        _layout?.maxHorizontalExtent ?? horizontal ?? _horizontal,
      ),
    );
    if (next == _scroll && nextX == _horizontal) return;
    _scroll = next;
    _horizontal = nextX;
    _requestedPage = null;
    notifyListeners();
  }

  void jumpToPage(int page) {
    if (page < 0 || (_layout != null && page >= pageCount)) {
      throw RangeError('Page is outside the document.');
    }
    _requestedPage = page;
    if (_layout != null) {
      _scroll = math.min(_layout!.pageTop(page), maxScrollExtent);
    }
    notifyListeners();
  }

  void _accept(NativeDocumentViewport layout) {
    _layout = layout;
    _scroll = math.min(layout.scrollOffset, layout.maxScrollExtent);
    _horizontal = math.min(layout.horizontalOffset, layout.maxHorizontalExtent);
  }

  void _moveTouch(NativeDocumentViewport limits, double zoom, Offset scroll) {
    final y = scroll.dy.clamp(0.0, limits.maxScrollExtent);
    final x = scroll.dx.clamp(0.0, limits.maxHorizontalExtent);
    if (zoom == _zoom && y == _scroll && x == _horizontal) return;
    _zoom = zoom;
    _scroll = y;
    _horizontal = x;
    _requestedPage = null;
    notifyListeners();
  }

  void _follow(Map<String, Object?>? caret) {
    final layout = _layout;
    if (caret == null || layout == null) return;
    final offset = _offsetToReveal(
      layout,
      caret,
      startingOffset: Offset(_horizontal, _scroll),
    );
    if (offset != null) scrollTo(offset.dy, horizontal: offset.dx);
  }

  Offset? _offsetToReveal(
    NativeDocumentViewport layout,
    Map<String, Object?> caret, {
    Offset? startingOffset,
    double bottomInset = 0,
  }) {
    final page = caret['page'] as int;
    if (page < 0 || page >= layout.pages.length) return null;
    final rect = layout.geometryFor(page).caret(caret);
    double y =
        startingOffset?.dy ??
        math.min(layout.scrollOffset, layout.maxScrollExtent);
    double x =
        startingOffset?.dx ??
        math.min(layout.horizontalOffset, layout.maxHorizontalExtent);
    final bottom = math.max(layout.viewport.height, rect.height);
    if (rect.top < 0) y += rect.top;
    if (rect.bottom > bottom) {
      // Keyboard clearance applies when a reveal is needed.
      y += rect.bottom - math.max(bottom - bottomInset, rect.height);
    }
    if (rect.left < 0) x += rect.left;
    if (rect.right > layout.viewport.width) {
      x += rect.right - layout.viewport.width;
    }
    return Offset(
      x.clamp(0.0, layout.maxHorizontalExtent),
      y.clamp(0.0, layout.maxScrollExtent),
    );
  }
}

class _ViewportRequest {
  const _ViewportRequest(this.size, this.dpr, this.generation, this.serial);
  final Size size;
  final double dpr;
  final int generation, serial;
}

class _PageImage {
  const _PageImage(this.image, this.page, this.origin, this.size);
  final ui.Image image;
  final int page;
  final Offset origin;
  final Size size;
}

/// One multi-page viewport owner for input, CPU regions and optional GPU output.
/// GPU batches reuse the same authoritative layout without per-page view owners.
class NativePagedDocumentView extends StatefulWidget {
  const NativePagedDocumentView({
    super.key,
    required this.document,
    this.controller,
    this.gpuController,
    this.editable = true,
    this.maxViewportHeight,
    this.maxPages = 256,
    this.touchNavigation = false,
    this.allowLargeDocuments = false,
    this.onViewportReady,
    this.onCurrentPageChanged,
    this.onUserScroll,
    this.onControllerChanged,
    this.onPagePoint,
    this.onPageContextMenu,
    this.onTableSelectionProperties,
    this.readClipboard,
    this.writeClipboard,
  });
  final NativeDocument document;
  final NativePagedViewportController? controller;

  /// Optional presentation owner for this exact [document]. The creator owns
  /// disposal and must await retirement before closing the Native document.
  final NativeTextureController? gpuController;
  final bool editable;

  /// Maximum body height when mobile toolbars are hidden. The Android output
  /// can reserve this height; navigation and hit testing use the visible area.
  final double? maxViewportHeight;
  final int maxPages;
  final bool touchNavigation;

  /// Enables sparse page measurements beyond [maxPages] for CPU touch views.
  final bool allowLargeDocuments;
  final ValueChanged<NativeEditorController?>? onControllerChanged;
  final void Function(int page, double x, double y)? onPagePoint;
  final NativePageContextMenu? onPageContextMenu;
  final NativeTableSelectionProperties? onTableSelectionProperties;
  final NativeClipboardReader? readClipboard;
  final NativeClipboardWriter? writeClipboard;

  /// The shared layout and (for CPU) decoded batch are ready for Flutter paint.
  /// GPU publication has its own controller state; this is not consumer completion.
  final ValueChanged<NativeDocumentViewport>? onViewportReady;

  /// The zero-based reading page after layout, independent of pixel delivery.
  /// Reports the initial page and each change at most once per frame.
  final ValueChanged<int>? onCurrentPageChanged;

  /// Actual vertical displacement during a finger pan, fling or scroll wheel.
  /// Positive values move further down the document, in logical pixels.
  final ValueChanged<double>? onUserScroll;
  @override
  State<NativePagedDocumentView> createState() =>
      _NativePagedDocumentViewState();
}

class _NativePagedDocumentViewState extends State<NativePagedDocumentView>
    with TickerProviderStateMixin, WidgetsBindingObserver {
  late NativePagedViewportController _controller;
  NativeEditorController? _editor;
  int? _reportedPage;
  bool _pageReportScheduled = false;
  double _touchZoom = 1;
  StreamSubscription<NativeDocumentInfo>? _changes;
  StreamSubscription<int>? _invalidations;
  List<NativePageSize>? _pages;
  List<_PageImage> _images = [];
  NativeDocumentViewport? _layout;
  double? _cpuDeviceScale;
  (ui.FlutterView, double, double)? _androidWindow;
  Size _androidBackingSize = Size.zero;
  (Size, double)? _surfaceFrameExtent;

  Object? _identity, _key, _error;
  int _serial = 0;
  bool _running = false, _cpuFallbackRequested = false;
  _ViewportRequest? _latest;
  Future<void> _retiring = Future.value();
  NativePageDimensions? _touchDimensions;
  final _currentTouchPageSizes = <int>{};
  NativeDocumentViewport? _reportedTouchLayout;
  // Keep the last sharp scene while Flutter composites a pan or pinch.
  NativeDocumentViewport? _androidScrollFrame;
  // Native may be replaying a new viewport while the compositor keeps the
  // sampled buffer at the last finger position.
  NativeDocumentViewport? _androidRetainedFrame;
  NativeDocumentViewport? get _androidDisplayedFrame =>
      _androidRetainedFrame ?? _androidScrollFrame;
  _ViewportRequest? _touchViewport;
  final _touchRasters = <_TouchRaster>[];
  int _retiringTouchBytes = 0;
  int? _expandedRasterCache, _disabledRasterCache;
  (int, int, int, int, int, double)? _cachedEditingPage;
  Timer? _touchSettle;
  bool _androidCommandZoom = false;
  bool _androidCaretNearEdge = false;
  (Size, double)? _deferredAndroidCaretExtent;
  Timer? _touchTypingSettle;
  Ticker? _fling;
  Ticker? _selectionScroll;
  double? _selectionDragY;
  Duration _lastSelectionScroll = Duration.zero;
  ClampingScrollSimulation? _flingX, _flingY;
  double _lastFlingTime = 0;
  bool _touchGesture = false;
  bool _pinched = false;
  bool _trackpadGesture = false;
  bool _followTouchCaret = false;
  bool _brakeTap = false;
  NativeTypingPreview? _typingPreview;
  Object? _paintedTypingToken;
  _TouchCaret? _touchCaret;
  Map<String, Object?>? _resizeTouchCaret;
  NativeViewportAnchor? _touchRebase;
  Set<_TouchRasterKey> _desiredDetails = const {};
  bool _touchDrainScheduled = false;
  bool _touchReadyScheduled = false;
  bool _touchMeasured = false;
  int _touchDirection = 1;
  final _mobileGpuViewKey = GlobalKey();
  NativeTextureController? _ownedMobileGpu;
  bool _mobileGpuSelecting = false;
  Object? _mobileGpuSelectionError;
  static const _androidGpuEnabled = bool.fromEnvironment(
    'RHWP_ANDROID_GPU',
    defaultValue: true,
  );
  int _mobileGpuEpoch = 0;
  NativeTextureController? get _gpu => widget.gpuController ?? _ownedMobileGpu;
  bool get _androidTouchGpu =>
      widget.touchNavigation && _gpu?.platform == NativeTexturePlatform.android;
  bool get _iosTouchGpu =>
      widget.touchNavigation &&
      _gpu?.platform == NativeTexturePlatform.iosMetalView;
  bool get _hasIosMetal => _iosTouchGpu && _gpu?.needsCpuFallback != true;
  bool get _mobileTouchGpu => _androidTouchGpu || _iosTouchGpu;
  bool get _touchGpuActive =>
      _androidTouchGpu && _gpu?.needsCpuFallback != true;

  NativeRasterSurface? _nativeSurface;
  bool _surfaceCreating = false, _surfaceDisabled = false;
  bool _surfaceScheduled = false, _surfacePresenting = false;
  int _surfaceEpoch = 0, _surfaceRasterVersion = 0;
  Object? _surfaceRequested;
  Color _surfaceBackground = const Color(0xffdddddd);
  NativeDocumentViewport? _surfaceFrameLayout;
  int _surfaceFrameVersion = -1;

  bool get _usesTouchRasters =>
      widget.touchNavigation && (_gpu == null || _mobileTouchGpu);
  bool get _compositingZoom =>
      _androidCommandZoom || (_touchGesture && _pinched);
  bool get _touchMoving =>
      _touchGesture ||
      _fling?.isActive == true ||
      _selectionScroll?.isActive == true;

  bool get _isIos => defaultTargetPlatform == TargetPlatform.iOS;
  bool get _mobileGpuEnabled => _isIos
      ? const bool.fromEnvironment('RHWP_IOS_GPU', defaultValue: true)
      : _androidGpuEnabled;

  void _considerMobileGpu() {
    if (kIsWeb ||
        (!_isIos && defaultTargetPlatform != TargetPlatform.android) ||
        !widget.touchNavigation ||
        widget.gpuController != null ||
        _ownedMobileGpu != null ||
        _mobileGpuSelecting ||
        _mobileGpuSelectionError != null ||
        !_mobileGpuEnabled) {
      return;
    }
    final document = widget.document, transport = widget.document.transport;
    if (transport is! NativeOwnerTransport) return;
    final capabilities = transport.capabilities[_isIos ? 'gpuMetal' : 'gpuGl'];
    if (capabilities is! Map || capabilities['available'] != true) return;
    _mobileGpuSelecting = true;
    final epoch = ++_mobileGpuEpoch;
    unawaited(
      NativePresentation.connect(nativeLibrary: transport.nativeLibraryPath)
          .then<void>((presentation) {
            if (!mounted || epoch != _mobileGpuEpoch || document.isDisposed) {
              return;
            }
            if (!presentation.available) {
              throw const NativeCallException(
                'unsupportedPresentation',
                'Native GPU snapshots are unavailable.',
              );
            }
            _mobileGpuSelecting = false;
            _closeNativeSurface();
            final display = View.of(context).display.size;
            _ownedMobileGpu = NativeTextureController(
              document: document,
              presentation: presentation,
              platform: _isIos
                  ? NativeTexturePlatform.iosMetalView
                  : NativeTexturePlatform.android,
              useTileGroups:
                  _isIos && display.width * display.height > 4 * 1024 * 1024,
              operationTimeout: const Duration(seconds: 10),
            );
            _bindGpu();
            _invalidate(metadata: true);
          })
          .catchError((Object error) {
            if (!mounted || epoch != _mobileGpuEpoch) return;
            _mobileGpuSelecting = false;
            _mobileGpuSelectionError = error;
            setState(() => _key = null);
          }),
    );
  }

  void _closeMobileGpu() {
    ++_mobileGpuEpoch;
    _mobileGpuSelecting = false;
    final previous = _ownedMobileGpu;
    _ownedMobileGpu = null;
    previous?.removeListener(_gpuChanged);
    previous?.dispose();
  }

  void _considerNativeSurface(Size size, double dpr) {
    final transport = widget.document.transport;
    if (_nativeSurface != null ||
        _surfaceCreating ||
        _surfaceDisabled ||
        !_usesTouchRasters ||
        _touchGpuActive ||
        _mobileGpuSelecting ||
        kIsWeb ||
        defaultTargetPlatform != TargetPlatform.android ||
        transport is! NativeRasterTileTransport ||
        !(transport as NativeRasterTileTransport).supportsNativeRasterTiles) {
      return;
    }
    final width = (size.width * dpr).ceil(),
        height = (size.height * dpr).ceil();
    if (width < 1 ||
        height < 1 ||
        width > 8192 ||
        height > 8192 ||
        width * height > 8 * 1024 * 1024) {
      return;
    }
    _surfaceCreating = true;
    final epoch = ++_surfaceEpoch;
    unawaited(
      NativeRasterSurface.create(width, height).then<void>(
        (surface) {
          if (!mounted || epoch != _surfaceEpoch) {
            unawaited(
              surface.disposeSurface().then<void>(
                (_) {},
                onError: (Object _) {},
              ),
            );
            return;
          }
          _surfaceCreating = false;
          _nativeSurface = surface;
          surface.addListener(_nativeSurfaceChanged);
          _invalidate(metadata: true);
        },
        onError: (Object _, StackTrace _) {
          if (!mounted || epoch != _surfaceEpoch) return;
          _surfaceCreating = false;
          _surfaceDisabled = true;
          setState(() => _key = null);
        },
      ),
    );
  }

  void _nativeSurfaceChanged() {
    if (!mounted) return;
    final surface = _nativeSurface;
    if (surface?.error != null) {
      _fallbackFromNativeSurface();
      return;
    }
    setState(() {
      _surfaceRequested = null;
      if (surface?.available != true) _surfaceFrameLayout = null;
    });
  }

  void _closeNativeSurface() {
    ++_surfaceEpoch;
    _surfaceCreating = false;
    final surface = _nativeSurface;
    _nativeSurface = null;
    _surfaceRequested = null;
    _surfaceFrameLayout = null;
    _surfaceFrameVersion = -1;
    surface?.removeListener(_nativeSurfaceChanged);
    if (surface != null) {
      unawaited(
        surface.disposeSurface().then<void>((_) {}, onError: (Object _) {}),
      );
    }
  }

  void _fallbackFromNativeSurface() {
    _surfaceDisabled = true;
    _closeNativeSurface();
    if (mounted) _invalidate(metadata: true);
  }

  void _scheduleNativeScene(Color background) {
    _surfaceBackground = background;
    final surface = _nativeSurface;
    final layout = _layout;
    if (surface == null ||
        !surface.available ||
        layout == null ||
        _surfaceScheduled ||
        _surfacePresenting) {
      return;
    }
    final key = (
      layout,
      _surfaceRasterVersion,
      surface.generation,
      background.toARGB32(),
      _androidBackingSize,
    );
    if (_surfaceRequested == key) return;
    _surfaceScheduled = true;
    WidgetsBinding.instance.addPostFrameCallback((_) {
      _surfaceScheduled = false;
      if (mounted && identical(surface, _nativeSurface)) {
        unawaited(_presentNativeScene(surface, background));
      }
    });
    // An old Surface may finish after the replacement view has become idle.
    WidgetsBinding.instance.scheduleFrame();
  }

  Future<void> _presentNativeScene(
    NativeRasterSurface surface,
    Color background,
  ) async {
    final layout = _layout;
    if (layout == null || _surfacePresenting || !surface.available) return;
    final version = _surfaceRasterVersion;
    final extent = _androidBackingSize;
    final key = (
      layout,
      version,
      surface.generation,
      background.toARGB32(),
      extent,
    );
    if (_surfaceRequested == key) return;
    _surfaceRequested = key;
    _surfacePresenting = true;
    final dpr = MediaQuery.devicePixelRatioOf(context);
    final held = <_TouchRaster>[];
    final pages = <Map<String, Object?>>[], tiles = <Map<String, Object?>>[];
    Map<String, Object?> rect(Rect value) => {
      'left': value.left * dpr,
      'top': value.top * dpr,
      'right': value.right * dpr,
      'bottom': value.bottom * dpr,
    };
    final width = (extent.width * dpr).ceil();
    final height = (extent.height * dpr).ceil();
    // The Android backing surface can extend below the visible widget while
    // the keyboard is open. Its reserved rows still need their cached tiles.
    final clip = Rect.fromLTWH(0, 0, width / dpr, height / dpr);
    final placements = {
      for (final page in layout.missingPageSizes)
        page: layout.geometryFor(page),
      ...layout.visiblePages,
    };
    for (final entry in placements.entries) {
      final geometry = entry.value, bounds = entry.value.pageBounds;
      final pageClip = bounds.intersect(clip);
      if (pageClip.isEmpty) continue;
      pages.add(rect(bounds));
      for (final raster in _touchRasters.where(
        (r) => r.page == entry.key && r.nativeTileId != null,
      )) {
        final destination = raster.visibleDestination(geometry, pageClip);
        if (destination == null) continue;
        raster.retainForSurface();
        held.add(raster);
        tiles.add({
          'id': raster.nativeTileId,
          ...rect(destination),
          'clipLeft': bounds.left * dpr,
          'clipTop': bounds.top * dpr,
          'clipRight': bounds.right * dpr,
          'clipBottom': bounds.bottom * dpr,
        });
      }
    }
    try {
      final posted = await surface.present(
        width: width,
        height: height,
        background: background.toARGB32(),
        pages: pages,
        tiles: tiles,
      );
      if (!mounted || !identical(surface, _nativeSurface)) return;
      if (posted) {
        setState(() {
          _surfaceFrameLayout = layout;
          _surfaceFrameExtent = (extent, dpr);
          _surfaceFrameVersion = version;
        });
        _reportTouchReady();
      } else if (!posted && surface.available && _surfaceRequested == key) {
        _fallbackFromNativeSurface();
      }
    } catch (_) {
      if (mounted && identical(surface, _nativeSurface)) {
        _fallbackFromNativeSurface();
      }
    } finally {
      for (final raster in held) {
        raster.releaseFromSurface();
      }
      _surfacePresenting = false;
      if (mounted && _nativeSurface?.available == true) {
        _scheduleNativeScene(_surfaceBackground);
      }
    }
  }

  Object? _sourceIdentity() {
    final info = widget.document.info;
    return info == null
        ? null
        : (info.documentId, info.revision, info.fontGeneration, info.pageCount);
  }

  @override
  void initState() {
    super.initState();
    WidgetsBinding.instance.addObserver(this);
    _bindController();
    _bindDocument();
    _bindGpu();
  }

  void _bindGpu() {
    final gpu = _gpu;
    if (gpu != null && !identical(gpu.document, widget.document)) {
      throw ArgumentError('GPU and paged view must share one Native document.');
    }
    _cpuFallbackRequested = gpu?.needsCpuFallback ?? false;
    gpu?.addListener(_gpuChanged);
  }

  void _gpuChanged() {
    if (!mounted) return;
    final gpu = _gpu;
    if (gpu?.needsCpuFallback == true && !_cpuFallbackRequested) {
      _cpuFallbackRequested = true;
      scheduleMicrotask(() {
        if (mounted) _invalidate(retainTouch: _iosTouchGpu);
      });
    } else if (_iosTouchGpu && gpu!.canDisplay) {
      _reportTouchReady();
    } else if (_androidTouchGpu && gpu!.needsCpuPreview) {
      // Reuse the current layout and view generation. Invalidating here would
      // cancel the accepted GPU frame whose publication we are waiting for.
      _queueTouchRaster();
    } else if (_androidTouchGpu && gpu?.canDisplay == true) {
      if (_androidScrollFrame != null) {
        // Publication may arrive after the last pointer or fling tick.
        scheduleMicrotask(() {
          if (mounted) setState(() {});
        });
      }
      if (_cpuFallbackRequested) {
        _cpuFallbackRequested = false;
        // Retire a bitmap fallback only after the replacement is visible.
        if (_nativeSurface != null || _surfaceCreating) {
          scheduleMicrotask(() {
            if (!mounted || !identical(gpu, _gpu) || gpu!.needsCpuFallback) {
              return;
            }
            _closeNativeSurface();
            _clearTouchRasters();
            setState(() {});
            _reportTouchReady();
          });
        }
      }
      _reportTouchReady();
    }
  }

  void _bindController() {
    _controller = widget.controller ?? NativePagedViewportController();
    _attachController();
    _controller.addListener(_navigate);
  }

  void _resetNavigation() {
    _selectionDragChanged(null);
    _controller._layout = null;
    _reportedPage = null;
    _controller._requestedPage = null;
    _controller._scroll = 0;
    _controller._horizontal = 0;
  }

  void _attachController() {
    final previous = _controller._documentOwner;
    if (previous != null && !identical(previous, widget.document)) {
      _resetNavigation();
    }
    _controller._documentOwner = widget.document;
    _controller._view = this;
  }

  Map<String, Object?>? _rendererStatus() {
    if (!mounted ||
        kIsWeb ||
        (!_isIos && defaultTargetPlatform != TargetPlatform.android) ||
        widget.document.isDisposed ||
        widget.document.info == null) {
      return null;
    }
    final gpu = _gpu, viewport = _touchViewport, layout = _layout;
    final published = gpu?.mobilePublishedFrame ?? const <String, Object?>{};
    final showRetained =
        gpu?.retainsPreviousFrame == true &&
        (_androidRetainedFrame != null && gpu!.canFreezeAndroidFrame ||
            _androidScrollFrame == null &&
                !(gpu!.needsCpuPreview &&
                    layout != null &&
                    _hasCurrentTouchCover(layout)));
    final String output;
    if (gpu?.phase == NativeTexturePhase.failed) {
      output = 'failed';
    } else if (gpu?.canDisplay == true || showRetained) {
      output = _iosTouchGpu ? 'metalView' : 'gpuTexture';
    } else if (_nativeSurface != null &&
        _surfaceFrameLayout != null &&
        _surfaceFrameExtent == (_androidBackingSize, viewport?.dpr)) {
      output = 'cpuSurface';
    } else {
      output = 'cpuTiles';
    }
    final capabilities =
        widget.document.transport.capabilities[_isIos ? 'gpuMetal' : 'gpuGl'];
    Object? reason = gpu?.diagnostic ?? _mobileGpuSelectionError;
    if (gpu == null && reason == null && !_mobileGpuSelecting) {
      if (!_mobileGpuEnabled) {
        reason = _isIos ? 'RHWP_IOS_GPU=false' : 'RHWP_ANDROID_GPU=false';
      } else if (widget.document.transport is! NativeOwnerTransport) {
        reason = 'Native presentation owner unavailable';
      } else if (capabilities is! Map || capabilities['available'] != true) {
        reason = _isIos
            ? 'Native gpuMetal unavailable'
            : 'Native gpuGl unavailable';
      }
    }
    return {
      'output': output,
      if (_isIos) 'platform': 'ios',
      'phase':
          gpu?.phase.name ??
          (_mobileGpuSelecting ? 'initializing' : 'unavailable'),
      if (reason != null) 'reason': reason.toString(),
      if (viewport != null) ...{
        'width': (viewport.size.width * viewport.dpr).ceil(),
        'height': (viewport.size.height * viewport.dpr).ceil(),
        'dpr': viewport.dpr,
      },
      if (published.isNotEmpty) 'lastGpuFrame': published,
    };
  }

  void _bindDocument() {
    _attachController();
    _identity = _sourceIdentity();
    _changes = widget.document.changes.listen((_) {
      final previous = _identity as (int, int, int, int)?;
      final next = _sourceIdentity() as (int, int, int, int)?;
      if (previous == next) return;
      if (previous?.$1 != next?.$1) {
        _expandedRasterCache = null;
        _disabledRasterCache = null;
        _cachedEditingPage = null;
        _resetNavigation();
        _touchCaret = null;
        _resizeTouchCaret = null;
        _followTouchCaret = false;
        _stopFling();
      }
      final hold =
          _usesTouchRasters &&
          previous != null &&
          next != null &&
          previous.$1 == next.$1 &&
          previous.$3 == next.$3;
      final pageCountChanged = previous?.$4 != next?.$4;
      if (hold) {
        if (pageCountChanged) {
          _touchRebase = (_layout ?? _controller._layout)?.anchorAt(
            _controller.scrollOffset,
          );
        }
        _touchTypingSettle?.cancel();
        _touchTypingSettle = Timer(const Duration(milliseconds: 150), () {
          _touchTypingSettle = null;
          // Keep publishing even if the native caret is unavailable or late.
          if (_deferredAndroidCaretExtent != null) {
            setState(() => _deferredAndroidCaretExtent = null);
          }
          _queueTouchRaster();
        });
      }
      _identity = next;
      _invalidate(
        metadata: true,
        retainTouch: hold,
        pageCountChanged: pageCountChanged,
      );
    });
    _invalidations = widget.document.rasterInvalidations.listen((_) {
      // Mobile retires pixels when the authoritative document changes, not
      // when an edit enters the FIFO and could still fail or be cancelled.
      if (!_usesTouchRasters) {
        _invalidate(metadata: true);
      } else if (mounted &&
          _touchViewport?.generation != widget.document.viewGeneration) {
        setState(() => _key = null);
      }
    });
  }

  void _navigate() {
    _deferredAndroidCaretExtent = null;
    if (!_usesTouchRasters) {
      _invalidate();
      return;
    }
    _followTouchCaret = false;
    _resizeTouchCaret = null;
    _touchRebase = null;
    final previous = _layout;
    if (!_touchGesture &&
        previous != null &&
        previous.zoom != _controller.zoom) {
      _stopFling();
      _retainAndroidGestureFrame(previous);
      _androidCommandZoom = _androidScrollFrame != null;
    }
    final jump = _controller._requestedPage;
    if (jump != null) {
      // Fit-page and fit-width zoom then jump to the already visible page.
      if (!_androidCommandZoom ||
          previous?.visiblePages.containsKey(jump) != true) {
        _androidScrollFrame = null;
        _androidCommandZoom = false;
      }
      _stopFling();
      _selectionDragChanged(null);
    }
    _scheduleTouchRaster();
    setState(() => _error = null);
  }

  void _scheduleTouchRaster() {
    _touchSettle?.cancel();
    _touchSettle = Timer(const Duration(milliseconds: 100), () {
      _touchSettle = null;
      if (_androidCommandZoom || _iosTouchGpu) {
        setState(() => _androidCommandZoom = false);
      }
      _queueTouchRaster();
    });
  }

  void _clearImages() {
    _cpuDeviceScale = null;
    if (_images.isEmpty) return;
    final previous = _images;
    _images = [];
    final done = Completer<void>();
    final prior = _retiring;
    WidgetsBinding.instance.addPostFrameCallback((_) {
      for (final item in previous) {
        item.image.dispose();
      }
      done.complete();
    });
    WidgetsBinding.instance.scheduleFrame();
    _retiring = Future.wait([prior, done.future]).then((_) {});
  }

  void _invalidate({
    bool metadata = false,
    bool retainTouch = false,
    bool pageCountChanged = false,
  }) {
    if (!mounted) return;
    _androidCommandZoom = false;
    _androidScrollFrame = null;
    ++_serial;
    _latest = null;
    _key = null;
    if (!widget.document.isDisposed) widget.document.beginView();
    final gpu = _gpu;
    final awaitCaret =
        retainTouch &&
        _followTouchCaret &&
        (_androidCaretNearEdge || pageCountChanged) &&
        _touchGpuActive &&
        (gpu!.canDisplay || gpu.retainsPreviousFrame) &&
        _touchViewport != null;
    _deferredAndroidCaretExtent = awaitCaret
        ? (_androidBackingSize, _touchViewport!.dpr)
        : null;
    gpu?.suspendViewport(retainAndroidFrame: awaitCaret);
    _clearImages();
    if (!retainTouch) {
      _clearTouchRasters();
      _surfaceFrameLayout = null;
      _surfaceRequested = null;
      _resizeTouchCaret = null;
      _typingPreview = null;
      _paintedTypingToken = null;
      _touchRebase = null;
      _touchTypingSettle?.cancel();
      _touchTypingSettle = null;
    }
    _desiredDetails = const {};
    _reportedTouchLayout = null;
    _touchViewport = null;
    _layout = null;
    if (metadata) {
      _pages = null;
      _currentTouchPageSizes.clear();
      // Retained images keep their measured placement until a new result
      // proves a size changed. Fresh raster requests still need a current size.
      if (!retainTouch) {
        _touchDimensions = null;
        _touchMeasured = false;
      }
    }
    setState(() {
      _error = null;
    });
  }

  bool _current(_ViewportRequest request) =>
      mounted &&
      request.serial == _serial &&
      !widget.document.isDisposed &&
      request.generation == widget.document.viewGeneration;

  void _retainAndroidGestureFrame(NativeDocumentViewport layout) {
    if (_touchGpuActive &&
        _androidScrollFrame == null &&
        _gpu!.displaysDocumentViewport(
          layout,
          deviceScale: _touchViewport?.dpr,
        )) {
      _androidScrollFrame = layout;
    }
  }

  void _reportUserScroll(double previous) {
    final delta = _controller.scrollOffset - previous;
    if (delta != 0) widget.onUserScroll?.call(delta);
  }

  void _updateScale(ScaleUpdateDetails event) {
    // Flutter reports two pointers for a trackpad pan as well as a pinch.
    _pinched |= _trackpadGesture ? event.scale != 1 : event.pointerCount > 1;
    final previous = _controller.scrollOffset;
    if (_usesTouchRasters) {
      _moveTouchViewport(event);
    } else {
      _controller.setZoom((_touchZoom * event.scale).clamp(.25, 4));
      _controller.scrollTo(
        previous - event.focalPointDelta.dy,
        horizontal: _controller.horizontalOffset - event.focalPointDelta.dx,
      );
    }
    if (!_pinched) _reportUserScroll(previous);
  }

  void _moveTouchViewport(ScaleUpdateDetails event) {
    _followTouchCaret = false;
    final current = _layout;
    if (current == null) return;
    // Multiple pointer updates can arrive before LayoutBuilder runs again.
    final layout = current.zoom == _controller.zoom
        ? current
        : current.repositioned(zoom: _controller.zoom);
    final nextZoom = (_touchZoom * event.scale).clamp(.25, 4.0);
    final motion = event.focalPointDelta;
    if (motion.dy != 0) _touchDirection = motion.dy < 0 ? 1 : -1;
    final scroll = Offset(
      _controller.horizontalOffset,
      _controller.scrollOffset,
    );
    if (nextZoom != _controller.zoom || motion != Offset.zero) {
      _retainAndroidGestureFrame(current);
    }
    if (nextZoom == _controller.zoom) {
      _controller._moveTouch(layout, nextZoom, scroll - motion);
      return;
    }
    final focus = event.localFocalPoint;
    final previous = focus - motion;
    final anchor = layout.anchorAt(scroll.dy + previous.dy);
    final zoomed = layout.repositioned(zoom: nextZoom);
    final documentX = scroll.dx + previous.dx - layout.contentWidth / 2;
    _controller._moveTouch(
      zoomed,
      nextZoom,
      Offset(
        documentX * zoomed.scale / layout.scale +
            zoomed.contentWidth / 2 -
            focus.dx,
        zoomed.offsetForAnchor(anchor) - focus.dy,
      ),
    );
  }

  void _beginTouch(ScaleStartDetails event) {
    _stopFling();
    _selectionDragChanged(null);
    _resizeTouchCaret = null;
    _touchZoom = _controller.zoom;
    _touchGesture = true;
    _trackpadGesture = event.kind == PointerDeviceKind.trackpad;
    _pinched = !_trackpadGesture && event.pointerCount > 1;
  }

  void _endTouch(ScaleEndDetails event) {
    _touchGesture = false;
    if (_androidScrollFrame != null || _iosTouchGpu) setState(() {});
    if (!_usesTouchRasters || _pinched || _trackpadGesture || _layout == null) {
      _queueTouchRaster();
      return;
    }
    final velocity = -event.velocity.pixelsPerSecond;
    ClampingScrollSimulation? flingAxis(double speed) {
      if (speed.abs() < kMinFlingVelocity) return null;
      return ClampingScrollSimulation(
        position: 0,
        velocity: speed.clamp(-kMaxFlingVelocity, kMaxFlingVelocity),
      );
    }

    _flingX = flingAxis(velocity.dx);
    _flingY = flingAxis(velocity.dy);
    if (_flingX == null && _flingY == null) {
      _queueTouchRaster();
      return;
    }
    _lastFlingTime = 0;
    (_fling ??= createTicker(_advanceFling)).start();
  }

  void _advanceFling(Duration elapsed) {
    final layout = _layout ?? _controller._layout;
    if (layout == null) {
      _stopFling();
      return;
    }
    final t = elapsed.inMicroseconds / Duration.microsecondsPerSecond;
    final x = _flingX;
    final y = _flingY;
    final horizontal =
        _controller.horizontalOffset +
        (x == null ? 0 : x.x(t) - x.x(_lastFlingTime));
    final previous = _controller.scrollOffset;
    final vertical = previous + (y == null ? 0 : y.x(t) - y.x(_lastFlingTime));
    _controller._moveTouch(
      layout,
      _controller.zoom,
      Offset(horizontal, vertical),
    );
    _reportUserScroll(previous);
    _lastFlingTime = t;
    if (x?.isDone(t) == true ||
        horizontal < 0 ||
        horizontal > layout.maxHorizontalExtent) {
      _flingX = null;
    }
    if (y?.isDone(t) == true ||
        vertical < 0 ||
        vertical > layout.maxScrollExtent) {
      _flingY = null;
    }
    if (_flingX == null && _flingY == null) {
      _stopFling();
      _scheduleTouchRaster();
    }
  }

  void _stopFling() {
    if (_fling?.isActive == true) {
      _fling!.stop();
      if (_androidScrollFrame != null) setState(() {});
    }
    _flingX = null;
    _flingY = null;
  }

  double _selectionScrollSpeed(double y, double extent) {
    final edge = math.min(56.0, extent / 4);
    final top = ((edge - y) / edge).clamp(0.0, 1.0);
    final bottom = ((y - extent + edge) / edge).clamp(0.0, 1.0);
    return (bottom - top) * 680;
  }

  void _stopSelectionScroll() {
    if (_selectionScroll?.isActive != true) return;
    _selectionScroll!.stop();
    _scheduleTouchRaster();
  }

  void _selectionDragChanged(double? y) {
    _selectionDragY = y;
    final layout = _layout;
    if (y == null ||
        layout == null ||
        _selectionScrollSpeed(y, layout.viewport.height) == 0) {
      _stopSelectionScroll();
      return;
    }
    if (_selectionScroll?.isActive == true) return;
    _stopFling();
    _followTouchCaret = false;
    _resizeTouchCaret = null;
    _lastSelectionScroll = Duration.zero;
    (_selectionScroll ??= createTicker(_advanceSelectionScroll)).start();
  }

  void _advanceSelectionScroll(Duration elapsed) {
    final layout = _layout, y = _selectionDragY;
    if (layout == null || y == null) {
      _stopSelectionScroll();
      return;
    }
    // A late frame or resume must not jump over document content.
    final seconds =
        ((elapsed - _lastSelectionScroll).inMicroseconds /
                Duration.microsecondsPerSecond)
            .clamp(0.0, .05);
    _lastSelectionScroll = elapsed;
    if (seconds == 0) return;
    final speed = _selectionScrollSpeed(y, layout.viewport.height);
    final scroll = _controller.scrollOffset;
    final next = (scroll + speed * seconds).clamp(0.0, layout.maxScrollExtent);
    if (next == scroll) {
      _stopSelectionScroll();
      return;
    }
    _touchDirection = speed < 0 ? -1 : 1;
    _controller._moveTouch(
      layout,
      _controller.zoom,
      Offset(_controller.horizontalOffset, next),
    );
  }

  void _caretChanged(Map<String, Object?>? caret) {
    final page = caret?['page'];
    final x = caret?['x'], y = caret?['y'], height = caret?['height'];
    _touchCaret = page is int && x is num && y is num && height is num
        ? (
            page: page,
            rect: Rect.fromLTWH(
              x.toDouble(),
              y.toDouble(),
              0,
              height.toDouble(),
            ),
          )
        : null;
    if (_selectionDragY == null &&
        (!_usesTouchRasters || (_followTouchCaret && !_touchMoving))) {
      _followTouchCaret = false;
      final previous = _layout;
      final offset = Offset(
        _controller.horizontalOffset,
        _controller.scrollOffset,
      );
      _controller._follow(caret);
      if (previous != null &&
          _gpu?.canFreezeAndroidFrame == true &&
          offset !=
              Offset(_controller.horizontalOffset, _controller.scrollOffset)) {
        _retainAndroidGestureFrame(previous);
      }
      if (_usesTouchRasters) _resizeTouchCaret = caret;
    } else if (_resizeTouchCaret != null) {
      _resizeTouchCaret = caret;
    }
    if (_deferredAndroidCaretExtent != null) {
      setState(() => _deferredAndroidCaretExtent = null);
    }
    if (_touchTypingSettle != null) _queueTouchRaster();
  }

  bool _caretAtScrollableEdge() {
    final caret = _resizeTouchCaret, layout = _layout;
    if (caret == null || layout == null) return false;
    final geometry = layout.visiblePages[caret['page']];
    if (geometry == null) return true;
    final rect = geometry.caret(caret), line = rect.height;
    return layout.scrollOffset > 0 && rect.top <= line ||
        layout.scrollOffset < layout.maxScrollExtent &&
            rect.bottom >= layout.viewport.height - line ||
        layout.horizontalOffset > 0 && rect.left <= line ||
        layout.horizontalOffset < layout.maxHorizontalExtent &&
            rect.right >= layout.viewport.width - line;
  }

  void _caretIntent() {
    // Interior typing can submit immediately. At a scrollable edge, a wrap
    // or paragraph break can move the line just beyond the current viewport.
    if (_touchGpuActive && !_followTouchCaret) {
      _androidCaretNearEdge = _caretAtScrollableEdge();
    }
    _followTouchCaret = true;
    _resizeTouchCaret = null;
    _stopFling();
  }

  void _touchPointerDown(PointerDownEvent event) {
    if (event.kind == PointerDeviceKind.touch) {
      _brakeTap = _fling?.isActive == true;
      _resizeTouchCaret = null;
      if (_brakeTap) _followTouchCaret = false;
    } else if (event.kind == PointerDeviceKind.mouse &&
        (event.buttons & kPrimaryButton) != 0) {
      _followTouchCaret = false;
      _resizeTouchCaret = null;
    }
    _stopFling();
    _selectionDragChanged(null);
  }

  void _showTypingPreview(NativeTypingPreview? preview) {
    if (_touchGpuActive || !mounted || identical(_typingPreview, preview)) {
      return;
    }
    if (preview != null && !preview.matchesSource(widget.document.info)) return;
    // Pending edits and acknowledgements change scheduling only. Repaint
    // when a Native raster arrives, or resume work when the edit is cleared.
    _typingPreview = preview;
    if (preview == null) {
      _queueTouchRaster();
      return;
    }
    final accepted = preview.accepted;
    if (accepted == null) {
      // The preview remembers the old location. Only a subsequent Native
      // caret notification can confirm where this edit actually landed.
      _touchCaret = null;
      return;
    }
    final layout = _layout ?? _controller._layout;
    final document = widget.document;
    if (!_running &&
        !_touchMoving &&
        _retiringTouchBytes == 0 &&
        document.transport.capabilities['renderPatch'] == true &&
        identical(accepted, document.info) &&
        _identity == _sourceIdentity() &&
        layout != null &&
        layout.pages.length == accepted.pageCount &&
        preview.source.pageCount == accepted.pageCount) {
      final dpr = MediaQuery.devicePixelRatioOf(context);
      final target = _TouchRasterTarget.typingLine(
        layout,
        dpr,
        preview,
        _touchCaret,
      );
      if (target != null &&
          !_touchRasters.any(
            (raster) =>
                raster.key == target.key &&
                raster.isFresh(accepted) &&
                _encloses(raster.region, target.region),
          )) {
        final request = _ViewportRequest(
          layout.viewport,
          dpr,
          document.viewGeneration,
          _serial,
        );
        _running = true;
        unawaited(_paintAcceptedLine(request, target, preview.token));
        return;
      }
    }
    _queueTouchRaster();
  }

  Future<void> _paintAcceptedLine(
    _ViewportRequest request,
    _TouchRasterTarget target,
    Object token,
  ) async {
    try {
      // Submit before the editor queries caretRect. A new edit or a viewport
      // change can still cancel this request and invalidate its frame stamp.
      await _renderTouchTarget(request, target, typingToken: token);
    } catch (_) {
      // A changed extent or lost surface can invalidate this first crop.
      // The normal raster pass measures this revision and reports its errors.
    } finally {
      _running = false;
      _queueTouchRaster();
    }
  }

  void _configureTouchViewport(Size size, double dpr) {
    final request = _ViewportRequest(
      size,
      dpr,
      widget.document.viewGeneration,
      _serial,
    );
    _touchViewport = request;
    try {
      final count = widget.document.info!.pageCount;
      if (!widget.allowLargeDocuments &&
          (widget.maxPages < 1 ||
              widget.maxPages > 256 ||
              count > widget.maxPages)) {
        throw const NativeCallException(
          'pageLimit',
          'Reference document viewport supports at most 256 pages.',
        );
      }
      _touchDimensions =
          _touchDimensions?.resized(count) ??
          NativePageDimensions(pageCount: count);
      final jump = _controller._requestedPage;
      _updateTouchLayout(
        request,
        anchor: jump == null
            ? _touchRebase
            : NativeViewportAnchor.pageStart(jump),
        revealCaretOnShrink: jump == null,
      );
      _touchRebase = null;
      _controller._requestedPage = null;
      _reportTouchReady();
      _queueTouchRaster();
    } catch (error) {
      _layout = null;
      _error = error;
    }
  }

  void _updateTouchLayout(
    _ViewportRequest request, {
    NativeViewportAnchor? anchor,
    bool revealCaretOnShrink = false,
  }) {
    final previous = _layout ?? _controller._layout;
    var layout = NativeDocumentViewport.lazy(
      dimensions: _touchDimensions!,
      viewport: request.size,
      zoom: _controller.zoom,
      scrollOffset: _controller.scrollOffset,
      horizontalOffset: _controller.horizontalOffset,
      maxVisiblePages: 12,
      anchor: anchor,
      fitEstimatedWidth: true,
    );
    if (anchor != null &&
        previous != null &&
        previous.viewport.width == layout.viewport.width &&
        previous.contentWidth != layout.contentWidth) {
      final centerShift = (layout.contentWidth - previous.contentWidth) / 2;
      layout = layout.repositioned(
        horizontalOffset: (_controller.horizontalOffset + centerShift).clamp(
          0.0,
          layout.maxHorizontalExtent,
        ),
      );
    }
    // The keyboard can shrink the body after a tap's Native caret reply.
    final caret = _resizeTouchCaret;
    if (revealCaretOnShrink &&
        !_touchMoving &&
        caret != null &&
        previous != null &&
        previous.viewport.width == layout.viewport.width &&
        previous.viewport.height > layout.viewport.height) {
      final offset = _controller._offsetToReveal(
        layout,
        caret,
        bottomInset: 12,
      );
      if (offset != null) {
        if (_gpu?.documentSurfaceSize == _androidBackingSize) {
          _retainAndroidGestureFrame(previous);
        }
        layout = layout.repositioned(
          scrollOffset: offset.dy,
          horizontalOffset: offset.dx,
        );
      }
    }
    _layout = layout;
    _controller._accept(layout);
    _schedulePageReport();
    _key = (
      _sourceIdentity(),
      request.size,
      request.dpr,
      _controller.zoom,
      _controller.scrollOffset,
      _controller.horizontalOffset,
      null,
    );
  }

  bool _hasCurrentTouchCover(NativeDocumentViewport layout) {
    final info = widget.document.info;
    return info != null &&
        layout.missingPageSizes.isEmpty &&
        layout.visiblePages.isNotEmpty &&
        layout.visiblePages.keys.every(
          (page) => _touchRasters.any(
            (raster) =>
                raster.page == page &&
                raster.image != null &&
                raster.isFresh(info) &&
                _encloses(raster.region, layout.regionFor(page)),
          ),
        );
  }

  bool _hasSettledTouchCover(NativeDocumentViewport layout, double dpr) {
    if (!_hasCurrentTouchCover(layout)) return false;
    final info = widget.document.info!;
    final fresh = {
      for (final raster in _touchRasters)
        if (raster.image != null && raster.isFresh(info)) raster.key,
    };
    // Use the same target grid and memory budget as the CPU painter.
    return _TouchRasterTarget.details(
      layout,
      dpr,
      _touchCaret,
    ).every((target) => fresh.contains(target.key));
  }

  /// Returns the compositor offset of the scene currently assigned to Native.
  /// Keep the last sampled image in document coordinates through a rebase.
  /// Legacy producers hand off to decoded page pixels at the new position.
  Offset? _androidScrollTranslation(
    NativeDocumentViewport? layout,
    double dpr,
  ) {
    final target = _androidScrollFrame;
    final gpu = _gpu;
    if (target == null) {
      _androidRetainedFrame = null;
      return null;
    }
    // Once the target is posted, let Flutter sample it at its own geometry
    // before asking for another rebase during a long fling.
    final arrived =
        _androidRetainedFrame != null &&
        gpu?.displaysDocumentViewport(target, deviceScale: dpr) == true;
    if (arrived || gpu?.canFreezeAndroidFrame != true) {
      _androidRetainedFrame = null;
    }
    final anchor = _androidDisplayedFrame!;
    if (layout == null ||
        gpu == null ||
        !_touchGpuActive ||
        gpu.isPaused ||
        widget.document.isDisposed ||
        widget.document.info == null ||
        layout.viewport != anchor.viewport &&
            (layout.viewport.width != anchor.viewport.width ||
                gpu.documentSurfaceSize != _androidBackingSize) ||
        gpu.outputDeviceScale != dpr ||
        anchor.visiblePages.isEmpty) {
      _androidScrollFrame = null;
      _androidRetainedFrame = null;
      return null;
    }
    final scale = layout.scale / anchor.scale;
    final delta = layout.translationFrom(
      anchor,
      anchor.visiblePages.keys.first,
    );
    final transformed = scale != 1 || delta != Offset.zero;
    if (!transformed &&
        !_touchMoving &&
        gpu.displaysDocumentViewport(layout, deviceScale: dpr)) {
      _androidScrollFrame = null;
      return null;
    }
    if (arrived) {
      WidgetsBinding.instance.addPostFrameCallback((_) {
        if (mounted) setState(() {});
      });
    }
    if (arrived || _androidRetainedFrame != null) return delta;
    // Keep one published scene through a pinch or a burst of zoom commands.
    if (_compositingZoom) return delta;
    final viewport = Offset.zero & layout.viewport;
    // Refresh long drags and flings before their full-resolution pixels have
    // entirely left the screen, and always refresh the final resting position.
    final refresh =
        !_touchMoving ||
        delta.dy.abs() >= viewport.height / 2 ||
        delta.dx.abs() >= viewport.width / 2;
    if (!transformed ||
        !refresh ||
        layout.missingPageSizes.isNotEmpty ||
        _touchMoving && !gpu.canDisplay) {
      return delta;
    }
    final retain =
        gpu.canFreezeAndroidFrame &&
        gpu.displaysDocumentViewport(anchor, deviceScale: dpr);
    if (retain ||
        (_touchMoving
            ? _hasCurrentTouchCover(layout) ||
                  !viewport.overlaps(delta & (layout.viewport * scale))
            : _hasSettledTouchCover(layout, dpr))) {
      if (retain) _androidRetainedFrame = anchor;
      _androidScrollFrame = layout;
      return retain ? delta : Offset.zero;
    }
    return delta;
  }

  void _schedulePageReport() {
    if (widget.onCurrentPageChanged == null ||
        _pageReportScheduled ||
        _reportedPage == _controller.currentPage) {
      return;
    }
    _pageReportScheduled = true;
    WidgetsBinding.instance.addPostFrameCallback((_) {
      _pageReportScheduled = false;
      if (!mounted || _controller._layout == null) return;
      final page = _controller.currentPage;
      if (page == _reportedPage) return;
      _reportedPage = page;
      widget.onCurrentPageChanged?.call(page);
    });
    WidgetsBinding.instance.ensureVisualUpdate();
  }

  void _reportTouchReady() {
    final layout = _layout;
    bool hasPixels(NativeDocumentViewport value) {
      if (_iosTouchGpu &&
          _gpu!.displaysDocumentViewport(
            value,
            deviceScale: _touchViewport?.dpr,
          )) {
        return true;
      }
      if (_touchGpuActive) {
        return _gpu!.displaysDocumentViewport(
              value,
              deviceScale: _touchViewport?.dpr,
            ) ||
            _gpu!.needsCpuPreview && _hasCurrentTouchCover(value);
      }
      return _touchRasters.any(
        (raster) => value.visiblePages.containsKey(raster.page),
      );
    }

    if (_nativeSurface != null &&
        (!identical(layout, _surfaceFrameLayout) ||
            _surfaceFrameVersion != _surfaceRasterVersion)) {
      return;
    }
    if (_touchReadyScheduled ||
        layout == null ||
        layout == _reportedTouchLayout ||
        !hasPixels(layout)) {
      return;
    }
    _touchReadyScheduled = true;
    WidgetsBinding.instance.addPostFrameCallback((_) {
      _touchReadyScheduled = false;
      final current = _layout;
      if (!mounted ||
          !_usesTouchRasters ||
          current == null ||
          current == _reportedTouchLayout ||
          !hasPixels(current)) {
        return;
      }
      _reportedTouchLayout = current;
      widget.onViewportReady?.call(current);
    });
  }

  void _queueTouchRaster() {
    final request = _touchViewport;
    if (!mounted || request == null || !_current(request)) return;
    _latest = request;
    if (_running || _touchDrainScheduled) return;
    _touchDrainScheduled = true;
    WidgetsBinding.instance.addPostFrameCallback((_) {
      _touchDrainScheduled = false;
      if (mounted) unawaited(_drain());
    });
    WidgetsBinding.instance.ensureVisualUpdate();
  }

  Future<void> _renderTouch(_ViewportRequest request) async {
    await _retiring;
    if (!_current(request)) return;
    final layout = _layout;
    final info = widget.document.info;
    if (layout == null || _touchDimensions == null || info == null) return;
    try {
      final frame = _androidDisplayedFrame;
      // A pinch that only magnifies pixels we already have needs no CPU
      // raster. Zooming out can expose other paper, which uses page previews.
      if (_touchGpuActive &&
          _compositingZoom &&
          frame != null &&
          layout.missingPageSizes.isEmpty &&
          layout.visiblePages.keys.every(
            (page) =>
                frame.visiblePages.containsKey(page) &&
                _encloses(frame.regionFor(page), layout.regionFor(page)),
          )) {
        return;
      }
      // A frozen resting frame already covers the overlapping document. Let
      // the GPU supply the newly exposed edge unless publication is delayed.
      final gpuPreview =
          _touchGpuActive &&
          (_gpu!.needsCpuPreview ||
              frame != null && (_touchMoving || _androidRetainedFrame == null));
      // iOS keeps Flutter tiles behind its native layer for immediate gesture
      // feedback. During typing, give the owner to the Metal snapshot first.
      if ((_touchGpuActive && !gpuPreview) ||
          (_hasIosMetal && !_touchMoving && _touchTypingSettle != null)) {
        final missing =
            layout.missingPageSizes.firstOrNull ??
            layout.visiblePages.keys
                .where((page) => !_currentTouchPageSizes.contains(page))
                .firstOrNull;
        if (missing != null) {
          await _measureTouchPage(request, missing);
        } else {
          _reportTouchReady();
        }
        return;
      }
      final typing = _typingPreview?.matchesSource(info) == true
          ? _typingPreview
          : null;
      final accepted = typing?.accepted;
      if (typing != null && accepted == null && !_touchMoving) return;
      if (typing != null &&
          accepted != null &&
          !_touchMoving &&
          accepted.documentId == info.documentId &&
          accepted.revision == info.revision &&
          accepted.fontGeneration == info.fontGeneration) {
        // A selection-only command can publish new geometry at the same revision.
        final caret = identical(accepted, info) ? _touchCaret : null;
        final patch = _TouchRasterTarget.typingLine(
          layout,
          request.dpr,
          typing,
          caret,
        );
        // An unchanged page count can retain exact dimensions from the
        // preceding revision. This crop uses current Native pixels at the old
        // anchor just like the immediate path; normal tiles still remeasure.
        final canPatchBeforeMeasure =
            patch != null &&
            typing.source.pageCount == accepted.pageCount &&
            widget.document.transport.capabilities['renderPatch'] == true;
        final page = caret?.page ?? typing.page;
        if (!canPatchBeforeMeasure &&
            page < layout.pages.length &&
            (layout.visiblePages.containsKey(page) ||
                layout.missingPageSizes.contains(page)) &&
            !_currentTouchPageSizes.contains(page)) {
          await _measureTouchPage(request, page);
          return;
        }
        if (patch != null &&
            !_touchRasters.any(
              (raster) =>
                  raster.key == patch.key &&
                  raster.isFresh(info) &&
                  _encloses(raster.region, patch.region),
            )) {
          await _renderTouchTarget(
            request,
            patch,
            interruptible: true,
            typingToken: typing.token,
          );
          return;
        }
        if (patch != null && _touchCaret != null) {
          setState(() => _retireTypingPreview(typing));
        }
      }
      // After the edited line is visible, leave the worker available for the
      // next keystroke. A caret on a different page still needs its own pixels.
      if (!_touchMoving &&
          _touchTypingSettle != null &&
          widget.document.transport.capabilities['renderPatch'] == true &&
          _touchRasters.any(
            (raster) =>
                raster.isTypingPatch &&
                raster.page == (_touchCaret?.page ?? typing?.page) &&
                raster.isFresh(info),
          )) {
        return;
      }
      final visible = layout.visiblePages.keys;
      final missingSurface = visible
          .where(
            (page) => !_touchRasters.any(
              (raster) =>
                  raster.page == page &&
                  (!gpuPreview || raster.preview && raster.isFresh(info)),
            ),
          )
          .firstOrNull;
      if (missingSurface != null) {
        if (_currentTouchPageSizes.contains(missingSurface)) {
          await _renderTouchTarget(
            request,
            _TouchRasterTarget.page(layout, missingSurface),
            interruptible: true,
          );
        } else {
          await _measureTouchPage(request, missingSurface);
        }
        return;
      }
      final missingSize =
          layout.missingPageSizes.firstOrNull ??
          visible
              .where((page) => !_currentTouchPageSizes.contains(page))
              .firstOrNull;
      if (missingSize != null) {
        await _measureTouchPage(request, missingSize);
        return;
      }
      if (visible.isEmpty) return;
      final panningGpu = _androidScrollFrame != null;
      // Once a legacy SurfaceTexture settles, keep its old pose while the
      // existing tile pipeline prepares a sharp cover for the buffer change.
      if (!_touchMoving &&
          (!panningGpu || !_gpu!.canFreezeAndroidFrame) &&
          (_touchSettle == null || _touchTypingSettle != null)) {
        final targets = _TouchRasterTarget.details(
          layout,
          request.dpr,
          _touchCaret,
        );
        _desiredDetails = {for (final target in targets) target.key};
        final fresh = {
          for (final raster in _touchRasters)
            if (raster.isFresh(info)) raster.key,
        };
        final missing = targets
            .where((target) => !fresh.contains(target.key))
            .firstOrNull;
        if (typing != null &&
            accepted != null &&
            accepted.documentId == info.documentId &&
            accepted.fontGeneration == info.fontGeneration &&
            accepted.revision <= info.revision &&
            targets.any((target) => target.page == typing.page) &&
            targets.every(
              (target) =>
                  target.page != typing.page || fresh.contains(target.key),
            )) {
          setState(() => _retireTypingPreview(typing));
        }
        if (missing != null &&
            (_touchTypingSettle == null || missing.underCaret(_touchCaret))) {
          await _renderTouchTarget(request, missing, interruptible: true);
          return;
        }
      }
      if (_touchTypingSettle != null ||
          gpuPreview && (!panningGpu || !_touchMoving)) {
        return;
      }

      final before = visible.first - 1;
      final after = visible.last + 1;
      final neighbors = [
        _touchDirection > 0 ? after : before,
        if (!panningGpu) _touchDirection > 0 ? before : after,
      ];
      for (final page in neighbors) {
        if (page < 0 ||
            page >= layout.pages.length ||
            _touchRasters.any(
              (raster) => raster.page == page && raster.preview,
            )) {
          continue;
        }
        if (!_currentTouchPageSizes.contains(page)) {
          await _measureTouchPage(request, page);
        } else {
          await _renderTouchTarget(
            request,
            _TouchRasterTarget.page(layout, page),
            interruptible: true,
          );
        }
        return;
      }
    } catch (error) {
      if (_current(request)) {
        setState(() {
          if (_androidScrollFrame != null && _touchGpuActive) {
            // A failed optional edge preview must not pin the previous scene.
            _androidScrollFrame = null;
          } else {
            _error = error;
          }
        });
      }
    }
  }

  Future<void> _measureTouchPage(_ViewportRequest request, int page) async {
    final measured = await widget.document.pageSize(page);
    if (!_current(request)) return;
    final current = _layout;
    final viewport = _touchViewport;
    if (current == null || viewport == null) return;
    _currentTouchPageSizes.add(page);
    final previous = current.pages[page];
    if (current.hasExactPageSize(page) &&
        measured.width == previous.width &&
        measured.height == previous.height) {
      _queueTouchRaster();
      return;
    }
    if (!_touchMeasured) {
      _touchDimensions = NativePageDimensions(
        pageCount: _touchDimensions!.pageCount,
        estimate: measured,
      );
      _touchMeasured = true;
    }
    _touchDimensions!.setPage(page, measured);
    final anchor = current.anchorAt(_controller.scrollOffset);
    setState(() => _updateTouchLayout(viewport, anchor: anchor));
    _reportTouchReady();
    _queueTouchRaster();
  }

  Future<void> _renderTouchTarget(
    _ViewportRequest request,
    _TouchRasterTarget target, {
    bool interruptible = false,
    Object? typingToken,
  }) async {
    final document = widget.document;
    final infoBefore = document.info!;
    final id = infoBefore.documentId;
    final key = (
      id,
      infoBefore.revision,
      infoBefore.fontGeneration,
      request.generation,
      target.page,
      target.scale,
    );
    final patchCapable = document.transport.capabilities['renderPatch'] == true;
    final fastPatch = target.isTypingPatch && patchCapable;
    final warmEditedPage =
        patchCapable &&
        !target.preview &&
        !target.isTypingPatch &&
        _cachedEditingPage != key &&
        _touchRasters.any(
          (raster) =>
              raster.isTypingPatch &&
              raster.page == target.page &&
              raster.isFresh(infoBefore),
        );
    var tiled = !target.isTypingPatch;
    var preparePage = false;
    if (((target.isTypingPatch && !fastPatch) || warmEditedPage) &&
        document.transport.capabilities['rasterCacheControls'] == true) {
      final fits = target.canCachePage(_layout!.pages[target.page]);
      if (fits && _disabledRasterCache != id && _expandedRasterCache != id) {
        _expandedRasterCache = id;
        var configured = false;
        try {
          configured = await document.setRasterCacheLimit(
            _editingPageCacheBytes,
          );
        } on NativeCallException {
          // The cache is optional. Keep rendering when an older host declines.
        }
        if (!mounted || !identical(widget.document, document)) return;
        if (!configured && _expandedRasterCache == id) {
          _expandedRasterCache = null;
          _disabledRasterCache = id;
        }
        if (!_current(request)) return;
      }
      preparePage = fits && _expandedRasterCache == id;
      tiled = !fits || _disabledRasterCache == id;
    } else if (!target.preview && _cachedEditingPage == key) {
      tiled = false;
    }
    // Tiles on another page/scale share the Native LRU and may evict the
    // prepared page. Only consecutive crops from a confirmed page use it.
    if (tiled || _cachedEditingPage != key) _cachedEditingPage = null;
    final region = target.region;
    final useSurface = _nativeSurface != null;
    NativeRasterFrame? frame;
    try {
      frame = await document.renderRegion(
        page: target.page,
        x: region.left,
        y: region.top,
        width: region.width,
        height: region.height,
        scale: target.scale,
        viewGeneration: request.generation,
        interruptible: interruptible,
        tiled: tiled,
        patch: fastPatch,
        nativeRaster: useSurface,
      );
    } catch (_) {
      if (useSurface && mounted) {
        _fallbackFromNativeSurface();
        return;
      }
      rethrow;
    }
    if (!_current(request)) {
      frame?.releaseNativeTile?.call();
      return;
    }
    if (frame == null) {
      if (interruptible) _scheduleTouchRaster();
      return;
    }
    if (preparePage && _expandedRasterCache == id) _cachedEditingPage = key;
    if (useSurface && frame.nativeTileId == null) {
      _fallbackFromNativeSurface();
      return;
    }
    final image = frame.nativeTileId == null
        ? await decodeNativeRasterFrame(frame)
        : null;
    if (!_current(request) ||
        !widget.document.isCurrent(frame.stamp) ||
        (typingToken != null &&
            !identical(typingToken, _typingPreview?.token))) {
      image?.dispose();
      frame.releaseNativeTile?.call();
      return;
    }
    final raster = _TouchRaster(target, frame, image);
    final retired = <_TouchRaster>[];
    final visible = _layout?.visiblePages.keys.toSet() ?? const <int>{};
    final working = {
      ...visible,
      if (visible.isNotEmpty) ...[visible.first - 1, visible.last + 1],
    };
    final info = widget.document.info!;
    setState(() {
      _touchRasters.removeWhere((old) {
        final samePreview =
            old.preview && raster.preview && old.page == raster.page;
        if (old.key != raster.key && !samePreview) return false;
        // Two fast edits on different lines can arrive before either full
        // tile. Keep the first line visible until newer pixels cover it.
        if (old.isTypingPatch && !_encloses(raster.region, old.region)) {
          return false;
        }
        retired.add(old);
        return true;
      });
      // A preview belongs over older revisions and beneath the detail already
      // painted for its own revision.
      final firstDetail = raster.preview
          ? _touchRasters.indexWhere(
              (item) => item.page == raster.page && item.isFresh(info),
            )
          : -1;
      if (firstDetail < 0) {
        _touchRasters.add(raster);
      } else {
        _touchRasters.insert(firstDetail, raster);
      }
      if (!raster.preview &&
          !raster.isTypingPatch &&
          _touchRasters.any((item) => item.isTypingPatch)) {
        final details = {
          for (final item in _touchRasters)
            if (item.isFresh(info) && !item.preview && !item.isTypingPatch)
              item.key,
        };
        _touchRasters.removeWhere((item) {
          if (!item.isTypingPatch || !item.coveredByDetails(details)) {
            return false;
          }
          retired.add(item);
          return true;
        });
      }
      var retained = _touchRasters.fold(0, (sum, item) => sum + item.bytes);
      while (retained > _touchCacheBytes || _touchRasters.length > 96) {
        final evicted = _touchRasters.firstWhere(
          (item) => item != raster && !working.contains(item.page),
          orElse: () => _touchRasters.firstWhere(
            (item) =>
                item != raster &&
                !item.preview &&
                (!item.isFresh(info) || !_desiredDetails.contains(item.key)),
            orElse: () => _touchRasters.first,
          ),
        );
        _touchRasters.remove(evicted);
        retained -= evicted.bytes;
        retired.add(evicted);
      }
      // The editor can anchor subsequent keystrokes to its next Native caret
      // as soon as this edit has actual ink. Keep our request until the final
      // caret arrives in case the edit wrapped beyond this first strip.
      if (typingToken != null) _paintedTypingToken = typingToken;
      _error = null;
    });
    ++_surfaceRasterVersion;
    _retireTouchRasters(retired);
    _reportTouchReady();
    _queueTouchRaster();
  }

  void _retireTypingPreview(NativeTypingPreview preview) {
    _paintedTypingToken = preview.token;
    _typingPreview = null;
  }

  void _clearTouchRasters() {
    if (_touchRasters.isEmpty) return;
    _retireTouchRasters(List.of(_touchRasters), clear: true);
    _touchRasters.clear();
  }

  void _retireTouchRasters(List<_TouchRaster> retired, {bool clear = false}) {
    if (retired.isEmpty) return;
    final bytes = retired.fold(0, (sum, raster) => sum + raster.bytes);
    _retiringTouchBytes += bytes;

    // Old images remain drawable until this frame paints their replacements.
    // Use spare cache capacity for the next tile while disposal is pending.
    final waitForPaint =
        clear ||
        _retiringTouchBytes >= _touchCacheBytes - _touchDetailBudget ||
        _touchRasters.fold(_retiringTouchBytes, (sum, r) => sum + r.bytes) >=
            _touchCacheBytes;
    final done = waitForPaint ? Completer<void>() : null;
    if (done != null) {
      _retiring = Future.wait([_retiring, done.future]).then((_) {});
    }
    WidgetsBinding.instance.addPostFrameCallback((_) {
      for (final raster in retired) {
        raster.dispose();
      }
      _retiringTouchBytes -= bytes;
      done?.complete();
    });
    WidgetsBinding.instance.scheduleFrame();
  }

  void _configure(Size size, double dpr) {
    if (widget.document.info == null ||
        widget.document.isDisposed ||
        size.isEmpty ||
        !size.isFinite) {
      return;
    }
    _considerMobileGpu();
    if (_mobileGpuSelecting) return;
    _considerNativeSurface(_androidBackingSize, dpr);
    if (_surfaceCreating) return;
    final key = (
      _sourceIdentity(),
      size,
      dpr,
      _controller.zoom,
      _controller.scrollOffset,
      _controller.horizontalOffset,
      _controller._requestedPage,
    );
    if (_key == key) return;
    _key = key;
    if (_usesTouchRasters) {
      _configureTouchViewport(size, dpr);
      return;
    }
    // This build paints the cover immediately on resize/DPR changes. Waiting
    // until the post-frame render would expose the previous placement once.
    _clearImages();
    _layout = null;
    final request = _ViewportRequest(
      size,
      dpr,
      widget.document.beginView(),
      ++_serial,
    );
    _latest = request;
    WidgetsBinding.instance.addPostFrameCallback((_) {
      if (mounted) unawaited(_drain());
    });
  }

  Future<void> _drain() async {
    if (_running) return;
    _running = true;
    try {
      while (mounted && _latest != null) {
        final request = _latest!;
        _latest = null;
        await (_usesTouchRasters ? _renderTouch(request) : _render(request));
      }
    } finally {
      _running = false;
    }
  }

  Future<void> _render(_ViewportRequest request) async {
    final images = <_PageImage>[];
    try {
      _clearImages();
      if (mounted) setState(() {});
      await _retiring;
      if (!_current(request)) return;
      if (_pages == null) {
        final info = await widget.document.refreshInfo();
        if (!_current(request)) return;
        if (widget.maxPages < 1 ||
            widget.maxPages > 256 ||
            info.pageCount < 1 ||
            info.pageCount > widget.maxPages) {
          throw const NativeCallException(
            'pageLimit',
            'Reference document viewport supports at most 256 pages.',
          );
        }
        final pages = <NativePageSize>[];
        for (var page = 0; page < info.pageCount; ++page) {
          pages.add(await widget.document.pageSize(page));
          if (!_current(request)) return;
        }
        _pages = pages;
      }
      var layout = NativeDocumentViewport(
        pages: _pages!,
        viewport: request.size,
        scrollOffset: _controller.scrollOffset,
        horizontalOffset: _controller.horizontalOffset,
        zoom: _controller.zoom,
        deviceScale: request.dpr,
        rasterPolicy: widget.gpuController?.useTileGroups == true
            ? NativeViewportRasterPolicy.gpuTiled
            : NativeViewportRasterPolicy.cpuBounded,
      );
      final targetPage = _controller._requestedPage;
      if (targetPage != null) {
        // A valid queued jump can outlive repagination. Resolve it against
        // this fresh authoritative page list rather than latching an error.
        final page = math.max(0, math.min(targetPage, _pages!.length - 1));
        layout = NativeDocumentViewport(
          pages: _pages!,
          viewport: request.size,
          scrollOffset: layout.pageTop(page),
          horizontalOffset: _controller.horizontalOffset,
          zoom: _controller.zoom,
          deviceScale: request.dpr,
          rasterPolicy: widget.gpuController?.useTileGroups == true
              ? NativeViewportRasterPolicy.gpuTiled
              : NativeViewportRasterPolicy.cpuBounded,
        );
        _controller._requestedPage = null;
      }
      _controller._accept(layout);
      _schedulePageReport();
      final gpu = _gpu;
      if (gpu != null && !gpu.needsCpuFallback) {
        if (!_current(request)) return;
        setState(() {
          _layout = layout;
          _error = null;
        });
        widget.onViewportReady?.call(layout);
        return;
      }
      final cpuLayout = layout.boundedCpuFallback();
      final rasterDpr = cpuLayout.deviceScale;
      int decodedBytes = 0;
      for (final entry in layout.visiblePages.entries) {
        final region = layout.regionFor(entry.key);
        final frame = await widget.document.renderRegion(
          page: entry.key,
          x: region.left,
          y: region.top,
          width: region.width,
          height: region.height,
          scale: layout.scale * rasterDpr,
          viewGeneration: request.generation,
        );
        if (!_current(request) || frame == null) return;
        decodedBytes += frame.stride * frame.height;
        if (decodedBytes > maxReferenceBytes) {
          throw const NativeCallException(
            'viewportLimit',
            'Decoded page regions exceed 16 MiB.',
          );
        }
        final image = await decodeNativeRasterFrame(frame);
        if (!_current(request) || !widget.document.isCurrent(frame.stamp)) {
          image.dispose();
          return;
        }
        images.add(
          _PageImage(
            image,
            entry.key,
            entry.value.origin +
                Offset(frame.originX / rasterDpr, frame.originY / rasterDpr),
            Size(frame.width / rasterDpr, frame.height / rasterDpr),
          ),
        );
      }
      if (!_current(request)) return;
      _key = (
        _sourceIdentity(),
        request.size,
        request.dpr,
        _controller.zoom,
        _controller.scrollOffset,
        _controller.horizontalOffset,
        _controller._requestedPage,
      );
      setState(() {
        _layout = layout;
        _images = List.of(images);
        _cpuDeviceScale = rasterDpr;
        _error = null;
      });
      images.clear();
      widget.onViewportReady?.call(layout);
    } catch (error) {
      if (_current(request)) {
        setState(() {
          _error = error;
          _layout = null;
        });
      }
    } finally {
      for (final item in images) {
        item.image.dispose();
      }
    }
  }

  Size _backingSize(Size viewport, double dpr) {
    final view = View.of(context);
    final window = (view, viewport.width, dpr);
    final hint = widget.maxViewportHeight;
    var height = hint != null && hint.isFinite
        ? math.max(hint, viewport.height)
        : viewport.height;
    if (_androidWindow == window && view.viewInsets.bottom > 0) {
      height = math.max(height, _androidBackingSize.height);
    }
    _androidWindow = window;
    // An optional reserve must not push a valid document over the Android
    // target limit on large displays; the visible viewport has priority.
    final pixels = height * dpr;
    return height > viewport.height &&
            pixels <= 4096 &&
            pixels.ceil() * (viewport.width * dpr).ceil() <=
                (_isIos && _gpu?.useTileGroups != true ? 4 : 8) * 1024 * 1024
        ? Size(viewport.width, height)
        : viewport;
  }

  void _editorChanged(NativeEditorController? editor) {
    final availabilityChanged = (_editor == null) != (editor == null);
    _editor = editor;
    widget.onControllerChanged?.call(editor);
    // The editor may detach during a child rebuild. Keep reading available
    // while binding, but only advertise actions that can reach a controller.
    if (availabilityChanged) {
      scheduleMicrotask(() {
        if (mounted && identical(_editor, editor)) setState(() {});
      });
    }
  }

  void _activatePagePoint(int page, double x, double y) {
    final editor = _editor;
    if (editor == null) return;
    unawaited(
      editor
          .point(page, x, y)
          .then<void>((_) => editor.focusTextInput())
          .catchError((Object _) {}),
    );
  }

  void _changeForm(Map anchor, Map<String, Object?> change) {
    unawaited(
      _editor?.setFormControl(anchor, change).catchError((Object _) {}),
    );
  }

  void _revealSemantics(Rect rect) {
    final height = _layout?.viewport.height;
    if (!mounted || height == null) return;
    final delta = rect.top < 0 || rect.height > height
        ? rect.top
        : math.max(0.0, rect.bottom - height);
    if (delta != 0) _controller.scrollTo(_controller.scrollOffset + delta);
  }

  void _scrollSemantics(bool forward) {
    final height = _layout?.viewport.height;
    if (!mounted || height == null) return;
    // Keep a little of the previous screen, as page scrolling does elsewhere.
    _controller.scrollTo(
      _controller.scrollOffset + (forward ? height : -height) * .8,
    );
  }

  @override
  Widget build(BuildContext context) => LayoutBuilder(
    builder: (context, constraints) {
      final size = Size(constraints.maxWidth, constraints.maxHeight);
      final dpr = MediaQuery.devicePixelRatioOf(context);
      _androidBackingSize =
          !kIsWeb &&
              (_isIos || defaultTargetPlatform == TargetPlatform.android) &&
              widget.touchNavigation &&
              size.isFinite &&
              !size.isEmpty
          ? _backingSize(size, dpr)
          : size;
      if (_deferredAndroidCaretExtent != (_androidBackingSize, dpr)) {
        _deferredAndroidCaretExtent = null;
      }
      _configure(size, dpr);
      final backgroundColor = Theme.of(context).brightness == Brightness.dark
          ? Theme.of(context).colorScheme.surface
          : const Color(0xffdddddd);
      _scheduleNativeScene(backgroundColor);
      final currentCpuCover =
          _androidTouchGpu &&
          _layout != null &&
          _gpu!.retainsPreviousFrame &&
          _hasCurrentTouchCover(_layout!);
      final scrollTranslation = _androidScrollTranslation(
        _layout,
        MediaQuery.devicePixelRatioOf(context),
      );
      Widget cpuBackground(BuildContext context) => ColoredBox(
        color: backgroundColor,
        child: CustomPaint(
          painter: _usesTouchRasters
              ? _TouchPagesPainter(
                  _layout,
                  currentCpuCover || scrollTranslation != null
                      ? _touchRasters
                            .where((r) => r.isFresh(widget.document.info!))
                            .toList()
                      : List.of(_touchRasters),
                )
              : _PagesPainter(_images),
          child:
              _nativeSurface != null &&
                  _surfaceFrameLayout != null &&
                  _surfaceFrameExtent == (_androidBackingSize, dpr)
              ? Stack(
                  clipBehavior: Clip.hardEdge,
                  children: [
                    Positioned(
                      left: 0,
                      right: 0,
                      top: 0,
                      height: _androidBackingSize.height,
                      child: Texture(
                        textureId: _nativeSurface!.textureId,
                        filterQuality: FilterQuality.low,
                      ),
                    ),
                  ],
                )
              : null,
        ),
      );
      final layout = _nativeSurface == null ? _layout : _surfaceFrameLayout;
      Widget background(BuildContext context) {
        final gpu = _gpu;
        if (gpu == null) return cpuBackground(context);
        final output = NativeTextureView.document(
          controller: gpu,
          documentViewport:
              _deferredAndroidCaretExtent != null ||
                  (_iosTouchGpu && (_touchMoving || _touchSettle != null)) ||
                  _mobileTouchGpu &&
                      (!_touchMeasured ||
                          layout == null ||
                          layout.visiblePages.isEmpty ||
                          layout.missingPageSizes.isNotEmpty)
              ? null
              : _androidScrollFrame ?? layout,
          scrollTranslation: scrollTranslation,
          freezeScrollFrame: _androidRetainedFrame != null,
          zoomedViewports:
              scrollTranslation != null &&
                  layout != null &&
                  _androidDisplayedFrame != null &&
                  layout.scale != _androidDisplayedFrame!.scale
              ? (source: _androidDisplayedFrame!, target: layout)
              : null,
          deviceScale: _mobileTouchGpu
              ? MediaQuery.devicePixelRatioOf(context)
              : null,
          backingHeight: _mobileTouchGpu ? _androidBackingSize.height : null,
          coverColor: backgroundColor,
          hasCurrentCpuCover: currentCpuCover,
          cpuFallback: cpuBackground,
        );
        return _mobileTouchGpu
            ? NativeGpuLifecycle(
                key: _mobileGpuViewKey,
                controller: gpu,
                child: output,
              )
            : output;
      }

      return Listener(
        onPointerDown: _usesTouchRasters ? _touchPointerDown : null,
        onPointerSignal: (event) {
          _followTouchCaret = false;
          _resizeTouchCaret = null;
          _stopFling();
          _selectionDragChanged(null);
          if (event is PointerScrollEvent) {
            if (HardwareKeyboard.instance.isControlPressed ||
                HardwareKeyboard.instance.isMetaPressed) {
              _controller.setZoom(
                (_controller.zoom * (event.scrollDelta.dy < 0 ? 1.1 : 1 / 1.1))
                    .clamp(.25, 4),
              );
            } else {
              final previous = _controller.scrollOffset;
              _controller.scrollTo(
                previous + event.scrollDelta.dy,
                horizontal: _controller.horizontalOffset + event.scrollDelta.dx,
              );
              _reportUserScroll(previous);
            }
          }
        },
        child: GestureDetector(
          // Read-only GPU views have no editor to hit during a pan or pinch.
          behavior: HitTestBehavior.opaque,
          supportedDevices: const {
            PointerDeviceKind.touch,
            PointerDeviceKind.trackpad,
          },
          onScaleStart: widget.touchNavigation ? _beginTouch : null,
          onScaleUpdate: widget.touchNavigation ? _updateScale : null,
          onScaleEnd: widget.touchNavigation ? _endTouch : null,
          child: Stack(
            fit: StackFit.expand,
            children: [
              if (widget.editable)
                NativeEditorView(
                  document: widget.document,
                  pageViewports: layout?.visiblePages ?? const {},
                  backgroundBuilder: background,
                  onCaretChanged: _caretChanged,
                  onSelectionDragY: _usesTouchRasters
                      ? _selectionDragChanged
                      : null,
                  onCaretIntent: _usesTouchRasters ? _caretIntent : null,
                  allowTouchCaret: _usesTouchRasters ? () => !_brakeTap : null,
                  onTypingPreview:
                      _usesTouchRasters && !_touchGpuActive && !_hasIosMetal
                      ? _showTypingPreview
                      : null,
                  paintedTypingToken: _paintedTypingToken,
                  onControllerChanged: _editorChanged,
                  onPagePoint: widget.onPagePoint,
                  onPageContextMenu: widget.onPageContextMenu,
                  onTableSelectionProperties: widget.onTableSelectionProperties,
                  readClipboard: widget.readClipboard,
                  writeClipboard: widget.writeClipboard,
                  touchNavigation: widget.touchNavigation,
                )
              else
                background(context),
              if (NativePageSemantics.supports(widget.document))
                NativePageSemantics(
                  document: widget.document,
                  pages: layout?.visiblePages ?? const {},
                  pageCount: _controller.pageCount,
                  onActivate: widget.editable && _editor != null
                      ? _activatePagePoint
                      : null,
                  onForm: widget.editable && _editor != null
                      ? _changeForm
                      : null,
                  onReveal: _revealSemantics,
                  onScroll: _scrollSemantics,
                ),
              if (_cpuDeviceScale != null &&
                  layout != null &&
                  _cpuDeviceScale! < layout.deviceScale)
                const Align(
                  alignment: Alignment.bottomCenter,
                  child: ColoredBox(
                    color: Color(0xeeffffff),
                    child: Text('큰 화면을 낮은 해상도로 표시합니다.'),
                  ),
                ),
              if (_error != null)
                Align(
                  alignment: Alignment.bottomCenter,
                  child: ColoredBox(
                    color: const Color(0xeeffffff),
                    child: Text('문서 보기: $_error'),
                  ),
                ),
            ],
          ),
        ),
      );
    },
  );
  @override
  void didUpdateWidget(NativePagedDocumentView oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (oldWidget.onCurrentPageChanged == null &&
        widget.onCurrentPageChanged != null &&
        _controller._layout != null) {
      _reportedPage = null;
      _schedulePageReport();
    }
    if (widget.document != oldWidget.document ||
        widget.gpuController != oldWidget.gpuController ||
        !widget.touchNavigation) {
      _closeMobileGpu();
      _mobileGpuSelectionError = null;
    }
    if (widget.document != oldWidget.document || !_usesTouchRasters) {
      _closeNativeSurface();
      if (widget.document != oldWidget.document) _surfaceDisabled = false;
    }
    if (widget.document != oldWidget.document ||
        !_usesTouchRasters ||
        !widget.editable) {
      _selectionDragChanged(null);
      _releaseEditingCache(oldWidget.document);
      if (widget.document != oldWidget.document) _disabledRasterCache = null;
    }
    if (widget.gpuController != oldWidget.gpuController ||
        widget.document != oldWidget.document) {
      oldWidget.gpuController?.removeListener(_gpuChanged);
      _bindGpu();
      _invalidate();
    }
    if (widget.controller != oldWidget.controller) {
      _selectionDragChanged(null);
      _controller.removeListener(_navigate);
      if (identical(_controller._view, this)) _controller._view = null;
      if (oldWidget.controller == null) _controller.dispose();
      _bindController();
      _invalidate();
    }
    if (widget.document != oldWidget.document) {
      unawaited(_changes?.cancel());
      unawaited(_invalidations?.cancel());
      if (!oldWidget.document.isDisposed) oldWidget.document.beginView();
      _pages = null;
      _layout = null;
      _bindDocument();
      _invalidate(metadata: true);
    } else if (widget.maxPages != oldWidget.maxPages ||
        widget.touchNavigation != oldWidget.touchNavigation ||
        widget.allowLargeDocuments != oldWidget.allowLargeDocuments) {
      _invalidate(metadata: true);
    }
  }

  void _releaseEditingCache(NativeDocument document) {
    final id = _expandedRasterCache;
    _cachedEditingPage = null;
    _expandedRasterCache = null;
    if (id != null && !document.isDisposed && document.info?.documentId == id) {
      unawaited(
        document
            .setRasterCacheLimit(_defaultNativeRasterCacheBytes)
            .then<void>((_) {}, onError: (Object _) {}),
      );
    }
  }

  @override
  void didHaveMemoryPressure() {
    if (!_usesTouchRasters) return;
    if (_nativeSurface != null) _fallbackFromNativeSurface();
    _disabledRasterCache = widget.document.info?.documentId;
    _releaseEditingCache(widget.document);
  }

  @override
  void dispose() {
    WidgetsBinding.instance.removeObserver(this);
    _closeNativeSurface();
    _closeMobileGpu();
    _releaseEditingCache(widget.document);
    ++_serial;
    _latest = null;
    _touchSettle?.cancel();
    _touchTypingSettle?.cancel();
    _fling?.dispose();
    _selectionScroll?.dispose();
    _selectionScroll = null;
    unawaited(_changes?.cancel());
    unawaited(_invalidations?.cancel());
    widget.gpuController?.removeListener(_gpuChanged);
    if (!widget.document.isDisposed) widget.document.beginView();
    _clearImages();
    _clearTouchRasters();
    _controller.removeListener(_navigate);
    if (identical(_controller._view, this)) _controller._view = null;
    if (widget.controller == null) _controller.dispose();
    super.dispose();
  }
}

class _PagesPainter extends CustomPainter {
  const _PagesPainter(this.images);
  final List<_PageImage> images;
  @override
  void paint(Canvas canvas, Size size) {
    canvas.clipRect(Offset.zero & size);
    for (final item in images) {
      canvas.drawImageRect(
        item.image,
        Rect.fromLTWH(
          0,
          0,
          item.image.width.toDouble(),
          item.image.height.toDouble(),
        ),
        item.origin & item.size,
        Paint()..filterQuality = FilterQuality.low,
      );
    }
  }

  @override
  bool shouldRepaint(_PagesPainter oldDelegate) => images != oldDelegate.images;
}
