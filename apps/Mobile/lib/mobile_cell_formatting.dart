import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:rhwp_native_reference/rhwp_native.dart';

Future<void> editMobileCellBlock(
  BuildContext context,
  NativeDocument document,
  NativeDocumentInfo source,
  int page,
  Map<String, Object?> position,
) async {
  final block = await _chooseMobileCellBlock(
    context,
    document,
    source,
    page,
    position,
    allowIndividual: document.supportsExplicitCellSelection,
  );
  if (block == null || !context.mounted) return;
  final appearance = await block.appearance();
  if (!context.mounted) return;
  final patch = await showDialog<_CellPatch>(
    context: context,
    builder: (_) =>
        _CellFormatDialog(block, appearance.editable, appearance.values),
  );
  if (patch != null && context.mounted) {
    await block.format(patch.properties, borderScope: patch.scope);
  }
}

Future<void> editMobileTableGrid(
  BuildContext context,
  NativeDocument document,
  NativeDocumentInfo source,
  int page,
  Map<String, Object?> position,
) async {
  final block = await _chooseMobileCellBlock(
    context,
    document,
    source,
    page,
    position,
  );
  if (block == null || !context.mounted) return;
  const labels = {
    NativeTableGridAction.insertRowAbove: '위에 행 삽입',
    NativeTableGridAction.insertRowBelow: '아래에 행 삽입',
    NativeTableGridAction.insertColumnLeft: '왼쪽에 열 삽입',
    NativeTableGridAction.insertColumnRight: '오른쪽에 열 삽입',
    NativeTableGridAction.deleteRow: '행 삭제',
    NativeTableGridAction.deleteColumn: '열 삭제',
    NativeTableGridAction.merge: '셀 병합',
    NativeTableGridAction.split: '셀 나누기',
    NativeTableGridAction.unmerge: '셀 병합 해제',
  };
  final actions = labels.entries.where((entry) => block.canEditGrid(entry.key));
  final action = await showDialog<NativeTableGridAction>(
    context: context,
    builder: (context) => SimpleDialog(
      title: const Text('표 구조 편집'),
      children: [
        Padding(
          padding: const EdgeInsets.symmetric(horizontal: 24),
          child: Text(
            actions.isEmpty
                ? '선택한 셀의 구조를 변경할 수 없습니다.'
                : _rangeDescription(block),
          ),
        ),
        for (final entry in actions)
          SimpleDialogOption(
            onPressed: () => Navigator.pop(context, entry.key),
            child: Text(entry.value),
          ),
        SimpleDialogOption(
          onPressed: () => Navigator.pop(context),
          child: const Text('취소'),
        ),
      ],
    ),
  );
  if (action == null || !context.mounted) return;
  if (action == NativeTableGridAction.split) {
    final split = await _chooseCellSplit(context, block);
    if (split != null && context.mounted) {
      await block.editGrid(action, split: split);
    }
  } else {
    await block.editGrid(action);
  }
}

Future<({int rows, int columns, bool equalRowHeight})?> _chooseCellSplit(
  BuildContext context,
  NativeCellBlock block,
) {
  final form = GlobalKey<FormState>();
  var rows = 1;
  var columns = 2;
  var equalRowHeight = true;
  return showDialog(
    context: context,
    builder: (context) => StatefulBuilder(
      builder: (context, setState) => AlertDialog(
        title: const Text('셀 나누기'),
        scrollable: true,
        content: Form(
          key: form,
          child: Column(
            mainAxisSize: MainAxisSize.min,
            children: [
              TextFormField(
                initialValue: '1',
                keyboardType: TextInputType.number,
                inputFormatters: [FilteringTextInputFormatter.digitsOnly],
                decoration: const InputDecoration(labelText: '행 수'),
                onChanged: (value) => rows = int.tryParse(value) ?? 0,
                validator: (_) =>
                    rows < 1 || rows > 256 ? '1~256을 입력하세요.' : null,
              ),
              TextFormField(
                initialValue: '2',
                keyboardType: TextInputType.number,
                inputFormatters: [FilteringTextInputFormatter.digitsOnly],
                decoration: const InputDecoration(labelText: '열 수'),
                onChanged: (value) => columns = int.tryParse(value) ?? 0,
                validator: (_) {
                  if (columns < 1 || columns > 256) return '1~256을 입력하세요.';
                  final added = rows * columns - 1;
                  if (added < 1) return '두 개 이상의 셀로 나누세요.';
                  if (added * block.count > 4096) return '한 번에 추가할 셀이 너무 많습니다.';
                  return null;
                },
              ),
              CheckboxListTile(
                title: const Text('행 높이를 같게'),
                value: equalRowHeight,
                onChanged: (value) =>
                    setState(() => equalRowHeight = value ?? false),
                contentPadding: EdgeInsets.zero,
              ),
            ],
          ),
        ),
        actions: [
          TextButton(
            onPressed: () => Navigator.pop(context),
            child: const Text('취소'),
          ),
          FilledButton(
            onPressed: () {
              if (form.currentState!.validate()) {
                Navigator.pop(context, (
                  rows: rows,
                  columns: columns,
                  equalRowHeight: equalRowHeight,
                ));
              }
            },
            child: const Text('나누기'),
          ),
        ],
      ),
    ),
  );
}

Future<NativeCellBlock?> _chooseMobileCellBlock(
  BuildContext context,
  NativeDocument document,
  NativeDocumentInfo source,
  int page,
  Map<String, Object?> position, {
  bool allowIndividual = false,
}) async {
  final first = await document.selectTableCells(
    source,
    page: page,
    anchor: position,
  );
  if (first == null || !context.mounted) return null;
  // Only small tables need their individual outlines for the touch preview.
  // Coordinates work for every size, including rows on another page.
  final overview = first.rows * first.columns <= 256
      ? await document.selectTableCells(
          source,
          page: page,
          anchor: position,
          all: true,
        )
      : null;
  if (!context.mounted) return null;
  return showDialog<NativeCellBlock>(
    context: context,
    builder: (_) => _CellRangeDialog(
      first: first,
      overview: overview,
      allowIndividual: allowIndividual,
      query: ({anchor, range, point, summaryOnly = false, cells}) =>
          document.selectTableCells(
            source,
            page: page,
            anchor: anchor,
            range: range,
            point: point,
            summaryOnly: summaryOnly,
            cells: cells,
          ),
    ),
  );
}

typedef _Point = ({double x, double y});
typedef _CellQuery = Future<NativeCellBlock?> Function({
  Map<String, Object?>? anchor,
  NativeCellRange? range,
  _Point? point,
  bool summaryOnly,
  List<int>? cells,
});
typedef _CellPatch = ({String scope, Map<String, Object?> properties});

String _rangeDescription(NativeCellBlock block) {
  if (block.explicitCells != null) return '개별 셀 ${block.count}개';
  final r = block.range;
  final start = '${r.startRow + 1}행 ${r.startColumn + 1}열';
  final end = '${r.endRow + 1}행 ${r.endColumn + 1}열';
  return '${start == end ? start : '$start – $end'} · ${block.count}셀';
}

class _CellRangeDialog extends StatefulWidget {
  const _CellRangeDialog({
    required this.first,
    required this.overview,
    required this.query,
    required this.allowIndividual,
  });
  final NativeCellBlock first;
  final NativeCellBlock? overview;
  final _CellQuery query;
  final bool allowIndividual;

  @override
  State<_CellRangeDialog> createState() => _CellRangeDialogState();
}

class _CellRangeDialogState extends State<_CellRangeDialog> {
  late NativeCellBlock selected = widget.first;
  late final fields = List.generate(4, (_) => TextEditingController());
  bool busy = false;
  bool dirty = false;
  bool individual = false;
  String? error;

  @override
  void initState() {
    super.initState();
    _writeRange(selected.range);
  }

  void _writeRange(NativeCellRange r) {
    final values = [r.startRow, r.startColumn, r.endRow, r.endColumn];
    for (var i = 0; i < fields.length; i++) {
      fields[i].text = (values[i] + 1).toString();
    }
  }

  @override
  void dispose() {
    for (final field in fields) {
      field.dispose();
    }
    super.dispose();
  }

  Future<void> _resolve(
    Future<NativeCellBlock?> Function() query, {
    bool accept = false,
  }) async {
    if (busy) return;
    setState(() {
      busy = true;
      error = null;
    });
    try {
      final block = await query();
      if (!mounted || ModalRoute.of(context)?.isCurrent != true) return;
      if (block == null) {
        setState(() => error = '표 안의 셀을 선택하세요.');
        return;
      }
      if (accept) {
        Navigator.pop(context, block);
      } else {
        setState(() {
          selected = block;
          dirty = false;
          if (!individual) _writeRange(block.range);
        });
      }
    } catch (e) {
      if (mounted) setState(() => error = e.toString());
    } finally {
      if (mounted) setState(() => busy = false);
    }
  }

  Future<void> _accept() async {
    if (!dirty) {
      Navigator.pop(context, selected);
      return;
    }
    final coords = fields.map((f) => int.tryParse(f.text.trim()) ?? 0).toList();
    if (coords.any((v) => v < 1) ||
        coords[0] > selected.rows ||
        coords[2] > selected.rows ||
        coords[1] > selected.columns ||
        coords[3] > selected.columns) {
      setState(
        () => error =
            '행은 1~${selected.rows}, 열은 1~${selected.columns} 사이로 입력하세요.',
      );
      return;
    }
    final r = (
      startRow: coords[0] - 1,
      startColumn: coords[1] - 1,
      endRow: coords[2] - 1,
      endColumn: coords[3] - 1,
    );
    await _resolve(
      () => widget.query(
        anchor: widget.first.anchor,
        range: r,
        summaryOnly: true,
      ),
      accept: true,
    );
  }

  void _switchSelectionMode(bool value) {
    setState(() {
      individual = value;
      selected = widget.first;
      dirty = false;
      error = null;
      _writeRange(selected.range);
    });
  }

  Future<void> _toggleIndividualCell() async {
    final row = int.tryParse(fields[0].text.trim()) ?? 0;
    final column = int.tryParse(fields[1].text.trim()) ?? 0;
    if (row < 1 ||
        row > selected.rows ||
        column < 1 ||
        column > selected.columns) {
      setState(() => error = '표 안의 행과 열을 입력하세요.');
      return;
    }
    await _toggleCell(
      () => widget.query(
        anchor: widget.first.anchor,
        range: (
          startRow: row - 1,
          startColumn: column - 1,
          endRow: row - 1,
          endColumn: column - 1,
        ),
        summaryOnly: true,
      ),
    );
  }

  Future<void> _toggleCell(Future<NativeCellBlock?> Function() query) async {
    await _resolve(() async {
      final index = (await query())?.focusCellIndex;
      if (index == null) return null;
      final cells = {...?selected.explicitCells};
      if (!cells.remove(index)) cells.add(index);
      return cells.isEmpty
          ? widget.first
          : widget.query(anchor: widget.first.anchor, cells: cells.toList());
    });
  }

  Widget _field(int i, String label) => Expanded(
    child: TextField(
      controller: fields[i],
      enabled: !busy,
      keyboardType: TextInputType.number,
      textInputAction: i == 3 ? TextInputAction.done : TextInputAction.next,
      inputFormatters: [FilteringTextInputFormatter.digitsOnly],
      decoration: InputDecoration(labelText: label),
      onChanged: (_) => setState(() {
        if (!individual) dirty = true;
        error = null;
      }),
    ),
  );

  @override
  Widget build(BuildContext context) {
    final overview = widget.overview;
    return AlertDialog(
      title: const Text('셀 범위 선택'),
      content: SizedBox(
        width: 360,
        child: SingleChildScrollView(
          child: Column(
            mainAxisSize: MainAxisSize.min,
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              if (widget.allowIndividual)
                FilterChip(
                  label: const Text('개별 셀 선택'),
                  selected: individual,
                  onSelected: busy ? null : _switchSelectionMode,
                ),
              if (overview != null && overview.bounds.isNotEmpty) ...[
                if (!individual) const Text('끝 셀을 누르거나 시작 셀에서 끝 셀까지 드래그하세요.'),
                _CellMap(
                  overview.bounds,
                  dirty || (individual && selected.explicitCells == null)
                      ? const []
                      : selected.bounds,
                  (start, end) {
                    if (individual) {
                      _toggleCell(
                        () => widget.query(
                          anchor: widget.first.anchor,
                          point: end,
                        ),
                      );
                      return;
                    }
                    _resolve(() async {
                      final anchor = start == null
                          ? selected.anchor
                          : (await widget.query(
                              anchor: widget.first.anchor,
                              point: start,
                            ))?.focus;
                      return anchor == null
                          ? null
                          : widget.query(anchor: anchor, point: end);
                    });
                  },
                  enabled: !busy,
                  draggable: !individual,
                ),
              ],
              Text('${selected.rows}행 × ${selected.columns}열'),
              if (individual) ...[
                Row(
                  children: [
                    _field(0, '행'),
                    const SizedBox(width: 12),
                    _field(1, '열'),
                  ],
                ),
                TextButton(
                  onPressed: busy ? null : _toggleIndividualCell,
                  child: const Text('셀 선택 전환'),
                ),
              ] else ...[
                Row(
                  children: [
                    _field(0, '시작 행'),
                    const SizedBox(width: 12),
                    _field(1, '시작 열'),
                  ],
                ),
                Row(
                  children: [
                    _field(2, '끝 행'),
                    const SizedBox(width: 12),
                    _field(3, '끝 열'),
                  ],
                ),
                TextButton(
                  onPressed: busy
                      ? null
                      : () => _resolve(
                          () async =>
                              overview ??
                              await widget.query(
                                anchor: widget.first.anchor,
                                summaryOnly: true,
                                range: (
                                  startRow: 0,
                                  startColumn: 0,
                                  endRow: selected.rows - 1,
                                  endColumn: selected.columns - 1,
                                ),
                              ),
                        ),
                  child: const Text('표 전체 선택'),
                ),
              ],
              if (!dirty)
                Semantics(
                  liveRegion: true,
                  child: Text(
                    individual && selected.explicitCells == null
                        ? '선택한 셀 없음'
                        : _rangeDescription(selected),
                  ),
                ),
              if (error != null)
                Text(
                  error!,
                  style: TextStyle(color: Theme.of(context).colorScheme.error),
                ),
            ],
          ),
        ),
      ),
      actions: [
        TextButton(
          onPressed: () => Navigator.pop(context),
          child: const Text('취소'),
        ),
        FilledButton(
          onPressed: busy || (individual && selected.explicitCells == null)
              ? null
              : _accept,
          child: const Text('다음'),
        ),
      ],
    );
  }
}

Rect _rect(NativeCellBounds b) => Rect.fromLTWH(b.x, b.y, b.width, b.height);

class _CellMap extends StatefulWidget {
  const _CellMap(
    this.cells,
    this.selected,
    this.onRange, {
    required this.enabled,
    required this.draggable,
  });
  final List<NativeCellBounds> cells, selected;
  final void Function(_Point? start, _Point end) onRange;
  final bool enabled;
  final bool draggable;
  @override
  State<_CellMap> createState() => _CellMapState();
}

class _CellMapState extends State<_CellMap> {
  Offset? start, end;

  @override
  Widget build(BuildContext context) {
    final rect = widget.cells.map(_rect).reduce((a, b) => a.expandToInclude(b));
    if (rect.isEmpty) return const SizedBox.shrink();
    return Padding(
      padding: const EdgeInsets.symmetric(vertical: 10),
      child: SizedBox(
        height: 112,
        width: double.infinity,
        child: LayoutBuilder(
          builder: (context, constraints) {
            final size = constraints.biggest;
            final fit = applyBoxFit(
              BoxFit.contain,
              rect.size,
              size,
            ).destination;
            final shown = Alignment.center.inscribe(fit, Offset.zero & size);
            _Point point(Offset offset) => (
              x:
                  rect.left +
                  (offset.dx - shown.left) * rect.width / shown.width,
              y:
                  rect.top +
                  (offset.dy - shown.top) * rect.height / shown.height,
            );
            return GestureDetector(
              excludeFromSemantics: true,
              behavior: HitTestBehavior.opaque,
              onTapUp: widget.enabled
                  ? (d) => widget.onRange(null, point(d.localPosition))
                  : null,
              onPanDown: widget.enabled && widget.draggable
                  ? (d) {
                      start = d.localPosition;
                    }
                  : null,
              onPanUpdate: widget.enabled && widget.draggable
                  ? (d) => setState(() => end = d.localPosition)
                  : null,
              onPanCancel: () => setState(() {
                start = end = null;
              }),
              onPanEnd: widget.enabled && widget.draggable
                  ? (_) {
                      if (start != null && end != null) {
                        widget.onRange(point(start!), point(end!));
                      }
                      setState(() {
                        start = end = null;
                      });
                    }
                  : null,
              child: CustomPaint(
                key: const ValueKey('table-cell-preview'),
                painter: _CellMapPainter(
                  rect,
                  shown,
                  widget.cells,
                  widget.selected,
                  Theme.of(context).colorScheme,
                  start != null && end != null
                      ? Rect.fromPoints(start!, end!)
                      : null,
                ),
              ),
            );
          },
        ),
      ),
    );
  }
}

class _CellMapPainter extends CustomPainter {
  const _CellMapPainter(
    this.source,
    this.shown,
    this.cells,
    this.selected,
    this.colors,
    this.drag,
  );
  final Rect source, shown;
  final List<NativeCellBounds> cells, selected;
  final ColorScheme colors;
  final Rect? drag;
  @override
  void paint(Canvas canvas, Size size) {
    final scale = shown.width / source.width;
    canvas.save();
    canvas.translate(shown.left, shown.top);
    canvas.scale(scale);
    canvas.translate(-source.left, -source.top);
    final paint = Paint()..color = colors.primaryContainer;
    for (final cell in selected) {
      canvas.drawRect(_rect(cell), paint);
    }
    paint
      ..color = colors.outline
      ..style = PaintingStyle.stroke
      ..strokeWidth = 1 / scale;
    for (final cell in cells) {
      canvas.drawRect(_rect(cell), paint);
    }
    canvas.restore();
    if (drag != null) {
      canvas.drawRect(
        drag!.intersect(shown),
        Paint()..color = colors.primary.withValues(alpha: .25),
      );
    }
  }

  @override
  bool shouldRepaint(_CellMapPainter old) =>
      source != old.source ||
      shown != old.shown ||
      !identical(cells, old.cells) ||
      !identical(selected, old.selected) ||
      colors != old.colors ||
      drag != old.drag;
}

const _sides = {
  'borderTop': '위',
  'borderBottom': '아래',
  'borderLeft': '왼쪽',
  'borderRight': '오른쪽',
};
const _lines = [
  '없음',
  '실선',
  '파선',
  '점선',
  '일점쇄선',
  '이점쇄선',
  '긴 파선',
  '원형 점선',
  '이중 실선',
  '가는 선·굵은 선',
  '굵은 선·가는 선',
  '가는 선·굵은 선·가는 선',
  '물결',
  '이중 물결',
  '굵은 입체선',
  '굵은 입체선 반전',
  '가는 입체선',
  '가는 입체선 반전',
];
const _widths = [
  '0.1',
  '0.12',
  '0.15',
  '0.2',
  '0.25',
  '0.3',
  '0.4',
  '0.5',
  '0.6',
  '0.7',
  '1',
  '1.5',
  '2',
  '3',
  '4',
  '5',
];
final _rgb = RegExp(r'^#[0-9a-fA-F]{6}$');

class _CellFormatDialog extends StatefulWidget {
  const _CellFormatDialog(this.block, this.editable, this.values);
  final NativeCellBlock block;
  final bool editable;
  final Map<String, Object?> values;
  @override
  State<_CellFormatDialog> createState() => _CellFormatDialogState();
}

class _CellFormatDialogState extends State<_CellFormatDialog> {
  var scope = 'each';
  var fill = 'keep';
  var line = -1, width = -1;
  final sides = _sides.keys.toSet();
  late final fillColor = TextEditingController(
    text: widget.values['fillColor'] is String
        ? widget.values['fillColor'] as String
        : '#ffffff',
  );
  final borderColor = TextEditingController();
  String? error;

  @override
  void dispose() {
    fillColor.dispose();
    borderColor.dispose();
    super.dispose();
  }

  void _apply() {
    final color = borderColor.text.trim();
    final background = fillColor.text.trim();
    if (fill == 'solid' && !_rgb.hasMatch(background) ||
        color.isNotEmpty && !_rgb.hasMatch(color)) {
      setState(() => error = '색을 #RRGGBB 형식으로 입력하세요.');
      return;
    }
    final stroke = <String, Object?>{
      if (line >= 0) 'type': line,
      if (width >= 0) 'width': width,
      if (color.isNotEmpty) 'color': color,
    };
    if (stroke.isNotEmpty && sides.isEmpty) {
      setState(() => error = '서식을 바꿀 테두리를 선택하세요.');
      return;
    }
    final properties = <String, Object?>{
      if (fill != 'keep') 'fillType': fill,
      if (fill == 'solid') 'fillColor': background,
      if (stroke.isNotEmpty)
        for (final side in sides) side: stroke,
    };
    Navigator.pop(context, (scope: scope, properties: properties));
  }

  Widget _choice<T>(
    String label,
    T value,
    Map<T, String> options,
    ValueChanged<T> change,
  ) {
    return DropdownButtonFormField<T>(
      key: ValueKey(label),
      initialValue: value,
      isExpanded: true,
      decoration: InputDecoration(labelText: label),
      items: [
        for (final item in options.entries)
          DropdownMenuItem(value: item.key, child: Text(item.value)),
      ],
      onChanged: (v) {
        if (v != null) setState(() => change(v));
      },
    );
  }

  String _borderValue(String side) {
    final edge = widget.values[side];
    if (edge is! Map) return '혼합';
    final type = edge['type'], w = edge['width'], color = edge['color'];
    if (type == 0) return '없음';
    return [
      type is int && type >= 0 && type < _lines.length
          ? _lines[type]
          : '선 종류 혼합',
      w is int && w >= 0 && w < _widths.length ? '${_widths[w]} mm' : '굵기 혼합',
      color ?? '색 혼합',
    ].join(' · ');
  }

  @override
  Widget build(BuildContext context) {
    final values = widget.values;
    final currentFill = switch (values['fillType']) {
      'none' => '없음',
      'solid' => values['fillColor'] ?? '색 혼합',
      _ => '혼합',
    };
    final changed =
        fill != 'keep' ||
        line >= 0 ||
        width >= 0 ||
        borderColor.text.trim().isNotEmpty;
    return AlertDialog(
      title: const Text('셀 테두리와 배경'),
      content: SizedBox(
        width: 360,
        child: SingleChildScrollView(
          child: Column(
            mainAxisSize: MainAxisSize.min,
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Text(_rangeDescription(widget.block)),
              if (!widget.editable) const Text('보호된 선택 범위 · 읽기 전용'),
              ExpansionTile(
                tilePadding: EdgeInsets.zero,
                initiallyExpanded: !widget.editable,
                title: const Text('현재 서식'),
                children: [
                  Align(
                    alignment: Alignment.centerLeft,
                    child: Text('배경: $currentFill'),
                  ),
                  for (final side in _sides.entries)
                    Align(
                      alignment: Alignment.centerLeft,
                      child: Text('${side.value}: ${_borderValue(side.key)}'),
                    ),
                ],
              ),
              if (widget.editable) ...[
                _choice('배경', fill, {
                  'keep': '유지',
                  'solid': '색 채우기',
                  'none': '채우기 없음',
                }, (v) => fill = v),
                if (fill == 'solid')
                  TextField(
                    controller: fillColor,
                    decoration: const InputDecoration(
                      labelText: '배경색',
                      hintText: '#RRGGBB',
                    ),
                  ),
                _choice('테두리 적용 범위', scope, {
                  'each': '각 셀',
                  'outer': '선택 영역 바깥쪽',
                  'inner': '선택 영역 안쪽',
                  'asOne': '한 셀처럼',
                }, (v) => scope = v),
                Wrap(
                  spacing: 4,
                  children: [
                    for (final side in _sides.entries)
                      FilterChip(
                        label: Text(side.value),
                        selected: sides.contains(side.key),
                        onSelected: (on) => setState(
                          () =>
                              on ? sides.add(side.key) : sides.remove(side.key),
                        ),
                      ),
                  ],
                ),
                _choice('선 종류', line, {
                  -1: '유지',
                  for (final (i, s) in _lines.indexed) i: s,
                }, (v) => line = v),
                _choice('선 굵기 (mm)', width, {
                  -1: '유지',
                  for (final (i, s) in _widths.indexed) i: s,
                }, (v) => width = v),
                TextField(
                  controller: borderColor,
                  onChanged: (_) => setState(() {}),
                  decoration: const InputDecoration(
                    labelText: '선 색',
                    hintText: '기존 색 유지 또는 #RRGGBB',
                  ),
                ),
                if (error != null)
                  Text(
                    error!,
                    style: TextStyle(
                      color: Theme.of(context).colorScheme.error,
                    ),
                  ),
              ],
            ],
          ),
        ),
      ),
      actions: [
        TextButton(
          onPressed: () => Navigator.pop(context),
          child: Text(widget.editable ? '취소' : '닫기'),
        ),
        if (widget.editable)
          FilledButton(
            onPressed: changed ? _apply : null,
            child: const Text('적용'),
          ),
      ],
    );
  }
}
