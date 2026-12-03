import 'dart:typed_data';

import 'package:flutter_test/flutter_test.dart';
import 'package:rhwp_native_reference/rhwp_native.dart';

import 'support/fake_transport.dart';

class _Cells extends FakeTransport {
  bool stale = false;
  final edits = <Map>[];
  final selections = <Map>[];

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
        reply.addAll({
          'page': 0,
          'fontGeneration': fontGeneration,
          'selection': {
            'rectangular': true,
            'anchor': {'physical': 0},
            'focus': {'physical': 2},
            'rowCount': 2,
            'columnCount': 2,
            'selectedCellCount': 3,
            'cellIndices': summary ? [] : [0, 1, 2],
            'bounds': [
              if (!summary) {'x': 1, 'y': 2, 'width': 30, 'height': 20},
            ],
            'gridRange': {
              'startRow': 0,
              'startColumn': 0,
              'endRow': 1,
              'endColumn': 1,
            },
          },
        });
      case 'tableCellAppearance':
        reply['appearance'] = {
          'selectedCellCount': 3,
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

void main() {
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
