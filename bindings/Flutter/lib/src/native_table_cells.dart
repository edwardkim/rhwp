import 'native_document.dart';

typedef NativeCellRange = ({
  int startRow,
  int startColumn,
  int endRow,
  int endColumn,
});

typedef NativeCellBounds = ({double x, double y, double width, double height});

/// A table cell selection in a particular document revision.
class NativeCellBlock {
  NativeCellBlock._(
    this._document,
    this.source,
    this.range,
    this.rows,
    this.columns,
    this.count,
    this.explicitCells,
    this.bounds,
    this._selection,
  );

  final NativeDocument _document;
  final NativeDocumentInfo source;

  /// The bounding grid range, not necessarily every cell in an explicit set.
  final NativeCellRange range;
  final int rows;
  final int columns;
  final int count;

  /// Native's immutable physical indices, or null for an implicit selection.
  final List<int>? explicitCells;

  /// Page rectangles for painting. A summary-only response omits the geometry.
  final List<NativeCellBounds> bounds;
  final Map<String, Object?> _selection;

  Map<String, Object?> get anchor =>
      _selection['anchor']! as Map<String, Object?>;
  Map<String, Object?> get focus =>
      _selection['focus']! as Map<String, Object?>;

  /// The physical index of Native's resolved focus cell, when available.
  int? get focusCellIndex {
    final path = focus['cellPath'];
    if (path is! List || path.isEmpty) return null;
    final entry = path.last;
    final cell = entry is Map ? entry['cell'] : null;
    return cell is int && cell >= 0 ? cell : null;
  }

  Map<String, Object?> get _targetFields => {
    'selection': _selection,
    'cells': ?explicitCells,
  };

  Future<({bool editable, Map<String, Object?> values})> appearance() async {
    final reply = await _document.request(
      'tableCellAppearance',
      _targetFields,
      source,
    );
    _checkTarget(reply, 'tableCellAppearance', source);
    final result = reply['appearance'];
    if (result is! Map ||
        result['selectedCellCount'] != count ||
        result['editable'] is! bool ||
        result['values'] is! Map<String, Object?>) {
      throw const FormatException('Invalid cell appearance');
    }
    return (
      editable: result['editable'] as bool,
      values: result['values'] as Map<String, Object?>,
    );
  }

  /// Opens editing only once the user applies the patch. Native's endpoints
  /// and any explicit cells target the captured document revision.
  Future<void> format(
    Map<String, Object?> patch, {
    required String borderScope,
  }) async {
    if (patch.isEmpty) return;
    if (_document.info?.editing != true) {
      await _document.request('beginEdit', {
        'selection': {'anchor': anchor, 'focus': anchor},
      }, source);
    }
    await _document.request('executeCommand', {
      'command': {
        'command': 'formatTableCells',
        ..._targetFields,
        'borderScope': borderScope,
        'properties': patch,
      },
    }, source);
  }
}

void _checkTarget(
  Map<String, Object?> reply,
  String kind,
  NativeDocumentInfo source,
) {
  final target = reply['target'];
  if (reply['kind'] != kind ||
      target is! Map ||
      target['documentId'] != source.documentId ||
      target['revision'] != source.revision) {
    throw const FormatException('Cell selection document changed');
  }
}

extension NativeTableCellSelection on NativeDocument {
  bool get supportsCellRangeFormatting =>
      transport.capabilities['tableCellGridRange'] == true &&
      transport.capabilities['tableCellSelection'] == true &&
      transport.capabilities['tableCellAppearance'] == true;

  bool get supportsExplicitCellSelection =>
      supportsCellRangeFormatting &&
      transport.capabilities['nonContiguousTableCells'] == true;

  /// Selects a range or, with [anchor] and [cells], an explicit set of physical
  /// table cell indices. Native returns the authoritative deduplicated set.
  Future<NativeCellBlock?> selectTableCells(
    NativeDocumentInfo source, {
    required int page,
    Map<String, Object?>? anchor,
    NativeCellRange? range,
    ({double x, double y})? point,
    bool all = false,
    bool summaryOnly = false,
    List<int>? cells,
  }) async {
    // Keep the requested indices stable while waiting for the Native reply.
    final requestedCells = cells == null ? null : List<int>.unmodifiable(cells);
    if (requestedCells != null &&
        (!supportsExplicitCellSelection ||
            anchor == null ||
            requestedCells.isEmpty ||
            requestedCells.any((cell) => cell < 0 || cell > 0xffffffff) ||
            range != null ||
            point != null ||
            all ||
            summaryOnly)) {
      throw ArgumentError('Invalid explicit cell selection');
    }
    if (summaryOnly &&
        (anchor == null || range == null || point != null || all)) {
      throw ArgumentError(
        'A cell range summary requires an anchor and gridRange.',
      );
    }
    final reply = await request('tableCellSelection', {
      'page': page,
      'fontGeneration': source.fontGeneration,
      'anchor': ?anchor,
      'cells': ?requestedCells,
      if (range != null)
        'gridRange': {
          'startRow': range.startRow,
          'startColumn': range.startColumn,
          'endRow': range.endRow,
          'endColumn': range.endColumn,
        },
      if (point != null) 'point': {'x': point.x, 'y': point.y},
      if (all) 'all': true,
      if (summaryOnly &&
          transport.capabilities['tableCellSelectionSummary'] == true)
        'summaryOnly': true,
    }, source);
    _checkTarget(reply, 'tableCellSelection', source);
    if (reply['page'] != page ||
        reply['fontGeneration'] != source.fontGeneration) {
      throw const FormatException('Cell selection layout changed');
    }
    final selected = reply['selection'];
    if (selected == null) return null;
    if (selected is! Map ||
        selected['rectangular'] is! bool ||
        (requestedCells == null && selected['rectangular'] != true) ||
        selected['anchor'] is! Map<String, Object?> ||
        selected['focus'] is! Map<String, Object?> ||
        selected['gridRange'] is! Map ||
        selected['bounds'] is! List) {
      throw const FormatException('Invalid cell selection');
    }
    final grid = selected['gridRange'] as Map;
    final parsed = (
      startRow: grid['startRow'] as int,
      startColumn: grid['startColumn'] as int,
      endRow: grid['endRow'] as int,
      endColumn: grid['endColumn'] as int,
    );
    final rows = selected['rowCount'] as int;
    final columns = selected['columnCount'] as int;
    final count = selected['selectedCellCount'] as int;
    if (count < 1 ||
        parsed.startRow < 0 ||
        parsed.endRow >= rows ||
        parsed.startRow > parsed.endRow ||
        parsed.startColumn < 0 ||
        parsed.endColumn >= columns ||
        parsed.startColumn > parsed.endColumn) {
      throw const FormatException('Invalid cell selection range');
    }
    List<int>? explicitCells;
    if (requestedCells != null) {
      final requested = requestedCells.toSet();
      final chosen = selected['cellIndices'];
      if (chosen is! List ||
          chosen.length != count ||
          requested.length != count ||
          chosen.toSet().length != count ||
          !chosen.every((index) => index is int && requested.contains(index))) {
        throw const FormatException('Invalid explicit cell indices');
      }
      explicitCells = List<int>.unmodifiable(chosen.cast<int>());
    }
    final bounds = <NativeCellBounds>[];
    for (final rect in selected['bounds'] as List) {
      if (rect is! Map) throw const FormatException('Invalid cell bounds');
      final x = (rect['x'] as num).toDouble(),
          y = (rect['y'] as num).toDouble();
      final width = (rect['width'] as num).toDouble(),
          height = (rect['height'] as num).toDouble();
      if (!x.isFinite ||
          !y.isFinite ||
          !width.isFinite ||
          !height.isFinite ||
          width < 0 ||
          height < 0) {
        throw const FormatException('Invalid cell bounds');
      }
      bounds.add((x: x, y: y, width: width, height: height));
    }
    return NativeCellBlock._(
      this,
      source,
      parsed,
      rows,
      columns,
      count,
      explicitCells,
      bounds,
      {'anchor': selected['anchor'], 'focus': selected['focus']},
    );
  }
}
