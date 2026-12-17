// Native editing contract for the first-table example. No rendering required.
import 'dart:io';

import 'package:flutter_test/flutter_test.dart';
import 'package:rhwp_native_reference/rhwp_native.dart';

import '../example/bin/first_table.dart' as example;

const _owner = String.fromEnvironment('RHWP_OWNER_LIBRARY');
const _native = String.fromEnvironment('RHWP_NATIVE_LIBRARY');

void main() {
  for (final format in ['hwp', 'hwpx']) {
    test(
      'diagonal cells survive undo, redo and two $format saves',
      () async {
        final directory = await Directory.systemTemp.createTemp('rhwp-cells-');
        addTearDown(() => directory.delete(recursive: true));
        final document = await NativeDocument.connect(
          await NativeOwnerTransport.connect(
            dispatcherLibrary: _owner,
            nativeLibrary: _native,
          ),
        );
        addTearDown(document.dispose);
        final anchor = await example.insertTable(document);
        // Read by row and column independently of the explicit-index request.
        Future<List<Object?>> colours() async {
          final result = <Object?>[];
          for (final (row, column) in [(0, 0), (0, 1), (1, 0), (1, 1)]) {
            final cell = await document.selectTableCells(
              document.info!,
              page: 0,
              anchor: anchor,
              range: (
                startRow: row,
                startColumn: column,
                endRow: row,
                endColumn: column,
              ),
            );
            expect(cell!.count, 1);
            result.add((await cell.appearance()).values['fillColor']);
          }
          return result;
        }

        final original = await colours();
        expect(original, isNot(contains(example.fill)));
        final expected = [example.fill, original[1], original[2], example.fill];
        await example.shadeDiagonal(document, anchor);
        expect(await colours(), expected);
        await document.request('undo');
        expect(await colours(), original);
        await document.request('redo');
        expect(await colours(), expected);

        final files = NativeFileStore(document);
        for (var cycle = 1; cycle <= 2; cycle++) {
          final path = directory.uri
              .resolve('table-$cycle.$format')
              .toFilePath();
          final saved = await files.saveCheckpoint(
            destination: path,
            checkpoint: document.info!,
            requireNew: true,
          );
          expect(saved.cancelled, isFalse);
          await files.openPath(path);
          expect(await colours(), expected);
          expect(await example.cellColours(document, anchor), expected);
        }
      },
      skip: _owner.isEmpty || _native.isEmpty
          ? 'Set RHWP_OWNER_LIBRARY and RHWP_NATIVE_LIBRARY for real file I/O.'
          : false,
    );
  }
}
