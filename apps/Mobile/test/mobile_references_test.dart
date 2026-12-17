import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:rhwp_mobile/mobile_references.dart';
import 'package:rhwp_mobile/mobile_tablet_toolbar.dart';
import 'package:rhwp_native_reference/rhwp_native.dart';

const _owner = String.fromEnvironment('RHWP_OWNER_LIBRARY');
const _native = String.fromEnvironment('RHWP_NATIVE_LIBRARY');

Future<void> _wait(WidgetTester tester, bool Function() ready) async {
  for (var i = 0; i < 250 && !ready(); i++) {
    await tester.pump(const Duration(milliseconds: 16));
    await tester.runAsync(
      () => Future<void>.delayed(const Duration(milliseconds: 8)),
    );
  }
  expect(ready(), isTrue);
}

void main() {
  test('reference buttons require Native reference editing', () {
    for (final action in [
      MobileToolbarAction.hyperlink,
      MobileToolbarAction.bookmark,
      MobileToolbarAction.footnote,
    ]) {
      expect(
        action.isSupported(const {'agentDocumentInspection': true}),
        isFalse,
      );
      expect(
        action.isSupported(const {'insertDocumentReferences': true}),
        isTrue,
      );
    }
  });

  testWidgets(
    'reference insertion requires the original settled selection',
    (tester) async {
      final document = (await tester.runAsync(() async {
        final transport = await NativeOwnerTransport.connect(
          dispatcherLibrary: _owner,
          nativeLibrary: _native,
        );
        return NativeDocument.connect(transport);
      }))!;
      try {
        expect(
          document.transport.capabilities['insertDocumentReferences'],
          isTrue,
        );
        var reference = MobileReference.hyperlink;
        Object? failure;
        var finished = false;
        await tester.pumpWidget(
          MaterialApp(
            home: Scaffold(
              body: Builder(
                builder: (context) => TextButton(
                  onPressed: () async {
                    try {
                      await insertMobileReference(context, document, reference);
                    } catch (error) {
                      failure = error;
                    } finally {
                      finished = true;
                    }
                  },
                  child: const Text('문서 참조 작업'),
                ),
              ),
            ),
          ),
        );

        Future<void> select(int a, int b) async {
          Map<String, Object?> position(int offset) => {
            'section': 0,
            'paragraph': 0,
            'scalarOffset': offset,
            'cellPath': <Object?>[],
          };
          await document.request('setSelection', {
            'selection': {'anchor': position(a), 'focus': position(b)},
          });
        }

        Future<void> start() async {
          await document.newDocument(replacing: document.info);
          final setup =
              (await document.request('pageSetup', {'page': 0}))['pageSetup']
                  as Map;
          final position = setup['startPosition'];
          await document.request('beginEdit', {
            'selection': {'anchor': position, 'focus': position},
          });
          await document.request('replace', {'text': '한글 본문'});
          await select(0, reference == MobileReference.hyperlink ? 2 : 0);
        }

        Future<void> open(String value) async {
          failure = null;
          finished = false;
          await tester.tap(find.text('문서 참조 작업'));
          await _wait(
            tester,
            () => finished || find.byType(AlertDialog).evaluate().isNotEmpty,
          );
          expect(failure, isNull);
          await tester.pumpAndSettle();
          expect(find.text('${reference.label} 삽입'), findsOneWidget);
          final submit = find.widgetWithText(FilledButton, '삽입');
          expect(tester.widget<FilledButton>(submit).onPressed, isNull);
          await tester.enterText(find.byType(TextField), value);
          await tester.pump();
          expect(tester.widget<FilledButton>(submit).onPressed, isNotNull);
        }

        Future<void> close(String label) async {
          await tester.tap(find.text(label));
          await _wait(tester, () => finished);
          await tester.pumpAndSettle();
        }

        await tester.runAsync(start);
        final initial = document.info!.revision;
        await open('https://example.org/');
        await close('취소');
        expect(document.info!.revision, initial);
        await open('https://example.org/');
        await tester.runAsync(() => select(1, 3));
        await close('삽입');
        expect(
          failure,
          isA<NativeCallException>().having(
            (e) => e.code,
            'code',
            'staleSelection',
          ),
        );
        expect(document.info!.revision, initial);

        for (final (type, value) in [
          (MobileReference.hyperlink, 'https://example.org/'),
          (MobileReference.bookmark, '본문표시'),
          (MobileReference.footnote, '한국어 각주'),
        ]) {
          reference = type;
          await tester.runAsync(start);
          final before = document.info!.revision;
          await open(value);
          await close('삽입');
          expect(failure, isNull, reason: type.name);
          expect(document.info!.revision, before + 1);
          await tester.runAsync(() async {
            await document.request('undo');
            await document.request('redo');
            for (final format in ['hwp', 'hwpx']) {
              final snapshot = await document.prepareSave(format);
              await document.cancelSave(snapshot);
              await document.openBytes(snapshot.bytes);
              final report = await document.request('accessibility', {
                'request': {'maxNodes': 32},
              });
              final accessibility = report['snapshot'] as Map;
              final text = (accessibility['nodes'] as List)
                  .whereType<Map>()
                  .map((node) => node['text'])
                  .whereType<String>()
                  .join();
              expect(text, contains('한글 본문'), reason: format);
            }
          });
        }
      } finally {
        await tester.pumpWidget(const SizedBox.shrink());
        await tester.runAsync(document.dispose);
      }
    },
    variant: TargetPlatformVariant({
      TargetPlatform.android,
      TargetPlatform.iOS,
    }),
    skip: _native.isEmpty || _owner.isEmpty,
  );
}
