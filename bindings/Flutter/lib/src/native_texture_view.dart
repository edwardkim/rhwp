import 'dart:async';
import 'dart:math' as math;

import 'package:flutter/foundation.dart';
import 'package:flutter/material.dart';
import 'package:flutter/rendering.dart' show PlatformViewHitTestBehavior;
import 'package:flutter/services.dart';

import 'native_document.dart';
import 'native_ffi.dart';
import 'native_gpu_cache_trim.dart';
import 'native_gpu_tiles.dart';
import 'native_gpu_trace.dart';
import 'native_presentation.dart';
import 'native_producer_ready.dart';
import 'native_viewport.dart';

enum NativeTexturePlatform {
  android('rhwp_native/texture_android'),
  linux('rhwp_native/texture_linux'),
  macos('rhwp_native/texture_macos'),
  macosMetalView('rhwp_native/metal_view_macos'),
  iosMetalView('rhwp_native/metal_view_ios'),
  windows('rhwp_native/texture_windows');

  const NativeTexturePlatform(this.channelName);
  final String channelName;
  bool get isMetalView => this == macosMetalView || this == iosMetalView;

  static NativeTexturePlatform? current({bool preferContinuous = false}) =>
      switch (defaultTargetPlatform) {
        TargetPlatform.android => android,
        TargetPlatform.linux => linux,
        TargetPlatform.iOS => iosMetalView,
        TargetPlatform.macOS => preferContinuous ? macosMetalView : macos,
        TargetPlatform.windows => windows,
        _ => null,
      };
}

enum NativeTexturePhase {
  initializing,
  pending,
  visible,
  fallback,
  failed,
  closing,
  retirePending,
  closed,
}

// One UI isolate retains at most four owned/ambiguous captures, including late
// channel futures. Ambiguity never authorizes release of a possibly transferred
// native handle. Process-wide native/plugin quotas remain independent limits.
final class _OwnedSnapshot {
  _OwnedSnapshot(this.metadata) {
    retained.add(this);
  }
  static final retained = <_OwnedSnapshot>{};
  static _OwnedSnapshot? reserve(NativePresentation metadata) =>
      retained.length >= 4 ? null : _OwnedSnapshot(metadata);
  final NativePresentation metadata;
  int? id;
  NativePresentationStamp? stamp;
  bool settled = false,
      capturePending = false,
      sending = false,
      ambiguous = false,
      releaseAttempted = false;
  Future<void>? releasing;

  void bind(Map<String, Object?> value) {
    final snapshot = value['snapshot'];
    if (snapshot is! int || snapshot <= 0) {
      throw const NativeCallException(
        'invalidSnapshot',
        'Missing snapshot handle.',
      );
    }
    id = snapshot;
    final rawStamp = value['stamp'];
    if (rawStamp is! Map) {
      throw const NativeCallException(
        'invalidStamp',
        'Missing captured source stamp.',
      );
    }
    stamp = NativePresentationStamp.fromJson(
      Map<String, Object?>.from(rawStamp),
    );
  }

  void transferred() {
    if (settled) return;
    settled = true;
    sending = false;
    ambiguous = false;
    retained.remove(this);
  }

  Future<void> releaseOwned() {
    if (settled || capturePending || sending || ambiguous) {
      return Future.value();
    }
    return releasing ??= _release();
  }

  Future<void> _release() async {
    if (releaseAttempted) return;
    releaseAttempted = true;
    try {
      if (id != null) await metadata.releaseSnapshot(id!);
      settled = true;
      retained.remove(this);
    } catch (_) {
      ambiguous = true; // A failed cleanup is neither success nor permission to retry a release.
      rethrow;
    }
  }
}

class _Plan {
  _Plan(NativePageViewport viewport, this.dpr, int page, this.clear)
    : backingHeight = null,
      viewport = viewport.viewport,
      pages = [(page: page, viewport: viewport)];
  _Plan.document(
    NativeDocumentViewport layout,
    this.clear, {
    double? deviceScale,
    this.backingHeight,
  }) : viewport = Size(
         layout.viewport.width,
         math.max(backingHeight ?? 0, layout.viewport.height),
       ),
       dpr = deviceScale ?? layout.deviceScale,
       pages = [
         for (final entry in layout.visiblePages.entries)
           (page: entry.key, viewport: entry.value),
       ] {
    // The keyboard can expose only the top of the same surface. Preserve
    // measured placements below the clip without issuing metadata requests.
    if (viewport.height <= layout.viewport.height || pages.isEmpty) return;
    for (
      var index = pages.last.page + 1;
      index < layout.pages.length && pages.length < 4;
      ++index
    ) {
      if (!layout.hasExactPageSize(index)) break;
      final page = layout.geometryFor(index);
      if (!page.pageBounds.overlaps(Offset.zero & viewport)) break;
      pages.add((page: index, viewport: page));
    }
  }
  final Size viewport;
  final double? backingHeight;
  final double dpr;
  final int clear;
  final List<({int page, NativePageViewport viewport})> pages;
  Object? _pageKey(int index) {
    if (index >= pages.length) return null;
    final entry = pages[index];
    return (
      entry.page,
      entry.viewport.page.width,
      entry.viewport.page.height,
      entry.viewport.zoom,
      entry.viewport.origin,
    );
  }

  Object get key => (
    viewport,
    dpr,
    clear,
    pages.length,
    _pageKey(0),
    _pageKey(1),
    _pageKey(2),
    _pageKey(3),
  );
  ({int width, int height}) geometry({
    bool tiled = false,
    bool largeTarget = false,
  }) {
    final physicalWidth = viewport.width * dpr;
    final physicalHeight = viewport.height * dpr;
    if (!dpr.isFinite ||
        dpr <= 0 ||
        dpr > 16 ||
        !physicalWidth.isFinite ||
        !physicalHeight.isFinite ||
        physicalWidth <= 0 ||
        physicalHeight <= 0 ||
        physicalWidth > (tiled ? 8192 : 4096) ||
        physicalHeight > (tiled ? 8192 : 4096)) {
      throw const NativeCallException(
        'viewportLimit',
        'GPU viewport exceeds its dimension bound.',
      );
    }
    final width = physicalWidth.ceil(), height = physicalHeight.ceil();
    if (width * height > (tiled || largeTarget ? 8 : 4) * 1024 * 1024 ||
        pages.isEmpty ||
        pages.length > 4 ||
        clear < 0 ||
        clear > 0xffffffff) {
      throw const NativeCallException(
        'viewportLimit',
        'GPU viewport exceeds its pixel/page bound.',
      );
    }
    for (final entry in pages) {
      final scale = entry.viewport.zoom * dpr;
      final origin = entry.viewport.origin * dpr;
      if (entry.page < 0 ||
          !scale.isFinite ||
          scale <= 0 ||
          scale > 16 ||
          !origin.dx.isFinite ||
          !origin.dy.isFinite ||
          origin.dx.abs() > 16777216 ||
          origin.dy.abs() > 16777216) {
        throw const NativeCallException(
          'viewportLimit',
          'GPU placement exceeds its coordinate bound.',
        );
      }
    }
    return (width: width, height: height);
  }

  Map<String, Object?> submission(
    int texture,
    List<_OwnedSnapshot> snapshots, {
    bool tiled = false,
    bool largeTarget = false,
  }) {
    final size = geometry(tiled: tiled, largeTarget: largeTarget);
    return {
      'textureId': texture,
      'stamp': snapshots.first.stamp!.toJson(),
      'width': size.width,
      'height': size.height,
      'clearColor': clear,
      'placements': [
        for (var index = 0; index < pages.length; ++index)
          {
            'snapshot': snapshots[index].id,
            'scale': pages[index].viewport.zoom * dpr,
            'originX': pages[index].viewport.origin.dx * dpr,
            'originY': pages[index].viewport.origin.dy * dpr,
            'backgroundColor': 0xffffffff,
          },
      ],
    };
  }
}

/// Bounded GPU control only. NativeDocument serializes configure/capture behind
/// edits on its legacy owner. This object calls cross-thread metadata and small
/// platform messages; it does not parse documents or replay pixels on Dart.
class NativeTextureController extends ChangeNotifier {
  NativeTextureController({
    required this.document,
    required this.presentation,
    required this.platform,
    MethodChannel? channel,
    this.pollInterval = const Duration(milliseconds: 100),
    this.operationTimeout = const Duration(seconds: 2),
    this.allowImmutableOwnershipTransfer = false,
    this.useTileGroups = false,
    this.trace,
  }) : channel = useTileGroups
           ? NativeTileGroupChannel(
               channel ?? MethodChannel(platform.channelName),
               windows: platform == NativeTexturePlatform.windows,
             )
           : channel ?? MethodChannel(platform.channelName) {
    if (allowImmutableOwnershipTransfer &&
        platform != NativeTexturePlatform.windows) {
      throw ArgumentError(
        'Immutable ownership transfer is supported only by the Windows texture backend.',
      );
    }
    if (pollInterval < const Duration(milliseconds: 10) ||
        pollInterval > const Duration(seconds: 1) ||
        operationTimeout <= Duration.zero ||
        operationTimeout > const Duration(seconds: 10)) {
      throw ArgumentError(
        'GPU polling and timeout must have positive bounded cadence.',
      );
    }
    _info = document.info;
    _infoChanges = document.changes.listen((info) {
      final previous = _info;
      _info = info;
      if (previous?.documentId != info.documentId ||
          previous?.revision != info.revision ||
          previous?.fontGeneration != info.fontGeneration) {
        invalidate();
      }
    });
    _invalidations = document.rasterInvalidations.listen((_) {
      if (document.isDisposed) {
        unawaited(close());
      } else {
        invalidate();
      }
    });
    _timer = Timer.periodic(pollInterval, (_) => _tick());
  }
  final NativeDocument document;
  final NativePresentation presentation;
  final NativeTexturePlatform platform;
  final MethodChannel channel;
  final Duration pollInterval, operationTimeout;
  final bool allowImmutableOwnershipTransfer;

  /// Uses two existing native producer slots with one presentation owner.
  /// Requires an explicit tile-group capability from the selected plugin.
  final bool useTileGroups;
  bool get _largeTarget => platform == NativeTexturePlatform.android;
  NativeTileGroupChannel? get _tileChannel => channel is NativeTileGroupChannel
      ? channel as NativeTileGroupChannel
      : null;
  List<int> get tileTextureIds => _tileChannel?.textures ?? const [];
  List<Rect> get physicalTiles => _tileChannel?.physicalTiles ?? const [];
  Size? get documentSurfaceSize => _plan?.viewport;
  double _outputDeviceScale = 1;
  double get outputDeviceScale => _outputDeviceScale;

  /// Optional producer diagnostics; no compositor display or GPU fence claim.
  final NativeGpuTrace? trace;
  late final Timer _timer;
  late final StreamSubscription<NativeDocumentInfo> _infoChanges;
  late final StreamSubscription<int> _invalidations;
  NativeDocumentInfo? _info;
  NativeTexturePhase _phase = NativeTexturePhase.initializing;
  NativeTexturePhase get phase => _phase;
  Object? diagnostic;
  Map<String, Object?>? _mobilePublishedStatus;

  /// Metrics from the last confirmed frame for the current Android document.
  Map<String, Object?> get androidPublishedFrame =>
      platform == NativeTexturePlatform.android
      ? mobilePublishedFrame
      : const {};

  /// Current document's last published frame as reported by its mobile renderer.
  /// Reading this does not poll or schedule work on the render thread.
  Map<String, Object?> get mobilePublishedFrame {
    final status = _mobilePublishedStatus;
    final stamp = status?['renderedStamp'];
    if (status == null ||
        stamp is! Map ||
        stamp['documentId'] != document.info?.documentId) {
      return const {};
    }
    return {
      'revision': stamp['revision'],
      for (final key in const [
        'backend',
        'metalDevice',
        'simulator',
        'wholeFrameReadbacks',
        'frames',
        'glRenderer',
        'glVersion',
        'softwareRenderer',
        'framesSubmitted',
        'replayMicros',
        'flushSubmitMicros',
        'eglSwapMicros',
      ])
        if (status[key] != null) key: status[key],
    };
  }

  int? textureId;
  int _device = 0, _generation = 0, _view = 0, _raster = 0, _rpc = 0;
  static int _globalRpc = 0;
  bool _working = false,
      _polling = false,
      _paused = false,
      _wanted = false,
      _stopped = false,
      _closing = false,
      _notifierDisposed = false;
  _Plan? _plan;
  _Plan? _androidDeferredPlan;
  _Plan? _androidPostedPlan;
  NativePresentationStamp? _androidPostedStamp;
  bool _androidHasFrame = false;
  int? _androidPreviewGeneration;
  int _androidAdmissionRejections = 0;
  static const _androidPreviewDelay = Duration(milliseconds: 250);
  static const _androidPublicationLimit = Duration(seconds: 60);
  List<_OwnedSnapshot> _frames = const [];
  _OwnedSnapshot? get _frame => _frames.firstOrNull;
  Object? _configurationKey;
  Future<void>? _closeFuture;
  Future<void>? _platformCloseFuture;
  Future<void>? _nativeRetireAckFuture;
  bool _platformCloseActive = false,
      _platformCloseSent = false,
      _createAttempted = false,
      _platformUnregistered = false,
      _nativeCloseComplete = false,
      _negotiatedRetireAck = false,
      _nativeRetireReady = false,
      _retirementPending = false;
  int _attachedViews = 0;
  Object? _retirementDiagnostic;
  Timer? _frameTimeout, _admissionTimeout, _retryTimer;
  int _visibilitySerial = 0, _nativeVisibleGeneration = -1;
  bool _coverPending = false,
      _coverWorking = false,
      _nativeCoverConfirmed = false;
  Completer<void>? _coverWaiter;
  VoidCallback? _detachReadyEvents;
  final _readySerials = <int, int>{};
  bool _readyEventPending = false, _readyEventsAvailable = false;
  Future<void>? _pauseFuture;
  Future<NativeGpuCacheTrimResult>? _trimFuture;
  VoidCallback? _cancelTrim;
  int _trimRequestId = 0, _trimEpoch = 0;
  Timer? _coverWaitDeadline;
  final _releases = <Future<void>>{};
  static int get retainedOwnedSnapshots => _OwnedSnapshot.retained.length;

  void _trace(
    NativeGpuTraceStage stage, {
    int? generation,
    NativeGpuTraceFailure? failure,
    Map<String, Object?>? status,
  }) {
    final recorder = trace;
    if (recorder == null) return;
    final counters = <NativeGpuCounter, int>{
      NativeGpuCounter.dartOwnedSnapshots: retainedOwnedSnapshots,
      NativeGpuCounter.controllerRpc: _rpc,
      NativeGpuCounter.isolateRpc: _globalRpc,
      NativeGpuCounter.visiblePages: _plan?.pages.length ?? 0,
    };
    final limits = status?['limits'];
    if (limits is Map) {
      for (final entry in const {
        'producerOwnedBytes': NativeGpuCounter.pluginProducerOwnedBytes,
        'importPendingBytes': NativeGpuCounter.pluginImportPendingBytes,
        'reservedTargetBytes': NativeGpuCounter.pluginReservedTargetBytes,
        'outstandingFrames': NativeGpuCounter.pluginOutstandingFrames,
        'descriptorTickets': NativeGpuCounter.pluginDescriptorTickets,
        'wholeFrameReadbacks': NativeGpuCounter.pluginWholeFrameReadbacks,
      }.entries) {
        final value = limits[entry.key];
        if (value is int) counters[entry.value] = value;
      }
    }
    final readbacks = status?['wholeFrameReadbacks'];
    if (readbacks is int) {
      counters[NativeGpuCounter.pluginWholeFrameReadbacks] = readbacks;
    }
    final current = generation ?? _generation;
    final stamp = _frame?.stamp;
    final cacheSample =
        stage == NativeGpuTraceStage.producerReady &&
            current == _generation &&
            !_closing &&
            !_stopped &&
            stamp != null &&
            status != null
        ? NativeGpuCacheSample.fromStatus(status, stamp)
        : null;
    recorder.record(
      stage,
      generation: current,
      failure: failure,
      counters: counters,
      producerDiagnostics: cacheSample,
    );
  }

  void _traceSuperseded() {
    if (_generation > 0 && (_working || _phase == NativeTexturePhase.pending)) {
      _trace(NativeGpuTraceStage.superseded);
    }
  }

  bool get canDisplay =>
      _phase == NativeTexturePhase.visible &&
      _frames.isNotEmpty &&
      _frames.every(_localCurrent);

  /// Keeps the completed Android surface visible during same-source edits and
  /// navigation. A live Surface can receive a buffer before its Dart status
  /// receipt. Only a frozen image may retain an older gesture transform.
  bool get retainsPreviousFrame {
    final old = _androidPostedPlan, next = _plan ?? _androidDeferredPlan;
    final stamp = _androidPostedStamp, info = document.info;
    return platform == NativeTexturePlatform.android &&
        !canDisplay &&
        _androidHasFrame &&
        old != null &&
        next != null &&
        stamp != null &&
        info != null &&
        !_closing &&
        !_stopped &&
        !_paused &&
        !document.isDisposed &&
        stamp.documentId == info.documentId &&
        stamp.fontGeneration == info.fontGeneration &&
        stamp.deviceGeneration == _device &&
        old.viewport == next.viewport &&
        old.dpr == next.dpr;
  }

  /// Only ImageReader-backed Android textures keep sampling the same buffer
  /// while frozen. Only navigation within the posted revision may reuse it.
  bool get canFreezeAndroidFrame =>
      _mobilePublishedStatus?['frameFreezeSupported'] == true &&
      _androidHasFrame &&
      _androidPostedStamp?.revision == document.info?.revision &&
      (canDisplay || retainsPreviousFrame);

  bool displaysDocumentViewport(
    NativeDocumentViewport viewport, {
    double? deviceScale,
  }) {
    final plan = _plan;
    return canDisplay &&
        plan != null &&
        plan.key ==
            _Plan.document(
              viewport,
              plan.clear,
              deviceScale: deviceScale,
              backingHeight: plan.backingHeight,
            ).key;
  }

  /// An accepted Android frame is still owned by the producer. The touch view
  /// may paint CPU tiles until the current GPU stamp is confirmed.
  bool get needsCpuPreview =>
      _androidPreviewGeneration == _generation &&
      _phase == NativeTexturePhase.pending &&
      !_paused;

  bool get needsCpuFallback => _phase == NativeTexturePhase.fallback;
  bool get isPaused => _paused;
  bool get _nativeView => platform.isMetalView;
  bool get _requiresRetireAck => _nativeView || _negotiatedRetireAck;

  /// Tracks owner/registration close only, not immutable consumer GPU credits.
  bool get retirementPending => _retirementPending;
  Object? get retirementDiagnostic => _retirementDiagnostic;
  bool get shouldPaintTexture =>
      textureId != null &&
      !_platformUnregistered &&
      _phase != NativeTexturePhase.closed;

  void _attachView() => ++_attachedViews;

  void _detachView() {
    if (_attachedViews > 0) --_attachedViews;
    if (_attachedViews == 0 && textureId != null && !_nativeCloseComplete) {
      _retirementPending = true;
      _retirementDiagnostic ??= const NativeCallException(
        'textureUnmounted',
        'Texture unmounted before native retirement; bounded native retire/quarantine may remain.',
      );
    }
  }

  bool _localCurrent(_OwnedSnapshot? snapshot) {
    final stamp = snapshot?.stamp, info = document.info;
    return !_closing &&
        !_stopped &&
        !_paused &&
        !document.isDisposed &&
        stamp != null &&
        info != null &&
        stamp.documentId == info.documentId &&
        stamp.revision == info.revision &&
        stamp.fontGeneration == info.fontGeneration &&
        stamp.viewGeneration == document.presentationGeneration &&
        stamp.deviceGeneration == _device &&
        stamp.deviceScale == _plan?.dpr &&
        _raster == document.rasterInvalidationGeneration;
  }

  void configure(
    NativePageViewport viewport, {
    required double deviceScale,
    int page = 0,
    int clearColor = 0xff55575a,
    int invalidationGeneration = 0,
  }) {
    final plan = _Plan(viewport, deviceScale, page, clearColor);
    _configurePlan(plan, invalidationGeneration);
  }

  /// Publishes the visible pages of one Native document layout in one target.
  /// Every capture uses the same full stamp and retains the isolate-wide cap.
  void configureDocument(
    NativeDocumentViewport viewport, {
    int clearColor = 0xffdddddd,
    int invalidationGeneration = 0,
    double? deviceScale,
    double? backingHeight,
  }) {
    _configurePlan(
      _Plan.document(
        viewport,
        clearColor,
        deviceScale: deviceScale,
        backingHeight: backingHeight,
      ),
      invalidationGeneration,
    );
  }

  /// Covers the mounted registration while a replacement layout is pending.
  /// During an Android text edit the last frame may remain at its original
  /// placement while the native caret determines the next capture geometry.
  void suspendViewport({bool retainAndroidFrame = false}) =>
      _suspendViewport(retainAndroidFrame: retainAndroidFrame);

  void _suspendViewport({
    NativeCallException? viewportError,
    Object? key,
    bool retainAndroidFrame = false,
  }) {
    if (_closing || _stopped) return;
    if (_plan == null) {
      if (!retainAndroidFrame && _androidDeferredPlan != null) {
        _androidDeferredPlan = null;
        _signal();
      }
      return;
    }
    _androidDeferredPlan =
        retainAndroidFrame && _plan!.key == _androidPostedPlan?.key
        ? _plan
        : null;
    _traceSuperseded();
    _plan = null;
    _configurationKey = key;
    ++_generation;
    _wanted = false;
    // A hint queued behind a status RPC belongs to the suspended plan.
    _readyEventPending = false;
    if (viewportError != null) {
      diagnostic = viewportError;
      _phase = NativeTexturePhase.fallback;
      _frames = const [];
      _androidHasFrame = false;
      _trace(NativeGpuTraceStage.fallback);
    } else {
      _phase = NativeTexturePhase.pending;
    }
    _frameTimeout?.cancel();
    _admissionTimeout?.cancel();
    _retryTimer?.cancel();
    _retryTimer = null;
    _requestNativeCover();
    _signal();
  }

  void _configurePlan(_Plan plan, int invalidationGeneration) {
    final key = (plan.key, invalidationGeneration);
    if (_closing || _stopped || key == _configurationKey) return;
    _configurationKey = key;
    _androidDeferredPlan = null;
    _plan = plan;
    // Geometry admission runs before a native snapshot is allocated.
    try {
      final size = plan.geometry(
        tiled: useTileGroups,
        largeTarget: _largeTarget,
      );
      _tileChannel?.plan(size.width, size.height);
      _outputDeviceScale = plan.dpr;
    } catch (error) {
      // Rotation, window resizing or a zoomed-out tablet can temporarily
      // exceed this frame's bounds without losing its EGL context.
      if ((platform == NativeTexturePlatform.android ||
              platform == NativeTexturePlatform.iosMetalView) &&
          error is NativeCallException &&
          error.code == 'viewportLimit') {
        _suspendViewport(viewportError: error, key: key);
      } else {
        _fail(error, fallback: true);
      }
      return;
    }
    diagnostic = null;
    _invalidate(configurationChanged: true);
  }

  void invalidate() => _invalidate();

  void _invalidate({bool configurationChanged = false}) {
    if (_closing || _stopped || _plan == null || document.isDisposed) return;
    _traceSuperseded();
    _readyEventPending = false;
    ++_generation;
    _view = document.beginPresentation();
    _raster = document.rasterInvalidationGeneration;
    _wanted = !_paused;
    _androidAdmissionRejections = 0;
    _phase = NativeTexturePhase.pending;
    if (configurationChanged) _trace(NativeGpuTraceStage.configured);
    _trace(NativeGpuTraceStage.invalidated);
    _frameTimeout?.cancel();
    _retryTimer?.cancel();
    _retryTimer = null;
    _admissionTimeout?.cancel();
    if (allowImmutableOwnershipTransfer && !_paused) {
      final generation = _generation;
      _admissionTimeout = Timer(operationTimeout, () {
        if (_current(generation)) {
          _fail(
            TimeoutException('GPU frame admission timed out.'),
            fallback: true,
          );
        }
      });
    }
    _requestNativeCover();
    _signal(); // Cover cached platform pixels in this same UI turn.
    if (!_paused) unawaited(_pump());
  }

  /// Trims unused Native targets without changing publication or snapshot
  /// ownership. Concurrent calls share the first request's future and target.
  /// A final busy receipt is returned immediately; only pending work is polled.
  Future<NativeGpuCacheTrimResult> trimCaches({int targetBytes = 0}) {
    if (targetBytes < 0 ||
        targetBytes > NativeGpuCacheTrimResult.maxTargetBytes) {
      throw ArgumentError.value(
        targetBytes,
        'targetBytes',
        'Invalid trim target.',
      );
    }
    final id = textureId, device = _device;
    NativeGpuCacheTrimResult unavailable(String reason, {int? requestId}) =>
        NativeGpuCacheTrimResult.unavailable(
          reason: reason,
          textureId: id,
          deviceGeneration: device > 0 ? device : null,
          requestId: requestId,
          targetBytes: targetBytes,
        );
    if (_closing || _stopped || document.isDisposed) {
      return Future.value(unavailable('closed'));
    }
    final existing = _trimFuture;
    if (existing != null) return existing;
    if (id == null || device <= 0) {
      return Future.value(unavailable('notReady'));
    }
    if (_trimRequestId == 0x7fffffffffffffff) {
      return Future.error(
        const NativeCallException(
          'trimRequestLimit',
          'GPU trim IDs exhausted.',
        ),
      );
    }
    final request = ++_trimRequestId, epoch = ++_trimEpoch;
    final memberIds = List<int>.of(tileTextureIds);
    final done = Completer<NativeGpuCacheTrimResult>();
    _trimFuture = done.future;
    _cancelTrim = () {
      if (!done.isCompleted) {
        done.complete(unavailable('closed', requestId: request));
      }
    };
    bool current() =>
        epoch == _trimEpoch &&
        !_closing &&
        !_stopped &&
        !document.isDisposed &&
        textureId == id &&
        _device == device;
    Future<NativeGpuCacheTrimResult> perform() async {
      var method = 'trimCache';
      while (current()) {
        final reply = await _invoke(method, {
          'textureId': id,
          'deviceGeneration': device,
          'requestId': request,
          'targetBytes': targetBytes,
        });
        if (!current()) return unavailable('ownerChanged', requestId: request);
        final result = NativeGpuCacheTrimResult.fromJson(
          reply,
          textureId: id,
          deviceGeneration: device,
          requestId: request,
          targetBytes: targetBytes,
          memberTextureIds: memberIds,
        );
        if (!result.pending) return result;
        await Future<void>.delayed(pollInterval);
        method = 'trimCacheStatus';
      }
      return unavailable('ownerChanged', requestId: request);
    }

    unawaited(() async {
      try {
        final result = await perform().timeout(operationTimeout);
        if (!done.isCompleted) done.complete(result);
      } catch (error, stack) {
        final unsupported =
            error is MissingPluginException ||
            (error is PlatformException &&
                const {
                  'unsupported',
                  'featureDisabled',
                  'notImplemented',
                }.contains(error.code));
        if (!done.isCompleted) {
          if (unsupported) {
            done.complete(unavailable('unsupported', requestId: request));
          } else {
            done.completeError(error, stack);
          }
        }
      } finally {
        if (epoch == _trimEpoch) ++_trimEpoch;
        if (identical(_trimFuture, done.future)) {
          _trimFuture = null;
          _cancelTrim = null;
        }
      }
    }());
    return done.future;
  }

  void _cancelCacheTrim() {
    ++_trimEpoch; // Late channel replies retain their original RPC observer only.
    _cancelTrim?.call();
    _cancelTrim = null;
  }

  /// Stops presentation admission and waits for the native view to be hidden.
  /// Native registration, current frame leases and late RPC observers remain.
  Future<void> pause() {
    if (_closing || _stopped) {
      return Future.error(
        const NativeCallException('closed', 'Presentation is closing.'),
      );
    }
    if (_paused) return _pauseFuture ?? Future.value();
    _paused = true;
    if (_plan != null) {
      invalidate();
    } else {
      ++_generation;
      if (!needsCpuFallback) _phase = NativeTexturePhase.pending;
      _requestNativeCover();
      _signal();
    }
    return _pauseFuture = _waitForNativeCover();
  }

  /// Republishes the newest source and geometry after a presentation pause.
  void resume() {
    if (!_paused || _closing || _stopped) return;
    _paused = false;
    _pauseFuture = null;
    invalidate();
  }

  void _requestNativeCover() {
    if (!_nativeView || _platformUnregistered) return;
    ++_visibilitySerial;
    _nativeVisibleGeneration = -1;
    _nativeCoverConfirmed = false;
    _coverPending = true;
    unawaited(_flushNativeCover());
  }

  bool _visibilityReceipt(
    Map<String, Object?> reply,
    int id,
    int serial,
    bool covered,
  ) =>
      reply['textureId'] == id &&
      reply['visibilitySerial'] == serial &&
      reply['accepted'] == true &&
      reply['covered'] == covered;

  void _finishCoverWaiter([Object? error]) {
    final waiter = _coverWaiter;
    if (waiter == null) return;
    if (error == null &&
        (!_nativeCoverConfirmed || _coverPending || _coverWorking)) {
      return;
    }
    _coverWaiter = null;
    _coverWaitDeadline?.cancel();
    _coverWaitDeadline = null;
    if (error == null) {
      waiter.complete();
    } else {
      waiter.completeError(error);
    }
  }

  Future<void> _waitForNativeCover() {
    if (!_nativeView ||
        (_nativeCoverConfirmed && !_coverPending && !_coverWorking) ||
        (textureId == null && !_createAttempted)) {
      return Future.value();
    }
    final existing = _coverWaiter;
    if (existing != null) return existing.future;
    final waiter = Completer<void>();
    _coverWaiter = waiter;
    _coverWaitDeadline = Timer(operationTimeout, () {
      final error = TimeoutException('Native view cover was not confirmed.');
      _finishCoverWaiter(error);
      if (!_closing && !_stopped) _fail(error, fallback: true);
    });
    unawaited(_flushNativeCover());
    return waiter.future;
  }

  Future<void> _flushNativeCover() async {
    if (_coverWorking ||
        !_coverPending ||
        textureId == null ||
        _platformUnregistered ||
        _rpc >= 3 ||
        _globalRpc >= 8) {
      return;
    }
    _coverWorking = true;
    try {
      while (_coverPending && !_platformUnregistered && textureId != null) {
        if (_rpc >= 3 || _globalRpc >= 8) break;
        final id = textureId!, serial = _visibilitySerial;
        _coverPending = false;
        final reply = await _invoke('setCovered', {
          'textureId': id,
          'covered': true,
          'visibilitySerial': serial,
        });
        if (serial != _visibilitySerial) continue;
        if (!_visibilityReceipt(reply, id, serial, true)) {
          throw const NativeCallException(
            'invalidVisibilityReply',
            'Native view cover was not acknowledged.',
          );
        }
        _nativeCoverConfirmed = true;
      }
    } catch (error) {
      _finishCoverWaiter(error);
      if (!_closing && !_stopped) _fail(error, fallback: _canFallback(error));
    } finally {
      _coverWorking = false;
      _finishCoverWaiter();
    }
  }

  Future<bool> _uncoverNative(_OwnedSnapshot frame, int generation) async {
    if (!_current(generation) || !_localCurrent(frame)) return false;
    if (_nativeVisibleGeneration == generation) return true;
    if (!_nativeCoverConfirmed || _coverPending || _coverWorking) return false;
    final id = textureId!, serial = ++_visibilitySerial;
    final reply = await _invoke('setCovered', {
      'textureId': id,
      'covered': false,
      'visibilitySerial': serial,
      'stamp': frame.stamp!.toJson(),
    });
    if (!_current(generation) ||
        !_localCurrent(frame) ||
        serial != _visibilitySerial) {
      _requestNativeCover();
      return false;
    }
    if (!_visibilityReceipt(reply, id, serial, false) ||
        !frame.stamp!.matches(reply['renderedStamp'])) {
      throw const NativeCallException(
        'stalePresentation',
        'Native view did not confirm the current full stamp.',
      );
    }
    _nativeCoverConfirmed = false;
    _nativeVisibleGeneration = generation;
    return true;
  }

  void _signal() {
    if (!_notifierDisposed) notifyListeners();
  }

  bool _current(int generation) =>
      !_closing &&
      !_stopped &&
      !_paused &&
      generation == _generation &&
      !document.isDisposed &&
      _view == document.presentationGeneration &&
      _raster == document.rasterInvalidationGeneration;

  Map<String, Object?> _map(Object? value) {
    if (value is! Map ||
        value.length > 64 ||
        value.keys.any((key) => key is! String)) {
      throw const NativeCallException(
        'invalidTextureReply',
        'Expected a bounded texture status map.',
      );
    }
    final result = Map<String, Object?>.from(value);
    final ids = result['acceptedSnapshots'];
    if (ids != null && (ids is! List || ids.length > 8)) {
      throw const NativeCallException(
        'invalidTextureReply',
        'Invalid accepted snapshot receipt.',
      );
    }
    return result;
  }

  Future<Map<String, Object?>> _invoke(
    String method,
    Map<String, Object?> arguments, {
    void Function(Map<String, Object?>)? received,
    void Function(Object)? failed,
  }) {
    if (_rpc >= 3 || _globalRpc >= 8) {
      const error = NativeCallException(
        'textureRpcLimit',
        'Texture RPC credit is exhausted.',
      );
      failed?.call(error);
      throw error;
    }
    ++_rpc;
    ++_globalRpc;
    final future = channel
        .invokeMethod<Object?>(method, {
          ...arguments,
          if (_negotiatedRetireAck && arguments.containsKey('textureId'))
            'deviceGeneration': _device,
        })
        .then(_map);
    final observed = future.then(
      (value) {
        --_rpc;
        --_globalRpc;
        _trace(NativeGpuTraceStage.resourceSampled);
        received?.call(value);
        if ((_closing || _stopped) &&
            method != 'close' &&
            !_platformCloseActive) {
          unawaited(_closePlatform());
        }
        return value;
      },
      onError: (Object error, StackTrace stack) {
        --_rpc;
        --_globalRpc;
        _trace(NativeGpuTraceStage.resourceSampled);
        failed?.call(error);
        if ((_closing || _stopped) &&
            method != 'close' &&
            !_platformCloseActive) {
          unawaited(_closePlatform());
        }
        Error.throwWithStackTrace(error, stack);
      },
    );
    _trace(NativeGpuTraceStage.resourceSampled);
    // timeout does not cancel or forget the original reply/ownership observer.
    return observed.timeout(operationTimeout);
  }

  void _release(_OwnedSnapshot snapshot) {
    final future = snapshot.releaseOwned();
    _releases.add(future);
    unawaited(
      future.then<void>(
        (_) {
          _releases.remove(future);
        },
        onError: (Object error) {
          _releases.remove(future);
          if (!_closing) _fail(error, fallback: false);
        },
      ),
    );
  }

  bool _receipt(
    _OwnedSnapshot snapshot,
    Map<String, Object?> result, {
    bool requireIds = false,
  }) {
    final ids = result['acceptedSnapshots'];
    return snapshot.stamp!.matches(result['acceptedStamp']) &&
        ((!requireIds && ids == null) ||
            (ids is List && ids.contains(snapshot.id)));
  }

  bool _definiteRejection(Object error) =>
      error is MissingPluginException ||
      (error is NativeCallException &&
          const {
            'textureRpcLimit',
            'unsupportedPresentation',
            'viewportLimit',
          }.contains(error.code)) ||
      (error is PlatformException &&
          const {
            'backpressure',
            'staleFrame',
            'contextChanged',
            'notReady',
            'closing',
            'invalidArgument',
            'arguments',
            'limitExceeded',
            'targetTooLarge',
            'retireLimit',
            'featureDisabled',
            'unsupported',
            'closed',
          }.contains(error.code));
  void _submitReply(
    _OwnedSnapshot snapshot,
    Map<String, Object?> result, {
    bool requireIds = false,
  }) {
    snapshot.sending = false;
    if (result['accepted'] == true &&
        _receipt(snapshot, result, requireIds: requireIds)) {
      snapshot.transferred();
    } else if (result['accepted'] == false) {
      snapshot.ambiguous = false;
      _release(snapshot);
    } else {
      snapshot.ambiguous = true;
    }
  }

  void _submitError(_OwnedSnapshot snapshot, Object error) {
    snapshot.sending = false;
    if (_definiteRejection(error)) {
      snapshot.ambiguous = false;
      _release(snapshot);
    } else {
      snapshot.ambiguous = true;
    }
  }

  bool _retryableBackpressure(Object error) =>
      allowImmutableOwnershipTransfer &&
      error is PlatformException &&
      error.code == 'backpressure' &&
      error.details is Map &&
      (error.details as Map)['backpressureRetryable'] == true;

  void _retryAdmission(int generation) {
    if (!_current(generation)) return;
    _retryTimer?.cancel();
    _retryTimer = Timer(pollInterval, () {
      _retryTimer = null;
      if (!_current(generation)) return;
      _view = document.beginPresentation();
      _raster = document.rasterInvalidationGeneration;
      _wanted = true;
      unawaited(_pump());
    });
  }

  Future<void> _pump() async {
    if (_working ||
        !_wanted ||
        _closing ||
        _stopped ||
        _paused ||
        _plan == null) {
      return;
    }
    _working = true;
    final generation = _generation, plan = _plan!, view = _view;
    var pollAccepted = false;
    _wanted = false;
    final snapshots = <_OwnedSnapshot>[];
    try {
      if (!presentation.available ||
          document.transport.capabilities['ownerPresentationCleanup'] != true) {
        throw const NativeCallException(
          'unsupportedPresentation',
          'Full source checks and owner snapshot cleanup are required.',
        );
      }
      final transport = document.transport;
      final ownerPath = switch (transport) {
        NativeOwnerTransport owner => owner.nativeLibraryPath,
        NativePresentationOwnerIdentity identity => identity.nativeLibraryPath,
        _ => null,
      };
      if (ownerPath == null || ownerPath != presentation.libraryPath) {
        throw const NativeCallException(
          'nativeModuleMismatch',
          'GPU and document owners must use the same canonical native module.',
        );
      }
      if (textureId == null) {
        _createAttempted = true;
        final created = await _invoke(
          'create',
          {
            'libraryPath': presentation.libraryPath,
            if (platform == NativeTexturePlatform.windows ||
                platform == NativeTexturePlatform.macos)
              'closeAcknowledgementRequired': true,
            if (allowImmutableOwnershipTransfer)
              'publicationMode': 'immutableOwnershipTransfer',
          },
          received: (reply) {
            final id = reply['textureId'], device = reply['deviceGeneration'];
            if (id is int &&
                id >= (platform == NativeTexturePlatform.android ? 0 : 1) &&
                device is int &&
                device > 0) {
              _negotiatedRetireAck =
                  (platform == NativeTexturePlatform.windows ||
                      platform == NativeTexturePlatform.macos) &&
                  reply['closeAcknowledgementRequired'] == true &&
                  reply['limits'] is Map &&
                  (reply['limits'] as Map)['closeAcknowledgementRequired'] ==
                      true;
              textureId = id;
              _device = device;
              if (_nativeView) unawaited(_flushNativeCover());
              if (_closing || _stopped) {
                unawaited(_closePlatform());
              } else {
                _signal();
              }
            }
          },
          failed: (error) {
            if (_definiteRejection(error)) _createAttempted = false;
          },
        );
        if (textureId == null || _device == 0) {
          throw const NativeCallException(
            'invalidTextureReply',
            'Missing texture identity/device generation.',
          );
        }
        if (allowImmutableOwnershipTransfer &&
            (created['publicationMode'] != 'immutableOwnershipTransfer' ||
                created['limits'] is! Map ||
                (created['limits'] as Map)['continuousPresentationSupported'] !=
                    true)) {
          throw const NativeCallException(
            'unsupportedPresentation',
            'The Windows plugin did not negotiate immutable ownership transfer.',
          );
        }
        if (_nativeView &&
            (created['presentationKind'] != 'nativeView' ||
                created['viewType'] != 'rhwp_native/metal_view' ||
                created['ready'] != false)) {
          throw const NativeCallException(
            'unsupportedPresentation',
            'The plugin did not negotiate a native Metal view.',
          );
        }
        if (created['producerReadyEvents'] == true && !_closing && !_stopped) {
          _detachReadyEvents ??= NativeProducerReadyEvents.attach(
            channel,
            _producerReady,
            onAvailabilityChanged: (available) {
              _readyEventsAvailable = available;
            },
          );
        }
      }
      await _waitReady(generation).timeout(operationTimeout);
      if (!_current(generation)) return;
      // Reserve the entire batch before the first owner call. Partial admission
      // cannot exceed the four-credit cap or publish only part of a viewport.
      for (var index = 0; index < plan.pages.length; ++index) {
        final owned = _OwnedSnapshot.reserve(presentation);
        if (owned == null) {
          throw const NativeCallException(
            'snapshotCreditLimit',
            'Owned or ambiguous snapshot credit is exhausted.',
          );
        }
        snapshots.add(owned);
      }
      _trace(NativeGpuTraceStage.captureStarted, generation: generation);
      for (var index = 0; index < snapshots.length; ++index) {
        if (!_current(generation)) return;
        final owned = snapshots[index];
        final rawCapture = document.capturePresentation(
          page: plan.pages[index].page,
          viewGeneration: view,
          deviceGeneration: _device,
          deviceScale: plan.dpr,
          releaseSnapshot: presentation.releaseSnapshot,
        );
        owned.capturePending = true;
        final capture = rawCapture.then(
          (result) {
            owned.capturePending = false;
            try {
              owned.bind(result);
              if (!_current(generation)) _release(owned);
              return result;
            } catch (_) {
              _release(owned);
              rethrow;
            }
          },
          onError: (Object error, StackTrace stack) {
            owned.capturePending = false;
            _release(owned);
            Error.throwWithStackTrace(error, stack);
          },
        );
        await capture.timeout(operationTimeout);
        if (!_current(generation)) return;
        if (!_localCurrent(owned) ||
            !snapshots.first.stamp!.matches(owned.stamp!.toJson()) ||
            !await presentation
                .snapshotCheck(owned.id!, owned.stamp!)
                .timeout(operationTimeout)) {
          throw const NativeCallException(
            'stalePresentation',
            'The viewport snapshots do not share one current full stamp.',
          );
        }
      }
      if (!_current(generation)) return;
      _trace(NativeGpuTraceStage.captureCompleted, generation: generation);
      for (final owned in snapshots) {
        owned.sending = true;
      }
      final requireIds = useTileGroups || snapshots.length > 1;
      Map<String, Object?> reply;
      try {
        _trace(NativeGpuTraceStage.submitStarted, generation: generation);
        reply = await _invoke(
          'submit',
          plan.submission(
            textureId!,
            snapshots,
            tiled: useTileGroups,
            largeTarget: _largeTarget,
          ),
          received: (reply) {
            for (final owned in snapshots) {
              _submitReply(owned, reply, requireIds: requireIds);
            }
          },
          failed: (error) {
            for (final owned in snapshots) {
              _submitError(owned, error);
            }
          },
        );
        final rejection = reply['errorCode'];
        if (platform == NativeTexturePlatform.android &&
            reply['accepted'] == false &&
            rejection is String &&
            (rejection == 'notReady' || rejection == 'staleFrame')) {
          final message = reply['message'];
          throw PlatformException(
            code: rejection,
            message: message is String ? message : null,
          );
        }
      } catch (error) {
        // Only an explicit pre-accept rejection can release/retry a whole batch.
        final retryAndroidAdmission =
            platform == NativeTexturePlatform.android &&
            error is PlatformException &&
            (error.code == 'notReady' || error.code == 'staleFrame') &&
            _androidAdmissionRejections < 4;
        if ((retryAndroidAdmission || _retryableBackpressure(error)) &&
            snapshots.every((s) => !s.sending && !s.ambiguous) &&
            _current(generation)) {
          if (retryAndroidAdmission) {
            ++_androidAdmissionRejections;
          } else {
            _trace(
              NativeGpuTraceStage.backpressure,
              generation: generation,
              failure: NativeGpuTraceFailure.backpressure,
            );
          }
          await Future.wait(snapshots.map((s) => s.releaseOwned()))
              .timeout(operationTimeout);
          if (_current(generation)) _retryAdmission(generation);
          return;
        }
        for (final owned in snapshots) {
          if (!owned.settled && (owned.sending || owned.ambiguous)) {
            owned.ambiguous = true;
            await _reconcile(owned, requireIds: requireIds);
          }
        }
        rethrow;
      }
      if (reply['accepted'] != true || snapshots.any((s) => !s.settled)) {
        for (final owned in snapshots) {
          if (owned.ambiguous) await _reconcile(owned, requireIds: requireIds);
        }
        throw NativeCallException(
          snapshots.any((s) => s.ambiguous)
              ? 'ambiguousOwnership'
              : 'backpressure',
          'The viewport batch was not conclusively accepted.',
        );
      }
      _trace(
        NativeGpuTraceStage.accepted,
        generation: generation,
        status: reply,
      );
      if (!_current(generation)) return;
      _admissionTimeout?.cancel();
      _admissionTimeout = null;
      _frames = List.unmodifiable(snapshots);
      _phase = NativeTexturePhase.pending;
      _publicationDeadline(generation);
      _signal();
      pollAccepted = true;
    } catch (error) {
      if (_current(generation)) _fail(error, fallback: _canFallback(error));
    } finally {
      final callerReleases = <Future<void>>[];
      for (final owned in snapshots) {
        if (!owned.settled && !owned.sending && !owned.ambiguous) {
          _release(owned);
          final releasing = owned.releasing;
          if (releasing != null) callerReleases.add(releasing);
        }
      }
      // A replacement four-page plan needs all four credits. Do not race the
      // confirmed caller releases of an obsolete batch; ambiguous/pending IDs
      // are never refunded by this wait or by a new viewport generation.
      if (_wanted && !_closing && !_stopped && callerReleases.isNotEmpty) {
        try {
          await Future.wait(callerReleases).timeout(operationTimeout);
        } catch (error) {
          if (!_closing && !_stopped) {
            _fail(error, fallback: _canFallback(error));
          }
        }
      }
      _working = false;
      if (!_closing &&
          !_stopped &&
          generation == _generation &&
          _view != document.presentationGeneration) {
        _fail(
          const NativeCallException(
            'stalePresentation',
            'Another viewport took presentation ownership.',
          ),
          fallback: true,
        );
      }
      if (_wanted && !_closing && !_stopped && !_paused) {
        unawaited(_pump());
      } else if (pollAccepted &&
          _current(generation) &&
          identical(_frame, snapshots.first)) {
        // Probe exactly once after acceptance, once submission is serialized.
        // A slow producer returns to the existing periodic polling cadence.
        unawaited(_poll());
      }
      _drainReadyEvent();
    }
  }

  Future<void> _waitReady(int generation) async {
    while (_current(generation)) {
      final status = await _invoke('status', {'textureId': textureId});
      _trace(
        NativeGpuTraceStage.statusPolled,
        generation: generation,
        status: status,
      );
      _checkStatus(status);
      if (platform == NativeTexturePlatform.linux || status['ready'] == true) {
        return;
      }
      await Future<void>.delayed(pollInterval);
    }
  }

  void _publicationDeadline(int generation) {
    _frameTimeout?.cancel();
    void expire() {
      if (_current(generation) && _phase != NativeTexturePhase.visible) {
        _fail(
          TimeoutException('GPU frame publication timed out.'),
          fallback: true,
        );
      }
    }

    if (platform != NativeTexturePlatform.android) {
      _frameTimeout = Timer(operationTimeout, expire);
      return;
    }
    _androidPreviewGeneration = null;
    _frameTimeout = Timer(_androidPreviewDelay, () {
      if (!_current(generation) || _phase != NativeTexturePhase.pending) return;
      _frameTimeout = Timer(
        _androidPublicationLimit - _androidPreviewDelay,
        expire,
      );
      _androidPreviewGeneration = generation;
      _signal();
    });
  }

  Future<void> _reconcile(
    _OwnedSnapshot snapshot, {
    bool requireIds = false,
  }) async {
    if (textureId == null || _rpc >= 3) return;
    try {
      final result = await _invoke('status', {'textureId': textureId});
      if (_receipt(snapshot, result, requireIds: requireIds)) {
        snapshot.transferred();
      }
      // An older status is not a rejection: a late submit may still execute.
    } catch (_) {
      /* Retain the bounded ambiguous handle; never guess ownership. */
    }
  }

  void _checkStatus(Map<String, Object?> status) {
    if (platform == NativeTexturePlatform.android &&
        status['hasFrame'] == false) {
      _androidHasFrame = false;
    }
    final device = status['deviceGeneration'];
    if (device is! int || device <= 0 || device != _device) {
      throw const NativeCallException(
        'contextChanged',
        'Texture device generation changed.',
      );
    }
    final code = status['errorCode'] ?? status['code'],
        message = status['error'] ?? status['message'];
    if (status['deviceFailure'] == true) {
      throw NativeCallException(
        'deviceLost',
        message is String ? message : 'The GPU device was removed.',
      );
    }
    if ((code is String && code.isNotEmpty) ||
        (message is String && message.isNotEmpty)) {
      throw NativeCallException(
        code is String && code.isNotEmpty ? code : 'nativeTextureError',
        message is String
            ? message.substring(0, math.min(message.length, 2048))
            : 'Texture rendering failed.',
      );
    }
    // A producer may close itself after a replay/resource failure. Preserve its
    // typed diagnostic instead of replacing it with a normal-close fallback.
    if (status['closed'] == true || status['closing'] == true) {
      throw const NativeCallException('closed', 'Texture owner is closing.');
    }
  }

  bool _canFallback(Object error) =>
      (platform == NativeTexturePlatform.iosMetalView &&
          error is NativeCallException &&
          const {
            'resourceError',
            'limitExceeded',
            'nativeTextureError',
          }.contains(error.code)) ||
      (platform == NativeTexturePlatform.android &&
          error is NativeCallException &&
          const {
            'allocationFailed',
            'targetUnavailable',
            'contextCreationFailed',
            'contextUnavailable',
            'submissionFailed',
            'recoveryBudgetExhausted',
            'limitExceeded',
          }.contains(error.code)) ||
      error is MissingPluginException ||
      error is TimeoutException ||
      (error is NativeCallException &&
          const {
            'unsupportedPresentation',
            'unsupported',
            'featureDisabled',
            'backendUnavailable',
            'backpressure',
            'targetTooLarge',
            'retireLimit',
            'snapshotCreditLimit',
            'contextChanged',
            'deviceLost',
            'closed',
            'stalePresentation',
            'staleFrame',
            'ambiguousOwnership',
            'textureRpcLimit',
          }.contains(error.code)) ||
      (error is PlatformException &&
          const {
            'unsupported',
            'featureDisabled',
            'backendUnavailable',
            'backpressure',
            'targetTooLarge',
            'retireLimit',
            'notReady',
            'closing',
            'closed',
            'contextChanged',
            'staleFrame',
          }.contains(error.code));

  void _fail(Object error, {required bool fallback}) {
    if (_closing || _stopped) return;
    final code = switch (error) {
      NativeCallException() => error.code,
      PlatformException() => error.code,
      _ => '',
    };
    final failure = switch (error) {
      TimeoutException() => NativeGpuTraceFailure.timeout,
      MissingPluginException() => NativeGpuTraceFailure.unsupported,
      _ => switch (code) {
        'stalePresentation' || 'staleFrame' => NativeGpuTraceFailure.stale,
        'backpressure' ||
        'snapshotCreditLimit' ||
        'textureRpcLimit' => NativeGpuTraceFailure.backpressure,
        'unsupportedPresentation' ||
        'unsupported' ||
        'featureDisabled' ||
        'backendUnavailable' => NativeGpuTraceFailure.unsupported,
        'deviceLost' || 'contextChanged' => NativeGpuTraceFailure.device,
        _ => NativeGpuTraceFailure.other,
      },
    };
    diagnostic = error;
    _stopped = true;
    _cancelCacheTrim();
    _stopReadyEvents();
    _wanted = false;
    _phase = fallback ? NativeTexturePhase.fallback : NativeTexturePhase.failed;
    _timer.cancel();
    _frameTimeout?.cancel();
    _admissionTimeout?.cancel();
    _retryTimer?.cancel();
    _retryTimer = null;
    _finishCoverWaiter(error);
    _requestNativeCover();
    if (failure == NativeGpuTraceFailure.timeout) {
      _trace(NativeGpuTraceStage.timeout, failure: failure);
    } else if (failure == NativeGpuTraceFailure.stale) {
      _trace(NativeGpuTraceStage.stale, failure: failure);
    }
    _trace(NativeGpuTraceStage.failed, failure: failure);
    if (fallback) _trace(NativeGpuTraceStage.fallback, failure: failure);
    _signal();
    unawaited(_closePlatform());
  }

  void _tick() {
    if (_nativeView) unawaited(_flushNativeCover());
    if (_working ||
        _polling ||
        _closing ||
        _stopped ||
        _paused ||
        _plan == null ||
        _retryTimer != null) {
      return;
    }
    if (_wanted) {
      unawaited(_pump());
      return;
    }
    // A fully checked current publication needs no idle platform/snapshot RPC.
    // Pending work still polls until the existing publication deadline, and a
    // missing/failed event transport keeps the legacy polling path.
    if (_frame != null &&
        (!_readyEventsAvailable || !canDisplay || _readyEventPending)) {
      unawaited(_poll());
    }
  }

  void _stopReadyEvents() {
    _detachReadyEvents?.call();
    _detachReadyEvents = null;
    _readyEventPending = false;
    _readyEventsAvailable = false;
    _readySerials.clear();
  }

  void _producerReady(Object? event) {
    if (_closing || _stopped || _paused || _plan == null || event is! Map) {
      return;
    }
    final unavailable =
        platform == NativeTexturePlatform.android &&
        event['event'] == 'producerUnavailable';
    if (event['event'] != 'producerReady' && !unavailable) return;
    final id = event['textureId'], serial = event['serial'];
    if (id is! int ||
        serial is! int ||
        serial < (unavailable ? 0 : 1) ||
        serial > 0x7fffffffffffffff ||
        !(useTileGroups ? tileTextureIds.contains(id) : textureId == id) ||
        event['deviceGeneration'] != _device) {
      return;
    }
    if (unavailable) {
      // A Surface cleanup or asynchronous device failure can reuse the latest
      // posted serial. It is a wake-up hint, never a new publication receipt.
      _androidHasFrame = false;
      _readyEventPending = true;
      _drainReadyEvent();
      return;
    }
    final info = document.info;
    if (info == null ||
        document.isDisposed ||
        _raster != document.rasterInvalidationGeneration ||
        !NativePresentationStamp(
          documentId: info.documentId,
          revision: info.revision,
          fontGeneration: info.fontGeneration,
          viewGeneration: _view,
          deviceGeneration: _device,
          deviceScale: _plan!.dpr,
        ).matches(event['stamp']) ||
        serial <= (_readySerials[id] ?? 0)) {
      return;
    }
    _readySerials[id] = serial; // At most the current one/two registrations.
    _readyEventPending = true;
    _drainReadyEvent();
  }

  void _drainReadyEvent() {
    if (!_readyEventPending ||
        _working ||
        _polling ||
        _wanted ||
        _closing ||
        _stopped ||
        _paused ||
        _frame == null) {
      return;
    }
    // A hint cannot clear the cover. The ordinary status/full-stamp/snapshot
    // checks below must confirm the entire publication (including both tiles).
    _readyEventPending = false;
    unawaited(_poll());
  }

  Future<void> _poll() async {
    if (_polling ||
        _closing ||
        _stopped ||
        _paused ||
        _frame == null ||
        textureId == null) {
      return;
    }
    _polling = true;
    _readyEventPending = false;
    final frame = _frame!, generation = _generation;
    try {
      if (!_localCurrent(frame)) {
        throw const NativeCallException(
          'stalePresentation',
          'Another source/view owns the viewport.',
        );
      }
      final status = await _invoke('status', {'textureId': textureId});
      _trace(
        NativeGpuTraceStage.statusPolled,
        generation: generation,
        status: status,
      );
      _checkStatus(status);
      if (!_current(generation)) return;
      final rendered = platform == NativeTexturePlatform.macos
          ? status['hasFrame'] == true &&
                frame.stamp!.matches(status['acceptedStamp'])
          : frame.stamp!.matches(status['renderedStamp']) &&
                (platform == NativeTexturePlatform.linux ||
                    status['hasFrame'] == true);
      if (!rendered) {
        if (_phase == NativeTexturePhase.visible) {
          _phase = NativeTexturePhase.pending;
          _requestNativeCover();
          _publicationDeadline(generation);
          _signal();
        }
        return;
      }
      // A matching stamp alone cannot prove that every page was published.
      if ((useTileGroups || _frames.length > 1) &&
          !_frames.every((s) => _receipt(s, status, requireIds: true))) {
        throw const NativeCallException(
          'stalePresentation',
          'The published viewport is missing a page receipt.',
        );
      }
      for (final owned in _frames) {
        if (!await presentation
            .snapshotCheck(owned.id!, owned.stamp!)
            .timeout(operationTimeout)) {
          throw const NativeCallException(
            'stalePresentation',
            'The full source stamp is no longer current.',
          );
        }
      }
      if (!_current(generation) || !_localCurrent(frame)) return;
      if (_nativeView && (!await _uncoverNative(frame, generation))) return;
      if (_current(generation) && _localCurrent(frame)) {
        final changed = _phase != NativeTexturePhase.visible;
        if (platform == NativeTexturePlatform.android) {
          _androidPostedPlan = _plan;
          _androidPostedStamp = frame.stamp;
          _androidHasFrame = status['hasFrame'] == true;
        }
        if (platform == NativeTexturePlatform.android ||
            platform == NativeTexturePlatform.iosMetalView) {
          _mobilePublishedStatus = status;
        }
        _phase = NativeTexturePhase.visible;
        _frameTimeout?.cancel();
        if (changed) {
          _trace(
            NativeGpuTraceStage.producerReady,
            generation: generation,
            status: status,
          );
          _signal();
        }
      }
    } catch (error) {
      if (!_closing && !_stopped && generation == _generation) {
        _fail(error, fallback: _canFallback(error));
      }
    } finally {
      _polling = false;
      _drainReadyEvent();
    }
  }

  bool _observeCloseStatus(
    Map<String, Object?> status, {
    bool fromRetireAck = false,
  }) {
    final unregistered =
        status['registered'] == false ||
        status['unregistered'] == true ||
        status['textureUnregisteredNotification'] == true;
    final registrationChanged = unregistered && !_platformUnregistered;
    if (unregistered) _platformUnregistered = true;
    if (_requiresRetireAck &&
        unregistered &&
        status['closed'] == true &&
        status['ownerFinished'] == true &&
        (!_nativeView || status['nativeViewLayerDetached'] == true)) {
      _nativeRetireReady = true;
    }
    final complete = switch (platform) {
      NativeTexturePlatform.android || NativeTexturePlatform.linux =>
        status['cleanupComplete'] == true && status['registered'] == false,
      NativeTexturePlatform.iosMetalView ||
      NativeTexturePlatform.macosMetalView ||
      NativeTexturePlatform.macos ||
      NativeTexturePlatform.windows =>
        _requiresRetireAck
            ? fromRetireAck &&
                  _nativeRetireReady &&
                  status['textureId'] == textureId &&
                  status['acknowledged'] == true &&
                  status['closed'] == true &&
                  status['ownerFinished'] == true &&
                  status['registered'] == false &&
                  (_nativeView
                      ? status['nativeViewLayerDetached'] == true
                      : status['deviceGeneration'] == _device)
            : status['ownerFinished'] == true && unregistered,
    };
    if (complete) {
      // Owner/registration completion is not consumer GPU completion or a
      // refund of immutable/quarantined frame credits on any platform.
      _nativeCloseComplete = true;
      _retirementPending = false;
      _retirementDiagnostic = null;
      if (_closing) _phase = NativeTexturePhase.closed;
      _signal();
    } else if (registrationChanged) {
      _signal();
    }
    if (_requiresRetireAck &&
        _nativeRetireReady &&
        !_platformCloseActive &&
        !_nativeCloseComplete &&
        _nativeRetireAckFuture == null) {
      _ackRetirementWhenAvailable();
    }
    return complete;
  }

  void _ackRetirementWhenAvailable() {
    if (_rpc < 3 && _globalRpc < 8 && _nativeRetireAckFuture == null) {
      unawaited(_ackNativeRetirement().catchError((Object _) {}));
    }
  }

  Future<void> _ackNativeRetirement() {
    final existing = _nativeRetireAckFuture;
    if (existing != null) return existing;
    final done = Completer<void>();
    _nativeRetireAckFuture =
        done.future; // One acknowledgement, including late replies.
    unawaited(() async {
      try {
        await _invoke(
          'retireAck',
          {'textureId': textureId},
          received: (reply) {
            if (!_observeCloseStatus(reply, fromRetireAck: true)) {
              throw const NativeCallException(
                'retirePending',
                'Native close acknowledgement was not confirmed.',
              );
            }
          },
        );
        done.complete();
      } catch (error, stack) {
        _retirementUnconfirmed(error);
        done.completeError(error, stack);
      }
    }());
    return done.future;
  }

  void _retirementUnconfirmed(Object error) {
    _retirementPending = true;
    _retirementDiagnostic ??= error;
    if (_closing) _phase = NativeTexturePhase.retirePending;
    _signal();
  }

  Future<void> _closePlatform() {
    final existing = _platformCloseFuture;
    if (existing != null) return existing;
    final done = Completer<void>();
    _platformCloseFuture = done.future;
    _platformCloseActive = true;
    Timer? poll, deadline;
    var invoking = false;
    void finish({Object? error}) {
      if (done.isCompleted) return;
      poll?.cancel();
      deadline?.cancel();
      _platformCloseActive = false;
      if (error != null) {
        _retirementUnconfirmed(error);
        // A create/credit can arrive after this bounded wait. Its existing
        // ownership observer may start the one native close once the ID is known.
        if (!_platformCloseSent) _platformCloseFuture = null;
      }
      // A bounded close wait may expire just after observing owner completion.
      // Send its one explicit ack; its original late observer remains live.
      if (_requiresRetireAck && _nativeRetireReady && !_nativeCloseComplete) {
        _ackRetirementWhenAvailable();
      }
      done.complete();
    }

    void received(Map<String, Object?> status) {
      if (_observeCloseStatus(status)) finish();
    }

    Future<void> attempt() async {
      if (done.isCompleted || invoking) return;
      final id = textureId;
      if (id == null) {
        if (!_createAttempted && !_working) {
          _nativeCloseComplete =
              true; // No native texture handle was transferred.
          _retirementPending = false;
          _retirementDiagnostic = null;
          if (_closing) _phase = NativeTexturePhase.closed;
          _signal();
          finish();
        }
        return;
      }
      if (_rpc >= 3 || _globalRpc >= 8) return;
      invoking = true;
      try {
        if (_requiresRetireAck && _nativeRetireReady) {
          await _ackNativeRetirement();
          if (_nativeCloseComplete) finish();
          return;
        }
        final method = _platformCloseSent ? 'status' : 'close';
        _platformCloseSent = true;
        await _invoke(method, {'textureId': id}, received: received);
      } catch (error) {
        // Native close/status is never retried beyond this single deadline.
        // Late original replies still observe real cleanup and release RPC credit.
        finish(error: error);
      } finally {
        invoking = false;
      }
    }

    deadline = Timer(operationTimeout, () {
      finish(
        error: const NativeCallException(
          'retirePending',
          'Native texture retirement was not confirmed before the deadline; bounded native retire/quarantine may remain.',
        ),
      );
    });
    poll = Timer.periodic(pollInterval, (_) => unawaited(attempt()));
    unawaited(attempt());
    return done.future;
  }

  Future<void> close() {
    if (_closeFuture != null) return _closeFuture!;
    final generation = _generation;
    final superseded =
        _generation > 0 && (_working || _phase == NativeTexturePhase.pending);
    final done = Completer<void>();
    _closeFuture =
        done.future; // Publish idempotency before notifying listeners.
    _closing = true;
    _stopped = true;
    _cancelCacheTrim();
    _stopReadyEvents();
    ++_generation;
    _wanted = false;
    _phase = NativeTexturePhase.closing;
    _retirementPending =
        !_nativeCloseComplete && (textureId != null || _createAttempted);
    _timer.cancel();
    _frameTimeout?.cancel();
    _admissionTimeout?.cancel();
    _retryTimer?.cancel();
    _retryTimer = null;
    _finishCoverWaiter(
      const NativeCallException('closed', 'Presentation is closing.'),
    );
    _requestNativeCover();
    if (superseded) {
      _trace(NativeGpuTraceStage.superseded, generation: generation);
    }
    _trace(NativeGpuTraceStage.closeRequested, generation: generation);
    _signal();
    unawaited(_infoChanges.cancel());
    unawaited(_invalidations.cancel());
    unawaited(() async {
      await _closePlatform();
      if (_nativeCloseComplete) {
        _phase = NativeTexturePhase.closed;
        _signal();
      } else {
        _retirementUnconfirmed(
          _retirementDiagnostic ??
              const NativeCallException(
                'retirePending',
                'Native texture retirement remains unconfirmed.',
              ),
        );
      }
      if (_releases.isNotEmpty) {
        try {
          await Future.wait(_releases.toList()).timeout(operationTimeout);
        } catch (_) {}
      }
      done.complete();
    }());
    return _closeFuture!;
  }

  @override
  void dispose() {
    unawaited(close());
    _notifierDisposed = true;
    super.dispose();
  }
}

/// External texture stays painted underneath an opaque cover while a new frame
/// is pending. Offstage/Opacity(0) would stop Linux populate and its close path.
/// The supplied fallback belongs to the host's single CPU/input viewport owner.
class NativeTextureView extends StatefulWidget {
  const NativeTextureView({
    super.key,
    required this.controller,
    required this.viewport,
    required this.cpuFallback,
    this.page = 0,
    this.invalidationGeneration = 0,
    this.coverColor = const Color(0xff55575a),
  }) : documentViewport = null,
       deviceScale = null,
       backingHeight = null,
       hasCurrentCpuCover = false,
       freezeScrollFrame = false,
       scrollTranslation = null,
       zoomedViewports = null;

  const NativeTextureView.document({
    super.key,
    required this.controller,
    required this.documentViewport,
    required this.cpuFallback,
    this.invalidationGeneration = 0,
    this.coverColor = const Color(0xffdddddd),
    this.deviceScale,
    this.backingHeight,
    this.hasCurrentCpuCover = false,
    this.scrollTranslation,
    this.freezeScrollFrame = false,
    this.zoomedViewports,
  }) : viewport = null,
       page = 0;

  final double? deviceScale;
  final NativeTextureController controller;
  final NativePageViewport? viewport;
  final NativeDocumentViewport? documentViewport;
  final WidgetBuilder cpuFallback;

  /// The fallback can paint the complete current document viewport over an
  /// older Android texture while the producer finishes the next frame.
  final bool hasCurrentCpuCover;

  /// While Android pans a fixed native scene, Flutter moves that texture
  /// over cached document pages. During a rebase, freeze the sampled image
  /// or use a complete page cover until the destination stamp is ready.
  final Offset? scrollTranslation;
  final bool freezeScrollFrame;

  /// Source and displayed viewports while compositing a change in page scale.
  final ({NativeDocumentViewport source, NativeDocumentViewport target})?
  zoomedViewports;

  /// Logical height of the Android surface behind the visible viewport.
  final double? backingHeight;
  final int page, invalidationGeneration;
  final Color coverColor;
  @override
  State<NativeTextureView> createState() => _NativeTextureViewState();
}

class _NativeTextureViewState extends State<NativeTextureView> {
  @override
  void initState() {
    super.initState();
    widget.controller._attachView();
    widget.controller.addListener(_changed);
  }

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    _configure();
  }

  void _configure() {
    final layout = widget.documentViewport;
    if (layout != null) {
      widget.controller.configureDocument(
        layout,
        clearColor: widget.coverColor.toARGB32(),
        invalidationGeneration: widget.invalidationGeneration,
        deviceScale: widget.deviceScale,
        backingHeight: widget.backingHeight,
      );
    } else if (widget.viewport != null) {
      widget.controller.configure(
        widget.viewport!,
        deviceScale: MediaQuery.devicePixelRatioOf(context),
        page: widget.page,
        clearColor: widget.coverColor.toARGB32(),
        invalidationGeneration: widget.invalidationGeneration,
      );
    } else if (widget.controller.platform != NativeTexturePlatform.android) {
      widget.controller.suspendViewport();
    }
  }

  void _changed() {
    if (mounted) setState(() {});
  }

  @override
  void didUpdateWidget(NativeTextureView oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (!identical(oldWidget.controller, widget.controller)) {
      oldWidget.controller.removeListener(_changed);
      oldWidget.controller._detachView();
      unawaited(oldWidget.controller.close());
      widget.controller._attachView();
      widget.controller.addListener(_changed);
    }
    _configure();
  }

  @override
  Widget build(BuildContext context) {
    final controller = widget.controller;
    final visible = controller.canDisplay;
    final retained = controller.retainsPreviousFrame;
    final frozen = widget.freezeScrollFrame && controller.canFreezeAndroidFrame;
    Widget texture(int id) => IgnorePointer(
      child: controller.platform == NativeTexturePlatform.iosMetalView
          ? UiKitView(
              key: ValueKey(id),
              viewType: 'rhwp_native/metal_view',
              creationParams: {'handle': id},
              creationParamsCodec: const StandardMessageCodec(),
              hitTestBehavior: PlatformViewHitTestBehavior.transparent,
            )
          : controller.platform == NativeTexturePlatform.macosMetalView
          ? AppKitView(
              key: ValueKey(id),
              viewType: 'rhwp_native/metal_view',
              creationParams: {'handle': id},
              creationParamsCodec: const StandardMessageCodec(),
              hitTestBehavior: PlatformViewHitTestBehavior.transparent,
            )
          : Texture(
              textureId: id,
              freeze: frozen,
              filterQuality: FilterQuality.low,
            ),
    );
    final translation = widget.scrollTranslation;
    final zoom = widget.zoomedViewports;
    Widget output(int id) {
      if (translation == null || !(visible || frozen)) return texture(id);
      if (zoom != null) {
        final source = zoom.source, target = zoom.target;
        final scale = target.scale / source.scale;
        // Each captured page scales about its own new origin. Clipping its
        // original pixels leaves fixed-width gutters and newly exposed paper
        // to the page preview underneath without scaling the spacing.
        Widget projectPage(int page) {
          final offset = target.translationFrom(source, page);
          return ClipRect(
            key: ValueKey(page),
            clipper: _ProjectedPageClip(target.visiblePages[page]!.pageBounds),
            child: Transform(
              transform: Matrix4.translationValues(offset.dx, offset.dy, 0)
                ..scaleByDouble(scale, scale, 1, 1),
              child: texture(id),
            ),
          );
        }

        return Stack(
          fit: StackFit.expand,
          children: [
            for (final page in source.visiblePages.keys)
              if (target.visiblePages.containsKey(page)) projectPage(page),
          ],
        );
      }
      if (translation == Offset.zero) return texture(id);
      return Transform.translate(
        key: const ValueKey('rhwp-android-scroll-frame'),
        offset: translation,
        child: texture(id),
      );
    }

    return ClipRect(
      child: Stack(
        fit: StackFit.expand,
        children: [
          if ((visible || frozen) &&
              translation != null &&
              (zoom != null || translation != Offset.zero))
            Positioned.fill(child: widget.cpuFallback(context)),
          if (controller.shouldPaintTexture && controller.useTileGroups)
            for (
              var index = 0;
              index < controller.tileTextureIds.length;
              ++index
            )
              if (index < controller.physicalTiles.length)
                Positioned(
                  key: ValueKey(
                    'rhwp-native-tile-${controller.tileTextureIds[index]}',
                  ),
                  left:
                      controller.physicalTiles[index].left /
                      controller.outputDeviceScale,
                  top:
                      controller.physicalTiles[index].top /
                      controller.outputDeviceScale,
                  width:
                      controller.physicalTiles[index].width /
                      controller.outputDeviceScale,
                  height:
                      controller.physicalTiles[index].height /
                      controller.outputDeviceScale,
                  child: output(controller.tileTextureIds[index]),
                ),
          if (controller.shouldPaintTexture && !controller.useTileGroups)
            if (widget.backingHeight case final height?)
              Positioned(
                left: 0,
                right: 0,
                top: 0,
                height: height,
                child: output(controller.textureId!),
              )
            else
              output(controller.textureId!),
          if (!visible &&
              !frozen &&
              (translation != null ||
                  !retained ||
                  controller.needsCpuPreview && widget.hasCurrentCpuCover))
            Positioned.fill(
              key: const ValueKey('rhwp-native-texture-cover'),
              child: ColoredBox(
                color: widget.coverColor.withAlpha(255),
                child: controller.phase == NativeTexturePhase.failed
                    ? Center(child: Text('문서 표시 실패: ${controller.diagnostic}'))
                    : widget.cpuFallback(context),
              ),
            ),
        ],
      ),
    );
  }

  @override
  void dispose() {
    widget.controller.removeListener(_changed);
    widget.controller._detachView();
    unawaited(widget.controller.close());
    super.dispose();
  }
}

class _ProjectedPageClip extends CustomClipper<Rect> {
  const _ProjectedPageClip(this.bounds);
  final Rect bounds;

  @override
  Rect getClip(Size size) => bounds.intersect(Offset.zero & size);

  @override
  bool shouldReclip(_ProjectedPageClip oldClipper) =>
      oldClipper.bounds != bounds;
}
