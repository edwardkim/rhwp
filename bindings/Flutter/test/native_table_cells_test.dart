import 'dart:typed_data';

import 'package:flutter_test/flutter_test.dart';
import 'package:rhwp_native_reference/rhwp_native.dart';

import 'support/fake_transport.dart';

class _Cells extends FakeTransport {
  bool stale = false;
  bool explicitRectangle = false;
  List<Object?>? explicitIndices;
  final edits = <Map>[];
  final selections = <Map>[];
  final appearances = <Map>[];

  @override
  Map<String, Object?> get info => {...super.info, 'editing': true};

  @override
  Future<Map<String, Object?>> hostRequest(
    Map<String, Object?> request, {
    Uint8List? data,
  }) async {
    final command = request['command'] as Map?;
    final op = command?['op'];
    if (![
      'tableCellSelection',
      'tableCellAppearance',
      'executeCommand',
    ].contains(op)) {
      return super.hostRequest(request, data: data);
    }
    final id = ++serial;
    final reply = <String, Object?>{
      'ok': true,
      'requestId': id,
      'kind': op,
      'target': {
        'documentId': documentId,
        'revision': stale ? revision + 1 : revision,
      },
    };
    switch (op) {
      case 'tableCellSelection':
        selections.add(command!);
        final summary = command['summaryOnly'] == true;
        final requested = (command['cells'] as List?)?.cast<int>().toSet();
        final canonical = requested?.toList();
        canonical?.sort();
        final explicit = requested != null;
        reply.addAll({
          'page': 0,
          'fontGeneration': fontGeneration,
          'selection': {
            'rectangular': !explicit || explicitRectangle,
            'anchor': canonical == null
                ? {'physical': 0}
                : _position(canonical.first),
            'focus': canonical == null
                ? {'physical': 2}
                : _position(canonical.last),
            'rowCount': 2,
            'columnCount': 2,
            'selectedCellCount': requested?.length ?? 3,
            'cellIndices': canonical != null
                ? explicitIndices ?? canonical
                : (summary ? [] : [0, 1, 2]),
            'bounds': [
              if (!summary) {'x': 1, 'y': 2, 'width': 30, 'height': 20},
            ],
            'gridRange': {
              'startRow': 0,
              'startColumn': 0,
              'endRow': explicit && explicitRectangle ? 0 : 1,
              'endColumn': 1,
            },
          },
        });
      case 'tableCellAppearance':
        appearances.add(command!);
        reply['appearance'] = {
          'selectedCellCount': (command['cells'] as List?)?.length ?? 3,
          'editable': true,
          'values': {'fillType': null},
        };
      case 'executeCommand':
        edits.add(command!['command'] as Map);
        revision++;
    }
    completions.add(reply);
    return {'ok': true, 'requestId': id};
  }
}

Map<String, Object?> _position(int index) => {
  'section': 0,
  'paragraph': 0,
  'offset': 0,
  'cellPath': [
    {'control': 0, 'cell': index, 'paragraph': 0},
  ],
};

const _rangeCapabilities = {
  'tableCellGridRange': true,
  'tableCellSelection': true,
  'tableCellAppearance': true,
};

void main() {
  test(
    'explicit cells retain Native indices in reads and formatting',
    () async {
      final transport = _Cells()..explicitIndices = [0, 3];
      transport.capabilities.addAll({
        ..._rangeCapabilities,
        'nonContiguousTableCells': true,
      });
      final doc = await NativeDocument.connect(transport);
      addTearDown(doc.dispose);
      final source = await doc.newDocument();
      expect(doc.supportsExplicitCellSelection, isTrue);

      final indices = [3, 0, 3];
      final selection = doc.selectTableCells(
        source,
        page: 0,
        anchor: _position(0),
        cells: indices,
      );
      indices
        ..clear()
        ..add(1);
      final block = (await selection)!;
      expect(transport.selections.single['cells'], [3, 0, 3]);
      expect(block.explicitCells, [0, 3]);
      expect(() => block.explicitCells!.add(1), throwsUnsupportedError);
      expect(block.count, 2);
      expect(block.focusCellIndex, 3);
      final endpoints = {'anchor': _position(0), 'focus': _position(3)};

      expect((await block.appearance()).editable, isTrue);
      expect(transport.appearances.single['selection'], endpoints);
      expect(transport.appearances.single['cells'], [0, 3]);
      expect(transport.edits, isEmpty);

      await block.format({
        'borderRight': {'color': '#789abc'},
      }, borderScope: 'each');
      expect(transport.edits.single, {
        'command': 'formatTableCells',
        'selection': endpoints,
        'cells': [0, 3],
        'borderScope': 'each',
        'properties': {
          'borderRight': {'color': '#789abc'},
        },
      });
      await expectLater(
        block.appearance(),
        throwsA(isA<NativeCallException>()),
      );
    },
  );

  test(
    'explicit cell replies must contain exactly the requested set',
    () async {
      final transport = _Cells();
      transport.capabilities.addAll({
        ..._rangeCapabilities,
        'nonContiguousTableCells': true,
      });
      final doc = await NativeDocument.connect(transport);
      addTearDown(doc.dispose);
      final source = await doc.newDocument();
      Future<NativeCellBlock?> choose([List<int> cells = const [0, 3]]) =>
          doc.selectTableCells(
            source,
            page: 0,
            anchor: _position(0),
            cells: cells,
          );

      for (final returned in <List<Object?>>[
        [0],
        [0, 0],
        [0, 2],
        [0, '3'],
      ]) {
        transport.explicitIndices = returned;
        await expectLater(choose(), throwsFormatException);
      }
      transport.explicitRectangle = true;
      transport.explicitIndices = [0, 1];
      expect((await choose([1, 0]))!.explicitCells, [0, 1]);
      expect(transport.edits, isEmpty);
    },
  );

  test('invalid explicit selections are rejected before transport', () async {
    final transport = _Cells();
    transport.capabilities.addAll(_rangeCapabilities);
    final doc = await NativeDocument.connect(transport);
    addTearDown(doc.dispose);
    final source = await doc.newDocument();
    final anchor = _position(0);

    expect(doc.supportsExplicitCellSelection, isFalse);
    await expectLater(
      doc.selectTableCells(source, page: 0, anchor: anchor, cells: [0, 3]),
      throwsArgumentError,
    );
    transport.capabilities['nonContiguousTableCells'] = true;
    Future<void> reject({
      Map<String, Object?>? anchor,
      NativeCellRange? range,
      ({double x, double y})? point,
      bool all = false,
      bool summaryOnly = false,
      List<int> cells = const [0, 3],
    }) => expectLater(
      doc.selectTableCells(
        source,
        page: 0,
        anchor: anchor,
        range: range,
        point: point,
        all: all,
        summaryOnly: summaryOnly,
        cells: cells,
      ),
      throwsArgumentError,
    );
    await reject();
    await reject(anchor: anchor, cells: []);
    await reject(anchor: anchor, cells: [-1]);
    await reject(anchor: anchor, cells: [0x100000000]);
    await reject(anchor: anchor, point: (x: 1.0, y: 2.0));
    await reject(anchor: anchor, all: true);
    await reject(anchor: anchor, summaryOnly: true);
    await reject(
      anchor: anchor,
      range: (startRow: 0, startColumn: 0, endRow: 1, endColumn: 1),
    );
    expect(transport.selections, isEmpty);
  });

  test(
    'numeric summaries opt in on capable engines and keep legacy rectangles',
    () async {
      final transport = _Cells();
      final doc = await NativeDocument.connect(transport);
      addTearDown(doc.dispose);
      final source = await doc.newDocument();
      const anchor = {'physical': 0};
      const range = (startRow: 0, startColumn: 0, endRow: 1, endColumn: 1);
      Future<NativeCellBlock> choose({bool summary = false}) async =>
          (await doc.selectTableCells(
            source,
            page: 0,
            anchor: anchor,
            range: range,
            summaryOnly: summary,
          ))!;

      final legacy = await choose(summary: true);
      expect(transport.selections.last.containsKey('summaryOnly'), isFalse);
      expect(transport.selections.last.containsKey('cells'), isFalse);
      expect(legacy.explicitCells, isNull);
      expect(legacy.focusCellIndex, isNull);
      expect(legacy.bounds, isNotEmpty);
      transport.capabilities['tableCellSelectionSummary'] = true;
      final compact = await choose(summary: true);
      expect(transport.selections.last['summaryOnly'], isTrue);
      expect(compact.bounds, isEmpty);
      expect(compact.range, legacy.range);
      expect(compact.count, legacy.count);
      expect(compact.anchor, legacy.anchor);
      expect(compact.focus, legacy.focus);
      expect((await choose()).bounds, legacy.bounds);
      expect(transport.selections.last.containsKey('summaryOnly'), isFalse);
      await expectLater(
        doc.selectTableCells(
          source,
          page: 0,
          anchor: anchor,
          point: (x: 1.0, y: 2.0),
          summaryOnly: true,
        ),
        throwsArgumentError,
      );
      expect(transport.selections, hasLength(3));
    },
  );

  test('merged range supplies normalized endpoints; queries never invalidate the renderer', () async {
    final transport = _Cells();
    final doc = await NativeDocument.connect(transport);
    addTearDown(doc.dispose);
    final source = await doc.newDocument();
    expect(doc.supportsCellRangeFormatting, isFalse);
    transport.capabilities.addAll({
      'tableCellGridRange': true,
      'tableCellSelection': true,
      'tableCellAppearance': true,
    });
    expect(doc.supportsCellRangeFormatting, isTrue);
    final generation = doc.rasterInvalidationGeneration;
    final block = (await doc.selectTableCells(
      source,
      page: 0,
      anchor: {'physical': 0},
      range: (startRow: 1, startColumn: 0, endRow: 1, endColumn: 1),
    ))!;
    expect(block.range, (startRow: 0, startColumn: 0, endRow: 1, endColumn: 1));
    expect(block.count, 3);
    expect((await block.appearance()).values['fillType'], isNull);
    await block.format({}, borderScope: 'each');
    expect(doc.rasterInvalidationGeneration, generation);
    await block.format({
      'borderRight': {'color': '#789abc'},
    }, borderScope: 'outer');
    expect(transport.edits.single, {
      'command': 'formatTableCells',
      'selection': {
        'anchor': {'physical': 0},
        'focus': {'physical': 2},
      },
      'borderScope': 'outer',
      'properties': {
        'borderRight': {'color': '#789abc'},
      },
    });
    expect(doc.rasterInvalidationGeneration, generation + 1);
    await expectLater(block.appearance(), throwsA(isA<NativeCallException>()));
  });

  test(
    'selection and appearance replies must match their original target',
    () async {
      final transport = _Cells();
      final doc = await NativeDocument.connect(transport);
      addTearDown(doc.dispose);
      final source = await doc.newDocument();
      final block = (await doc.selectTableCells(
        source,
        page: 0,
        anchor: {'physical': 0},
      ))!;
      transport.stale = true;
      await expectLater(block.appearance(), throwsFormatException);
      await expectLater(
        doc.selectTableCells(source, page: 0, anchor: {'physical': 0}),
        throwsFormatException,
      );
      expect(transport.edits, isEmpty);
    },
  );
}
