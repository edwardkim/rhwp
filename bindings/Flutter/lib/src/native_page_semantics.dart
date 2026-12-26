import 'dart:async';
import 'dart:math' as math;

import 'package:flutter/rendering.dart';
import 'package:flutter/widgets.dart';

import 'native_document.dart';
import 'native_viewport.dart';

/// The control's address is the `anchor` of its region. The change holds either
/// `value` (check boxes and radio buttons) or `text` (combo boxes and fields).
typedef NativeFormChanged = void Function(
  Map anchor,
  Map<String, Object?> change,
);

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
    this.onForm,
    this.onReveal,
    this.onScroll,
  });

  final NativeDocument document;

  /// Visible pages in viewport coordinates, as used by painting and hit tests.
  final Map<int, NativePageViewport> pages;
  final int pageCount;

  /// Places the caret at a page point. Null in a read-only view.
  final void Function(int page, double x, double y)? onActivate;

  /// Changes a form control. Null in a read-only view.
  final NativeFormChanged? onForm;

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
  _PageText(
    this.source,
    this.nodes, {
    this.regions = const [],
    this.incomplete = false,
  });

  /// Revision and font generation; a selection change keeps the text valid.
  final (int, int, int) source;
  final List<Map> nodes;

  /// Headers, notes, text boxes, captions, pictures and equations in reading
  /// order. `nodeIndex` is the number of [nodes] read before each of them.
  final List<Map> regions;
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
    final nodes = <Map>[], regions = <Map>[];
    var incomplete = false, offset = 0;
    try {
      for (var batch = 0; ; batch++) {
        final result = await document.request('accessibility', {
          'request': {
            'page': page,
            'nodeOffset': offset,
            'includeCellLayout': true,
            if (document.transport.capabilities['accessibilitySemantics'] ==
                true)
              'includeSemantics': true,
            'geometry': false,
            'maxNodes': _maxNodes,
            'maxTextBytes': _maxTextBytes,
            'maxGeometryQueries': 0,
            'maxSelectionRects': 1,
          },
        }, document.info);
        final snapshot = result['snapshot']! as Map;
        nodes.addAll((snapshot['nodes']! as List).cast<Map>());
        regions.addAll((snapshot['regions'] as List? ?? const []).cast<Map>());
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
    return _PageText(source, nodes, regions: regions, incomplete: incomplete);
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

  bool get _supportsForms =>
      widget.document.transport.capabilities['formControls'] == true;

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
          _supportsForms ? widget.onForm : null,
          widget.onReveal,
        ),
      ),
    );
  }
}

const _regionNames = {
  'masterPage': '바탕쪽',
  'header': '머리말',
  'footer': '꼬리말',
  'footnotes': '각주',
  'endnotes': '미주',
  'noteReference': '주석 번호',
  'textBox': '글상자',
  'caption': '캡션',
  'table': '표 설명',
  'picture': '그림',
  'equation': '수식',
  'drawing': '그리기 개체',
  'object': '개체',
  'form': '양식 개체',
};

String _address(Map position) =>
    '${position['section']}/${position['paragraph']}/'
    '${[for (final entry in (position['cellPath'] as List).cast<Map>()) '${entry['control']}.${entry['cell']}.${entry['paragraph']}'].join('/')}';

/// Speaks equations, pictures and note numbers where they stand in a line.
String _spoken(Map node, List<Map> inlines) {
  final text = (node['text']! as String).runes.toList();
  final start = (node['start'] as Map?)?['scalarOffset'] as int? ?? 0;
  final buffer = StringBuffer();
  if (node['marker'] case final String marker) buffer.write('$marker ');
  var from = 0;
  inlines.sort((a, b) => _offset(a).compareTo(_offset(b)));
  for (final region in inlines) {
    final to = (_offset(region) - start).clamp(from, text.length);
    buffer.write(String.fromCharCodes(text, from, to));
    final label = region['label'] ?? _regionNames[region['kind']];
    buffer.write(region['kind'] == 'noteReference' ? label : ' $label ');
    from = to;
  }
  buffer.write(String.fromCharCodes(text, from));
  return buffer.toString();
}

int _offset(Map region) =>
    ((region['anchor'] as Map)['position'] as Map)['scalarOffset']! as int;

class _PageSemanticsPainter extends CustomPainter {
  _PageSemanticsPainter(
    this.text,
    this.pages,
    this.pageCount,
    this.direction,
    this.onActivate,
    this.onForm,
    this.onReveal,
  );

  final Map<int, _PageText> text;
  final Map<int, NativePageViewport> pages;
  final int pageCount;
  final TextDirection direction;
  final void Function(int page, double x, double y)? onActivate;
  final NativeFormChanged? onForm;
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
      final hosts = <String>{
        if (content.regions.isNotEmpty)
          for (final node in content.nodes) _address(node['start']! as Map),
      };
      final inlines = <String, List<Map>>{};
      final blocks = <Map>[];
      for (final region in content.regions) {
        final anchor = region['anchor'] as Map?;
        final host = anchor == null
            ? null
            : _address(anchor['position']! as Map);
        if (host != null &&
            anchor!['inline'] == true &&
            (region['items']! as List).isEmpty &&
            region['kind'] != 'table' &&
            region['kind'] != 'form' &&
            hosts.contains(host)) {
          (inlines[host] ??= []).add(region);
        } else {
          blocks.add(region);
        }
      }
      var block = 0;
      // Regions that precede node [index], or all that remain.
      void addRegions([int? index]) {
        for (; block < blocks.length; block++) {
          final region = blocks[block];
          if (index != null && (region['nodeIndex']! as int) > index) return;
          if (region['form'] case final Map form) {
            final rect = _union(placement, region['pageBounds']);
            if (rect == null) continue;
            add(
              'region-$page-${region['key']}',
              rect,
              _form(
                region,
                form,
                next(),
                !viewport.overlaps(rect),
                _reveal(rect, viewport),
              ),
            );
            continue;
          }
          final name = _regionNames[region['kind']] ?? '개체';
          final items = (region['items']! as List).cast<Map>();
          void entry(String key, String? label, Object? bounds, bool image) {
            final rect = _union(placement, bounds);
            if (rect == null) return;
            add(
              'region-$page-${region['key']}$key',
              rect,
              SemanticsProperties(
                sortKey: next(),
                textDirection: direction,
                image: image,
                label: label ?? name,
                hint: label == null ? null : name,
                hidden: !viewport.overlaps(rect),
                onDidGainAccessibilityFocus: _reveal(rect, viewport),
              ),
            );
          }

          final label = region['label'] as String?;
          if (items.isEmpty || label != null) {
            entry(
              '',
              label,
              region['pageBounds'],
              items.isEmpty && region['kind'] != 'table',
            );
          }
          for (final (at, item) in items.indexed) {
            final picture = item['kind'] == 'picture';
            final text = item['text']! as String;
            entry(
              '/$at',
              text.isEmpty ? _regionNames['picture'] : text,
              item['pageBounds'],
              picture,
            );
          }
        }
      }

      for (final (index, node) in content.nodes.indexed) {
        addRegions(index);
        final label = _spoken(
          node,
          content.regions.isEmpty
              ? []
              : inlines[_address(node['start']! as Map)] ?? [],
        );
        final rect = _union(placement, node['pageBounds']);
        if (label.trim().isEmpty || rect == null) continue;
        final first = _visible(node['pageBounds']).first;
        final cell = node['cellLayout'] as Map?;
        add(
          'text-$page-$index',
          rect,
          SemanticsProperties(
            sortKey: next(),
            textDirection: direction,
            header: node['headingLevel'] != null ? true : null,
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
      addRegions();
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
            label: '이 쪽에는 아직 읽어 드리지 못하는 내용이 더 있습니다.',
            onDidGainAccessibilityFocus: _reveal(bottom, viewport),
          ),
        );
      }
    }
    return result;
  }

  SemanticsProperties _form(
    Map region,
    Map form,
    SemanticsSortKey sortKey,
    bool hidden,
    VoidCallback? onFocus,
  ) {
    final type = form['type'];
    final value = form['value'] as int?;
    final text = form['text'] as String?;
    final readOnly = form['readOnly'] == true;
    final enabled = form['enabled'] == true;
    final checkable = type == 'checkBox' || type == 'radioButton';
    final field = type == 'edit';
    final anchor = region['anchor'] as Map?;
    final change = onForm == null || anchor == null || !enabled || readOnly
        ? null
        : (Map<String, Object?> change) => onForm!(anchor, change);
    final items = (form['items'] as List? ?? const []).cast<String>();
    final at = items.indexOf(text ?? '');
    // Assistive technology steps through the choices of a combo box.
    final following = type == 'comboBox' && at + 1 < items.length
        ? items[at + 1]
        : null;
    final previous = type == 'comboBox' && at > 0 ? items[at - 1] : null;
    return SemanticsProperties(
      sortKey: sortKey,
      textDirection: direction,
      label: region['label'] as String? ?? _regionNames['form'],
      hidden: hidden,
      enabled: enabled,
      button: type == 'pushButton' ? true : null,
      checked: checkable ? value == 1 : null,
      mixed: checkable ? value == 2 : null,
      inMutuallyExclusiveGroup: type == 'radioButton' ? true : null,
      textField: field ? true : null,
      readOnly: field ? change == null : null,
      obscured: field ? form['password'] == true : null,
      multiline: field ? form['multiLine'] == true : null,
      value: checkable ? null : text,
      hint: items.isEmpty ? null : items.join(', '),
      increasedValue: change == null ? null : following,
      decreasedValue: change == null ? null : previous,
      onIncrease: change == null || following == null
          ? null
          : () => change({'text': following}),
      onDecrease: change == null || previous == null
          ? null
          : () => change({'text': previous}),
      onTap: change == null || !checkable
          ? null
          : () => change({'value': type == 'checkBox' && value == 1 ? 0 : 1}),
      onSetText: change == null || !field
          ? null
          : (text) => change({'text': text}),
      onDidGainAccessibilityFocus: onFocus,
    );
  }

  static Iterable<Map> _visible(Object? bounds) => (bounds as List? ?? const [])
      .cast<Map>()
      .where((b) => (b['width']! as num) > 0 && (b['height']! as num) > 0);

  static Rect? _union(NativePageViewport placement, Object? bounds) {
    final parts = _visible(bounds).map(placement.rectangle);
    return parts.isEmpty ? null : parts.reduce((a, b) => a.expandToInclude(b));
  }

  VoidCallback? _reveal(Rect rect, Rect viewport) =>
      onReveal == null ||
          (rect.top >= viewport.top && rect.bottom <= viewport.bottom)
      ? null
      : () => onReveal!(rect);
}
