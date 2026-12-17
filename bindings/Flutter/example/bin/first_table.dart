import 'dart:io';

import 'package:rhwp_native_reference/rhwp_native.dart';

/// Create a document, shade two cells and verify the saved file without a GUI.
Future<void> main(List<String> args) async {
  if (args.length != 3) {
    stderr.writeln(
      'Usage: dart run example/bin/first_table.dart <owner> <native> <new.hwp(x)>',
    );
    exitCode = 64;
    return;
  }

  final transport = await NativeOwnerTransport.connect(
    dispatcherLibrary: args[0],
    nativeLibrary: args[1],
  );
  final document = await NativeDocument.connect(transport);
  try {
    final anchor = await insertTable(document);
    final original = await cellColours(document, anchor);
    await shadeDiagonal(document, anchor);

    // Refuse overwrites and lossy saves. Read the published file back from disk.
    final files = NativeFileStore(document);
    final saved = await files.saveCheckpoint(
      destination: args[2],
      checkpoint: document.info!,
      requireNew: true,
    );
    if (saved.cancelled) throw StateError('Save requires review of data loss.');
    await files.openPath(args[2]);
    final colours = await cellColours(document, anchor);
    if (colours[0] != fill ||
        colours[3] != fill ||
        colours[1] != original[1] ||
        colours[2] != original[2]) {
      throw StateError('Unexpected cell colours after reopen: $colours');
    }
    stdout.writeln('Reopened ${args[2]}: $colours');
  } on NativeFileChanged catch (error) {
    stderr.writeln(
      'Choose a new output path. File not replaced: ${error.path}',
    );
    exitCode = 1;
  } finally {
    await document.dispose();
  }
}

const fill = '#bbaacc';

Future<Map<String, Object?>> insertTable(NativeDocument document) async {
  if (!document.supportsExplicitCellSelection ||
      document.transport.capabilities['createTable'] != true) {
    throw UnsupportedError('Use the Native library built from this checkout.');
  }
  final info = await document.newDocument();
  final page = await document.request('pageSetup', {'page': 0}, info);
  final start = (page['pageSetup'] as Map)['startPosition'];
  await document.request('beginEdit', {
    'selection': {'anchor': start, 'focus': start},
  }, info);
  await document.request('executeCommand', {
    'command': {'command': 'createTable', 'rows': 2, 'columns': 2},
  });
  // In this new document the only table stays at this address after saving.
  return document.info!.selection!['focus'] as Map<String, Object?>;
}

Future<void> shadeDiagonal(
  NativeDocument document,
  Map<String, Object?> anchor,
) async {
  final block = await document.selectTableCells(
    document.info!,
    page: 0,
    anchor: anchor,
    cells: const [0, 3],
  );
  if (block == null || !(await block.appearance()).editable) {
    throw StateError('The selected cells cannot be edited.');
  }
  await block.format({
    'fillType': 'solid',
    'fillColor': fill,
  }, borderScope: 'each');
}

Future<List<Object?>> cellColours(
  NativeDocument document,
  Map<String, Object?> anchor,
) async {
  final colours = <Object?>[];
  for (var index = 0; index < 4; index++) {
    final cell = await document.selectTableCells(
      document.info!,
      page: 0,
      anchor: anchor,
      cells: [index],
    );
    if (cell == null) throw StateError('Missing cell $index');
    colours.add((await cell.appearance()).values['fillColor']);
  }
  return colours;
}
