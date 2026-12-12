import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:rhwp_mobile/mobile_tools.dart';
import 'package:rhwp_native_reference/rhwp_native.dart';

const _owner = String.fromEnvironment('RHWP_OWNER_LIBRARY');
const _native = String.fromEnvironment('RHWP_NATIVE_LIBRARY');

Map<String, Object?> _position(int offset) => {
  'section': 0,
  'paragraph': 0,
  'scalarOffset': offset,
  'cellPath': const [],
};

Future<void> _waitFor(WidgetTester tester, bool Function() ready) async {
  for (var attempt = 0; attempt < 300 && !ready(); attempt++) {
    await tester.pump(const Duration(milliseconds: 16));
    await tester.runAsync(
      () => Future<void>.delayed(const Duration(milliseconds: 8)),
    );
  }
  expect(ready(), isTrue);
}

void main() {
  testWidgets(
    'saves sparse language font and metrics in HWP and HWPX',
    (tester) async {
      const caption = '한A';
      final selection = {'anchor': _position(0), 'focus': _position(2)};
      final document = (await tester.runAsync(() async {
        final transport = await NativeOwnerTransport.connect(
          dispatcherLibrary: _owner,
          nativeLibrary: _native,
        );
        expect(transport.capabilities['characterFontLanguageSlots'], isTrue);
        expect(transport.capabilities['characterMetricsFormatting'], isTrue);
        final result = await NativeDocument.connect(transport);
        await result.newDocument();
        await result.request('beginEdit', {
          'selection': {'anchor': _position(0), 'focus': _position(0)},
        });
        await result.request('replace', {'text': caption});
        await result.request('setSelection', {'selection': selection});
        return result;
      }))!;

      Future<Map> settings() async {
        final info = document.info!;
        final reply = await document.request('selectionFormatting', {
          'fontGeneration': info.fontGeneration,
          'selection': selection,
        }, info);
        return reply['formatting'] as Map;
      }

      final old = (await tester.runAsync(settings))!;
      try {
        var finished = false;
        Object? failure;
        await tester.pumpWidget(
          MaterialApp(
            home: Scaffold(
              body: Builder(
                builder: (context) {
                  return TextButton(
                    onPressed: () async {
                      try {
                        await formatMobileSelection(
                          context,
                          document,
                          requestedOption: 'characterSlots',
                        );
                      } catch (error) {
                        failure = error;
                      } finally {
                        finished = true;
                      }
                    },
                    child: const Text('글자 모양 열기'),
                  );
                },
              ),
            ),
          ),
        );
        await tester.tap(find.text('글자 모양 열기'));
        await _waitFor(
          tester,
          () => find.text('언어별 글자 모양').evaluate().isNotEmpty || finished,
        );
        expect(failure, isNull);
        await tester.pumpAndSettle();
        await tester.enterText(
          find.widgetWithText(TextFormField, '장평 (%)'),
          '125',
        );
        await tester.tap(find.byType(DropdownButton<int>));
        await tester.pumpAndSettle();
        await tester.tap(find.text('영문').last);
        await tester.pumpAndSettle();
        for (final (label, text) in [
          ('글꼴 이름', 'DejaVu Serif'),
          ('자간 (%)', '-10'),
          ('상대 크기 (%)', '110'),
          ('글자 위치 (%)', '-7'),
        ]) {
          final field = find.widgetWithText(TextFormField, label);
          await tester.ensureVisible(field);
          await tester.enterText(field, text);
        }
        await tester.tap(find.text('적용'));
        await _waitFor(tester, () => finished);
        expect(failure, isNull);
        await tester.runAsync(() async {
          for (final format in ['hwp', 'hwpx']) {
            final prepared = await document.prepareSave(format);
            await document.cancelSave(prepared);
            await document.openBytes(prepared.bytes);
            await document.request('beginEdit', {'selection': selection});
            final result = await settings();
            final names = result['fontNames'] as List;
            final metrics = result['metrics'] as List;
            expect(names[1]['value'], 'DejaVu Serif', reason: format);
            expect(metrics[0]['ratio']['value'], 125, reason: format);
            expect(metrics[1]['spacing']['value'], -10, reason: format);
            expect(metrics[1]['relativeSize']['value'], 110, reason: format);
            expect(metrics[1]['offset']['value'], -7, reason: format);
            expect(
              metrics.sublist(2),
              (old['metrics'] as List).sublist(2),
              reason: format,
            );
            expect(names[0], (old['fontNames'] as List)[0], reason: format);
          }
        });
      } finally {
        await tester.pumpWidget(const SizedBox.shrink());
        await tester.runAsync(document.dispose);
      }
    },
    variant: TargetPlatformVariant({
      TargetPlatform.android,
      TargetPlatform.iOS,
    }),
    skip: _owner.isEmpty || _native.isEmpty,
  );
}
