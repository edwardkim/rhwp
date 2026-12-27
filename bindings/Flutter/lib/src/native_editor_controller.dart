import 'dart:async';
import 'dart:math' as math;

import 'package:flutter/foundation.dart';
import 'package:flutter/services.dart';

import 'native_document.dart';
import 'native_ffi.dart';
import 'native_ime.dart';
import 'native_semantic_text.dart';

typedef NativeClipboardReader =
    Future<({String plain, String? html})?> Function();
typedef NativeClipboardWriter = Future<void> Function(
  String plain,
  String? html,
);

/// Page-local Native caret geometry for both ends of the displayed selection.
typedef NativeSelectionHandles = ({
  NativeDocumentInfo source,
  Map<String, Object?> anchor,
  Map<String, Object?> focus,
  bool anchorIsStart,
});

class _HandleDrag {
  _HandleDrag(this.initial, this.anchor) : source = initial.source;
  final NativeSelectionHandles initial;
  final bool anchor;
  NativeDocumentInfo source;
  ({int page, double x, double y})? latest;
  Future<void>? pending;
}

class _ImeBatch {
  bool needsGeometry = true;
}

/// Serialized editor input over one NativeDocument. The native worker owns all
/// text, history, layout, hit testing and geometry; Flutter holds snapshots only.
class NativeEditorController extends ChangeNotifier {
  NativeEditorController(
    this.document, {
    this.readClipboard,
    this.writeClipboard,
    this._requestKeyboard,
  }) : documentId = document.info?.documentId,
       editorGeneration = document.beginEditor() {
    if (documentId == null) {
      throw StateError('Open a document before attaching an editor.');
    }
  }
  final NativeDocument document;
  final NativeClipboardReader? readClipboard;
  final NativeClipboardWriter? writeClipboard;
  final VoidCallback? _requestKeyboard;
  final int? documentId;
  final int editorGeneration;
  int _optimisticBatches = 0;
  _ImeBatch? _trailingIme;
  Future<void> _tail = Future<void>.value();
  ({Future<void> tail, Future<void> done})? _focusSettlement;
  int _pending = 0;
  int _inputEpoch = 0;
  bool _disposed = false;
  Timer? _accessibilityTimer;
  NativeImeSnapshot? _ime;
  NativeDocumentInfo? _imeSource;
  NativeSemanticText? _semanticText;
  NativeDocumentInfo? _semanticSource;
  TextEditingValue? get semanticValue =>
      identical(_semanticSource, document.info) ? _semanticText?.value : null;
  bool get hasNativeSelection {
    final range = document.info?.selection;
    return range != null &&
        !NativeSemanticText.samePosition(
          range['anchor'] as Map,
          range['focus'] as Map,
        );
  }

  // The platform may have already queued another delta when Native advances
  // to the next paragraph or recenters its bounded surrounding-text window.
  ({TextEditingValue platform, NativeImeSnapshot native})? _platformWindow;
  (Object, Map<String, Object?>)? _wordDrag;
  Object? _pointerAnchor;
  NativeDocumentInfo? _geometrySource;
  ({NativeDocumentInfo source, Future<NativeSelectionHandles?> result})?
  _handles;
  _HandleDrag? _handleDrag;
  TextEditingValue value = TextEditingValue.empty;
  Object? error;
  Map<String, Object?>? caret;
  List<Map<String, Object?>> rectangles = const [];
  Map<String, Object?>? semantics;
  double? preferredX;
  int get pending => _pending;
  bool get ready =>
      !_disposed && _ime != null && document.info?.documentId == documentId;

  /// Whether the last surrounding-text snapshot includes the paragraph end.
  bool get hasCompleteTypingContext =>
      (_ime?.expected['context'] as Map?)?['textTruncated'] != true;

  // Every mutation publishes a new info object, including selection-only
  // changes that do not advance the revision.
  NativeImeSnapshot? get _currentIme =>
      identical(_imeSource, document.info) ? _ime : null;

  void _guard() {
    if (_disposed || document.isDisposed) throw const NativeDisposedException();
    if (document.editorGeneration != editorGeneration ||
        document.info?.documentId != documentId) {
      throw const NativeCallException(
        'staleDocument',
        'Editor belongs to a replaced document.',
      );
    }
  }

  Future<void> _run(
    Future<void> Function() action, {
    _ImeBatch? ime,
    _HandleDrag? handleDrag,
  }) {
    if (!identical(handleDrag, _handleDrag)) _handleDrag = null;
    _guard();
    if (_pending >= 32) {
      throw const NativeCallException(
        'inputLimit',
        'Editor input queue is full.',
      );
    }
    final epoch = _inputEpoch;
    final done = Completer<void>();
    if (ime != null) {
      _optimisticBatches++;
      _trailingIme?.needsGeometry = false;
    }
    // A non-IME action (save, selection, focus loss, ...) ends the run.
    _trailingIme = ime;
    _pending++;
    _tail = _tail.then((_) async {
      try {
        _guard();
        if (epoch != _inputEpoch) {
          throw const NativeCallException(
            'staleInput',
            'Input context was refreshed.',
          );
        }
        if (ime == null) _platformWindow = null;
        await action();
        _guard();
        error = null;
        done.complete();
      } catch (failure, stack) {
        _platformWindow = null;
        _inputEpoch++;
        error = failure;
        caret = null;
        rectangles = const [];
        // Querying the authority after a failed/stale delta never retries the
        // mutation or replaces the user's bytes with an optimistic platform copy.
        if (!_disposed &&
            !document.isDisposed &&
            document.editorGeneration == editorGeneration &&
            epoch == _inputEpoch - 1) {
          try {
            await document.refreshInfo();
            _guard();
            await _readIme();
            value = _ime!.value;
          } catch (_) {
            _ime = null;
            _imeSource = null;
          }
        }
        done.completeError(failure, stack);
      } finally {
        if (ime != null) {
          if (identical(_trailingIme, ime)) _trailingIme = null;
          _optimisticBatches--;
          if (!_disposed && _optimisticBatches == 0 && _ime != null) {
            value = _ime!.value;
          }
        }
        _pending--;
        if (!_disposed) notifyListeners();
      }
    });
    return done.future;
  }

  Future<void> initialize({int? page}) => _run(() async {
    if (document.transport.capabilities['atomicImeEdits'] != true) {
      throw const NativeCallException(
        'unsupportedIme',
        'Native library has no atomic IME ABI.',
      );
    }
    await document.refreshInfo();
    await _settleComposition(cancel: true);
    if (!document.info!.editing) {
      Object? point = const {
        'section': 0,
        'paragraph': 0,
        'scalarOffset': 0,
        'cellPath': <Object?>[],
      };
      if (page != null &&
          document.transport.capabilities['pageSetup'] == true) {
        final result = await document.request('pageSetup', {'page': page});
        final setup = result['pageSetup'];
        point = setup is Map ? setup['startPosition'] : null;
      }
      if (point != null) {
        try {
          await document.request('beginEdit', {
            'selection': {'anchor': point, 'focus': point},
          });
        } on NativeCallException catch (error) {
          // The first paragraph may hold an inline object and so no caret.
          // Editing then starts at the first point or form control chosen.
          if (error.code != 'unsupported') rethrow;
        }
      }
    }
    await _synchronize();
  });

  Future<void> refresh() => _run(_synchronize);

  /// Refreshes an externally positioned Native caret before opening input.
  Future<void> focusTextInput() => _run(() async {
    await _synchronize();
    if (ready) _requestKeyboard?.call();
  });

  Future<void> _readIme() async {
    final result = await document.request('imeEditContext');
    _guard();
    final snapshot = NativeImeSnapshot(
      Map<String, Object?>.from(result['context']! as Map),
    );
    final source = document.info!;
    if (snapshot.expected['revision'] != source.revision ||
        snapshot.expected['fontGeneration'] != source.fontGeneration) {
      throw const NativeCallException(
        'staleContext',
        'Native IME context changed before receipt.',
      );
    }
    _ime = snapshot;
    _imeSource = source;
    _semanticSource = source;
    _semanticText = NativeSemanticText.fromIme(snapshot);
    // Only queued IME edits own a newer optimistic value. A pointer release
    // at the same position can finish without another context read.
    if (_optimisticBatches == 0) value = snapshot.value;
  }

  Future<void> _synchronize({
    bool reuseIme = false,
    bool deferAccessibility = false,
    ({NativeDocumentInfo source, Map<String, Object?>? caret})? knownFocus,
  }) async {
    try {
      if (!reuseIme || _currentIme == null) await _readIme();
    } on NativeCallException catch (failure) {
      if (failure.code != 'invalidArgument' &&
          failure.code != 'unsupported' &&
          failure.code != 'limitExceeded') {
        rethrow;
      }
      _ime =
          null; // Multi-paragraph/object selections remain native and copyable.
      _imeSource = null;
      value = TextEditingValue.empty;
      final snapshot = semantics;
      final info = document.info!;
      _semanticText = null;
      _semanticSource = info;
      if (snapshot?['revision'] == info.revision &&
          snapshot?['fontGeneration'] == info.fontGeneration) {
        _publishSemanticRange(info, snapshot!);
      }
    }
    _guard();
    final info = document.info!;
    final selection = info.selection;
    _geometrySource = null;
    _handles = null;
    caret = null;
    rectangles = const [];
    if (selection != null) {
      try {
        final focusCaret =
            (identical(knownFocus?.source, info) ? knownFocus?.caret : null) ??
            (await document.request('caretRect', {
                  'position': selection['focus'],
                }, info))['caret']
                as Map?;
        final collapsed = NativeSemanticText.samePosition(
          selection['anchor'] as Map,
          selection['focus'] as Map,
        );
        final regions = collapsed
            ? null
            : await document.request('selectionRects', {
                'selection': selection,
              });
        if (_ownsInfo(info)) {
          _geometrySource = info;
          caret = focusCaret == null
              ? null
              : Map<String, Object?>.from(focusCaret);
          if (regions != null) {
            rectangles = List.unmodifiable(
              (regions['rects']! as List)
                  .take(64)
                  .map((item) => Map<String, Object?>.from(item as Map)),
            );
          }
        }
      } on NativeCallException {
        /* Native geometry may be unavailable for controls. */
      }
    }
    _accessibilityTimer?.cancel();
    _accessibilityTimer = null;
    if (deferAccessibility) {
      _scheduleAccessibility(info);
    } else {
      await _readAccessibility(info);
    }
  }

  bool _ownsInfo(NativeDocumentInfo info) =>
      !_disposed &&
      !document.isDisposed &&
      document.editorGeneration == editorGeneration &&
      identical(document.info, info);

  void _scheduleAccessibility(NativeDocumentInfo info) {
    _accessibilityTimer = Timer(const Duration(milliseconds: 120), () {
      _accessibilityTimer = null;
      if (!_ownsInfo(info)) return;
      if (_pending != 0) {
        _scheduleAccessibility(info);
        return;
      }
      unawaited(
        _readAccessibility(info).then<void>(
          (updated) {
            if (updated && _ownsInfo(info)) notifyListeners();
          },
          onError: (Object _, StackTrace _) {
            if (_ownsInfo(info)) {
              semantics = null;
              notifyListeners();
            }
          },
        ),
      );
    });
  }

  void _publishSemanticRange(NativeDocumentInfo info, Map snapshot) {
    final selection = info.selection;
    if (_currentIme != null || selection == null) return;
    _semanticSource = info;
    _semanticText = NativeSemanticText.fromSelection(
      snapshot['nodes'] as List? ?? const [],
      selection['anchor'] as Map,
      selection['focus'] as Map,
    );
  }

  Future<bool> _readAccessibility(NativeDocumentInfo info) async {
    if (!_ownsInfo(info)) return false;
    final selection = info.selection;
    final anchor = selection?['anchor'] as Map?,
        focus = selection?['focus'] as Map?;
    final scopedRange =
        _currentIme == null &&
        anchor != null &&
        focus != null &&
        NativeSemanticText.sameContainer(anchor, focus);
    final a = await document.request('accessibility', {
      'request': {
        if (scopedRange)
          'range': {
            'section': anchor['section'],
            'startParagraph': math.min(
              anchor['paragraph'] as int,
              focus['paragraph'] as int,
            ),
            'endParagraph':
                math.max(
                  anchor['paragraph'] as int,
                  focus['paragraph'] as int,
                ) +
                1,
          },
        'geometry': false,
        'maxNodes': 64,
        'maxTextBytes': 32768,
        'maxDepth': scopedRange ? (anchor['cellPath'] as List).length : 4,
        'maxGeometryQueries': 0,
        // Native ABI 1 requires a positive cap even with geometry disabled.
        'maxSelectionRects': 1,
      },
    }, info);
    final snapshot = Map<String, Object?>.from(a['snapshot']! as Map);
    if (_ownsInfo(info) &&
        snapshot['revision'] == info.revision &&
        snapshot['fontGeneration'] == info.fontGeneration) {
      semantics = Map.unmodifiable(snapshot);
      _publishSemanticRange(info, snapshot);
      return true;
    }
    return false;
  }

  Future<void> applyDeltas(
    List<TextEditingDelta> deltas, {
    ValueChanged<NativeDocumentInfo>? onApplied,
  }) {
    if (deltas.isEmpty) return Future<void>.value();
    if (deltas.length > 32) {
      throw const NativeCallException('inputLimit', 'Too many IME deltas.');
    }
    final changes = <(TextEditingValue, TextEditingValue)>[];
    final window = _platformWindow;
    var next = value;
    if (_optimisticBatches == 0 &&
        deltas.first.oldText != next.text &&
        window != null &&
        identical(window.native, _currentIme) &&
        window.platform.text == deltas.first.oldText) {
      next = window.platform;
    }
    for (final delta in deltas) {
      if (delta.oldText != next.text) {
        throw const FormatException('Stale platform oldText.');
      }
      final after = delta.apply(next);
      checkNativeText(after.text);
      changes.add((next, after));
      next = after;
    }
    if (changes.length == 1 &&
        value == next &&
        _pending == 0 &&
        document.isIdle &&
        error == null &&
        _currentIme?.value == next) {
      _guard();
      _platformWindow = null; // The keyboard accepted the new Native window.
      return Future<void>.value();
    }
    final batch = _ImeBatch();
    final future = _run(() async {
      for (final (before, after) in changes) {
        if (_currentIme == null) await _readIme();
        final snapshot = _ime!;
        final window = _platformWindow;
        final projected = nativeImeWindowEdit(
          snapshot.value,
          before,
          after,
          continuingWindow:
              window != null &&
              identical(window.native, snapshot) &&
              window.platform == before,
        );
        if (projected != snapshot.value ||
            (before == after && window == null)) {
          final edit = nativeImeDelta(snapshot, snapshot.value, projected);
          await document.request('applyImeEdit', {
            'expected': snapshot.expected,
            'edit': edit,
          });
          await _readIme();
        }
        _platformWindow = after == _ime!.value
            ? null
            : (platform: after, native: _ime!);
      }
      // The view consumes caret geometry once queued input settles. Keep all
      // Native mutations and their context checks, even for transient preedit.
      if (batch.needsGeometry) {
        // The bounded IME context now belongs to the accepted edit. A view may
        // request its native line pixels before the potentially long caret scan.
        if (_currentIme != null) onApplied?.call(document.info!);
        await _synchronize(reuseIme: true, deferAccessibility: true);
      }
    }, ime: batch);
    value = next;
    return future;
  }

  Future<void> setEditingValue(
    TextEditingValue next, {
    ValueChanged<NativeDocumentInfo>? onApplied,
  }) {
    checkNativeText(next.text);
    final window = _platformWindow;
    var previous = value;
    if (_pending == 0 &&
        window != null &&
        identical(window.native, _currentIme) &&
        next != value) {
      // Full-value messages carry no oldText. Recognize a continuation only if
      // it preserves more of the last keyboard window and edits inside the new
      // paragraph. An explicit local-window echo ends this handoff.
      int changedUnits(TextEditingValue base) {
        final diff = nativeTextDifference(base.text, next.text);
        return diff.range.end - diff.range.start + diff.text.length;
      }

      if (window.platform == next ||
          changedUnits(window.platform) < changedUnits(value)) {
        try {
          nativeImeWindowEdit(
            window.native.value,
            window.platform,
            next,
            continuingWindow: true,
          );
          previous = window.platform;
        } on FormatException {
          // A full value can instead be a fresh replacement in the new window.
        }
      }
    }
    final difference = nativeTextDifference(previous.text, next.text);
    return applyDeltas([
      TextEditingDeltaReplacement(
        oldText: previous.text,
        replacementText: difference.text,
        replacedRange: difference.range,
        selection: next.selection,
        composing: next.composing,
      ),
    ], onApplied: onApplied);
  }

  Future<void> command(
    String command, {
    bool extend = false,
    ValueChanged<NativeDocumentInfo>? onApplied,
  }) => _run(() async {
    if ((command == 'undo' || command == 'redo') &&
        document.info?.compositionId != null) {
      await _settleComposition(cancel: true);
      await _synchronize();
      return;
    }
    await _settleComposition();
    // Committing a preedit can advance the revision independently of the
    // following command. Only that command's own change is published here.
    final beforeCommand = document.info!;
    if (command == 'undo' || command == 'redo') {
      await document.request(command);
    } else {
      final args = <String, Object?>{'command': command};
      if ([
        'moveLeft',
        'moveRight',
        'moveUp',
        'moveDown',
        'home',
        'end',
      ].contains(command)) {
        args['extendSelection'] = extend;
      }
      if (command == 'moveUp' || command == 'moveDown') {
        args['preferredX'] = preferredX;
      }
      final result = await document.request('executeCommand', {
        'command': args,
      });
      final outcome = result['outcome']! as Map;
      preferredX = (outcome['preferredX'] as num?)?.toDouble();
    }
    final info = document.info!;
    if (info.documentId == beforeCommand.documentId &&
        info.revision > beforeCommand.revision) {
      onApplied?.call(info);
    }
    await _synchronize();
  });

  /// Changes a form control delivered by the page accessibility snapshot as one
  /// undoable edit. The text selection stays where it is.
  Future<void> setFormControl(Map anchor, Map<String, Object?> change) =>
      _run(() async {
        await _settleComposition();
        final position = anchor['position']! as Map;
        await document.request('executeCommand', {
          'command': {
            'command': 'setFormControl',
            'form': {'position': position, 'control': anchor['control']},
            'change': change,
          },
        });
        await _synchronize();
      });

  Future<void> _settleComposition({bool cancel = false}) async {
    final id = document.info?.compositionId;
    if (id != null) {
      await document.request(
        cancel ? 'cancelComposition' : 'commitComposition',
        {'compositionId': id},
      );
    }
  }

  /// Settle accepted input before taking a save checkpoint.
  /// Ordinary focus loss commits the native preedit; Escape explicitly cancels.
  Future<void> focusLost({bool cancel = false}) {
    // Applying focus changes synchronously can queue the blur before the host
    // awaits its save barrier. Share that commit only at the same queue tail.
    final previous = _focusSettlement;
    if (!cancel && previous != null && identical(previous.tail, _tail)) {
      _guard();
      return previous.done;
    }
    final result = _run(() async {
      await _settleComposition(cancel: cancel);
      await _synchronize();
    });
    if (cancel) return result;
    final tail = _tail;
    final done = result.whenComplete(() {
      if (identical(_focusSettlement?.tail, tail)) _focusSettlement = null;
    });
    _focusSettlement = (tail: tail, done: done);
    return done;
  }

  Future<void> point(
    int page,
    double x,
    double y, {
    bool extend = false,
    Object? wordDrag,
    Object? pointerDrag,
    VoidCallback? onTextHit,
  }) => _placeSelection(
    page,
    x,
    y,
    extend: extend,
    wordDrag: wordDrag,
    pointerDrag: pointerDrag,
    onTextHit: onTextHit,
  );

  /// Select the same Unicode word as the Native WinUI host at a page point.
  /// A context gesture may intercept pictures or unaddressable text-box hits.
  /// [stillCurrent] drops hit results if its viewport or gesture has changed.
  Future<void> selectWordAt(
    int page,
    double x,
    double y, {
    Object? wordDrag,
    VoidCallback? onTextHit,
    VoidCallback? onObjectHit,
    bool Function()? stillCurrent,
  }) => _placeSelection(
    page,
    x,
    y,
    selectWord: true,
    wordDrag: wordDrag,
    pointerDrag: wordDrag,
    onTextHit: onTextHit,
    onObjectHit: onObjectHit,
    stillCurrent: stillCurrent,
  );

  Future<Map?> _hitText(int page, double x, double y) async {
    try {
      final hit = await document.request('hitTest', {
        'page': page,
        'x': x,
        'y': y,
      }, document.info!);
      return hit['hit']! as Map;
    } on NativeCallException catch (failure) {
      // Objects without an editable text address are valid page points.
      if (failure.code == 'unsupported') return null;
      rethrow;
    }
  }

  Future<void> _placeSelection(
    int page,
    double x,
    double y, {
    bool extend = false,
    bool selectWord = false,
    Object? wordDrag,
    Object? pointerDrag,
    VoidCallback? onTextHit,
    VoidCallback? onObjectHit,
    bool Function()? stillCurrent,
  }) => _run(() async {
    if (!extend) _pointerAnchor = null;
    if (extend &&
        pointerDrag != null &&
        !identical(pointerDrag, _pointerAnchor)) {
      return;
    }
    var hitSource = document.info!;
    final capabilities = document.transport.capabilities;
    final pickTopmost = capabilities['editableObjectAt'] == true;
    if (onObjectHit != null &&
        (pickTopmost || capabilities['pictureObjectProperties'] == true)) {
      // A text hit can snap to text behind an inline or floating object.
      try {
        final reply = await document.request(
          pickTopmost ? 'editableObjectAt' : 'pictureObjectAt',
          {'page': page, 'x': x, 'y': y},
          hitSource,
        );
        if (!_ownsInfo(hitSource) || stillCurrent?.call() == false) return;
        final isObject = pickTopmost
            ? reply['object'] is Map || reply['pictureAddress'] is Map
            : reply['picture'] is Map;
        if (reply['page'] == page && isObject) {
          onObjectHit();
          return;
        }
      } on NativeCallException catch (error) {
        if (error.code != 'unsupported') rethrow;
        if (!_ownsInfo(hitSource) || stillCurrent?.call() == false) return;
      }
    }
    var position = await _hitText(page, x, y);
    if (stillCurrent?.call() == false) return;
    if (position == null) {
      if (_ownsInfo(hitSource)) onObjectHit?.call();
      return;
    }
    if (document.info!.compositionId != null) {
      await _settleComposition();
      // Committing the preedit may move the line under the pointer.
      hitSource = document.info!;
      position = await _hitText(page, x, y);
      if (position == null) {
        await _synchronize();
        return;
      }
    }
    final info = document.info!;
    final focus = Map<String, Object?>.from(position['position']! as Map);
    final current = document.info!.selection;
    final anchor = extend ? (current?['anchor'] ?? focus) : focus;
    final word = _wordDrag;
    final selection = extend && word != null && identical(word.$1, wordDrag)
        ? _extendWord(word.$2, focus)
        : {'anchor': anchor, 'focus': focus};
    final dragging = extend && pointerDrag != null;
    if (dragging &&
        info.editing &&
        current != null &&
        identical(_geometrySource, info) &&
        NativeSemanticText.samePosition(
          current['anchor'] as Map,
          selection['anchor'] as Map,
        ) &&
        NativeSemanticText.samePosition(
          current['focus'] as Map,
          selection['focus'] as Map,
        )) {
      onTextHit?.call();
      return;
    }
    final nativeWord =
        selectWord &&
        document.transport.capabilities['textUnitSelection'] == true;
    if (!info.editing || !nativeWord) {
      await document.request(info.editing ? 'setSelection' : 'beginEdit', {
        'selection': selection,
      }, info);
    }
    if (nativeWord) {
      await document.request('executeCommand', {
        'command': {
          'command': 'selectTextUnit',
          'unit': 'word',
          'position': focus,
        },
      }, info);
    }
    if (selectWord) {
      final selected = document.info!.selection;
      _wordDrag = wordDrag == null || selected == null
          ? null
          : (wordDrag, selected);
    }
    if (!extend) _pointerAnchor = pointerDrag;
    onTextHit?.call();
    preferredX = null;
    final updated = document.info!;
    final hitCaret = position['caret'];
    final actualFocus = updated.selection?['focus'];
    // A selection-only move keeps the hit's native layout. Word snapping
    // can change the endpoint, so use its geometry only for the exact focus.
    final reuseHit =
        dragging &&
        hitCaret is Map &&
        actualFocus is Map &&
        updated.documentId == hitSource.documentId &&
        updated.revision == hitSource.revision &&
        updated.fontGeneration == hitSource.fontGeneration &&
        NativeSemanticText.samePosition(actualFocus, focus);
    await _synchronize(
      deferAccessibility: dragging || selectWord || wordDrag != null,
      knownFocus: reuseHit
          ? (source: updated, caret: Map<String, Object?>.from(hitCaret))
          : null,
    );
  });

  // The body paragraph or the leaf paragraph within the same nested cell
  // determines logical order. Native does not support cross-container ranges.
  static int? _comparePositions(Map a, Map b) {
    if (!NativeSemanticText.sameContainer(a, b)) return null;
    int paragraph(Map p) {
      final path = p['cellPath'] as List;
      return (path.isEmpty ? p : path.last)['paragraph'] as int;
    }

    final order = paragraph(a).compareTo(paragraph(b));
    return order != 0
        ? order
        : (a['scalarOffset'] as int).compareTo(b['scalarOffset'] as int);
  }

  static Map<String, Object?> _extendWord(
    Map<String, Object?> word,
    Map<String, Object?> focus,
  ) {
    final start = word['anchor']! as Map, end = word['focus']! as Map;
    if ((_comparePositions(focus, start) ?? 0) < 0) {
      return {'anchor': end, 'focus': focus};
    }
    if ((_comparePositions(focus, end) ?? 0) > 0) {
      return {'anchor': start, 'focus': focus};
    }
    return word;
  }

  /// Called by a touch view only when it intends to display selection handles.
  Future<NativeSelectionHandles?> selectionHandleGeometry() {
    final info = document.info, focus = caret;
    if (info == null ||
        !info.editing ||
        info.compositionId != null ||
        !identical(info, _geometrySource) ||
        !_ownsInfo(info) ||
        focus == null ||
        !hasNativeSelection) {
      return Future.value();
    }
    final cached = _handles;
    if (identical(cached?.source, info)) return cached!.result;
    final selection = info.selection!;
    final order = _comparePositions(
      selection['anchor'] as Map,
      selection['focus'] as Map,
    );
    if (order == null || order == 0) return Future.value();
    Future<NativeSelectionHandles?> readAnchor() async {
      try {
        final reply = await document.request('caretRect', {
          'position': selection['anchor'],
        }, info);
        final anchor = reply['caret'] as Map?;
        if (!_ownsInfo(info) || anchor == null) return null;
        return (
          source: info,
          anchor: Map<String, Object?>.from(anchor),
          focus: focus,
          anchorIsStart: order < 0,
        );
      } on NativeCallException {
        // A text endpoint can lack geometry, e.g. in an unsupported object.
        return null;
      } on NativeDisposedException {
        return null;
      }
    }

    final result = readAnchor();
    _handles = (source: info, result: result);
    return result;
  }

  Object? beginSelectionHandleDrag(
    NativeSelectionHandles handles, {
    required bool anchor,
  }) {
    if (_pending != 0 ||
        !_ownsInfo(handles.source) ||
        !identical(_geometrySource, handles.source) ||
        !hasNativeSelection) {
      return null;
    }
    return _handleDrag = _HandleDrag(handles, anchor);
  }

  bool isSelectionHandleDragActive(Object token) =>
      !_disposed && identical(_handleDrag, token);

  void endSelectionHandleDrag(Object drag) {
    if (identical(_handleDrag, drag)) _handleDrag = null;
  }

  /// Coalesce move events while a Native hit or selection update is in flight.
  Future<void> dragSelectionHandle(Object token, int page, double x, double y) {
    final drag = _handleDrag;
    if (drag == null || !identical(token, drag)) return Future.value();
    drag.latest = (page: page, x: x, y: y);
    Future<void> drain() async {
      try {
        while (identical(_handleDrag, drag) && drag.latest != null) {
          final point = drag.latest!;
          drag.latest = null;
          await _run(
            () => _moveHandle(drag, point.page, point.x, point.y),
            handleDrag: drag,
          );
        }
      } finally {
        drag.pending = null;
      }
    }

    return drag.pending ??= drain();
  }

  Future<void> _moveHandle(
    _HandleDrag drag,
    int page,
    double x,
    double y,
  ) async {
    bool current() => identical(_handleDrag, drag) && _ownsInfo(drag.source);
    if (!current()) {
      endSelectionHandleDrag(drag);
      return;
    }
    final Map hit;
    final Map<String, Object?> selection;
    try {
      final result = await _hitText(page, x, y);
      if (!current()) {
        endSelectionHandleDrag(drag);
        return;
      }
      if (result == null) return;
      hit = result;
      final moved = hit['position']! as Map;
      final range = drag.source.selection!;
      final key = drag.anchor ? 'anchor' : 'focus';
      final fixed = range[drag.anchor ? 'focus' : 'anchor'] as Map;
      final side = _comparePositions(moved, fixed);
      final isStart = drag.anchor == drag.initial.anchorIsStart;
      if (side == null ||
          (isStart ? side >= 0 : side <= 0) ||
          NativeSemanticText.samePosition(moved, range[key] as Map)) {
        return;
      }
      selection = {...range, key: moved};
      await document.setSelectionIfCurrent(
        selection,
        drag.source,
        stillCurrent: current,
      );
    } on NativeCallException catch (error) {
      if (error.code == 'staleSelection' || error.code == 'staleDocument') {
        endSelectionHandleDrag(drag);
        return;
      }
      rethrow;
    }
    final info = document.info!;
    final actual = info.selection;
    if (actual == null ||
        info.revision != drag.source.revision ||
        info.fontGeneration != drag.source.fontGeneration ||
        !NativeSemanticText.samePosition(
          actual['anchor'] as Map,
          selection['anchor'] as Map,
        ) ||
        !NativeSemanticText.samePosition(
          actual['focus'] as Map,
          selection['focus'] as Map,
        )) {
      endSelectionHandleDrag(drag);
      await _synchronize(deferAccessibility: true);
      return;
    }
    drag.source = info;
    final movedCaret = hit['caret'] as Map?;
    final geometry = movedCaret == null
        ? null
        : Map<String, Object?>.from(movedCaret);
    preferredX = null;
    await _synchronize(
      deferAccessibility: true,
      knownFocus: (
        source: info,
        caret: drag.anchor ? drag.initial.focus : geometry,
      ),
    );
    // Native returns the new caret in the page hit, and setSelection changes
    // neither layout nor the opposite endpoint. Reuse both when available.
    final anchor = drag.anchor ? geometry : drag.initial.anchor, focus = caret;
    if (_ownsInfo(info) &&
        identical(_geometrySource, info) &&
        anchor != null &&
        focus != null) {
      _handles = (
        source: info,
        result: Future.value((
          source: info,
          anchor: anchor,
          focus: focus,
          anchorIsStart: drag.initial.anchorIsStart,
        )),
      );
    }
  }

  Future<void> setLocalSelection(
    TextSelection selection, {
    TextEditingValue? displayedValue,
  }) {
    final snapshot = _semanticText, source = _semanticSource;
    if (displayedValue != null && !identical(displayedValue, semanticValue)) {
      return Future<void>.value();
    }
    if (snapshot == null || source == null || !_ownsInfo(source)) {
      throw const NativeCallException(
        'unsupportedSelection',
        'No current accessible text.',
      );
    }
    final range = {
      'anchor': snapshot.positionAt(selection.baseOffset),
      'focus': snapshot.positionAt(selection.extentOffset),
    };
    return _run(() async {
      // Several platform selections can queue against the same exposed text.
      // The absolute Native positions survive selection-only changes.
      final current = document.info!;
      if (source.revision != current.revision ||
          source.fontGeneration != current.fontGeneration) {
        return;
      }
      await _settleComposition();
      await document.request('setSelection', {'selection': range});
      await _synchronize();
    });
  }

  /// Platform accessibility actions address the current native focus directly.
  Future<void> selectTextUnitAtCaret({bool sentence = false}) => _run(() async {
    await _settleComposition();
    final info = document.info!;
    final focus = info.selection?['focus'];
    if (focus == null) return;
    await document.request('executeCommand', {
      'command': {
        'command': 'selectTextUnit',
        'unit': sentence ? 'sentence' : 'word',
        'position': focus,
      },
    }, info);
    preferredX = null;
    await _synchronize();
  });

  Future<void> moveSemanticCursor({
    required bool forward,
    required bool word,
    required bool extend,
  }) => _run(() async {
    final context = _semanticText;
    if (context == null || !identical(_semanticSource, document.info)) return;
    final range = context.value.selection;
    final target = context.nextOffset(forward: forward, word: word);
    await _settleComposition();
    if (range.extentOffset == target) {
      // A bounded window can end at a paragraph boundary. Native owns the
      // next paragraph/cell and its visual order.
      await document.request('executeCommand', {
        'command': {
          'command': forward ? 'moveRight' : 'moveLeft',
          'extendSelection': extend,
        },
      });
    } else {
      await document.request('setSelection', {
        'selection': {
          'anchor': context.positionAt(extend ? range.baseOffset : target),
          'focus': context.positionAt(target),
        },
      });
    }
    await _synchronize();
  });

  Future<void> copy({bool cut = false}) => _run(() async {
    await _settleComposition();
    final checkpoint = document.info!;
    final selection = checkpoint.selection;
    final result = await document.request('copySelection');
    final payload = result['payload']! as Map;
    final plain = payload['plainText']! as String;
    final write = writeClipboard;
    if (write == null) {
      await Clipboard.setData(ClipboardData(text: plain));
    } else {
      await write(plain, payload['html'] as String?);
    }
    if (cut && write == null) {
      await document.request('cutSelection');
    } else if (cut && selection != null) {
      await document.request('replaceRange', {
        'selection': selection,
        'text': '',
      }, checkpoint);
    }
    await _synchronize();
  });

  Future<void> paste() => _run(() async {
    final read = readClipboard;
    final rich = read == null ? null : await read();
    final plain = read == null
        ? (await Clipboard.getData(Clipboard.kTextPlain))?.text
        : rich?.plain;
    final html = rich?.html;
    if (plain == null && html == null) return;
    await _settleComposition();
    final selection = document.info?.selection;
    final anchor = selection?['anchor'];
    final focus = selection?['focus'];
    var pasted = false;
    if (html != null &&
        html.isNotEmpty &&
        anchor is Map &&
        focus is Map &&
        anchor['cellPath'] is List &&
        (anchor['cellPath'] as List).isEmpty &&
        focus['cellPath'] is List &&
        (focus['cellPath'] as List).isEmpty) {
      try {
        await document.request('pasteHtml', {'html': html});
        pasted = true;
      } on NativeCallException catch (error) {
        if (plain == null ||
            plain.isEmpty ||
            !const {
              'invalidArgument',
              'unsupported',
              'requestLimit',
              'limitExceeded',
            }.contains(error.code)) {
          rethrow;
        }
      }
    }
    if (!pasted && plain != null && (read == null || plain.isNotEmpty)) {
      await document.request('pasteText', {'text': plain});
    }
    await _synchronize();
  });

  @override
  void dispose() {
    document.endEditor(editorGeneration);
    _disposed = true;
    _inputEpoch++;
    _accessibilityTimer?.cancel();
    _ime = null;
    _imeSource = null;
    caret = null;
    rectangles = const [];
    super.dispose();
  }
}
