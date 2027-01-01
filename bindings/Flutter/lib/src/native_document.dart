import 'dart:async';
import 'dart:collection';
import 'dart:convert';
import 'dart:math' as math;
import 'dart:typed_data';

import 'native_ffi.dart';

class NativeDocumentInfo {
  const NativeDocumentInfo(
    this.documentId,
    this.revision,
    this.fontGeneration,
    this.pageCount, {
    this.details = const {},
  });
  factory NativeDocumentInfo.fromJson(Map<String, Object?> json) =>
      NativeDocumentInfo(
        json['documentId']! as int,
        json['revision']! as int,
        json['fontGeneration']! as int,
        json['pageCount']! as int,
        details: Map.unmodifiable(json),
      );
  final int documentId;
  final int revision;
  final int fontGeneration;
  final int pageCount;
  final Map<String, Object?> details;
  bool get isDirty => details['isDirty'] == true;
  bool get editing => details['editing'] == true;
  int? get compositionId => details['compositionId'] as int?;
  Map<String, Object?>? get selection => details['selection'] == null
      ? null
      : Map<String, Object?>.from(details['selection']! as Map);
  Map<String, Object?> get target => {
    'documentId': documentId,
    'revision': revision,
  };
}

class NativePageSize {
  const NativePageSize(this.width, this.height);
  final double width;
  final double height;
}

class NativeFrameStamp {
  const NativeFrameStamp(
    this.documentEpoch,
    this.documentId,
    this.revision,
    this.fontGeneration,
    this.viewGeneration,
  );
  final int documentEpoch;
  final int documentId;
  final int revision;
  final int fontGeneration;
  final int viewGeneration;
}

class NativeRasterFrame {
  const NativeRasterFrame({
    required this.pixels,
    required this.width,
    required this.height,
    required this.stride,
    required this.originX,
    required this.originY,
    required this.scale,
    required this.stamp,
    this.nativeTileId,
    this.releaseNativeTile,
  });

  /// An immutable native Android tile, with no Dart pixel allocation.
  final int? nativeTileId;
  final void Function()? releaseNativeTile;

  /// Owned Dart bytes. The legacy native buffer has already been released.
  final Uint8List pixels;
  final int width;
  final int height;
  final int stride;
  final int originX;
  final int originY;
  final double scale;
  final NativeFrameStamp stamp;
}

/// One immutable serialization/checkpoint; Native still owns its save token.
/// Dispose/cancel or acknowledge it exactly once after publication.
class NativePreparedSave {
  NativePreparedSave._(
    this._owner,
    this.documentId,
    this.revision,
    this.token,
    Uint8List bytes,
    Map<String, Object?> report,
  ) : bytes = bytes.asUnmodifiableView(),
      _report = jsonEncode(report);
  final NativeDocument _owner;
  final int documentId;
  final int revision;
  final int token;
  final Uint8List bytes;
  final String _report;
  bool _finished = false;
  bool _acknowledging = false;
  Future<void>? _cancelFuture;
  Map<String, Object?> get report =>
      Map<String, Object?>.from(jsonDecode(_report) as Map);
  bool get requiresLossAcceptance => (report['count']! as int) > 0;
}

/// Copied content. [payload] holds the plain text and HTML for other apps.
typedef NativeClipboardFragment = ({
  Uint8List bytes,
  Map<String, Object?> payload,
});

typedef NativeOriginalPicture = ({
  Uint8List bytes,
  String extension,
  String mimeType,
});

class _Operation {
  _Operation(
    this.build, {
    this.data,
    this.prepareSave = false,
    this.render = false,
    this.nativeRaster = false,
    this.interruptibleRaster = false,
    this.pollAfterSubmit = false,
    this.viewGeneration = 0,
    this.inputBytes = 0,
    this.refreshAfter = false,
    this.beforeSubmit,
    this.releaseSnapshot,
    this.pdf,
    this.originalPicture,
    this.fragment,
  });
  final Map<String, Object?>? Function() build;
  final Uint8List? data;
  final bool prepareSave;
  NativeDocumentInfo? preparedInfo;
  final bool render;
  final bool nativeRaster;
  final bool interruptibleRaster;
  final bool pollAfterSubmit;
  final int viewGeneration;
  final int inputBytes;
  final bool refreshAfter;
  final Future<void> Function(Map<String, Object?>)? beforeSubmit;
  final Future<void> Function(int)? releaseSnapshot;
  final (NativeDocumentInfo, int, int, int)? pdf;
  final NativeDocumentInfo? originalPicture;
  final NativeDocumentInfo? fragment;
  Map<String, Object?>? presentationStamp;
  bool refreshing = false;
  Map<String, Object?>? result;
  int get retainedBytes => (data?.length ?? 0) + inputBytes;
  final done = Completer<Object?>();
  int? requestId;
  bool cancelRequested = false;
  bool discardRaster = false;
  bool rasterCompleted = false;
  bool creditReleased = false;
  NativeFrameStamp? stamp;
  double scale = 1;
}

/// One document worker and one current viewport. Native Core is constructed and
/// run by Rust NativeRuntime; neither UI isolate nor dispatcher parses HWP.
class NativeDocument {
  NativeDocument._(this.transport, this.worker);
  static Future<NativeDocument> connect(NativeWorkerTransport transport) async {
    try {
      if (transport.capabilities['worker'] != true) {
        throw const NativeCallException(
          'unsupportedWorker',
          'Native library has no worker ABI.',
        );
      }
      return NativeDocument._(transport, await transport.createWorker());
    } catch (_) {
      await transport.close();
      rethrow;
    }
  }

  final NativeWorkerTransport transport;
  final int worker;
  final _queue = Queue<_Operation>();
  final _changes = StreamController<NativeDocumentInfo>.broadcast();
  final _rasterInvalidations = StreamController<int>.broadcast(sync: true);
  int _rasterInvalidationGeneration = 0;
  Timer? _timer;
  bool _waitingForWorker = false;
  late final bool _workerWait =
      transport is NativeOwnerTransport &&
      transport.capabilities['workerWait'] == true;
  _Operation? _pending;
  bool _pumping = false;
  bool _polling = false;
  bool _disposed = false;
  int _queuedBytes = 0;
  int _documentEpoch = 0;
  int _viewGeneration = 0;
  int _editorGeneration = 0;
  int _presentationGeneration = 0;
  NativeDocumentInfo? _info;
  Future<void>? _closeFuture;
  bool _preparingSave = false;
  NativePreparedSave? _preparedSave;
  Future<void>? _saveCleanup;
  (int, int)? _saveCleanupKey;
  int? _saveProtocolFailureDocument;

  NativeDocumentInfo? get info => _info;
  bool get isDisposed => _disposed;
  bool get isIdle => _pending == null && _queue.isEmpty;
  int get viewGeneration => _viewGeneration;
  int get editorGeneration => _editorGeneration;
  int get presentationGeneration => _presentationGeneration;
  int beginPresentation() {
    if (_disposed) throw const NativeDisposedException();
    return ++_presentationGeneration;
  }

  int beginEditor() {
    if (_disposed) throw const NativeDisposedException();
    return ++_editorGeneration;
  }

  void endEditor(int generation) {
    if (generation == _editorGeneration) _editorGeneration++;
  }

  Stream<NativeDocumentInfo> get changes => _changes.stream;
  Stream<int> get rasterInvalidations => _rasterInvalidations.stream;
  int get rasterInvalidationGeneration => _rasterInvalidationGeneration;

  int beginView() {
    if (_disposed) throw const NativeDisposedException();
    ++_viewGeneration;
    _cancelRender();
    return _viewGeneration;
  }

  bool isCurrent(NativeFrameStamp stamp) {
    final info = _info;
    return !_disposed &&
        info != null &&
        stamp.documentEpoch == _documentEpoch &&
        stamp.documentId == info.documentId &&
        stamp.revision == info.revision &&
        stamp.fontGeneration == info.fontGeneration &&
        stamp.viewGeneration == _viewGeneration;
  }

  Future<Object?> _enqueue(_Operation operation) {
    final bytes = operation.retainedBytes;
    _checkAdmission(bytes);
    _queuedBytes += bytes;
    _queue.add(operation);
    unawaited(_pump());
    return operation.done.future;
  }

  Future<Object?> _enqueueRasterIntent(
    _Operation operation, {
    required bool invalidate,
  }) {
    final future = _enqueue(operation);
    // Notify after FIFO acceptance: listeners may immediately queue capture,
    // which must remain behind this mutation and its fresh-info barrier.
    if (invalidate) _rasterInvalidations.add(++_rasterInvalidationGeneration);
    return future;
  }

  void _checkAdmission(int bytes) {
    if (_disposed) throw const NativeDisposedException();
    if (_queue.length + (_pending == null ? 0 : 1) >= 64 ||
        _queuedBytes + bytes > 32 * 1024 * 1024) {
      throw const NativeCallException('queueLimit', 'Reference FIFO is full.');
    }
  }

  Future<NativeDocumentInfo> newDocument({NativeDocumentInfo? replacing}) {
    _checkReplacement(replacing);
    _checkAdmission(0);
    beginView();
    return _enqueueRasterIntent(
      _Operation(() {
        _checkReplacement(replacing);
        return {'op': 'new', 'replace': replacing?.target ?? _info?.target};
      }),
      invalidate: true,
    ).then((value) => value! as NativeDocumentInfo);
  }

  Future<NativeDocumentInfo> openBytes(
    Uint8List bytes, {
    NativeDocumentInfo? replacing,
  }) => _openBytes(bytes, recovery: false, replacing: replacing);

  /// Explicit recovery selection opens dirty; it never adopts the source save.
  Future<NativeDocumentInfo> openRecoveryBytes(
    Uint8List bytes, {
    NativeDocumentInfo? replacing,
  }) => _openBytes(bytes, recovery: true, replacing: replacing);

  void _checkReplacement(NativeDocumentInfo? replacing) {
    if (replacing == null) return;
    final current = _info;
    if (current == null ||
        current.documentId != replacing.documentId ||
        current.revision != replacing.revision ||
        current.fontGeneration != replacing.fontGeneration) {
      throw const NativeCallException(
        'staleDocument',
        'Document changed while replacement was awaiting confirmation or I/O.',
      );
    }
  }

  Future<NativeDocumentInfo> _openBytes(
    Uint8List bytes, {
    required bool recovery,
    NativeDocumentInfo? replacing,
  }) {
    _checkReplacement(replacing);
    if (bytes.length > maxReferenceBytes) {
      throw const NativeCallException(
        'documentLimit',
        'Reference documents are limited to 16 MiB.',
      );
    }
    _checkAdmission(bytes.length);
    beginView();
    final owned = Uint8List.fromList(bytes);
    return _enqueueRasterIntent(
      _Operation(() {
        _checkReplacement(replacing);
        return {
          'op': recovery ? 'workerOpenRecovery' : 'workerOpen',
          'replace': replacing?.target ?? _info?.target,
        };
      }, data: owned),
      invalidate: true,
    ).then((value) => value! as NativeDocumentInfo);
  }

  Future<NativeDocumentInfo> refreshInfo() =>
      _enqueue(_Operation(() => const {'op': 'info'}))
          .then((value) => value! as NativeDocumentInfo);

  /// Inserts a private, bounded copy of a PNG/JPEG at the captured caret.
  Future<void> insertPicture(Uint8List bytes, NativeDocumentInfo expected) {
    final caps = transport.capabilities;
    final max = caps['maxPictureBytes'];
    if (caps['insertPicture'] != true ||
        max is! int ||
        bytes.isEmpty ||
        bytes.length > math.min(max, maxReferenceBytes)) {
      throw const NativeCallException(
        'pictureLimit',
        '지원하는 PNG/JPEG 용량을 확인해 주세요.',
      );
    }
    return _insertBytes(
      'workerInsertPicture',
      bytes,
      expected,
      '그림을 넣을 위치가 바뀌었습니다.',
    ).then((_) {});
  }

  /// Copies text, one table or one picture with the styles and images it uses,
  /// for [pasteFragment]. [source] is `{'kind': 'text', 'selection': …}`,
  /// `{'kind': 'table', 'position': …}` or `{'kind': 'picture', 'address': …}`.
  Future<NativeClipboardFragment> copyFragment(
    Map<String, Object?> source,
    NativeDocumentInfo expected,
  ) {
    if (transport.capabilities['richClipboardFragments'] != true) {
      throw const NativeCallException('unsupported', '문서 조각을 복사할 수 없습니다.');
    }
    _checkReplacement(expected);
    final encoded = jsonEncode(source);
    _checkAdmission(encoded.length);
    return _enqueue(
      _Operation(
        () {
          _checkReplacement(expected);
          return {
            'op': 'copyFragment',
            'target': expected.target,
            'source': jsonDecode(encoded),
          };
        },
        inputBytes: encoded.length,
        fragment: expected,
      ),
    ).then((value) => value! as NativeClipboardFragment);
  }

  /// Pastes bytes from [copyFragment] over the captured selection, as one undo.
  Future<Map<String, Object?>> pasteFragment(
    Uint8List bytes,
    NativeDocumentInfo expected,
  ) => _pasteBytes(
    'workerPasteFragment',
    'maxClipboardFragmentBytes',
    bytes,
    expected,
  );

  /// Pastes UTF-8 HTML with its tables and embedded (`data:`) pictures.
  Future<Map<String, Object?>> pasteHtmlObjects(
    Uint8List html,
    NativeDocumentInfo expected,
  ) => _pasteBytes('workerPasteHtml', 'maxHtmlObjectBytes', html, expected);

  Future<Map<String, Object?>> _pasteBytes(
    String operation,
    String limit,
    Uint8List bytes,
    NativeDocumentInfo expected,
  ) {
    final max = transport.capabilities[limit];
    if (max is! int ||
        bytes.isEmpty ||
        bytes.length > math.min(max, maxReferenceBytes)) {
      throw const NativeCallException('pasteLimit', '붙여넣을 내용의 크기를 확인해 주세요.');
    }
    return _insertBytes(operation, bytes, expected, '붙여넣을 위치가 바뀌었습니다.');
  }

  /// Sends a private copy of [bytes] to the selection captured in [expected].
  Future<Map<String, Object?>> _insertBytes(
    String operation,
    Uint8List bytes,
    NativeDocumentInfo expected,
    String moved,
  ) {
    final selection = jsonEncode(expected.selection);
    void checkCaret() {
      _checkReplacement(expected);
      final current = _requireInfo();
      if (current.compositionId != null ||
          jsonEncode(current.selection) != selection) {
        throw NativeCallException('staleSelection', moved);
      }
    }

    checkCaret();
    _checkAdmission(bytes.length);
    return _enqueueRasterIntent(
      _Operation(
        () {
          checkCaret();
          return {'op': operation, 'target': expected.target};
        },
        data: Uint8List.fromList(bytes),
        refreshAfter: true,
      ),
      invalidate: true,
    ).then((result) => Map<String, Object?>.from(result! as Map));
  }

  /// Serialize the current FIFO revision once; the bytes and report stay paired
  /// while the host obtains loss/overwrite approval and publishes the file.
  Future<NativePreparedSave> prepareSave(
    String format, {
    bool requireSettled = false,
    NativeDocumentInfo? checkpoint,
  }) {
    _checkReplacement(checkpoint);
    if (format != 'hwp' && format != 'hwpx') {
      throw ArgumentError.value(format, 'format', 'Expected hwp or hwpx.');
    }
    if (_saveCleanupKey != null && _saveCleanupKey!.$1 != _info?.documentId) {
      _saveCleanup = null;
      _saveCleanupKey = null;
    }
    if (_preparedSave != null &&
        _preparedSave!.documentId != _info?.documentId) {
      _preparedSave!._finished = true;
      _preparedSave = null;
    }
    if (_saveProtocolFailureDocument != _info?.documentId) {
      _saveProtocolFailureDocument = null;
    }
    if (_preparingSave ||
        _preparedSave != null ||
        _saveCleanup != null ||
        _saveProtocolFailureDocument != null) {
      throw StateError('Finish the pending save before preparing another.');
    }
    _checkAdmission(0);
    final documentId = _requireInfo().documentId;
    late _Operation operation;
    operation = _Operation(() {
      _checkReplacement(checkpoint);
      final info = _requireInfo();
      if (info.documentId != documentId) {
        throw const NativeCallException(
          'staleDocument',
          'Save source changed.',
        );
      }
      if (requireSettled && info.compositionId != null) {
        throw const NativeCallException(
          'compositionActive',
          'Wait for the pending input composition before saving.',
        );
      }
      operation.preparedInfo = info;
      return {'op': 'prepareSave', 'target': info.target, 'format': format};
    }, prepareSave: true);
    _preparingSave = true;
    return _enqueue(operation)
        .then((value) => value! as NativePreparedSave)
        .whenComplete(() => _preparingSave = false);
  }

  Future<NativeDocumentInfo> acknowledgeSave(
    NativePreparedSave prepared,
  ) async {
    _checkPrepared(prepared);
    if (prepared._acknowledging || prepared._cancelFuture != null) {
      throw StateError(
        'Save acknowledgement or cancellation is already pending.',
      );
    }
    prepared._acknowledging = true;
    try {
      final result = await _enqueue(
        _Operation(
          () => {
            'op': 'acknowledgeSave',
            'documentId': prepared.documentId,
            'token': prepared.token,
          },
          refreshAfter: true,
        ),
      ) as Map<String, Object?>;
      final status = result['status'];
      if (result['kind'] != 'saveStatus' ||
          result['documentId'] != prepared.documentId ||
          status is! Map ||
          status['savedRevision'] != prepared.revision ||
          status['revision'] is! int ||
          (status['revision']! as int) < prepared.revision ||
          result['isDirty'] is! bool ||
          status['dirty'] != result['isDirty'] ||
          result['isDirty'] != (status['revision'] != prepared.revision)) {
        throw const NativeCallException(
          'saveStatus',
          'Invalid saved checkpoint.',
        );
      }
      final info = _requireInfo();
      if (info.documentId != prepared.documentId) {
        throw const NativeCallException(
          'staleDocument',
          'Saved document was replaced.',
        );
      }
      prepared._finished = true;
      _preparedSave = null;
      return info;
    } finally {
      prepared._acknowledging = false;
    }
  }

  /// Cleanup gets a reserved zero-byte FIFO slot, including when user input has
  /// filled the normal admission queue. Closing the worker owns late tokens.
  Future<void> cancelSave(NativePreparedSave prepared) {
    if (!identical(prepared._owner, this)) throw ArgumentError('Foreign save.');
    if (prepared._finished) return Future<void>.value();
    if (prepared._acknowledging) {
      throw StateError('Acknowledgement is already pending.');
    }
    return prepared._cancelFuture ??= _cancelPrepared(prepared);
  }

  Future<void> _cancelPrepared(NativePreparedSave prepared) async {
    try {
      if (!_disposed) {
        await _reservedSaveCleanup(prepared.documentId, prepared.token);
      }
      prepared._finished = true;
      if (identical(_preparedSave, prepared)) _preparedSave = null;
    } catch (_) {
      if (_disposed || _info?.documentId != prepared.documentId) {
        prepared._finished = true;
        if (identical(_preparedSave, prepared)) _preparedSave = null;
      }
      rethrow;
    }
  }

  void _checkPrepared(NativePreparedSave prepared) {
    if (!identical(prepared._owner, this) ||
        prepared._finished ||
        !identical(prepared, _preparedSave)) {
      throw StateError('Save token is foreign or already finished.');
    }
    if (_disposed) throw const NativeDisposedException();
  }

  Future<void> _reservedSaveCleanup(int documentId, int token) {
    if (_disposed) return Future<void>.value();
    final existing = _saveCleanup;
    if (existing != null) {
      if (_saveCleanupKey == (documentId, token)) return existing;
      throw StateError('A prior save token has not been retired.');
    }
    final done = Completer<void>();
    _saveCleanup = done.future;
    _saveCleanupKey = (documentId, token);
    final operation = _Operation(
      () => {'op': 'cancelSave', 'documentId': documentId, 'token': token},
    );
    _queue.addFirst(operation);
    operation.done.future.then<void>(
      (value) {
        try {
          final result = value as Map<String, Object?>;
          if (result['kind'] != 'saveStatus' ||
              result['documentId'] != documentId) {
            throw const NativeCallException(
              'saveCleanup',
              'Invalid save token cleanup.',
            );
          }
          if (identical(_saveCleanup, done.future)) {
            _saveCleanup = null;
            _saveCleanupKey = null;
            if (_saveProtocolFailureDocument == documentId) {
              _saveProtocolFailureDocument = null;
            }
          }
          done.complete();
        } catch (error, stack) {
          done.completeError(error, stack);
        }
      },
      onError: (Object error, StackTrace stack) {
        // Keep the failed Future/key: a malformed prepare cannot silently reopen
        // admission while its Native token's retirement remains uncertain.
        done.completeError(error, stack);
      },
    );
    unawaited(_pump());
    return done.future;
  }

  /// Bounded editor/accessibility requests retain their accepted document ID.
  /// Mutations keep the FIFO slot through a fresh info response, so following
  /// commands see the authoritative revision and dirty/composition state.
  Future<Map<String, Object?>> request(
    String operation, [
    Map<String, Object?> fields = const {},
    NativeDocumentInfo? expected,
  ]) => _request(operation, fields, expected);

  /// Runs a dialog command only at the captured, settled editor selection.
  Future<Map<String, Object?>> executeCommandAtSelection(
    Map<String, Object?> command,
    NativeDocumentInfo expected,
  ) {
    final selection = expected.selection;
    if (selection == null || expected.compositionId != null) {
      throw const NativeCallException(
        'staleSelection',
        'A settled editor selection is required.',
      );
    }
    final captured = jsonEncode(selection);
    return _request(
      'executeCommand',
      {'command': command},
      expected,
      stillCurrent: () =>
          _info?.compositionId == null &&
          jsonEncode(_info?.selection) == captured,
    );
  }

  /// Check the displayed selection and gesture at FIFO dispatch, including
  /// selection-only changes which retain the document revision.
  Future<Map<String, Object?>> setSelectionIfCurrent(
    Map<String, Object?> selection,
    NativeDocumentInfo expected, {
    required bool Function() stillCurrent,
  }) => _request(
    'setSelection',
    {'selection': selection},
    expected,
    stillCurrent: stillCurrent,
  );

  Future<Map<String, Object?>> _request(
    String operation,
    Map<String, Object?> fields,
    NativeDocumentInfo? expected, {
    bool Function()? stillCurrent,
  }) {
    const reads = {
      'imeContext',
      'imeEditContext',
      'copySelection',
      'accessibility',
      'caretRect',
      'hitTest',
      'selectionRects',
      'searchText',
      'selectionFormatting',
      'paragraphStyles',
      'pageSetup',
      'systemFontFamilies',
      'tableObject',
      'tableCellSelection',
      'tableCellAppearance',
      'pictureObject',
      'pictureObjectAt',
      'editableObjectAt',
      'documentQuery',
      'textShape',
    };
    const mutations = {
      'beginEdit',
      'setSelection',
      'executeCommand',
      'applyImeEdit',
      'cutSelection',
      'removeFragment',
      'pasteText',
      'pasteHtml',
      'replace',
      'replaceRange',
      'replaceAllMatches',
      'undo',
      'redo',
      'cancelComposition',
      'commitComposition',
    };
    if (!reads.contains(operation) && !mutations.contains(operation)) {
      throw ArgumentError('Unsupported reference editor operation: $operation');
    }
    if (fields.containsKey('op') || fields.containsKey('target')) {
      throw ArgumentError(
        'Operation and target are owned by the document FIFO.',
      );
    }
    _checkReplacement(expected);
    final acceptedDocument = _requireInfo().documentId;
    final encoded = jsonEncode(fields);
    final bytes = utf8.encode(encoded).length;
    if (bytes > 256 * 1024) {
      throw const NativeCallException(
        'requestLimit',
        'Editor request exceeds 256 KiB.',
      );
    }
    final interactive = operation != 'accessibility';
    if (interactive) _preemptInterruptibleRasters();
    _checkAdmission(bytes);
    final owned = Map<String, Object?>.from(jsonDecode(encoded) as Map);
    final mutation = mutations.contains(operation);
    final raster =
        mutation &&
        operation != 'beginEdit' &&
        operation != 'setSelection' &&
        (operation != 'executeCommand' ||
            !const {
              'moveLeft',
              'moveRight',
              'moveUp',
              'moveDown',
              'home',
              'end',
              'moveWordLeft',
              'moveWordRight',
              'moveDocumentStart',
              'moveDocumentEnd',
              'navigateTableCell',
              'selectAll',
              'selectTextUnit',
            }.contains(
              (owned['command'] is Map
                  ? (owned['command']! as Map)['command']
                  : null),
            ));
    if (raster) _cancelRender();
    return _enqueueRasterIntent(
      _Operation(
        () {
          if (stillCurrent != null && !stillCurrent()) {
            throw const NativeCallException(
              'staleSelection',
              'Selection changed.',
            );
          }
          _checkReplacement(expected);
          final info = _requireInfo();
          if (info.documentId != acceptedDocument) {
            throw const NativeCallException(
              'staleDocument',
              'Document changed before editor input executed.',
            );
          }
          return {'op': operation, ...owned, 'target': info.target};
        },
        pollAfterSubmit: interactive,
        inputBytes: bytes,
        refreshAfter: mutation,
      ),
      invalidate: raster,
    ).then((result) => Map<String, Object?>.from(result! as Map));
  }

  /// Copies an embedded original only when explicitly requested. The address
  /// belongs to the document revision in which the picture was selected.
  Future<NativeOriginalPicture> exportPictureOriginal(
    Map<String, Object?> address,
    NativeDocumentInfo checkpoint,
  ) {
    if (transport.capabilities['exportPictureOriginal'] != true) {
      throw const NativeCallException('unsupported', '그림 원본을 내보낼 수 없습니다.');
    }
    const keys = ['section', 'paragraph', 'control'];
    if (address.length != keys.length) {
      throw const FormatException('본문 그림 위치가 올바르지 않습니다.');
    }
    final location = <String, int>{};
    for (final key in keys) {
      final index = address[key];
      if (index is! int || index < 0 || index > 0xffffffff) {
        throw const FormatException('그림 위치가 올바르지 않습니다.');
      }
      location[key] = index;
    }
    _checkReplacement(checkpoint);
    return _enqueue(
      _Operation(() {
        _checkReplacement(checkpoint);
        return {
          'op': 'exportPictureOriginal',
          'target': checkpoint.target,
          'address': location,
          'maxOutputBytes': maxReferenceBytes,
        };
      }, originalPicture: checkpoint),
    ).then((value) => value! as NativeOriginalPicture);
  }

  /// Renders live print bytes for exactly the requested document checkpoint.
  Future<Uint8List> exportPdf({
    required int firstPage,
    required int pageCount,
  }) {
    final caps = transport.capabilities;
    final maxPages = caps['maxLivePdfPages'];
    final nativeBytes = caps['maxLivePdfBytes'];
    final snapshot = _requireInfo();
    if (caps['livePdfExport'] != true ||
        maxPages is! int ||
        nativeBytes is! int ||
        nativeBytes < 1 ||
        pageCount < 1 ||
        pageCount > maxPages ||
        firstPage < 0 ||
        firstPage + pageCount > snapshot.pageCount) {
      throw const NativeCallException(
        'pdfUnavailable',
        '지원하지 않는 PDF 출력 범위입니다.',
      );
    }
    final limit = math.min(nativeBytes, maxReferenceBytes);
    return _enqueue(
      _Operation(() {
        _checkReplacement(snapshot);
        return {
          'op': 'exportPdf',
          'target': snapshot.target,
          'fontGeneration': snapshot.fontGeneration,
          'firstPage': firstPage,
          'pageCount': pageCount,
          'maxOutputBytes': limit,
          if (caps['taggedPdf'] == true) 'tagged': true,
        };
      }, pdf: (snapshot, firstPage, pageCount, limit)),
    ).then((value) => value! as Uint8List);
  }

  /// Capture owned immutable render input on the legacy owner dispatcher.
  /// The caller must release the resulting handle or transfer it exactly once
  /// to a platform adapter. Cleanup also covers a poll arriving after dispose.
  Future<Map<String, Object?>> capturePresentation({
    required int page,
    required int viewGeneration,
    required int deviceGeneration,
    required double deviceScale,
    required Future<void> Function(int) releaseSnapshot,
  }) {
    final presentation = transport.capabilities['presentation'];
    if (transport.capabilities['ownerPresentationCleanup'] != true ||
        presentation is! Map ||
        presentation['workerRenderSnapshots'] != true ||
        viewGeneration != _presentationGeneration ||
        deviceGeneration <= 0 ||
        !deviceScale.isFinite ||
        deviceScale <= 0 ||
        deviceScale > 16) {
      throw const NativeCallException(
        'unsupportedPresentation',
        'Invalid or unsupported snapshot presentation.',
      );
    }
    final acceptedDocument = _requireInfo().documentId;
    late _Operation operation;
    operation = _Operation(
      () {
        final info = _requireInfo();
        if (info.documentId != acceptedDocument ||
            viewGeneration != _presentationGeneration) {
          throw const NativeCallException(
            'stalePresentation',
            'Presentation changed before capture.',
          );
        }
        operation.presentationStamp = Map.unmodifiable({
          ...info.target,
          'fontGeneration': info.fontGeneration,
          'viewGeneration': viewGeneration,
          'deviceGeneration': deviceGeneration,
          'deviceScale': deviceScale,
        });
        return {
          'op': 'exportRenderSnapshot',
          'target': info.target,
          'fontGeneration': info.fontGeneration,
          'page': page,
          'profile': 'screen',
        };
      },
      beforeSubmit: (_) async {
        await transport.hostRequest({
          'op': 'presentationConfigure',
          'worker': worker,
          'stamp': operation.presentationStamp,
        });
      },
      releaseSnapshot: releaseSnapshot,
    );
    return _enqueue(operation)
        .then((result) => Map<String, Object?>.from(result! as Map));
  }

  /// Change this Native session's shared page/tile raster budget.
  Future<bool> setRasterCacheLimit(int bytes) async {
    RangeError.checkValueInInterval(bytes, 0, 64 * 1024 * 1024, 'bytes');
    if (transport.capabilities['rasterCacheControls'] != true) return false;
    final id = _requireInfo().documentId;
    final result = await _enqueue(
      _Operation(() {
        final info = _info;
        if (info == null || info.documentId != id) return null;
        return {
          'op': 'setRasterCacheLimit',
          'target': info.target,
          'maxBytes': bytes,
        };
      }, pollAfterSubmit: true),
    );
    return result is Map &&
        result['kind'] == 'rasterCacheLimit' &&
        result['maxBytes'] == bytes;
  }

  Future<NativePageSize> pageSize(int page) => _enqueue(
    _Operation(
      () => {'op': 'pageSize', 'target': _requireInfo().target, 'page': page},
    ),
  ).then((value) => value! as NativePageSize);

  /// An interruptible raster yields to editor requests and may complete
  /// without pixels even when the viewport generation has not changed.
  /// [patch] requests a bounded transient Skia replay when supported. Older
  /// engines use the existing [tiled] or direct region path.
  Future<NativeRasterFrame?> renderRegion({
    required int page,
    required double x,
    required double y,
    required double width,
    required double height,
    required double scale,
    int? viewGeneration,
    bool interruptible = false,
    bool tiled = true,
    bool patch = false,
    bool nativeRaster = false,
  }) {
    final view = viewGeneration ?? _viewGeneration;
    final values = [x, y, width, height, scale, x + width, y + height];
    if (values.any((value) => !value.isFinite) ||
        width <= 0 ||
        height <= 0 ||
        scale <= 0 ||
        scale > 64) {
      throw ArgumentError('Invalid native viewport geometry.');
    }
    final endpoints = [
      x * scale,
      y * scale,
      (x + width) * scale,
      (y + height) * scale,
    ];
    if (endpoints.any((value) => !value.isFinite || value.abs() > 16777216)) {
      throw ArgumentError('Viewport exceeds exact native pixel coordinates.');
    }
    final pixelWidth = endpoints[2].ceil() - endpoints[0].floor();
    final pixelHeight = endpoints[3].ceil() - endpoints[1].floor();
    final pixels = pixelWidth * pixelHeight;
    final usePatch =
        patch &&
        transport.capabilities['renderPatch'] == true &&
        pixelWidth <= 4096 &&
        pixelHeight <= 4096 &&
        pixels <= 1024 * 1024;
    if (pixels <= 0 || pixels * 4 > maxReferenceBytes) {
      throw const NativeCallException(
        'frameLimit',
        'Reference frames are limited to 16 MiB.',
      );
    }
    final operation = _Operation(
      () {
        if (view != _viewGeneration) return null;
        final info = _requireInfo();
        return {
          'op': usePatch
              ? 'renderPatch'
              : tiled && transport.capabilities['renderTiledRegion'] == true
              ? 'renderTiledRegion'
              : 'renderRegion',
          'target': info.target,
          'fontGeneration': info.fontGeneration,
          'page': page,
          'region': {'x': x, 'y': y, 'width': width, 'height': height},
          'scale': scale,
        };
      },
      render: true,
      nativeRaster: nativeRaster,
      interruptibleRaster: interruptible,
      viewGeneration: view,
    )..scale = scale;
    return _enqueue(operation).then((value) => value as NativeRasterFrame?);
  }

  NativeDocumentInfo _requireInfo() =>
      _info ?? (throw StateError('Open a native document first.'));

  Future<void> _pump() async {
    if (_pumping || _disposed || _pending != null) return;
    _pumping = true;
    try {
      while (!_disposed && _pending == null && _queue.isNotEmpty) {
        final operation = _queue.removeFirst();
        _pending = operation;
        try {
          final command = operation.build();
          if (command == null) {
            _finish(operation, null);
            continue;
          }
          if (operation.render) {
            final info = _requireInfo();
            operation.stamp = NativeFrameStamp(
              _documentEpoch,
              info.documentId,
              info.revision,
              info.fontGeneration,
              operation.viewGeneration,
            );
          }
          final beforeSubmit = operation.beforeSubmit;
          if (beforeSubmit != null) {
            await beforeSubmit(command);
          }
          if (_disposed) {
            _finish(operation, null, const NativeDisposedException());
            continue;
          }
          final accepted = operation.data != null
              ? await transport.hostRequest({
                  'worker': worker,
                  ...command,
                }, data: operation.data)
              : await transport.hostRequest({
                  'op': 'workerSubmit',
                  'worker': worker,
                  'command': command,
                });
          operation.requestId = accepted['requestId']! as int;
          if (operation.render &&
              (operation.discardRaster ||
                  operation.viewGeneration != _viewGeneration)) {
            _cancelRender();
          }
          if (operation.pollAfterSubmit) {
            unawaited(_poll());
          } else {
            _schedulePoll(Duration.zero);
          }
        } catch (error, stack) {
          _finish(operation, null, error, stack);
        }
      }
    } finally {
      _pumping = false;
    }
  }

  void _finish(
    _Operation operation,
    Object? value, [
    Object? error,
    StackTrace? stack,
  ]) {
    if (identical(_pending, operation)) _pending = null;
    if (!operation.creditReleased) {
      _queuedBytes -= operation.retainedBytes;
      operation.creditReleased = true;
    }
    if (!operation.done.isCompleted) {
      if (error == null) {
        operation.done.complete(value);
      } else {
        operation.done.completeError(error, stack);
      }
    }
  }

  void _cancelRender() {
    final pending = _pending;
    if (pending == null ||
        !pending.render ||
        pending.cancelRequested ||
        pending.rasterCompleted ||
        pending.requestId == null ||
        _disposed) {
      return;
    }
    pending.cancelRequested = true;
    // Cancellation does not free the native FIFO slot. Its real completion
    // still has to arrive before the next accepted document operation starts.
    unawaited(
      transport
          .hostRequest({
            'op': 'workerCancel',
            'worker': worker,
            'requestId': pending.requestId,
          })
          .then<void>((_) {}, onError: (Object _, StackTrace _) {}),
    );
  }

  void _preemptInterruptibleRasters() {
    final pending = _pending;
    if (pending != null && pending.interruptibleRaster) {
      pending.discardRaster = true;
      _cancelRender();
    }
    _queue.removeWhere((operation) {
      if (!operation.interruptibleRaster) return false;
      _finish(operation, null);
      return true;
    });
  }

  void _schedulePoll(Duration delay) {
    if (_disposed ||
        _pending?.requestId == null ||
        _timer != null ||
        _polling) {
      return;
    }
    _timer = Timer(delay, () {
      _timer = null;
      unawaited(_poll());
    });
  }

  Future<void> _poll() async {
    if (_polling || _disposed || _pending?.requestId == null) return;
    _polling = true;
    var waitedMs = 0;
    try {
      while (!_disposed) {
        final polling = _pending;
        if (polling == null || polling.requestId == null) break;
        final requestId = polling.requestId;
        final timer = _workerWait ? (Stopwatch()..start()) : null;
        final completion = await transport.pollWorker(worker);
        if (completion == null) {
          waitedMs = timer?.elapsedMilliseconds ?? 0;
          break;
        }
        _waitingForWorker = false;
        await _complete(completion, polling);
        // Interactive mutations can immediately poll their same-slot info
        // reply after admission.
        final next = _pending;
        if (next == null ||
            !next.pollAfterSubmit ||
            next.requestId == null ||
            (identical(next, polling) && next.requestId == requestId)) {
          break;
        }
      }
    } catch (error, stack) {
      if (!_disposed) {
        final pending = _pending;
        if (pending != null) {
          if (pending.refreshing) {
            _info = null;
            beginView();
          }
          _finish(pending, null, error, stack);
        }
        unawaited(
          dispose().then<void>((_) {}, onError: (Object _, StackTrace _) {}),
        );
      }
    } finally {
      _polling = false;
      if (_pending?.requestId != null) {
        // The owner may already have waited for the completion. Retain the
        // retry interval for immediate empty replies, including a busy owner.
        final intervalMs = _waitingForWorker ? 4 : 1;
        final delayMs = math.max(0, intervalMs - waitedMs);
        _schedulePoll(Duration(milliseconds: delayMs));
        _waitingForWorker = true;
      }
      unawaited(_pump());
    }
  }

  Future<void> _complete(
    Map<String, Object?> result, [
    _Operation? polling,
  ]) async {
    final operation = _pending ?? polling;
    final buffer = result['buffer'];
    if (_disposed ||
        operation == null ||
        operation.requestId != result['requestId']) {
      if (buffer is int) await transport.releaseBuffer(buffer);
      final snapshot = result['snapshot'];
      if (snapshot is int && operation?.releaseSnapshot != null) {
        await operation!.releaseSnapshot!(snapshot);
      }
      if (!_disposed) {
        throw const NativeCallException(
          'unexpectedCompletion',
          'Worker completion ID mismatch.',
        );
      }
      return;
    }
    if (operation.render) operation.rasterCompleted = true;
    if (operation.discardRaster) {
      if (buffer is int) await transport.releaseBuffer(buffer);
      _finish(operation, null);
      return;
    }
    if (result['ok'] != true) {
      if (operation.refreshing) {
        _info = null;
        beginView();
      }
      if (buffer is int) await transport.releaseBuffer(buffer);
      _finish(
        operation,
        null,
        NativeCallException('${result['code']}', '${result['error']}'),
      );
      return;
    }
    if (result['kind'] == 'cancelled' || result['kind'] == 'skipped') {
      if (buffer is int) await transport.releaseBuffer(buffer);
      _finish(
        operation,
        null,
        operation.render
            ? null
            : const NativeCallException(
                'cancelled',
                'Document request was cancelled.',
              ),
      );
      return;
    }
    final picture = operation.originalPicture;
    if (picture != null) {
      final target = result['target'];
      final length = result['byteLength'];
      final extension = result['extension'];
      final mime = result['mimeType'];
      var copying = false;
      try {
        if (result['kind'] != 'pictureOriginal' ||
            target is! Map ||
            target['documentId'] != picture.documentId ||
            target['revision'] != picture.revision ||
            buffer is! int ||
            buffer < 1 ||
            length is! int ||
            length < 1 ||
            length > maxReferenceBytes ||
            extension is! String ||
            !RegExp(r'^[a-z0-9]{1,8}$').hasMatch(extension) ||
            mime is! String ||
            !RegExp(r'^(image|application)/[a-z0-9.+-]{1,64}$')
                .hasMatch(mime)) {
          throw const FormatException('그림 원본 응답이 올바르지 않습니다.');
        }
        copying = true;
        final bytes = await transport.copyAndReleaseBuffer(buffer, length);
        if (_disposed) throw const NativeDisposedException();
        if (bytes.length != length) {
          throw const FormatException('그림 원본을 완전히 읽을 수 없습니다.');
        }
        _finish(operation, (
          bytes: bytes.asUnmodifiableView(),
          extension: extension,
          mimeType: mime,
        ));
      } catch (error, stack) {
        if (!copying && buffer is int) await transport.releaseBuffer(buffer);
        _finish(operation, null, error, stack);
      }
      return;
    }
    final fragment = operation.fragment;
    if (fragment != null) {
      final target = result['target'];
      final length = result['byteLength'];
      final payload = result['payload'];
      var copying = false;
      try {
        if (result['kind'] != 'clipboardFragment' ||
            target is! Map ||
            target['documentId'] != fragment.documentId ||
            target['revision'] != fragment.revision ||
            buffer is! int ||
            buffer < 1 ||
            length is! int ||
            length < 1 ||
            length > maxReferenceBytes ||
            payload is! Map) {
          throw const FormatException('복사한 조각의 응답이 올바르지 않습니다.');
        }
        copying = true;
        final bytes = await transport.copyAndReleaseBuffer(buffer, length);
        if (_disposed) throw const NativeDisposedException();
        if (bytes.length != length) {
          throw const FormatException('복사한 조각을 완전히 읽을 수 없습니다.');
        }
        _finish(operation, (
          bytes: bytes.asUnmodifiableView(),
          payload: Map<String, Object?>.unmodifiable(payload),
        ));
      } catch (error, stack) {
        if (!copying && buffer is int) await transport.releaseBuffer(buffer);
        _finish(operation, null, error, stack);
      }
      return;
    }
    final pdf = operation.pdf;
    if (pdf != null) {
      final (expected, firstPage, pageCount, limit) = pdf;
      final target = result['target'];
      final length = result['byteLength'];
      var copying = false;
      try {
        if (result['kind'] != 'exportedPdf' ||
            target is! Map ||
            target['documentId'] != expected.documentId ||
            target['revision'] != expected.revision ||
            result['fontGeneration'] != expected.fontGeneration ||
            result['firstPage'] != firstPage ||
            result['pageCount'] != pageCount ||
            buffer is! int ||
            buffer < 1 ||
            length is! int ||
            length < 10 ||
            length > limit) {
          throw const NativeCallException(
            'pdfReply',
            'PDF 응답의 문서 또는 범위가 다릅니다.',
          );
        }
        copying = true;
        final bytes = await transport.copyAndReleaseBuffer(buffer, length);
        if (_disposed) throw const NativeDisposedException();
        var end = bytes.length;
        while (end > 0 && const [9, 10, 12, 13, 32].contains(bytes[end - 1])) {
          end--;
        }
        if (bytes.length != length ||
            end < 10 ||
            ascii.decode(bytes.sublist(0, 5), allowInvalid: true) != '%PDF-' ||
            ascii.decode(bytes.sublist(end - 5, end), allowInvalid: true) !=
                '%%EOF') {
          throw const NativeCallException('pdfBytes', 'PDF 데이터가 완전하지 않습니다.');
        }
        _finish(operation, bytes.asUnmodifiableView());
      } catch (error, stack) {
        if (!copying && buffer is int) await transport.releaseBuffer(buffer);
        _finish(operation, null, error, stack);
      }
      return;
    }
    if (operation.prepareSave) {
      final expected = operation.preparedInfo!;
      final token = result['token'];
      final matchingToken =
          result['documentId'] == expected.documentId &&
          token is int &&
          token > 0;
      var copying = false;
      try {
        final length = result['byteLength'];
        final report = result['report'];
        if (result['kind'] != 'preparedSave' ||
            !matchingToken ||
            result['revision'] != expected.revision ||
            buffer is! int ||
            buffer <= 0 ||
            length is! int ||
            length < 0 ||
            length > maxReferenceBytes ||
            report is! Map ||
            report['count'] is! int ||
            (report['count']! as int) < 0 ||
            utf8.encode(jsonEncode(report)).length > 64 * 1024) {
          throw const NativeCallException(
            'preparedSave',
            'Invalid prepared save.',
          );
        }
        copying = true;
        final bytes = await transport.copyAndReleaseBuffer(buffer, length);
        if (bytes.length != length) {
          throw const NativeCallException(
            'saveBytes',
            'Incomplete prepared bytes.',
          );
        }
        if (_disposed) throw const NativeDisposedException();
        final prepared = NativePreparedSave._(
          this,
          expected.documentId,
          expected.revision,
          token,
          bytes,
          Map<String, Object?>.from(report),
        );
        _preparedSave = prepared;
        _finish(operation, prepared);
      } catch (error, stack) {
        _saveProtocolFailureDocument = expected.documentId;
        if (!copying && buffer is int) await transport.releaseBuffer(buffer);
        _finish(operation, null, error, stack);
        if (matchingToken && !_disposed) {
          unawaited(
            _reservedSaveCleanup(
              expected.documentId,
              token,
            ).catchError((Object _) {}),
          );
        }
      }
      return;
    }
    if (operation.releaseSnapshot != null &&
        result['kind'] == 'renderSnapshot') {
      final snapshot = result['snapshot'];
      final stamp = operation.presentationStamp!;
      final info = _info;
      final metadata = result['info'];
      if (snapshot is! int ||
          metadata is! Map ||
          metadata['current'] != true ||
          info == null ||
          stamp['documentId'] != info.documentId ||
          stamp['revision'] != info.revision ||
          stamp['fontGeneration'] != info.fontGeneration ||
          stamp['viewGeneration'] != _presentationGeneration) {
        if (snapshot is int) await operation.releaseSnapshot!(snapshot);
        _finish(
          operation,
          null,
          const NativeCallException(
            'stalePresentation',
            'Stale snapshot capture.',
          ),
        );
      } else {
        _finish(
          operation,
          Map<String, Object?>.unmodifiable({...result, 'stamp': stamp}),
        );
      }
      return;
    }
    if (operation.refreshAfter && !operation.refreshing) {
      operation.result = Map.unmodifiable(result);
      operation.refreshing = true;
      final accepted = await transport.hostRequest({
        'op': 'workerSubmit',
        'worker': worker,
        'command': {'op': 'info'},
      });
      operation.requestId = accepted['requestId']! as int;
      return;
    }
    if (operation.render) {
      final stamp = operation.stamp!;
      if (!isCurrent(stamp) ||
          result['revision'] != stamp.revision ||
          result['fontGeneration'] != stamp.fontGeneration) {
        if (buffer is int) await transport.releaseBuffer(buffer);
        _finish(operation, null);
        return;
      }
      var copying = false;
      try {
        final width = result['width']! as int,
            height = result['height']! as int;
        final stride = result['stride']! as int,
            length = result['byteLength']! as int;
        if (buffer is! int ||
            width <= 0 ||
            height <= 0 ||
            stride < width * 4 ||
            length != stride * height ||
            length > maxReferenceBytes) {
          throw const NativeCallException(
            'invalidFrame',
            'Invalid native RGBA frame.',
          );
        }
        copying = true;
        final tileTransport = transport is NativeRasterTileTransport
            ? transport as NativeRasterTileTransport
            : null;
        int? nativeTile;
        Uint8List bytes;
        void Function()? releaseTile;
        if (operation.nativeRaster &&
            tileTransport?.supportsNativeRasterTiles == true) {
          nativeTile = await tileTransport!.storeRasterTile(
            buffer,
            length,
            width: width,
            height: height,
            stride: stride,
          );
          var released = false;
          final tile = nativeTile;
          releaseTile = () {
            if (released) return;
            released = true;
            tileTransport.releaseRasterTile(tile);
          };
          bytes = Uint8List(0);
        } else {
          bytes = await transport.copyAndReleaseBuffer(buffer, length);
          if (bytes.length != length) {
            throw const NativeCallException(
              'invalidBufferLength',
              'Native pixel copy is incomplete.',
            );
          }
        }
        if (operation.discardRaster || !isCurrent(stamp)) {
          releaseTile?.call();
          _finish(operation, null);
          return;
        }
        _finish(
          operation,
          NativeRasterFrame(
            pixels: bytes.asUnmodifiableView(),
            nativeTileId: nativeTile,
            releaseNativeTile: releaseTile,
            width: width,
            height: height,
            stride: stride,
            originX: result['originX']! as int,
            originY: result['originY']! as int,
            scale: operation.scale,
            stamp: stamp,
          ),
        );
      } catch (error, stack) {
        if (!copying && buffer is int) await transport.releaseBuffer(buffer);
        _finish(operation, null, error, stack);
      }
    } else if (result['kind'] == 'info') {
      final info = NativeDocumentInfo.fromJson(
        Map<String, Object?>.from(result['info']! as Map),
      );
      if (_info?.documentId != info.documentId) ++_documentEpoch;
      _info = info;
      _changes.add(info);
      _finish(operation, operation.refreshing ? operation.result : info);
    } else if (result['kind'] == 'pageSize') {
      final size = result['size']! as Map;
      final width = (size['width']! as num).toDouble(),
          height = (size['height']! as num).toDouble();
      if (!width.isFinite || !height.isFinite || math.min(width, height) <= 0) {
        _finish(
          operation,
          null,
          const NativeCallException(
            'invalidPageSize',
            'Invalid native page extent.',
          ),
        );
      } else {
        _finish(operation, NativePageSize(width, height));
      }
    } else {
      _finish(operation, result);
    }
  }

  Future<void> dispose() {
    if (_closeFuture != null) return _closeFuture!;
    _disposed = true;
    _rasterInvalidations.add(++_rasterInvalidationGeneration);
    ++_viewGeneration;
    _timer?.cancel();
    final operations = [..._queue, ?_pending];
    _queue.clear();
    _pending = null;
    _queuedBytes = 0;
    for (final operation in operations) {
      operation.creditReleased = true;
      if (!operation.done.isCompleted) {
        operation.done.completeError(const NativeDisposedException());
      }
    }
    _closeFuture = transport.close().whenComplete(() {
      unawaited(_changes.close());
      unawaited(_rasterInvalidations.close());
    });
    return _closeFuture!;
  }
}

/// Serial image decoding with at most one decoding and one newest queued frame.
/// A decoded stale/disposed image is released, never published to a widget.
class CpuFramePresenter<T> {
  CpuFramePresenter({
    required this.decode,
    required this.disposeImage,
    required this.isCurrent,
    required this.onImage,
    required this.onError,
  });
  final Future<T> Function(NativeRasterFrame) decode;
  final void Function(T) disposeImage;
  final bool Function(NativeFrameStamp) isCurrent;
  final void Function(T?) onImage;
  final void Function(Object) onError;
  NativeRasterFrame? _queued;
  NativeRasterFrame? _decodingFrame;
  bool _decoding = false;
  bool _disposed = false;
  int _generation = 0;
  T? image;

  void offer(NativeRasterFrame frame) {
    if (_disposed || !isCurrent(frame.stamp)) return;
    _queued = frame;
    if (!_decoding) unawaited(_drain());
  }

  Future<void> _drain() async {
    _decoding = true;
    try {
      while (!_disposed && _queued != null) {
        final frame = _queued!;
        final generation = _generation;
        _queued = null;
        _decodingFrame = frame; // Keep Dart-owned pixels alive across decode.
        T? decoded;
        try {
          decoded = await decode(frame);
        } catch (error) {
          if (!_disposed && isCurrent(frame.stamp)) onError(error);
        } finally {
          _decodingFrame = null;
        }
        if (decoded == null) continue;
        if (_disposed || generation != _generation || !isCurrent(frame.stamp)) {
          disposeImage(decoded);
        } else {
          final previous = image;
          image = decoded;
          onImage(decoded);
          if (previous != null) disposeImage(previous);
        }
      }
    } finally {
      _decoding = false;
    }
  }

  void clear() {
    ++_generation;
    _queued = null;
    final previous = image;
    image = null;
    if (!_disposed) onImage(null);
    if (previous != null) disposeImage(previous);
  }

  void dispose() {
    if (_disposed) return;
    _disposed = true;
    clear();
  }

  /// Exposed for ownership tests; never more than two pixel frames are held.
  int get retainedFrameCount =>
      (_queued == null ? 0 : 1) + (_decodingFrame == null ? 0 : 1);
}
