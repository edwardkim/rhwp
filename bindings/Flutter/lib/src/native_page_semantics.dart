import 'dart:async';
import 'dart:math' as math;

import 'package:flutter/rendering.dart';
import 'package:flutter/widgets.dart';

import 'native_document.dart';
import 'native_viewport.dart';

/// Exposes the laid-out text of the visible pages to assistive technology.
///
/// The document itself is painted as pixels, so without this layer a read-only
/// view has nothing to read. Text is requested per page, only while a client
/// has semantics enabled, and never blocks painting or input.
class NativePageSemantics extends StatefulWidget {
  const NativePageSemantics({
    super.key,
    required this.document,
    required this.pages,
    required this.pageCount,
    this.onActivate,
    this.onReveal,
    this.onScroll,
  });

  final NativeDocument document;

  /// Visible pages in viewport coordinates, as used by painting and hit tests.
  final Map<int, NativePageViewport> pages;
  final int pageCount;

  /// Places the caret at a page point. Null in a read-only view.
  final void Function(int page, double x, double y)? onActivate;

  /// Brings a rectangle that received accessibility focus into the viewport.
  final ValueChanged<Rect>? onReveal;

  /// Scrolls by one screen; true moves further down the document.
  final ValueChanged<bool>? onScroll;

  static bool supports(NativeDocument document) =>
      document.transport.capabilities['accessibilityPageTextRanges'] == true;

  @override
  State<NativePageSemantics> createState() => _NativePageSemanticsState();
}

class _PageText {
  _PageText(this.source, this.nodes, {this.incomplete = false});

  /// Revision and font generation; a selection change keeps the text valid.
  final (int, int, int) source;
  final List<Map> nodes;
  final bool incomplete;
}

class _NativePageSemanticsState extends State<NativePageSemantics> {
  static const _editDelay = Duration(milliseconds: 150);

  /// Small batches let input and rendering run between requests.
  static const _maxNodes = 128, _maxTextBytes = 64 * 1024, _maxBatches = 16;

  final _text = <int, _PageText>{};
  StreamSubscription<NativeDocumentInfo>? _changes;
  Timer? _delay;
  bool _loading = false;

  (int, int, int)? get _source {
    final info = widget.document.info;
    return info == null
        ? null
        : (info.documentId, info.revision, info.fontGeneration);
  }

  @override
  void initState() {
    super.initState();
    SemanticsBinding.instance.addSemanticsEnabledListener(_enabledChanged);
    _bind();
  }

  void _bind() {
    _changes = widget.document.changes.listen((_) => _schedule(_editDelay));
    _schedule(Duration.zero);
  }

  void _enabledChanged() {
    if (SemanticsBinding.instance.semanticsEnabled) {
      _schedule(Duration.zero);
    } else {
      _delay?.cancel();
      _delay = null;
      _text.clear();
    }
  }

  void _schedule(Duration delay) {
    if (!mounted || !SemanticsBinding.instance.semanticsEnabled) return;
    _delay?.cancel();
    _delay = Timer(delay, () {
      _delay = null;
      unawaited(_load());
    });
  }

  int? get _nextPage {
    final source = _source;
    if (source == null || widget.document.isDisposed) return null;
    for (final page in widget.pages.keys) {
      if (page < widget.document.info!.pageCount &&
          _text[page]?.source != source) {
        return page;
      }
    }
    return null;
  }

  Future<void> _load() async {
    if (_loading || !NativePageSemantics.supports(widget.document)) return;
    _loading = true;
    try {
      while (mounted &&
          _delay == null &&
          SemanticsBinding.instance.semanticsEnabled) {
        final page = _nextPage;
        if (page == null) break;
        final document = widget.document, source = _source!;
        final result = await _read(document, page, source);
        if (!mounted) return;
        if (!identical(document, widget.document) || source != _source) {
          // The change listener has already scheduled the newer revision.
          continue;
        }
        setState(() {
          _text[page] = result;
          _text.removeWhere((key, _) => !widget.pages.containsKey(key));
        });
      }
    } finally {
      _loading = false;
    }
  }

  Future<_PageText> _read(
    NativeDocument document,
    int page,
    (int, int, int) source,
  ) async {
    final nodes = <Map>[];
    var incomplete = false, offset = 0;
    try {
      for (var batch = 0; ; batch++) {
        final result = await document.request('accessibility', {
          'request': {
            'page': page,
            'nodeOffset': offset,
            'includeCellLayout': true,
            'geometry': false,
            'maxNodes': _maxNodes,
            'maxTextBytes': _maxTextBytes,
            'maxGeometryQueries': 0,
            'maxSelectionRects': 1,
          },
        }, document.info);
        final snapshot = result['snapshot']! as Map;
        nodes.addAll((snapshot['nodes']! as List).cast<Map>());
        incomplete |= nodes.any((node) => node['textComplete'] == false);
        final next = snapshot['nextNodeOffset'] as int?;
        incomplete |= (snapshot['limitations'] as List? ?? const []).any(
          (value) =>
              !(value as String).startsWith('geometry') &&
              !(next != null && (value == 'nodeLimit' || value == 'textLimit')),
        );
        if (next == null) break;
        if (next <= offset || batch + 1 == _maxBatches) {
          incomplete = true;
          break;
        }
        offset = next;
      }
    } catch (_) {
      // A replaced document or a full queue must not take down the view. Keep
      // what was read and tell the reader that it is not the whole page.
      incomplete = true;
    }
    return _PageText(source, nodes, incomplete: incomplete);
  }

  @override
  void didUpdateWidget(NativePageSemantics oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (!identical(widget.document, oldWidget.document)) {
      unawaited(_changes?.cancel());
      _text.clear();
      _bind();
    } else if (_delay == null && !_loading && _nextPage != null) {
      _schedule(Duration.zero);
    }
  }

  @override
  void dispose() {
    SemanticsBinding.instance.removeSemanticsEnabledListener(_enabledChanged);
    _delay?.cancel();
    unawaited(_changes?.cancel());
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final scroll = widget.onScroll;
    return Semantics(
      container: true,
      explicitChildNodes: true,
      label: '문서 본문',
      // Swiping up reveals the following content.
      onScrollUp: scroll == null ? null : () => scroll(true),
      onScrollDown: scroll == null ? null : () => scroll(false),
      child: CustomPaint(
        size: Size.infinite,
        painter: _PageSemanticsPainter(
          Map.of(_text),
          widget.pages,
          widget.pageCount,
          Directionality.maybeOf(context) ?? TextDirection.ltr,
          widget.onActivate,
          widget.onReveal,
        ),
      ),
    );
  }
}

class _PageSemanticsPainter extends CustomPainter {
  _PageSemanticsPainter(
    this.text,
    this.pages,
    this.pageCount,
    this.direction,
    this.onActivate,
    this.onReveal,
  );

  final Map<int, _PageText> text;
  final Map<int, NativePageViewport> pages;
  final int pageCount;
  final TextDirection direction;
  final void Function(int page, double x, double y)? onActivate;
  final ValueChanged<Rect>? onReveal;

  @override
  void paint(Canvas canvas, Size size) {}

  // Sits above the editor: touches, drags and long presses belong to it.
  @override
  bool? hitTest(Offset position) => false;

  @override
  bool shouldRepaint(_PageSemanticsPainter oldDelegate) => false;

  @override
  bool shouldRebuildSemantics(_PageSemanticsPainter old) => true;

  @override
  SemanticsBuilderCallback get semanticsBuilder => _build;

  List<CustomPainterSemantics> _build(Size size) {
    final viewport = Offset.zero & size;
    final result = <CustomPainterSemantics>[];
    void add(String key, Rect rect, SemanticsProperties properties) =>
        result.add(
          CustomPainterSemantics(
            key: ValueKey(key),
            rect: rect,
            properties: properties,
          ),
        );
    for (final page in pages.keys.toList()..sort()) {
      final content = text[page];
      final placement = pages[page]!;
      if (content == null) continue;
      var order = 0;
      SemanticsSortKey next() => OrdinalSortKey(page * 1e6 + order++);
      final bounds = placement.pageBounds;
      final top = Rect.fromLTWH(bounds.left, bounds.top, bounds.width, 1);
      add(
        'page-$page',
        top,
        SemanticsProperties(
          sortKey: next(),
          textDirection: direction,
          header: true,
          hidden: !viewport.overlaps(top),
          label: '$pageCount쪽 중 ${page + 1}쪽',
          onDidGainAccessibilityFocus: _reveal(top, viewport),
        ),
      );
      for (final (index, node) in content.nodes.indexed) {
        final label = node['text']! as String;
        final regions = (node['pageBounds'] as List? ?? const [])
            .cast<Map>()
            .where((b) => (b['width']! as num) > 0 && (b['height']! as num) > 0)
            .toList();
        if (label.trim().isEmpty || regions.isEmpty) continue;
        final rect = regions
            .map(placement.rectangle)
            .reduce((a, b) => a.expandToInclude(b));
        final first = regions.first;
        final cell = node['cellLayout'] as Map?;
        add(
          'text-$page-$index',
          rect,
          SemanticsProperties(
            sortKey: next(),
            textDirection: direction,
            label: label,
            hint: cell == null
                ? null
                : '표 ${(cell['row']! as int) + 1}행 '
                      '${(cell['column']! as int) + 1}열',
            hidden: !viewport.overlaps(rect),
            onTap: onActivate == null
                ? null
                : () => onActivate!(
                    page,
                    (first['x']! as num).toDouble(),
                    (first['y']! as num) + (first['height']! as num) / 2,
                  ),
            onDidGainAccessibilityFocus: _reveal(rect, viewport),
          ),
        );
      }
      if (content.incomplete) {
        final bottom = Rect.fromLTWH(
          bounds.left,
          math.max(bounds.top, bounds.bottom - 1),
          bounds.width,
          1,
        );
        add(
          'note-$page',
          bottom,
          SemanticsProperties(
            sortKey: next(),
            textDirection: direction,
            hidden: !viewport.overlaps(bottom),
            label: '이 쪽에는 머리말, 각주, 글상자처럼 아직 읽어 드리지 못하는 내용이 더 있습니다.',
            onDidGainAccessibilityFocus: _reveal(bottom, viewport),
          ),
        );
      }
    }
    return result;
  }

  VoidCallback? _reveal(Rect rect, Rect viewport) =>
      onReveal == null ||
          (rect.top >= viewport.top && rect.bottom <= viewport.bottom)
      ? null
      : () => onReveal!(rect);
}
