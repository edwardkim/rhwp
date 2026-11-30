import 'package:flutter/foundation.dart';
import 'package:flutter/services.dart';

/// One Android external texture that presents Native raster tiles.
///
/// Tile pixels stay in Native storage. Page, tile and clip rectangles passed to
/// [present] are measured in physical viewport pixels. Call [disposeSurface]
/// and await its completion when the owning document view detaches.
class NativeRasterSurface extends ChangeNotifier {
  NativeRasterSurface._(
    this.textureId,
    this._width,
    this._height,
    this._generation,
    this._available,
  );

  static const _channel = MethodChannel('rhwp/native_raster');
  static final _surfaces = <int, NativeRasterSurface>{};
  static final _earlyChanges = <int, Map<Object?, Object?>>{};
  static bool _listening = false;
  static int _creating = 0;

  final int textureId;
  int _width, _height, _generation;
  bool _available, _disposed = false;
  String? _error;
  int _frame = 0;
  Future<void>? _closing;

  int get width => _width;
  int get height => _height;
  int get generation => _generation;
  bool get available => _available && !_disposed && _error == null;
  bool get isDisposed => _disposed;
  String? get error => _error;

  static Future<NativeRasterSurface> create(int width, int height) async {
    _checkSize(width, height);
    if (!_listening) {
      _channel.setMethodCallHandler(_handlePlatformCall);
      _listening = true;
    }
    ++_creating;
    try {
      final reply = await _channel.invokeMethod<Object?>('create', {
        'width': width,
        'height': height,
      });
      if (reply is! Map ||
          reply['textureId'] is! int ||
          (reply['textureId']! as int) < 0 ||
          reply['generation'] is! int ||
          (reply['generation']! as int) < 0 ||
          reply['available'] is! bool) {
        final id = reply is Map ? reply['textureId'] : null;
        if (id is int && id >= 0 && !_surfaces.containsKey(id)) {
          await _channel
              .invokeMethod<void>('destroy', {'textureId': id})
              .catchError((Object _) {});
        }
        throw const FormatException('Invalid Native raster surface reply.');
      }
      final id = reply['textureId']! as int;
      if (_surfaces.containsKey(id)) {
        throw const FormatException('Native raster texture is already owned.');
      }
      final surface = NativeRasterSurface._(
        id,
        width,
        height,
        reply['generation']! as int,
        reply['available']! as bool,
      );
      _surfaces[id] = surface;
      final early = _earlyChanges.remove(id);
      if (early != null) surface._surfaceChanged(early);
      return surface;
    } finally {
      if (--_creating == 0) _earlyChanges.clear();
    }
  }

  static void _checkSize(int width, int height) {
    if (width <= 0 ||
        height <= 0 ||
        width > 8192 ||
        height > 8192 ||
        width * height > 8 * 1024 * 1024) {
      throw ArgumentError('Native raster surface exceeds its viewport bounds.');
    }
  }

  static Future<void> _handlePlatformCall(MethodCall call) async {
    if (call.method != 'surfaceChanged' || call.arguments is! Map) return;
    final event = call.arguments as Map<Object?, Object?>;
    final id = event['textureId'];
    if (id is! int ||
        id < 0 ||
        event['generation'] is! int ||
        (event['generation']! as int) < 0 ||
        event['available'] is! bool) {
      return;
    }
    final surface = _surfaces[id];
    if (surface != null) {
      surface._surfaceChanged(event);
    } else if (_creating > 0 &&
        (_earlyChanges.containsKey(id) || _earlyChanges.length < 64)) {
      final previous = _earlyChanges[id]?['generation'] as int?;
      if (previous == null || (event['generation']! as int) >= previous) {
        _earlyChanges[id] = Map.of(event);
      }
    }
  }

  void _surfaceChanged(Map<Object?, Object?> event) {
    if (_disposed) return;
    final next = event['generation']! as int;
    if (next < _generation) return;
    final available = event['available']! as bool;
    final error = event['error'] is String ? event['error']! as String : null;
    if (next == _generation && available == _available && error == null) return;
    _generation = next;
    _available = available;
    _error ??= error;
    notifyListeners();
  }

  /// Completes true only for the latest posted scene on the same live surface.
  ///
  /// A false result includes a resize, a superseded scene or a lifecycle change.
  /// Availability notifications allow the caller to queue its latest scene again.
  Future<bool> present({
    required int width,
    required int height,
    required int background,
    required List<Map<String, Object?>> pages,
    required List<Map<String, Object?>> tiles,
  }) async {
    _checkSize(width, height);
    if (!available) return false;
    final frame = ++_frame;
    final source = _generation;
    final Object? reply;
    try {
      reply = await _channel.invokeMethod<Object?>('present', {
        'textureId': textureId,
        'generation': source,
        'frameId': frame,
        'width': width,
        'height': height,
        'background': background,
        'pages': [for (final page in pages) Map<String, Object?>.of(page)],
        'tiles': [for (final tile in tiles) Map<String, Object?>.of(tile)],
      });
    } catch (_) {
      if (_disposed) return false;
      rethrow;
    }
    if (_disposed) return false;
    if (reply is! Map ||
        reply['textureId'] != textureId ||
        reply['frameId'] != frame ||
        reply['generation'] is! int ||
        (reply['generation']! as int) < source ||
        reply['posted'] is! bool) {
      return false;
    }
    final next = reply['generation']! as int;
    var changed = false;
    if (next > _generation) {
      _generation = next;
      _available = false;
      changed = true;
    }
    if (frame == _frame &&
        next == _generation &&
        (_width != width || _height != height)) {
      _width = width;
      _height = height;
      changed = true;
    }
    if (changed) notifyListeners();
    return frame == _frame &&
        source == _generation &&
        next == source &&
        available &&
        reply['posted'] == true;
  }

  /// Removes routing before closing the platform resource and ignores late ACKs.
  Future<void> disposeSurface() {
    final closing = _closing;
    if (closing != null) return closing;
    _disposed = true;
    _available = false;
    _surfaces.remove(textureId);
    super.dispose();
    return _closing = _channel.invokeMethod<void>('destroy', {
      'textureId': textureId,
    });
  }
}
