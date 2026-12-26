import 'dart:async';
import 'dart:math' as math;

import 'package:flutter/cupertino.dart'
    show cupertinoTextSelectionHandleControls;
import 'package:flutter/gestures.dart';
import 'package:flutter/material.dart';
import 'package:flutter/rendering.dart';
import 'package:flutter/services.dart';

import 'native_document.dart';
import 'native_document_view.dart';
import 'native_editor_controller.dart';
import 'native_ffi.dart' show NativeCallException, NativeDisposedException;
import 'native_ime.dart' show nativeTextDifference;
import 'native_page_semantics.dart';
import 'native_semantic_text.dart' show NativeSemanticText;
import 'native_viewport.dart';

/// The Native page point and its Flutter global overlay anchor.
typedef NativePageContextMenu = void Function(
  int page,
  double x,
  double y,
  Offset globalPosition,
);

/// The Native cell text address whose table contains the selected word.
typedef NativeTableSelectionProperties = void Function(
  int page,
  Map<String, Object?> position,
);

typedef NativeEditorViewportBuilder = Widget Function(
  BuildContext context,
  NativeDocument document,
  int page,
  NativePageViewport viewport,
  WidgetBuilder cpuFallback,
);

/// A local typing preview anchored to a last-known native text line.
class NativeTypingPreview {
  const NativeTypingPreview({
    required this.token,
    required this.source,
    required this.page,
    required this.x,
    required this.y,
    required this.height,
    required this.text,
    required this.composing,
    this.accepted,
  });

  final Object token;
  final NativeDocumentInfo source;
  final int page;
  final double x, y, height;
  final String text;
  final bool composing;
  final NativeDocumentInfo? accepted;

  bool matchesSource(NativeDocumentInfo? info) =>
      info?.documentId == source.documentId &&
      info?.fontGeneration == source.fontGeneration;

  NativeTypingPreview accept(NativeDocumentInfo info, bool stillComposing) =>
      NativeTypingPreview(
        token: token,
        source: source,
        page: page,
        x: x,
        y: y,
        height: height,
        text: text,
        composing: stillComposing,
        accepted: info,
      );
}

/// A single-page input/semantics reference surface, over CPU or a caller's
/// external-texture viewport. Real platform IME/AT qualification is separate.
class NativeEditorView extends StatefulWidget {
  const NativeEditorView({
    super.key,
    required this.document,
    this.page = 0,
    this.viewportBuilder,
    this.onControllerChanged,

    this.pageViewports,
    this.backgroundBuilder,
    this.onCaretChanged,
    this.onCaretIntent,
    this.onSelectionDragY,
    this.allowTouchCaret,
    this.onTypingPreview,
    this.paintedTypingToken,
    this.touchNavigation = false,
    this.onPagePoint,
    this.onPageContextMenu,
    this.onTableSelectionProperties,
    this.readClipboard,
    this.writeClipboard,
  });
  final NativeDocument document;
  final int page;
  final NativeEditorViewportBuilder? viewportBuilder;

  /// Observe the view-owned editor to drain accepted input before host actions.
  /// The host must not dispose it. Null means it is being detached or replaced.
  final ValueChanged<NativeEditorController?>? onControllerChanged;

  /// Placements supplied by one multi-page viewport owner. This widget owns
  /// input only; [backgroundBuilder] must supply that owner's rendered pages.
  final Map<int, NativePageViewport>? pageViewports;
  final WidgetBuilder? backgroundBuilder;
  final ValueChanged<Map<String, Object?>?>? onCaretChanged;
  final VoidCallback? onCaretIntent;

  /// The finger's viewport Y during a selection handle drag, or null when it ends.
  final ValueChanged<double?>? onSelectionDragY;
  final bool Function()? allowTouchCaret;
  final ValueChanged<NativeTypingPreview?>? onTypingPreview;
  final Object? paintedTypingToken;
  final bool touchNavigation;
  final void Function(int page, double x, double y)? onPagePoint;

  /// Secondary click on a page, or touch long press on an object.
  final NativePageContextMenu? onPageContextMenu;

  /// Adds a properties action to the touch selection menu of an editable table.
  final NativeTableSelectionProperties? onTableSelectionProperties;
  final NativeClipboardReader? readClipboard;
  final NativeClipboardWriter? writeClipboard;
  @override
  State<NativeEditorView> createState() => _NativeEditorViewState();
}

class _NativeEditorViewState extends State<NativeEditorView>
    with TextInputClient, DeltaTextInputClient {
  static final _inlineLineBreak = RegExp(r'[\r\n\t\u2028\u2029]');
  final _focus = FocusNode();
  final _selectionMenu = ContextMenuController();
  bool _selectionMenuRequested = false;
  bool _selectionMenuScheduled = false;
  int _selectionMenuEpoch = 0;
  (NativeDocumentInfo, Offset, Offset, bool)? _selectionMenuPlacement;
  NativeEditorController? _editor;
  TextInputConnection? _connection;
  TextEditingValue? _platformValue;
  _InputRequest _inputRequest = _InputRequest.none;
  StreamSubscription<NativeDocumentInfo>? _changes;
  NativePageSize? _page;
  NativePageViewport? _geometry;
  Object? _error;
  int _binding = 0, _caretNotification = 0;
  int? _boundDocument;
  Size _size = Size.zero;
  Object? _dragTicket;
  ({int id, Object token, bool mouse})? _pointerDrag;
  ({Offset point, Object token, Object? word, bool mouse})? _dragLatest;
  (PointerDeviceKind, int, Offset)? _previousTap;
  Timer? _tapWindow;
  Object? _wordDrag;
  bool _wantsSelectionHandles = false;
  NativeDocumentInfo? _handleGeometryRequestedFor;
  NativeSelectionHandles? _selectionHandles;
  (NativeDocumentInfo, int)? _selectedTable;
  _SelectionHandleDrag? _handleDrag;
  NativeTypingPreview? _typingPreview;
  int? _typingOffset;

  @override
  void initState() {
    super.initState();
    _focus.addListener(_focusChanged);
    _listen();
  }

  void _listen() {
    _changes = widget.document.changes.listen((info) {
      if (info.documentId != _boundDocument) unawaited(_bind());
    });
    unawaited(_bind());
  }

  Future<void> _bind() async {
    final binding = ++_binding;
    _boundDocument = widget.document.info?.documentId;
    _closeInput();
    _typingPreview = null;
    _typingOffset = null;
    _dragTicket = null;
    _dragLatest = null;
    _pointerDrag = null;
    _clearTap();
    _wordDrag = null;
    _wantsSelectionHandles = false;
    _selectionHandles = null;
    _handleGeometryRequestedFor = null;
    _selectedTable = null;
    _dismissSelectionMenu();
    _endHandleDrag();
    final old = _editor;
    if (old != null) widget.onControllerChanged?.call(null);
    old?.removeListener(_changed);
    old?.dispose();
    _editor = null;
    _page = null;
    if (_boundDocument == null || !mounted || widget.document.isDisposed) {
      return;
    }
    final editor = NativeEditorController(
      widget.document,
      readClipboard: widget.readClipboard,
      writeClipboard: widget.writeClipboard,
      requestKeyboard: () {
        if (!mounted) return;
        _caretIntent();
        _requestKeyboard();
      },
    );
    _editor = editor;
    editor.addListener(_changed);
    try {
      final page = widget.pageViewports == null
          ? await widget.document.pageSize(widget.page)
          : null;
      if (!mounted || binding != _binding) return;
      setState(() {
        _page = page;
        _error = null;
      });
      await editor.initialize(
        page: widget.touchNavigation ? widget.page : null,
      );
      if (!mounted || binding != _binding) return;
      widget.onControllerChanged?.call(editor);
      _openInput();
    } catch (error) {
      if (mounted && binding == _binding) {
        setState(() {
          _error = error;
        });
      }
    }
  }

  void _changed() {
    if (!mounted) return;
    final editor = _editor;
    setState(() {
      _error = editor?.error;
    });
    if (editor?.ready == true) {
      _openInput();
      if (editor!.pending == 0) _syncPlatformValue(editor.value);
    } else {
      _closeInput();
    }
    _refreshSelectionHandles();
    // Native selection geometry remains valid without a paragraph IME context.
    // Only the latest settled owner may deliver it after this frame's layout.
    final binding = _binding, notification = ++_caretNotification;
    final document = widget.document, info = document.info;
    if (editor == null || info == null) return;
    WidgetsBinding.instance.addPostFrameCallback((_) {
      final current = document.info;
      if (!mounted ||
          binding != _binding ||
          notification != _caretNotification ||
          !identical(document, widget.document) ||
          !identical(editor, _editor) ||
          document.isDisposed ||
          document.editorGeneration != editor.editorGeneration ||
          current == null ||
          current.documentId != editor.documentId ||
          current.documentId != info.documentId ||
          current.revision != info.revision ||
          current.fontGeneration != info.fontGeneration ||
          editor.pending != 0) {
        return;
      }
      widget.onCaretChanged?.call(editor.caret);
      _inputGeometry();
    });
  }

  void _refreshSelectionHandles() {
    final editor = _editor, info = widget.document.info;
    final drag = _handleDrag;
    if (drag != null &&
        (editor?.hasNativeSelection != true ||
            !drag.editor.isSelectionHandleDragActive(drag.token))) {
      _dismissSelectionMenu();
      _endHandleDrag();
    }
    if (!_wantsSelectionHandles ||
        !_focus.hasFocus ||
        editor == null ||
        !editor.hasNativeSelection ||
        info == null) {
      _selectionHandles = null;
      _handleGeometryRequestedFor = null;
      if (editor?.pending == 0 && !editor!.hasNativeSelection) {
        _dismissSelectionMenu();
      }
      return;
    }
    if (editor.pending != 0 || identical(_handleGeometryRequestedFor, info)) {
      return;
    }
    _handleGeometryRequestedFor = info;
    bool current() =>
        mounted &&
        identical(editor, _editor) &&
        identical(info, widget.document.info) &&
        identical(info, _handleGeometryRequestedFor);
    unawaited(
      editor.selectionHandleGeometry().then<void>(
        (geometry) {
          if (current()) setState(() => _selectionHandles = geometry);
        },
        onError: (Object error, StackTrace stack) {
          if (current() && _selectionHandles != null) {
            setState(() => _selectionHandles = null);
          }
        },
      ),
    );
  }

  void _dismissSelectionMenu() {
    ++_selectionMenuEpoch;
    _selectionMenuRequested = false;
    _selectionMenuPlacement = null;
    _selectionMenu.remove();
  }

  void _scheduleSelectionMenu() {
    if (!_selectionMenuRequested || _selectionMenuScheduled) return;
    _selectionMenuScheduled = true;
    WidgetsBinding.instance.addPostFrameCallback((_) {
      _selectionMenuScheduled = false;
      if (mounted) _updateSelectionMenu();
    });
    WidgetsBinding.instance.ensureVisualUpdate();
  }

  void _updateSelectionMenu() {
    final editor = _editor, handles = _selectionHandles;
    if (!_selectionMenuRequested ||
        !_focus.hasFocus ||
        _wordDrag != null ||
        _handleDrag != null ||
        editor == null ||
        editor.pending != 0 ||
        handles == null ||
        !identical(handles.source, widget.document.info) ||
        Overlay.maybeOf(context, rootOverlay: true) == null) {
      _selectionMenu.remove();
      return;
    }
    final box = context.findRenderObject();
    if (box is! RenderBox || !box.hasSize) return;
    final viewport = Offset.zero & box.size;
    Rect? bounds;
    void include(Rect? rect) {
      if (rect == null || !viewport.overlaps(rect)) return;
      final visible = viewport.intersect(rect);
      bounds = bounds?.expandToInclude(visible) ?? visible;
    }

    for (final caret in [handles.anchor, handles.focus]) {
      include(_geometryFor(caret['page'] as int)?.caret(caret));
    }
    if (bounds == null) {
      // A selection may span every visible line, with both ends offscreen.
      for (final region in editor.rectangles) {
        include(
          _geometryFor(region['page'] as int)
              ?.rectangle(region['bounds']! as Map),
        );
      }
    }
    final visible = bounds;
    if (visible == null) {
      _selectionMenu.remove();
      return;
    }
    final above = box.localToGlobal(visible.topCenter);
    final below = box.localToGlobal(visible.bottomCenter);
    final selection = handles.source.selection!;
    final focus = selection['focus']! as Map;
    final page = handles.focus['page']! as int;
    final table = _selectedTable;
    final hasTable =
        widget.onTableSelectionProperties != null &&
        table != null &&
        table.$2 == page &&
        table.$1.documentId == handles.source.documentId &&
        table.$1.revision == handles.source.revision &&
        table.$1.fontGeneration == handles.source.fontGeneration &&
        NativeSemanticText.sameContainer(
          table.$1.selection!['focus'] as Map,
          focus,
        );
    final placement = (handles.source, above, below, hasTable);
    if (_selectionMenu.isShown && _selectionMenuPlacement == placement) return;
    _selectionMenuPlacement = placement;

    final menuEpoch = _selectionMenuEpoch;
    ContextMenuButtonItem button(
      ContextMenuButtonType type,
      String label,
      Future<void> Function() perform, {
      bool revealCaret = true,
    }) => ContextMenuButtonItem(
      type: type,
      label: label,
      onPressed: () {
        if (menuEpoch != _selectionMenuEpoch) return;
        _dismissSelectionMenu();
        if (!mounted ||
            !identical(editor, _editor) ||
            !identical(handles.source, widget.document.info) ||
            editor.pending != 0) {
          return;
        }
        if (revealCaret) _caretIntent();
        _perform(perform);
      },
    );

    _selectionMenu.show(
      context: context,
      contextMenuBuilder: (_) => TapRegion(
        onTapOutside: (_) => _dismissSelectionMenu(),
        child: AdaptiveTextSelectionToolbar.buttonItems(
          anchors: TextSelectionToolbarAnchors(
            primaryAnchor: above,
            secondaryAnchor: below,
          ),
          buttonItems: [
            button(
              ContextMenuButtonType.cut,
              '잘라내기',
              () => editor.copy(cut: true),
            ),
            button(
              ContextMenuButtonType.copy,
              '복사',
              editor.copy,
              revealCaret: false,
            ),
            button(ContextMenuButtonType.paste, '붙여넣기', editor.paste),
            button(
              ContextMenuButtonType.selectAll,
              '전체 선택',
              () => editor.command('selectAll'),
            ),
            if (hasTable)
              button(
                ContextMenuButtonType.custom,
                '표 속성',
                () async => widget.onTableSelectionProperties?.call(
                  page,
                  Map<String, Object?>.from(focus),
                ),
                revealCaret: false,
              ),
          ],
        ),
      ),
    );
  }

  void _startHandleDrag(
    NativeEditorController editor,
    NativeSelectionHandles handles,
    bool anchor,
    Rect caret,
    DragStartDetails details,
  ) {
    final box = context.findRenderObject();
    if (_handleDrag != null ||
        box is! RenderBox ||
        !identical(editor, _editor)) {
      return;
    }
    final token = editor.beginSelectionHandleDrag(handles, anchor: anchor);
    if (token == null) return;
    _dismissSelectionMenu();
    _clearTyping();
    _clearTap();
    final offset = caret.centerLeft - box.globalToLocal(details.globalPosition);
    _handleDrag = _SelectionHandleDrag(
      editor,
      token,
      anchor,
      offset,
      handles,
      caret,
    );
  }

  void _moveHandle(bool anchor, DragUpdateDetails details) {
    final drag = _handleDrag;
    if (drag == null || drag.anchor != anchor || drag.finishing) return;
    drag.pointer = details.globalPosition;
    final box = context.findRenderObject();
    if (box is RenderBox) {
      widget.onSelectionDragY?.call(
        box.globalToLocal(details.globalPosition).dy,
      );
    }
    _queueHandleHit(drag);
  }

  void _queueHandleHit(_SelectionHandleDrag drag) {
    drag.latest = drag.pointer;
    if (drag.latest != null && !drag.pending) {
      _perform(() => _flushHandleDrag(drag));
    }
  }

  void _resampleHandleAfterLayout(_SelectionHandleDrag? drag) {
    if (drag == null ||
        !identical(_handleDrag, drag) ||
        drag.finishing ||
        widget.onSelectionDragY == null) {
      return;
    }
    // A stationary finger needs a new hit after scrolling. Limit these
    // layout-driven hits to about 30/s and let pointer moves use the FIFO.
    final frame = WidgetsBinding.instance.currentFrameTimeStamp;
    final previous = drag.lastViewportHit;
    if (previous != null &&
        frame - previous < const Duration(milliseconds: 32)) {
      return;
    }
    drag.lastViewportHit = frame;
    _queueHandleHit(drag);
  }

  Future<void> _flushHandleDrag(_SelectionHandleDrag drag) async {
    drag.pending = true;
    try {
      while (identical(_handleDrag, drag)) {
        if (!mounted) break;
        final global = drag.latest;
        drag.latest = null;
        if (global == null) break;
        final box = context.findRenderObject();
        if (box is! RenderBox) break;
        final grip = box.globalToLocal(global) + drag.offset;
        final local = widget.onSelectionDragY == null
            ? grip
            : Offset(
                grip.dx,
                grip.dy.clamp(0.0, math.max(0.0, _size.height - 1)),
              );
        final page = _pageAt(local);
        final geometry = page == null ? null : _geometryFor(page);
        if (page == null || geometry == null) continue;
        final native = geometry.toNative(local);
        final hit = (page, native);
        if (drag.lastHit == hit) continue;
        drag.lastHit = hit;
        await drag.editor.dragSelectionHandle(
          drag.token,
          page,
          native.dx,
          native.dy,
        );
      }
    } catch (_) {
      if (identical(_handleDrag, drag)) {
        _dismissSelectionMenu();
        _endHandleDrag();
      }
      rethrow;
    } finally {
      drag.pending = false;
      if (identical(_handleDrag, drag) && drag.finishing) _endHandleDrag();
    }
  }

  void _finishHandle(bool anchor, {bool cancelled = false}) {
    final drag = _handleDrag;
    if (drag == null || drag.anchor != anchor) return;
    if (cancelled) {
      _dismissSelectionMenu();
      _endHandleDrag();
      return;
    }
    drag.finishing = true;
    _selectionMenuRequested = true;
    widget.onSelectionDragY?.call(null);
    if (widget.onSelectionDragY != null) _queueHandleHit(drag);
    if (!drag.pending) _endHandleDrag();
  }

  void _endHandleDrag() {
    final drag = _handleDrag;
    _handleDrag = null;
    if (drag != null) {
      if (!drag.finishing) widget.onSelectionDragY?.call(null);
      drag.editor.endSelectionHandleDrag(drag.token);
      if (drag.finishing) _scheduleSelectionMenu();
    }
  }

  Iterable<Widget> _selectionHandleWidgets(
    BuildContext context,
    NativeEditorController? editor,
  ) sync* {
    final drag = _handleDrag;
    final handles = _selectionHandles ?? drag?.handles;
    if (!widget.touchNavigation ||
        !_focus.hasFocus ||
        !_wantsSelectionHandles ||
        editor == null ||
        handles == null ||
        (!identical(handles.source, widget.document.info) &&
            _handleDrag == null)) {
      return;
    }
    final platform = Theme.of(context).platform;
    final cupertino =
        platform == TargetPlatform.iOS || platform == TargetPlatform.macOS;
    final controls = cupertino
        ? cupertinoTextSelectionHandleControls
        : materialTextSelectionHandleControls;
    final viewport = Offset.zero & _size;
    for (final anchor in [true, false]) {
      final caret = anchor ? handles.anchor : handles.focus;
      final measured = _geometryFor(caret['page'] as int)?.caret(caret);
      final visible = measured != null && viewport.overlaps(measured);
      // A scroll may carry the old endpoint out of view before the next
      // native hit returns. Keep the active recognizer under its original key.
      final rect = visible
          ? measured
          : (drag?.anchor == anchor ? drag?.caret : null);
      if (rect == null) continue;
      final start = anchor == handles.anchorIsStart;
      final type = start
          ? TextSelectionHandleType.left
          : TextSelectionHandleType.right;
      final visualSize = controls.getHandleSize(rect.height);
      final visualOrigin =
          rect.bottomLeft - controls.getHandleAnchor(type, rect.height);
      final knob =
          visualOrigin +
          Offset(
            visualSize.width / 2,
            cupertino
                ? (start ? 6 : visualSize.height - 6)
                : visualSize.height / 2,
          );
      final target = Rect.fromCenter(center: knob, width: 44, height: 44);
      yield Positioned.fromRect(
        key: ValueKey(anchor),
        rect: target,
        child: ExcludeSemantics(
          child: Listener(
            // An accepted pan reports a raw cancellation as onPanEnd.
            // Clear its Native token before that callback can flush.
            onPointerCancel: (event) {
              if (event.kind == PointerDeviceKind.touch) {
                _finishHandle(anchor, cancelled: true);
              }
            },
            child: GestureDetector(
              key: ValueKey(
                start
                    ? 'nativeSelectionStartHandle'
                    : 'nativeSelectionEndHandle',
              ),
              supportedDevices: const {PointerDeviceKind.touch},
              behavior: visible
                  ? HitTestBehavior.opaque
                  : HitTestBehavior.deferToChild,
              dragStartBehavior: DragStartBehavior.down,
              onPanStart: (details) =>
                  _startHandleDrag(editor, handles, anchor, rect, details),
              onPanUpdate: (details) => _moveHandle(anchor, details),
              onPanEnd: (_) => _finishHandle(anchor),
              onPanCancel: () => _finishHandle(anchor, cancelled: true),
              child: Stack(
                clipBehavior: Clip.none,
                children: [
                  if (visible)
                    Positioned(
                      left: visualOrigin.dx - target.left,
                      top: visualOrigin.dy - target.top,
                      child: IgnorePointer(
                        child: controls.buildHandle(context, type, rect.height),
                      ),
                    ),
                ],
              ),
            ),
          ),
        ),
      );
    }
  }

  void _perform(Future<void> Function() action) {
    try {
      unawaited(
        action().catchError((Object error, StackTrace stack) {
          if (mounted) {
            setState(() {
              _error = error;
            });
          }
        }),
      );
    } catch (error) {
      if (mounted) {
        setState(() {
          _error = error;
        });
      }
    }
  }

  void _requestKeyboard() {
    _inputRequest = _InputRequest.keyboard;
    if (!_focus.hasFocus) _focus.requestFocus();
    _openInput(showAttached: true);
  }

  void _focusForMouseSelection() {
    _inputRequest = _InputRequest.attach;
    if (!_focus.hasFocus) _focus.requestFocus();
    _openInput();
  }

  void _openInput({bool showAttached = false}) {
    final editor = _editor;
    if (_inputRequest == _InputRequest.none ||
        !_focus.hasFocus ||
        editor == null ||
        !editor.ready) {
      return;
    }
    final existing = _connection;
    if (existing != null && existing.attached) {
      // Android Back can hide the keyboard while leaving the client attached.
      if (showAttached) existing.show();
      return;
    }
    final connection = _connection = TextInput.attach(
      this,
      const TextInputConfiguration(
        inputType: TextInputType.multiline,
        inputAction: TextInputAction.newline,
        enableDeltaModel: true,
        autocorrect: false,
        enableSuggestions: false,
      ),
    );
    _platformValue = null;
    _syncPlatformValue(editor.value);
    if (_inputRequest == _InputRequest.keyboard) connection.show();
    _inputGeometry();
  }

  void _closeInput() {
    _connection?.close();
    _connection = null;
    _platformValue = null;
  }

  void _syncPlatformValue(TextEditingValue value) {
    final connection = _connection;
    if (connection == null || !connection.attached || value == _platformValue) {
      return;
    }
    connection.setEditingState(value);
    _platformValue = value;
  }

  void _focusChanged() {
    if (_focus.hasFocus) {
      if (_inputRequest == _InputRequest.none) {
        _inputRequest = _InputRequest.keyboard;
      }
      _openInput();
    } else {
      _inputRequest = _InputRequest.none;
      _dismissSelectionMenu();
      _endHandleDrag();
      _closeInput();
      final editor = _editor;
      if (editor != null) _perform(editor.focusLost);
    }
    _refreshSelectionHandles();
    if (mounted) setState(() {});
  }

  void _inputGeometry() {
    final connection = _connection;
    final caret = _editor?.caret;
    final geometry = caret == null
        ? _geometry
        : _geometryFor(caret['page'] as int);
    final box = context.findRenderObject();
    if (connection == null ||
        !connection.attached ||
        geometry == null ||
        box is! RenderBox ||
        !box.hasSize) {
      return;
    }
    connection.setEditableSizeAndTransform(box.size, box.getTransformTo(null));
    if (caret != null) {
      final rect = geometry.caret(caret);
      connection.setCaretRect(rect);
      if (_editor!.value.composing.isValid) connection.setComposingRect(rect);
    }
  }

  KeyEventResult _key(FocusNode node, KeyEvent event) {
    if (event is! KeyDownEvent && event is! KeyRepeatEvent) {
      return KeyEventResult.ignored;
    }
    final editor = _editor;
    if (editor == null) return KeyEventResult.ignored;
    final keyboard = HardwareKeyboard.instance;
    final shortcut =
        (keyboard.isControlPressed || keyboard.isMetaPressed) &&
        !keyboard.isAltPressed;
    if (shortcut) {
      final key = event.logicalKey;
      if (key == LogicalKeyboardKey.keyC) {
        _perform(editor.copy);
      } else if (key == LogicalKeyboardKey.keyX) {
        _caretIntent();
        _perform(() => editor.copy(cut: true));
      } else if (key == LogicalKeyboardKey.keyV) {
        _caretIntent();
        _perform(editor.paste);
      } else if (key == LogicalKeyboardKey.keyA) {
        _caretIntent();
        _perform(() => editor.command('selectAll'));
      } else if (key == LogicalKeyboardKey.keyZ) {
        _caretIntent();
        _perform(
          () => editor.command(keyboard.isShiftPressed ? 'redo' : 'undo'),
        );
      } else if (key == LogicalKeyboardKey.keyY) {
        _caretIntent();
        _perform(() => editor.command('redo'));
      } else {
        return KeyEventResult.ignored;
      }
      _dismissSelectionMenu();
      return KeyEventResult.handled;
    }
    if (event.logicalKey == LogicalKeyboardKey.escape) {
      _dismissSelectionMenu();
      _clearTyping();
      _perform(() => editor.focusLost(cancel: true));
      return KeyEventResult.handled;
    }
    // Let the platform IME own editing keys while composing; handling them here
    // as native document commands would apply the same input twice.
    if (editor.value.composing.isValid && !editor.value.composing.isCollapsed) {
      return KeyEventResult.ignored;
    }
    final command = {
      LogicalKeyboardKey.arrowLeft: 'moveLeft',
      LogicalKeyboardKey.arrowRight: 'moveRight',
      LogicalKeyboardKey.arrowUp: 'moveUp',
      LogicalKeyboardKey.arrowDown: 'moveDown',
      LogicalKeyboardKey.home: 'home',
      LogicalKeyboardKey.end: 'end',
      LogicalKeyboardKey.backspace: 'deleteBackward',
      LogicalKeyboardKey.delete: 'deleteForward',
      LogicalKeyboardKey.enter: 'splitParagraph',
    }[event.logicalKey];
    if (command == null) return KeyEventResult.ignored;
    _dismissSelectionMenu();
    _keyCommand(editor, command, extend: keyboard.isShiftPressed);
    return KeyEventResult.handled;
  }

  void _keyCommand(
    NativeEditorController editor,
    String command, {
    bool extend = false,
  }) {
    _caretIntent();
    if (command == 'splitParagraph' && widget.onTypingPreview != null) {
      _perform(
        () => _applyTyping(
          editor,
          (onApplied) =>
              editor.command(command, extend: extend, onApplied: onApplied),
          paragraphBreak: true,
        ),
      );
    } else {
      _perform(() => editor.command(command, extend: extend));
    }
  }

  NativePageViewport? _geometryFor(int page) => widget.pageViewports == null
      ? (page == widget.page ? _geometry : null)
      : widget.pageViewports![page];

  int? _pageAt(Offset local) {
    final placements = widget.pageViewports;
    if (placements != null) {
      for (final entry in placements.entries) {
        if (entry.value.pageBounds.contains(local)) return entry.key;
      }
      return null;
    }
    return _geometry?.pageBounds.contains(local) == true ? widget.page : null;
  }

  void _secondaryTap(TapUpDetails event) {
    _clearTap();
    final page = _pageAt(event.localPosition);
    if (page == null || _editor == null) return;
    final point = _geometryFor(page)!.toNative(event.localPosition);
    widget.onPageContextMenu?.call(
      page,
      point.dx,
      point.dy,
      event.globalPosition,
    );
  }

  Future<void> _checkSelectedTable(
    NativeEditorController editor,
    int page,
    Offset point,
    int menuEpoch,
  ) async {
    final document = editor.document, source = editor.document.info!;
    final focus = source.selection?['focus'];
    if (!source.editing ||
        document.transport.capabilities['tableObjectProperties'] != true ||
        focus is! Map ||
        (focus['cellPath'] as List).length != 1) {
      return;
    }
    try {
      final reply = await document.request('tableObject', {
        'page': page,
        'position': focus,
      }, source);
      if (!mounted ||
          !identical(editor, _editor) ||
          !identical(source, document.info) ||
          menuEpoch != _selectionMenuEpoch ||
          reply['page'] != page) {
        return;
      }
      final table = reply['table'];
      if (table is! Map || table['editable'] != true) return;
      final bounds = table['bounds'];
      if (bounds is! Map) return;
      // Text hits snap to the nearest cell even when the finger is in the margin.
      final rect = Rect.fromLTWH(
        (bounds['x'] as num).toDouble(),
        (bounds['y'] as num).toDouble(),
        (bounds['width'] as num).toDouble(),
        (bounds['height'] as num).toDouble(),
      );
      if (rect.contains(point)) {
        _selectedTable = (source, page);
        _scheduleSelectionMenu();
      }
    } on NativeCallException {
      // Object properties are optional. The existing text range stays usable.
    } on NativeDisposedException {
      // Its host has closed or replaced the document.
    }
  }

  void _point(
    Offset local, {
    bool extend = false,
    bool selectWord = false,
    Object? wordDrag,
    Object? pointerDrag,
    bool keyboard = false,
    bool mouseSelection = false,
    bool showSelectionHandles = false,
    Offset? objectMenuAnchor,
  }) {
    final page = _pageAt(local), editor = _editor;
    if (page == null || editor == null) return;
    final geometry = _geometryFor(page);
    if (geometry == null) return;
    final point = geometry.toNative(local);
    if (!extend) {
      _selectedTable = null;
      widget.onPagePoint?.call(page, point.dx, point.dy);
    }
    final menuEpoch = _selectionMenuEpoch;
    final source = widget.document.info;
    bool currentPoint() =>
        mounted &&
        identical(editor, _editor) &&
        identical(source, widget.document.info) &&
        menuEpoch == _selectionMenuEpoch &&
        _pageAt(local) == page &&
        _geometryFor(page)?.toNative(local) == point;
    final objectMenu =
        objectMenuAnchor != null && widget.onPageContextMenu != null;
    void objectHit() {
      _wordDrag = null;
      widget.onPageContextMenu?.call(
        page,
        point.dx,
        point.dy,
        objectMenuAnchor!,
      );
    }

    void placed() {
      if (!mounted || !identical(_editor, editor)) return;
      if (!extend) {
        _wantsSelectionHandles = showSelectionHandles;
        _endHandleDrag();
        if (showSelectionHandles && menuEpoch == _selectionMenuEpoch) {
          _selectionMenuRequested = true;
          if (widget.onTableSelectionProperties != null) {
            unawaited(_checkSelectedTable(editor, page, point, menuEpoch));
          }
          _scheduleSelectionMenu();
        }
      }
      if (mouseSelection) {
        _clearTyping();
        _focusForMouseSelection();
      } else {
        _caretIntent();
      }
      if (keyboard) {
        _requestKeyboard();
      } else if (selectWord) {
        _focus.requestFocus();
      }
    }

    _perform(
      () => selectWord
          ? editor.selectWordAt(
              page,
              point.dx,
              point.dy,
              wordDrag: wordDrag,
              onTextHit: placed,
              onObjectHit: objectMenu ? objectHit : null,
              stillCurrent: objectMenu ? currentPoint : null,
            )
          : editor.point(
              page,
              point.dx,
              point.dy,
              extend: extend,
              pointerDrag: pointerDrag,
              onTextHit: placed,
            ),
    );
  }

  void _touchPoint(Offset local) {
    if (widget.allowTouchCaret?.call() == false || _pageAt(local) == null) {
      return;
    }
    _point(local, keyboard: true);
  }

  void _clearTap() {
    _tapWindow?.cancel();
    _tapWindow = null;
    _previousTap = null;
  }

  void _tap(TapUpDetails event) {
    final previous = _previousTap;
    _clearTap();
    final touch = event.kind == PointerDeviceKind.touch;
    if (touch && widget.allowTouchCaret?.call() == false) return;
    final page = _pageAt(event.localPosition);
    if (page == null) return;
    final current = (event.kind, page, event.localPosition);
    final tolerance = touch ? kTouchSlop : kPrecisePointerPanSlop * 2;
    if (previous != null &&
        (current.$1, current.$2) == (previous.$1, previous.$2) &&
        (current.$3 - previous.$3).distanceSquared <= tolerance * tolerance) {
      _point(
        event.localPosition,
        selectWord: true,
        showSelectionHandles: touch,
      );
      return;
    }
    _previousTap = current;
    _tapWindow = Timer(kDoubleTapTimeout, _clearTap);
    if (touch) _touchPoint(event.localPosition);
  }

  void _startWordSelection(LongPressStartDetails event) {
    _clearTap();
    if (widget.allowTouchCaret?.call() == false ||
        _pageAt(event.localPosition) == null) {
      return;
    }
    _wordDrag = Object();
    _point(
      event.localPosition,
      selectWord: true,
      wordDrag: _wordDrag,
      showSelectionHandles: true,
      objectMenuAnchor: event.globalPosition,
    );
  }

  void _drag(
    Offset local,
    Object pointerDrag, {
    Object? wordDrag,
    bool mouseSelection = false,
  }) {
    final latestPoint = (
      point: local,
      token: pointerDrag,
      word: wordDrag,
      mouse: mouseSelection,
    );
    _dragLatest = latestPoint;
    if (_dragTicket != null) return;
    final ticket = Object();
    _dragTicket = ticket;
    final binding = _binding;
    final editor = _editor;
    final page = _pageAt(local);
    final geometry = page == null ? null : _geometryFor(page);
    if (editor == null || geometry == null || page == null) {
      _dragTicket = null;
      return;
    }
    final point = geometry.toNative(local);
    _perform(() async {
      try {
        await editor.point(
          page,
          point.dx,
          point.dy,
          extend: true,
          wordDrag: wordDrag,
          pointerDrag: pointerDrag,
          onTextHit: mouseSelection
              ? null
              : () {
                  if (mounted && binding == _binding) _caretIntent();
                },
        );
      } finally {
        if (identical(_dragTicket, ticket)) {
          _dragTicket = null;
          final latest = _dragLatest;
          _dragLatest = null;
          if (mounted &&
              binding == _binding &&
              latest != null &&
              latest != latestPoint) {
            _drag(
              latest.point,
              latest.token,
              wordDrag: latest.word,
              mouseSelection: latest.mouse,
            );
          }
        }
      }
    });
  }

  @override
  Widget build(BuildContext context) => LayoutBuilder(
    builder: (context, constraints) {
      if ((widget.pageViewports == null) !=
          (widget.backgroundBuilder == null)) {
        throw ArgumentError(
          'A document viewport needs both placements and its background.',
        );
      }
      _size = Size(constraints.maxWidth, constraints.maxHeight);
      final page = _page;
      final geometry = widget.pageViewports != null
          ? widget.pageViewports![widget.page]
          : page == null || !_size.isFinite || _size.isEmpty
          ? null
          : NativePageViewport.fit(page, _size);
      _geometry = geometry;
      _scheduleSelectionMenu();
      Widget cpuFallback(BuildContext context) =>
          NativeDocumentView(document: widget.document, page: widget.page);
      final Widget background;
      if (widget.backgroundBuilder != null) {
        background = widget.backgroundBuilder!(context);
      } else if (geometry != null && widget.viewportBuilder != null) {
        background = widget.viewportBuilder!(
          context,
          widget.document,
          widget.page,
          geometry,
          cpuFallback,
        );
      } else {
        background = cpuFallback(context);
      }
      final editor = _editor;
      final semanticValue = editor?.semanticValue;
      final selected = editor?.hasNativeSelection == true;
      final canSelectUnit =
          semanticValue != null &&
          widget.document.transport.capabilities['textUnitSelection'] == true;
      void selectUnit({bool sentence = false}) {
        _caretIntent();
        _perform(() => editor!.selectTextUnitAtCaret(sentence: sentence));
      }

      void move(bool forward, bool word, bool extend) {
        _caretIntent();
        _perform(
          () => editor!.moveSemanticCursor(
            forward: forward,
            word: word,
            extend: extend,
          ),
        );
      }

      final semantics = editor?.semantics;
      // The paged view exposes the text of the visible pages itself.
      final pageText =
          widget.pageViewports != null &&
          NativePageSemantics.supports(widget.document);
      final nodes = pageText
          ? const []
          : (semantics?['nodes'] as List?) ?? const [];
      final body = nodes
          .take(64)
          .map((node) => (node as Map)['text']! as String)
          .join('\n');
      return Focus(
        focusNode: _focus,
        onKeyEvent: _key,
        child: Semantics(
          container: true,
          label: pageText
              ? '문서 편집'
              : semantics?['complete'] == true && semantics?['range'] == null
              ? '문서 본문'
              : '문서 본문 일부',
          value: body,
          child: Semantics(
            container: true,
            textField: true,
            multiline: true,
            label: editor?.ready == true || !selected ? '현재 문단 입력' : '선택한 텍스트',
            focused: _focus.hasFocus,
            readOnly: editor?.ready != true,
            value: semanticValue?.text ?? '',
            focusable: true,
            onTap: editor?.ready == true ? _requestKeyboard : null,
            onLongPress: canSelectUnit ? selectUnit : null,
            customSemanticsActions: canSelectUnit
                ? {
                    const CustomSemanticsAction(label: '문장 선택'): () =>
                        selectUnit(sentence: true),
                  }
                : null,
            onCopy: selected ? () => _perform(editor!.copy) : null,
            onCut: selected
                ? () => _perform(() => editor!.copy(cut: true))
                : null,
            onPaste: editor?.ready == true || selected
                ? () => _perform(editor!.paste)
                : null,
            onMoveCursorForwardByCharacter: semanticValue == null
                ? null
                : (extend) => move(true, false, extend),
            onMoveCursorBackwardByCharacter: semanticValue == null
                ? null
                : (extend) => move(false, false, extend),
            onSetSelection: semanticValue != null
                ? (selection) => _perform(
                    () => editor!.setLocalSelection(
                      selection,
                      displayedValue: semanticValue,
                    ),
                  )
                : null,
            onSetText: editor?.ready == true
                ? (text) => _perform(
                    () => editor!.setEditingValue(
                      TextEditingValue(
                        text: text,
                        selection: TextSelection.collapsed(offset: text.length),
                      ),
                    ),
                  )
                : null,
            child: _SelectionSemantics(
              selection: semanticValue?.selection,
              forwardWord: semanticValue == null
                  ? null
                  : (extend) => move(true, true, extend),
              backwardWord: semanticValue == null
                  ? null
                  : (extend) => move(false, true, extend),
              child: Stack(
                fit: StackFit.expand,
                children: [
                  RawGestureDetector(
                    excludeFromSemantics: true,
                    gestures: {
                      TapGestureRecognizer:
                          GestureRecognizerFactoryWithHandlers<
                            TapGestureRecognizer
                          >(
                            TapGestureRecognizer.new,
                            (recognizer) => recognizer
                              ..supportedDevices = {
                                PointerDeviceKind.mouse,
                                if (widget.touchNavigation)
                                  PointerDeviceKind.touch,
                              }
                              ..onSecondaryTapUp =
                                  widget.onPageContextMenu == null
                                  ? null
                                  : _secondaryTap
                              ..onTapUp = _tap
                              ..onTapCancel = _clearTap,
                          ),
                      if (widget.touchNavigation)
                        LongPressGestureRecognizer:
                            GestureRecognizerFactoryWithHandlers<
                              LongPressGestureRecognizer
                            >(
                              () => LongPressGestureRecognizer(
                                supportedDevices: const {
                                  PointerDeviceKind.touch,
                                },
                              ),
                              (recognizer) => recognizer
                                ..onLongPressStart = _startWordSelection
                                ..onLongPressMoveUpdate = (event) {
                                  final drag = _wordDrag;
                                  if (drag != null) {
                                    _drag(
                                      event.localPosition,
                                      drag,
                                      wordDrag: drag,
                                    );
                                  }
                                }
                                ..onLongPressEnd = (_) {
                                  _wordDrag = null;
                                  _scheduleSelectionMenu();
                                }
                                ..onLongPressCancel = () {
                                  _wordDrag = null;
                                },
                            ),
                    },
                    child: Listener(
                      // The GPU texture only paints. The editor owns pointer
                      // input across the document, including unpainted space.
                      behavior: HitTestBehavior.opaque,
                      onPointerDown: (event) {
                        _dismissSelectionMenu();
                        if (widget.touchNavigation &&
                            event.kind == PointerDeviceKind.touch) {
                          return;
                        }
                        if ((event.buttons & kPrimaryButton) == 0) return;
                        final mouse =
                            widget.touchNavigation &&
                            event.kind == PointerDeviceKind.mouse;
                        final token = Object();
                        _pointerDrag = (
                          id: event.pointer,
                          token: token,
                          mouse: mouse,
                        );
                        _point(
                          event.localPosition,
                          pointerDrag: token,
                          keyboard: !mouse,
                          mouseSelection: mouse,
                        );
                      },
                      onPointerMove: (event) {
                        if (widget.touchNavigation &&
                            event.kind == PointerDeviceKind.touch) {
                          return;
                        }
                        final drag = _pointerDrag;
                        if (drag != null &&
                            drag.id == event.pointer &&
                            (event.buttons & kPrimaryButton) != 0) {
                          _drag(
                            event.localPosition,
                            drag.token,
                            mouseSelection: drag.mouse,
                          );
                        }
                      },
                      onPointerUp: (event) {
                        if (widget.touchNavigation &&
                            event.kind == PointerDeviceKind.touch) {
                          return;
                        }
                        final drag = _pointerDrag;
                        if (drag == null || drag.id != event.pointer) return;
                        _pointerDrag = null;
                        _drag(
                          event.localPosition,
                          drag.token,
                          mouseSelection: drag.mouse,
                        );
                      },
                      onPointerCancel: (event) {
                        if (widget.touchNavigation &&
                            event.kind == PointerDeviceKind.touch) {
                          _wordDrag = null;
                          _dismissSelectionMenu();
                          return;
                        }
                        if (_pointerDrag?.id == event.pointer) {
                          _pointerDrag = null;
                          _dragLatest = null;
                        }
                      },
                      onPointerSignal: (_) => _dismissSelectionMenu(),
                      child: Stack(
                        fit: StackFit.expand,
                        children: [
                          RepaintBoundary(child: background),
                          if ((_geometry != null ||
                                  widget.pageViewports != null) &&
                              editor != null)
                            IgnorePointer(
                              child: CustomPaint(
                                painter: _Overlay(
                                  editor,
                                  widget.pageViewports ??
                                      {widget.page: _geometry!},
                                  _focus.hasFocus,
                                  MediaQuery.highContrastOf(context),
                                ),
                              ),
                            ),
                          if (_error != null)
                            Align(
                              alignment: Alignment.bottomCenter,
                              child: ColoredBox(
                                color: const Color(0xccffffff),
                                child: Text('입력 상태: $_error'),
                              ),
                            ),
                        ],
                      ),
                    ),
                  ),
                  ..._selectionHandleWidgets(context, editor),
                ],
              ),
            ),
          ),
        ),
      );
    },
  );
  @override
  void didUpdateWidget(NativeEditorView oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (!widget.touchNavigation && oldWidget.touchNavigation) {
      _dismissSelectionMenu();
      _wantsSelectionHandles = false;
      _refreshSelectionHandles();
      _endHandleDrag();
    }
    final preview = _typingPreview;
    final composing = _editor?.value.composing;
    if (preview != null &&
        identical(widget.paintedTypingToken, preview.token) &&
        (composing == null || composing.isCollapsed)) {
      _typingPreview = null;
      _typingOffset = null;
    }
    if (widget.onControllerChanged != oldWidget.onControllerChanged) {
      oldWidget.onControllerChanged?.call(null);
      if (identical(widget.document, oldWidget.document) &&
          widget.page == oldWidget.page &&
          _editor?.ready == true) {
        widget.onControllerChanged?.call(_editor);
      }
    }
    if (!identical(widget.document, oldWidget.document)) {
      unawaited(_changes?.cancel());
      _listen();
    } else if (widget.page != oldWidget.page) {
      unawaited(_bind());
    } else if (widget.pageViewports != oldWidget.pageViewports) {
      final drag = _handleDrag;
      WidgetsBinding.instance.addPostFrameCallback((_) {
        if (!mounted) return;
        _inputGeometry();
        _resampleHandleAfterLayout(drag);
      });
    }
  }

  @override
  TextEditingValue? get currentTextEditingValue => _editor?.value;
  @override
  AutofillScope? get currentAutofillScope => null;

  bool get _acceptsPlatformInput =>
      mounted && _focus.hasFocus && _connection?.attached == true;

  void _clearTyping() {
    if (_typingPreview == null) return;
    _typingPreview = null;
    _typingOffset = null;
    widget.onTypingPreview?.call(null);
  }

  void _caretIntent() {
    _clearTyping();
    widget.onCaretIntent?.call();
  }

  NativeTypingPreview? _prepareTyping(
    NativeEditorController editor,
    TextEditingValue before,
    TextEditingValue after, {
    required bool paragraphBreak,
  }) {
    final source = widget.document.info;
    if (widget.onTypingPreview == null ||
        source == null ||
        (!paragraphBreak && before.text == after.text)) {
      return null;
    }
    final difference = nativeTextDifference(before.text, after.text);
    final previous = _typingPreview;
    final offset = _typingOffset;
    final range = difference.range;
    final caret = editor.caret;
    final int page;
    final double x, y, height;
    final int start;
    String text;
    if (previous != null &&
        previous.matchesSource(source) &&
        offset != null &&
        range.start >= offset &&
        range.end <= offset + previous.text.length) {
      page = previous.page;
      x = previous.x;
      y = previous.y;
      height = previous.height;
      start = offset;
      text = previous.text.replaceRange(
        range.start - offset,
        range.end - offset,
        difference.text,
      );
    } else if (caret?['page'] is int &&
        caret?['x'] is num &&
        caret?['y'] is num &&
        caret?['height'] is num &&
        _geometryFor(caret!['page'] as int) != null) {
      page = caret['page'] as int;
      x = (caret['x'] as num).toDouble();
      y = (caret['y'] as num).toDouble();
      height = (caret['height'] as num).toDouble();
      start = range.start;
      final appending =
          range.isCollapsed &&
          before.selection.isCollapsed &&
          start == before.selection.extentOffset &&
          start == before.text.length &&
          editor.hasCompleteTypingContext;
      text = appending ? difference.text : '';
    } else {
      _clearTyping();
      return null;
    }
    if (text.length > 64 ||
        text.contains(_inlineLineBreak) ||
        !after.selection.isCollapsed ||
        after.selection.extentOffset != start + text.length) {
      text = '';
    }
    _typingOffset = text.isEmpty ? null : start;
    return NativeTypingPreview(
      token: Object(),
      source: source,
      page: page,
      x: x,
      y: y,
      height: height,
      text: text,
      composing: after.composing.isValid && !after.composing.isCollapsed,
    );
  }

  Future<void> _applyTyping(
    NativeEditorController editor,
    Future<void> Function(ValueChanged<NativeDocumentInfo> onApplied) apply, {
    bool paragraphBreak = false,
  }) async {
    final binding = _binding, before = editor.value;
    NativeTypingPreview? pending;
    late final TextEditingValue after;
    void publish(NativeDocumentInfo info) {
      final preview = _typingPreview;
      if (!mounted ||
          _binding != binding ||
          !identical(editor, _editor) ||
          pending == null ||
          preview == null ||
          !identical(preview.token, pending.token) ||
          !identical(widget.document.info, info) ||
          !preview.matchesSource(info) ||
          identical(preview.accepted, info)) {
        return;
      }
      final accepted = preview.accept(
        info,
        after.composing.isValid && !after.composing.isCollapsed,
      );
      _typingPreview = accepted;
      widget.onTypingPreview?.call(accepted);
    }

    late final Future<void> edit;
    try {
      edit = apply(publish);
    } catch (_) {
      // The platform has already applied an edit that was refused at admission.
      _platformValue = null;
      if (editor.pending == 0) _syncPlatformValue(editor.value);
      rethrow;
    }
    after = editor.value;
    if (after.text != before.text || after.selection != before.selection) {
      _dismissSelectionMenu();
      widget.onCaretIntent?.call();
    }
    // The IME owns this optimistic value already. Reconcile only differences
    // when the authoritative Native context arrives.
    if (!paragraphBreak) _platformValue = after;
    // Command-based Enter has no optimistic IME delta. Its pre-split caret
    // still anchors a native crop as soon as the paragraph change commits.
    final created = _prepareTyping(
      editor,
      before,
      after,
      paragraphBreak: paragraphBreak,
    );
    final previous = _typingPreview;
    pending =
        created ??
        (previous != null &&
                before.text == after.text &&
                !identical(widget.paintedTypingToken, previous.token)
            ? previous
            : null);
    if (created != null) {
      _typingPreview = created;
      widget.onTypingPreview?.call(created);
    }
    try {
      await edit;
      // A superseding edit may skip its intermediate publication entirely.
      // Unlock raster work for an unacknowledged token still owned by this view.
      if (mounted &&
          binding == _binding &&
          pending != null &&
          identical(_typingPreview?.token, pending.token) &&
          _typingPreview?.accepted == null) {
        _clearTyping();
      }
    } catch (_) {
      if (mounted &&
          binding == _binding &&
          pending != null &&
          identical(_typingPreview?.token, pending.token)) {
        _clearTyping();
      }
      rethrow;
    }
  }

  @override
  void updateEditingValueWithDeltas(List<TextEditingDelta> deltas) {
    if (!_acceptsPlatformInput) return;
    final editor = _editor;
    if (editor != null) {
      _perform(
        () => _applyTyping(
          editor,
          (applied) => editor.applyDeltas(deltas, onApplied: applied),
        ),
      );
    }
  }

  @override
  void updateEditingValue(TextEditingValue value) {
    if (!_acceptsPlatformInput) return;
    final editor = _editor;
    if (editor != null) {
      _perform(
        () => _applyTyping(
          editor,
          (applied) => editor.setEditingValue(value, onApplied: applied),
        ),
      );
    }
  }

  @override
  void performAction(TextInputAction action) {
    // Multiline TextInput already delivered Enter in updateEditingValue. The
    // platform action follows that edit on Android and iOS. Older engines
    // implemented Enter only through the paragraph-split command.
    if (_acceptsPlatformInput &&
        action == TextInputAction.newline &&
        widget.document.transport.capabilities['imeParagraphBreaks'] != true) {
      final editor = _editor;
      if (editor != null) _keyCommand(editor, 'splitParagraph');
    }
  }

  @override
  void performSelector(String selectorName) {
    if (!_acceptsPlatformInput) return;
    final editor = _editor;
    if (editor == null) return;
    final name = selectorName.replaceAll(':', '');
    final extend = name.endsWith('AndModifySelection');
    final base = name.replaceAll('AndModifySelection', '');
    final command = {
      'moveLeft': 'moveLeft',
      'moveRight': 'moveRight',
      'moveUp': 'moveUp',
      'moveDown': 'moveDown',
      'moveToBeginningOfLine': 'home',
      'moveToEndOfLine': 'end',
      'deleteBackward': 'deleteBackward',
      'deleteForward': 'deleteForward',
      'insertNewline': 'splitParagraph',
      'selectAll': 'selectAll',
      'undo': 'undo',
      'redo': 'redo',
    }[base];
    if (command != null) {
      _keyCommand(editor, command, extend: extend);
    }
  }

  @override
  void performPrivateCommand(String action, Map<String, dynamic> data) {}
  @override
  void updateFloatingCursor(RawFloatingCursorPoint point) {}
  @override
  void showAutocorrectionPromptRect(int start, int end) {}
  @override
  void connectionClosed() {
    _inputRequest = _InputRequest.none;
    final connection = _connection;
    if (connection != null && connection.attached) {
      connection.connectionClosedReceived();
    }
    _connection = null;
    _platformValue = null;
    final editor = _editor;
    if (editor != null) _perform(editor.focusLost);
  }

  @override
  void dispose() {
    _binding++;
    _clearTap();
    _dismissSelectionMenu();
    _endHandleDrag();
    widget.onControllerChanged?.call(null);
    _closeInput();
    unawaited(_changes?.cancel());
    final editor = _editor;
    editor?.removeListener(_changed);
    if (editor != null) {
      try {
        unawaited(
          editor
              .focusLost()
              .then<void>((_) {}, onError: (Object _, StackTrace _) {})
              .whenComplete(editor.dispose),
        );
      } catch (_) {
        editor.dispose();
      }
    }
    _focus.removeListener(_focusChanged);
    _focus.dispose();
    super.dispose();
  }
}

enum _InputRequest { none, attach, keyboard }

class _SelectionHandleDrag {
  _SelectionHandleDrag(
    this.editor,
    this.token,
    this.anchor,
    this.offset,
    this.handles,
    this.caret,
  );

  final NativeEditorController editor;
  final Object token;
  final bool anchor;
  final Offset offset;
  final NativeSelectionHandles handles;
  final Rect caret;
  Offset? pointer, latest;
  (int, Offset)? lastHit;
  Duration? lastViewportHit;
  bool pending = false;
  bool finishing = false;
}

class _Overlay extends CustomPainter {
  _Overlay(this.editor, this.geometries, this.focused, this.highContrast);
  final NativeEditorController editor;
  final Map<int, NativePageViewport> geometries;
  final bool focused, highContrast;
  @override
  void paint(Canvas canvas, Size size) {
    canvas.clipRect(Offset.zero & size);
    for (final selection in editor.rectangles) {
      final geometry = geometries[selection['page']];
      if (geometry != null) {
        final rect = geometry.rectangle(selection['bounds']! as Map);
        canvas.drawRect(rect, Paint()..color = const Color(0x4d3278e6));
        if (highContrast) _outline(canvas, rect);
      }
    }
    final caret = editor.caret;
    final caretGeometry = caret == null ? null : geometries[caret['page']];
    if (focused && caret != null && caretGeometry != null) {
      final rect = caretGeometry.caret(caret);
      if (highContrast) {
        canvas.drawRect(
          rect.inflate(2),
          Paint()..color = const Color(0xffffffff),
        );
        canvas.drawRect(
          rect.inflate(1),
          Paint()..color = const Color(0xff000000),
        );
      } else {
        canvas.drawRect(rect, Paint()..color = const Color(0xff202020));
      }
    }
  }

  /// Pages keep the colors of the document, whatever the system theme is.
  /// A black and white pair stands out from any of them.
  /// Drawn outside the area to leave its text whole.
  static void _outline(Canvas canvas, Rect area) {
    final rect = area.inflate(2);
    final paint = Paint()..style = PaintingStyle.stroke;
    canvas.drawRect(
      rect,
      paint
        ..strokeWidth = 4
        ..color = const Color(0xffffffff),
    );
    canvas.drawRect(
      rect,
      paint
        ..strokeWidth = 2
        ..color = const Color(0xff000000),
    );
  }

  @override
  bool shouldRepaint(_Overlay oldDelegate) => true; // Snapshot fields change on one controller.
}

class _SelectionSemantics extends SingleChildRenderObjectWidget {
  const _SelectionSemantics({
    required this.selection,
    required this.forwardWord,
    required this.backwardWord,
    required super.child,
  });
  final void Function(bool)? forwardWord, backwardWord;
  final TextSelection? selection;
  @override
  RenderObject createRenderObject(BuildContext context) =>
      _SelectionSemanticsBox(this);
  @override
  void updateRenderObject(
    BuildContext context,
    covariant _SelectionSemanticsBox renderObject,
  ) {
    renderObject.update(this);
  }
}

class _SelectionSemanticsBox extends RenderProxyBox {
  _SelectionSemanticsBox(_SelectionSemantics widget) {
    update(widget);
  }
  void Function(bool)? _forwardWord, _backwardWord;
  TextSelection? _selection;
  void update(_SelectionSemantics widget) {
    if (_selection == widget.selection &&
        _forwardWord == widget.forwardWord &&
        _backwardWord == widget.backwardWord) {
      return;
    }
    _selection = widget.selection;
    _forwardWord = widget.forwardWord;
    _backwardWord = widget.backwardWord;
    markNeedsSemanticsUpdate();
  }

  @override
  void describeSemanticsConfiguration(SemanticsConfiguration config) {
    super.describeSemanticsConfiguration(config);
    final selection = _selection;
    if (selection != null && selection.isValid) {
      config.textSelection = selection;
      if (_forwardWord != null) {
        config.onMoveCursorForwardByWord = _forwardWord!;
      }
      if (_backwardWord != null) {
        config.onMoveCursorBackwardByWord = _backwardWord!;
      }
    }
  }
}
