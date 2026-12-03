import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:rhwp_native_reference/rhwp_native_flutter.dart';

import 'native_multipage_integration_test.dart' show pumpUntil;

const _owner = String.fromEnvironment('RHWP_OWNER_LIBRARY');
const _native = String.fromEnvironment('RHWP_NATIVE_LIBRARY');

// Inspect the real worker only between document operations, while widget
// frames and their queued timers are paused in the test harness.
Future<Map> _stats(WidgetTester tester, NativeDocument doc) async {
  expect(doc.isIdle, isTrue);
  return (await tester.runAsync(() async {
    final submitted = await doc.transport.hostRequest({
      'op': 'workerSubmit',
      'worker': doc.worker,
      'command': {'op': 'rasterCacheStats', 'target': doc.info!.target},
    });
    for (var i = 0; i < 500; ++i) {
      final reply = await doc.transport.pollWorker(doc.worker);
      if (reply != null) {
        expect(reply['requestId'], submitted['requestId']);
        return reply['stats']! as Map;
      }
      await Future<void>.delayed(const Duration(milliseconds: 2));
    }
    throw StateError('Timed out reading Native cache statistics.');
  }))!;
}

Future<Map> _waitForCount(
  WidgetTester tester,
  NativeDocument document,
  String counter,
  int minimum,
) async {
  Map stats = {};
  for (var i = 0; i < 160; ++i) {
    await tester.pump(const Duration(milliseconds: 10));
    await tester.runAsync(
      () => Future<void>.delayed(const Duration(milliseconds: 5)),
    );
    if (!document.isIdle) continue;
    stats = await _stats(tester, document);
    if ((stats[counter] as int) >= minimum) return stats;
  }
  fail('Native $counter did not reach $minimum: $stats');
}

void main() {
  testWidgets(
    'touch editing reuses one page and releases it on memory pressure',
    (tester) async {
      final document = (await tester.runAsync(() async {
        final transport = await NativeOwnerTransport.connect(
          dispatcherLibrary: _owner,
          nativeLibrary: _native,
        );
        final document = await NativeDocument.connect(transport);
        await document.newDocument();
        return document;
      }))!;
      NativeDocumentViewport? layout;
      NativeEditorController? editor;
      try {
        await tester.pumpWidget(
          MaterialApp(
            home: MediaQuery(
              data: const MediaQueryData(devicePixelRatio: 3),
              child: Center(
                child: SizedBox(
                  width: 600,
                  height: 350,
                  child: NativePagedDocumentView(
                    document: document,
                    touchNavigation: true,
                    onControllerChanged: (value) => editor = value,
                    onViewportReady: (value) => layout = value,
                  ),
                ),
              ),
            ),
          ),
        );
        await pumpUntil(tester, () => editor?.ready == true && layout != null);
        final top = tester.getTopLeft(find.byType(NativeEditorView));
        await tester.tapAt(
          top + layout!.geometryFor(0).caret(editor!.caret!).center,
        );
        await pumpUntil(
          tester,
          () => tester.testTextInput.hasAnyClients && editor!.pending == 0,
        );
        tester.testTextInput.updateEditingValue(
          const TextEditingValue(
            text: '한글',
            selection: TextSelection.collapsed(offset: 2),
          ),
        );
        await pumpUntil(
          tester,
          () => document.info!.revision > 0 && editor!.pending == 0,
        );
        final stats = await _waitForCount(tester, document, 'hits', 2);
        expect(stats['entries'], 1);
        expect(stats['hits'], greaterThanOrEqualTo(2));
        expect(stats['retainedBytes'], lessThanOrEqualTo(32 * 1024 * 1024));
        tester.binding.handleMemoryPressure();
        await pumpUntil(tester, () => document.isIdle);
        final trimmed = await _stats(tester, document);
        expect(trimmed['entries'], 0);
        final revision = document.info!.revision;
        tester.testTextInput.updateEditingValue(
          const TextEditingValue(
            text: '한글자',
            selection: TextSelection.collapsed(offset: 3),
          ),
        );
        await pumpUntil(
          tester,
          () => document.info!.revision > revision && editor!.pending == 0,
        );
        final later = await _waitForCount(
          tester,
          document,
          'tileReplays',
          (trimmed['tileReplays'] as int) + 1,
        );
        expect(later['replays'], trimmed['replays']);
        expect(later['entries'], 0);
      } finally {
        await tester.pumpWidget(const SizedBox.shrink());
        await tester.pump(const Duration(milliseconds: 250));
        await tester.runAsync(document.dispose);
      }
    },
    skip: _owner.isEmpty || _native.isEmpty,
  );
}
