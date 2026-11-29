import 'dart:async';
import 'dart:io';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:integration_test/integration_test.dart';
import 'package:rhwp_mobile/main.dart';
import 'package:rhwp_mobile/mobile_documents.dart';
import 'package:rhwp_native_reference/rhwp_native_flutter.dart';

class _SmokeDocuments extends MobileDocuments {
  _SmokeDocuments(this.directory);

  final Directory directory;
  ({String path, String name})? selected;

  @override
  Future<Directory> dataDirectory() async => directory;

  @override
  Future<({String path, String name})?> pick() async {
    final file = selected;
    selected = null;
    return file;
  }

  @override
  Future<({String path, String name})?> takePending() async => null;
}

Future<void> _waitFor(WidgetTester tester, bool Function() ready) async {
  final timer = Stopwatch()..start();
  while (!ready() && timer.elapsed < const Duration(seconds: 45)) {
    await tester.pump(const Duration(milliseconds: 50));
  }
  expect(ready(), isTrue);
}

void main() {
  IntegrationTestWidgetsFlutterBinding.ensureInitialized();

  testWidgets(
    'opens and paints local HWP and HWPX through the document picker',
    (tester) async {
      const formats = ['hwp', 'hwpx'];
      final data = await const MobileDocuments().dataDirectory();
      final directory = await data.createTemp('rhwp-device-smoke-');
      final documents = _SmokeDocuments(directory);
      NativeDocument? displayed;

      try {
        await tester.runAsync(() async {
          final writer = await NativeDocument.connect(
            await NativeOwnerTransport.connectBundled(),
          );
          try {
            await writer.newDocument();
            for (final format in formats) {
              final prepared = await writer.prepareSave(format);
              try {
                await File('${directory.path}/검증 문서.$format')
                    .writeAsBytes(prepared.bytes);
              } finally {
                await writer.cancelSave(prepared);
              }
            }
          } finally {
            await writer.dispose();
          }
        });

        await tester.pumpWidget(MobileApp(documents: documents));
        await tester.pumpAndSettle();
        final picker = find.text('문서 열기');
        final viewport = find.byType(NativePagedDocumentView);
        final frameReady = find.byKey(const ValueKey('nativeViewportReady'));
        final busy = find.byType(LinearProgressIndicator);
        int? previousId;

        for (final format in formats) {
          final name = '검증 문서.$format';
          final file = File('${directory.path}/$name');
          documents.selected = (path: file.path, name: name);
          if (previousId != null) {
            await tester.tap(find.byTooltip('파일'));
            await tester.pumpAndSettle();
          }
          await _waitFor(tester, () => picker.evaluate().isNotEmpty);
          await tester.tap(picker);
          await _waitFor(tester, () {
            if (viewport.evaluate().isEmpty ||
                frameReady.evaluate().isEmpty ||
                busy.evaluate().isNotEmpty ||
                find.text('$name · 1 / 1').evaluate().isEmpty) {
              return false;
            }
            displayed = tester
                .widget<NativePagedDocumentView>(viewport)
                .document;
            final info = displayed?.info;
            return info != null && info.documentId != previousId;
          });
          expect(displayed!.info!.isDirty, isFalse);
          expect(await file.exists(), isFalse);
          previousId = displayed!.info!.documentId;
        }
      } finally {
        await tester.pumpWidget(const SizedBox.shrink());
        await tester.pump();
        final closing = displayed?.dispose();
        if (closing != null) {
          var closed = false;
          unawaited(closing.then((_) => closed = true));
          await _waitFor(tester, () => closed);
        }
        await directory.delete(recursive: true);
      }
    },
  );
}
