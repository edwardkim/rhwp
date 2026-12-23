import 'dart:convert';
import 'dart:typed_data';

import 'package:flutter_test/flutter_test.dart';
import 'package:rhwp_native_reference/rhwp_native.dart';

import 'support/fake_transport.dart';

const _ownerLibrary = String.fromEnvironment('RHWP_OWNER_LIBRARY');
const _nativeLibrary = String.fromEnvironment('RHWP_NATIVE_LIBRARY');

class _Transport extends FakeTransport {
  _Transport() {
    capabilities.addAll({
      'richClipboardFragments': true,
      'maxClipboardFragmentBytes': 8,
      'maxHtmlObjectBytes': 8,
    });
  }
  final sent = <Map<String, Object?>>[];
  final sentBytes = <Uint8List>[];
  Map<String, Object?> fragment = const {};

  @override
  Map<String, Object?> get info => {
    ...super.info,
    'editing': true,
    'selection': {'anchor': 0, 'focus': 0},
  };

  @override
  Future<Map<String, Object?>> hostRequest(
    Map<String, Object?> request, {
    Uint8List? data,
  }) async {
    final op = request['op']! as String;
    if (op.startsWith('workerPaste')) {
      sent.add(request);
      sentBytes.add(data!);
      return _edited();
    }
    final command = request['command'];
    if (command is! Map || command['op'] == 'new' || command['op'] == 'info') {
      return super.hostRequest(request, data: data);
    }
    sent.add(Map<String, Object?>.from(command));
    if (command['op'] == 'copyFragment') {
      completions.add({
        'ok': true,
        'requestId': ++serial,
        'kind': 'clipboardFragment',
        'target': command['target'],
        'payload': {'plainText': '글', 'html': null},
        'buffer': 42,
        'byteLength': 4,
        ...fragment,
      });
      return {'ok': true, 'requestId': serial};
    }
    return _edited();
  }

  Map<String, Object?> _edited() {
    completions.add({
      'ok': true,
      'requestId': ++serial,
      'kind': 'edited',
      'outcome': {'revision': ++revision},
    });
    return {'ok': true, 'requestId': serial};
  }
}

Future<(_Transport, NativeDocument)> _open() async {
  final transport = _Transport();
  final document = await NativeDocument.connect(transport);
  addTearDown(document.dispose);
  await document.newDocument();
  return (transport, document);
}

Matcher _refused(String code) =>
    throwsA(isA<NativeCallException>().having((e) => e.code, 'code', code));

void main() {
  test('only caret movement keeps the rendered pages', () async {
    final (_, document) = await _open();
    Future<bool> repaints(String operation, Map<String, Object?> fields) async {
      final before = document.rasterInvalidationGeneration;
      await document.request(operation, fields);
      return document.rasterInvalidationGeneration != before;
    }

    for (final command in ['moveWordLeft', 'moveDocumentEnd', 'selectAll']) {
      expect(
        await repaints('executeCommand', {
          'command': {'command': command},
        }),
        isFalse,
        reason: command,
      );
    }
    for (final command in ['editStory', 'arrangeObjects', 'overwriteText']) {
      expect(
        await repaints('executeCommand', {
          'command': {'command': command},
        }),
        isTrue,
        reason: command,
      );
    }
    expect(await repaints('documentQuery', {'query': {}}), isFalse);
    expect(await repaints('removeFragment', {'source': {}}), isTrue);
  });

  test('a copied fragment is owned bytes with its text', () async {
    final (transport, document) = await _open();
    final source = {'kind': 'text', 'selection': document.info!.selection};
    final copied = await document.copyFragment(source, document.info!);
    expect(copied.bytes, [0, 0, 0, 255]);
    expect(copied.payload['plainText'], '글');
    expect(transport.sent.single['source'], source);
    expect(transport.released, [42]);

    transport.fragment = {'kind': 'edited'};
    await expectLater(
      document.copyFragment(source, document.info!),
      throwsFormatException,
    );
    expect(transport.copied, [42]);
    expect(transport.released, [42, 42]);
  });

  test('pasted bytes go only to the captured selection', () async {
    final (transport, document) = await _open();
    final opened = document.info!;
    final bytes = Uint8List.fromList([1, 2, 3]);
    final pasted = document.pasteFragment(bytes, opened);
    bytes[0] = 9;
    expect((await pasted)['kind'], 'edited');
    expect(transport.sent.single, {
      'op': 'workerPasteFragment',
      'worker': 11,
      'target': opened.target,
    });
    expect(transport.sentBytes.single, [1, 2, 3]);
    expect(document.info!.revision, opened.revision + 1);

    expect(
      () => document.pasteHtmlObjects(bytes, opened),
      _refused('staleDocument'),
    );
    expect(
      () => document.pasteHtmlObjects(Uint8List(9), document.info!),
      _refused('pasteLimit'),
    );
    expect(transport.sent, hasLength(1));
  });

  test(
    'copies a table into the text and edits a header with the real library',
    () async {
      final transport = await NativeOwnerTransport.connect(
        dispatcherLibrary: _ownerLibrary,
        nativeLibrary: _nativeLibrary,
      );
      addTearDown(transport.close);
      final document = await NativeDocument.connect(transport);
      addTearDown(document.dispose);
      await document.newDocument();
      final start = {
        'section': 0,
        'paragraph': 0,
        'scalarOffset': 0,
        'cellPath': <Object?>[],
      };
      final caret = {'anchor': start, 'focus': start};
      await document.request('beginEdit', {'selection': caret});

      final html = utf8.encode('<table><tr><td>가</td><td>나</td></tr></table>');
      await document.pasteHtmlObjects(html, document.info!);
      // 붙여넣은 표를 통째로 복사해 같은 자리에 다시 넣는다.
      for (var turn = 0; turn < 2; turn += 1) {
        await document.request('executeCommand', {
          'command': {'command': 'selectAll'},
        });
        final all = document.info!;
        final copied = await document.copyFragment({
          'kind': 'text',
          'selection': all.selection,
        }, all);
        expect(copied.bytes, isNotEmpty);
        await document.pasteFragment(copied.bytes, all);
        expect(document.info!.revision, greaterThan(all.revision));
      }

      await document.request('executeCommand', {
        'command': {
          'command': 'editStory',
          'action': {'kind': 'openHeaderFooter', 'page': 0, 'isHeader': true},
        },
      });
      final settings = await document.request('documentQuery', {
        'query': {'kind': 'sectionSettings', 'section': 0},
      });
      expect(settings['data'], isA<Map>());
      await document.request('undo');
    },
    skip: _ownerLibrary == '' || _nativeLibrary == ''
        ? 'Set RHWP_OWNER_LIBRARY and RHWP_NATIVE_LIBRARY.'
        : false,
  );
}
