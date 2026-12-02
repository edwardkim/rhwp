import 'dart:async';
import 'dart:typed_data';

import 'package:flutter_test/flutter_test.dart';
import 'package:rhwp_native_reference/rhwp_native.dart';

import 'support/fake_transport.dart';

class _PictureTransport extends FakeTransport {
  Map<String, Object?>? submitted;
  final reply = <String, Object?>{};

  @override
  Future<Map<String, Object?>> hostRequest(
    Map<String, Object?> request, {
    Uint8List? data,
  }) async {
    final result = await super.hostRequest(request, data: data);
    final command = request['command'] as Map?;
    if (command?['op'] == 'exportPictureOriginal') {
      submitted = Map<String, Object?>.from(command!);
      completions.add({
        'ok': true,
        'requestId': serial,
        'target': command['target'],
        'kind': 'pictureOriginal',
        'mimeType': 'image/jpeg',
        'extension': 'jpeg',
        'buffer': 47,
        'byteLength': 3,
        ...reply,
      });
    }
    return result;
  }
}

void main() {
  late _PictureTransport transport;
  late NativeDocument document;
  late NativeDocumentInfo opened;
  const address = {'section': 0, 'paragraph': 1, 'control': 2};
  setUp(() async {
    transport = _PictureTransport()
      ..capabilities['exportPictureOriginal'] = true;
    document = await NativeDocument.connect(transport);
    opened = await document.newDocument();
    addTearDown(document.dispose);
  });

  test('exports only the explicitly requested original, without refreshing or changing the view', () async {
    final input = Map.of(address);
    final generation = document.viewGeneration;
    transport.copyGate = Completer<Uint8List>()
      ..complete(Uint8List.fromList([7, 1, 3]));
    final result = document.exportPictureOriginal(input, opened);
    input['control'] = 11;
    final original = await result;
    expect(transport.submitted?['address'], address);
    expect(transport.submitted?['maxOutputBytes'], maxReferenceBytes);
    expect(original.bytes, [7, 1, 3]);
    expect(original.mimeType, 'image/jpeg');
    expect(original.extension, 'jpeg');
    expect(transport.copied, [47]);
    expect(transport.released, [47]);
    expect(transport.commands, ['new', 'exportPictureOriginal']);
    expect(document.viewGeneration, generation);
  });

  test('rejects stale, unbounded or unsafe metadata before copying and frees each buffer', () async {
    for (final invalid in [
      {
        'target': {'documentId': -1, 'revision': 0},
      },
      {'byteLength': maxReferenceBytes + 1},
      {'byteLength': 0},
      {'extension': '../jpg'},
      {'mimeType': 'image/\njpeg'},
    ]) {
      transport.reply
        ..clear()
        ..addAll(invalid);
      await expectLater(
        document.exportPictureOriginal(address, opened),
        throwsFormatException,
      );
    }
    expect(transport.copied, isEmpty);
    expect(transport.released, List.filled(5, 47));
  });

  test('rejects incomplete transport copies without releasing twice', () async {
    transport.copyGate = Completer<Uint8List>()..complete(Uint8List(1));
    await expectLater(
      document.exportPictureOriginal(address, opened),
      throwsFormatException,
    );
    expect(transport.released, [47]);
  });

  test('rejects a nested or out-of-range address before submitting', () {
    for (final invalid in [
      {
        ...address,
        'cellPath': [0],
      },
      {...address, 'section': 0x100000000},
    ]) {
      expect(
        () => document.exportPictureOriginal(invalid, opened),
        throwsFormatException,
      );
    }
    expect(transport.submitted, isNull);
  });

  test('does not submit disabled or obsolete requests', () async {
    transport.capabilities.remove('exportPictureOriginal');
    expect(
      () => document.exportPictureOriginal(address, opened),
      throwsA(isA<NativeCallException>()),
    );
    transport.capabilities['exportPictureOriginal'] = true;
    await document.newDocument();
    expect(
      () => document.exportPictureOriginal(address, opened),
      throwsA(isA<NativeCallException>()),
    );
    expect(transport.submitted, isNull);
  });
}
