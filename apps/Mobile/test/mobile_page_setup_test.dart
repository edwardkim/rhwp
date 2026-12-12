import 'dart:io';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:rhwp_mobile/mobile_page_setup.dart';
import 'package:rhwp_mobile/mobile_tools.dart';
import 'package:rhwp_native_reference/rhwp_native.dart';

const _original = <String, Object?>{
  'width': 59527,
  'height': 84188,
  'landscape': true,
  'binding': 0,
  'marginLeft': 31,
  'marginRight': 93,
  'marginTop': 11,
  'marginBottom': 7,
  'marginHeader': 91,
  'marginFooter': 13,
  'marginGutter': 33,
};

Widget _host(void Function(BuildContext) open) => MaterialApp(
  home: Scaffold(
    body: Builder(
      builder: (context) =>
          TextButton(onPressed: () => open(context), child: const Text('열기')),
    ),
  ),
);

Future<void> _choose(WidgetTester tester, String label, String choice) async {
  final menu = find.byKey(ValueKey(label));
  await tester.ensureVisible(menu);
  await tester.tap(menu);
  await tester.pumpAndSettle();
  final option = find.text(choice).last;
  await tester.ensureVisible(option);
  await tester.tap(option);
  await tester.pumpAndSettle();
}

Finder _dimension(String field) => find.byKey(ValueKey('page-setup-$field'));
FilledButton _apply(WidgetTester tester) =>
    tester.widget(find.widgetWithText(FilledButton, '적용'));

Future<void> _wait(WidgetTester tester, bool Function() ready) async {
  for (var i = 0; i < 300 && !ready(); i++) {
    await tester.pump(const Duration(milliseconds: 16));
    await tester.runAsync(
      () => Future<void>.delayed(const Duration(milliseconds: 8)),
    );
  }
  expect(ready(), isTrue);
}

void main() {
  testWidgets(
    'five presets use displayed orientation and preserve original HWP units',
    (tester) async {
      Map<String, Object?>? result;
      await tester.pumpWidget(
        _host((context) async {
          result = await requestMobilePageSettings(
            context,
            original: _original,
            page: 1,
            section: 1,
            editable: true,
          );
        }),
      );
      await tester.tap(find.text('열기'));
      await tester.pumpAndSettle();
      expect(find.text('현재 2쪽 · 2구역'), findsOneWidget);
      expect(_apply(tester).onPressed, isNull);
      String value(String field) =>
          tester.widget<TextField>(_dimension(field)).controller!.text;
      for (final (preset, width, height) in [
        ('A5', '148.00', '210.00'),
        ('B5 (JIS)', '182.00', '257.00'),
        ('Letter', '215.90', '279.40'),
        ('Legal', '215.90', '355.60'),
        ('A4', '210.00', '297.00'),
      ]) {
        await _choose(tester, '용지 종류', preset);
        expect(value('width'), height);
        expect(value('height'), width);
      }
      await _choose(tester, '용지 방향', '세로');
      expect(value('width'), '210.00');
      await _choose(tester, '용지 방향', '가로');
      expect(_apply(tester).onPressed, isNull);
      await _choose(tester, '제본 방식', '맞쪽 편집');
      await tester.tap(find.text('적용'));
      await tester.pumpAndSettle();
      expect(result, {..._original, 'binding': 1});
    },
  );

  testWidgets(
    'phone keyboard keeps custom input and validates physical body space',
    (tester) async {
      tester.view.physicalSize = const Size(360, 720);
      tester.view.devicePixelRatio = 1;
      addTearDown(tester.view.resetPhysicalSize);
      addTearDown(tester.view.resetDevicePixelRatio);
      addTearDown(tester.view.resetViewInsets);
      Map<String, Object?>? result;
      await tester.pumpWidget(
        _host((context) async {
          result = await requestMobilePageSettings(
            context,
            original: _original,
            page: 0,
            section: 0,
            editable: true,
          );
        }),
      );
      await tester.tap(find.text('열기'));
      await tester.pumpAndSettle();
      final width = _dimension('width');
      await tester.ensureVisible(width);
      final accessibleWidth = find.semantics
          .byLabel('폭 (mm)')
          .evaluate()
          .single;
      expect(
        accessibleWidth.getSemanticsData().flagsCollection.isTextField,
        isTrue,
      );
      expect(accessibleWidth.value, '297.00');
      await tester.showKeyboard(width);
      tester.view.viewInsets = FakeViewPadding(bottom: 220);
      await tester.pumpAndSettle();
      const typing = TextEditingValue(
        text: '12.5',
        selection: TextSelection.collapsed(offset: 4),
        composing: TextRange(start: 0, end: 4),
      );
      tester.testTextInput.updateEditingValue(typing);
      await tester.pump();
      expect(tester.widget<TextField>(width).controller!.value, typing);
      for (final invalid in ['2.53', '1016.01', 'NaN']) {
        await tester.enterText(width, invalid);
        await tester.pump();
        expect(_apply(tester).onPressed, isNull);
      }
      await tester.enterText(width, '2,54');
      await tester.pump();
      expect(_apply(tester).onPressed, isNotNull);
      final gutter = _dimension('marginGutter');
      await tester.ensureVisible(gutter);
      await tester.enterText(gutter, '3');
      await tester.pump();
      expect(_apply(tester).onPressed, isNull);
      await tester.enterText(gutter, '0');
      await tester.pump();
      expect(_apply(tester).onPressed, isNotNull);
      await tester.tap(find.text('적용'));
      await tester.pumpAndSettle();
      expect(result, {..._original, 'height': 720, 'marginGutter': 0});
    },
  );

  const dispatcher = String.fromEnvironment('RHWP_OWNER_LIBRARY');
  const native = String.fromEnvironment('RHWP_NATIVE_LIBRARY');
  testWidgets(
    'visible section keeps cancel, undo/redo, stale revision and HWP/HWPX round trips',
    (tester) async {
      final document = (await tester.runAsync(() async {
        final transport = await NativeOwnerTransport.connect(
          dispatcherLibrary: dispatcher,
          nativeLibrary: native,
        );
        final doc = await NativeDocument.connect(transport);
        await doc.openBytes(
          await File(
            '../../samples/semanticist21-20261124-rework/b5-no-column.hwpx',
          ).readAsBytes(),
        );
        return doc;
      }))!;
      Future<Map> setup(int page) async =>
          (await document.request('pageSetup', {'page': page}))['pageSetup']
              as Map;
      int last() => document.info!.pageCount - 1;
      final initial = document.info!;
      Object? error;
      var finished = false;
      try {
        late Map first, second;
        await tester.runAsync(() async {
          first = await setup(0);
          second = await setup(last());
          expect(first['section'], isNot(second['section']));
        });
        await tester.pumpWidget(
          _host((context) async {
            error = null;
            finished = false;
            try {
              await setMobilePageSetup(context, document, last());
            } catch (e) {
              error = e;
            } finally {
              finished = true;
            }
          }),
        );
        Future<void> open() async {
          await tester.tap(find.text('열기'));
          await _wait(
            tester,
            () => find.byType(AlertDialog).evaluate().isNotEmpty,
          );
          await tester.pumpAndSettle();
        }

        Future<void> close(String label) async {
          await tester.tap(find.text(label));
          await _wait(tester, () => finished);
          await tester.pumpAndSettle();
        }

        await open();
        await _choose(tester, '용지 종류', 'Legal');
        await close('취소');
        expect(error, isNull);
        expect(document.info!.revision, initial.revision);
        expect(document.info!.editing, isFalse);
        await open();
        await _choose(tester, '용지 종류', 'Legal');
        await _choose(tester, '용지 방향', '가로');
        await _choose(tester, '제본 방식', '위로 넘기기');
        await close('적용');
        expect(error, isNull);
        final changed = {
          ...second['settings'] as Map,
          'width': 61200,
          'height': 100800,
          'landscape': true,
          'binding': 2,
        };
        await tester.runAsync(() async {
          expect((await setup(0))['settings'], first['settings']);
          expect((await setup(last()))['settings'], changed);
        });
        await open();
        await _choose(tester, '용지 종류', 'A5');
        await tester.runAsync(() => document.request('undo'));
        await close('적용');
        expect(
          error,
          isA<NativeCallException>().having(
            (e) => e.code,
            'code',
            'staleDocument',
          ),
        );
        await tester.runAsync(() async {
          expect((await setup(last()))['settings'], second['settings']);
          await document.request('redo');
          expect((await setup(last()))['settings'], changed);
          for (final format in ['hwp', 'hwpx']) {
            final prepared = await document.prepareSave(format);
            await document.cancelSave(prepared);
            await document.openBytes(prepared.bytes);
            expect(
              (await setup(0))['settings'],
              first['settings'],
              reason: format,
            );
            expect((await setup(last()))['settings'], changed, reason: format);
          }
        });
      } finally {
        await tester.pumpWidget(const SizedBox.shrink());
        await tester.runAsync(document.dispose);
      }
    },
    skip: dispatcher.isEmpty || native.isEmpty,
  );

  Future<NativeDocument> newDocument() async {
    final transport = await NativeOwnerTransport.connect(
      dispatcherLibrary: dispatcher,
      nativeLibrary: native,
    );
    final document = await NativeDocument.connect(transport);
    try {
      await document.newDocument();
      expect(document.transport.capabilities['pageLayoutCommands'], isTrue);
      return document;
    } catch (_) {
      await document.dispose();
      rethrow;
    }
  }

  Future<Map<String, Object?>> pageSetup(NativeDocument document) async {
    final reply = await document.request('pageSetup', {'page': 0});
    return (reply['pageSetup']! as Map).cast<String, Object?>();
  }

  final platforms = TargetPlatformVariant({
    TargetPlatform.android,
    TargetPlatform.iOS,
  });

  testWidgets(
    'column settings preserve cancellation, stale revision and save history',
    (tester) async {
      final document = (await tester.runAsync(newDocument))!;
      final initial = document.info!;
      var finished = false;
      Object? error;
      try {
        final original = (await tester.runAsync(() => pageSetup(document)))!;
        await tester.pumpWidget(
          _host((context) async {
            error = null;
            finished = false;
            try {
              await setMobilePageColumns(context, document, 0);
            } catch (e) {
              error = e;
            } finally {
              finished = true;
            }
          }),
        );

        Future<void> open() async {
          await tester.tap(find.text('열기'));
          await _wait(tester, () => find.text('다단 설정').evaluate().isNotEmpty);
          await tester.pumpAndSettle();
        }

        Future<void> close(String label) async {
          await tester.tap(find.text(label));
          await _wait(tester, () => finished);
          await tester.pumpAndSettle();
        }

        Future<void> configure() async {
          await _choose(tester, '단 수', '3단');
          await _choose(tester, '단 종류', '배분 다단');
          final gap = find.widgetWithText(TextField, '단 간격 (mm)');
          await tester.ensureVisible(gap);
          await tester.enterText(gap, 'NaN');
          await tester.pump();
          expect(_apply(tester).onPressed, isNull);
          await tester.enterText(gap, '5.08');
          await tester.pump();
          expect(_apply(tester).onPressed, isNotNull);
        }

        await open();
        await configure();
        await close('취소');
        expect(error, isNull);
        expect(document.info!.revision, initial.revision);
        expect(document.info!.editing, isFalse);

        await open();
        await configure();
        await close('적용');
        expect(error, isNull);
        expect(document.info!.editing, isTrue);
        const columns = {'count': 3, 'kind': 1, 'sameWidth': true, 'gap': 1440};
        await tester.runAsync(() async {
          final changed = await pageSetup(document);
          expect(changed['columns'], columns);
          expect(changed['settings'], original['settings']);
        });

        await open();
        await _choose(tester, '단 수', '4단');
        await tester.runAsync(() => document.request('undo'));
        await close('적용');
        expect(
          error,
          isA<NativeCallException>().having(
            (e) => e.code,
            'code',
            'staleDocument',
          ),
        );
        await tester.runAsync(() async {
          expect((await pageSetup(document))['columns'], original['columns']);
          await document.request('redo');
          expect((await pageSetup(document))['columns'], columns);
          for (final format in ['hwp', 'hwpx']) {
            final prepared = await document.prepareSave(format);
            await document.cancelSave(prepared);
            await document.openBytes(prepared.bytes);
            final reopened = await pageSetup(document);
            expect(reopened['columns'], columns, reason: format);
            expect(reopened['settings'], original['settings'], reason: format);
          }
        });
      } finally {
        await tester.pumpWidget(const SizedBox.shrink());
        await tester.runAsync(document.dispose);
      }
    },
    variant: platforms,
    skip: dispatcher.isEmpty || native.isEmpty,
  );

  testWidgets(
    'page and column breaks advance the native caret and undo separately',
    (tester) async {
      await tester.runAsync(() async {
        final document = await newDocument();
        try {
          final start = (await pageSetup(document))['startPosition']! as Map;
          await document.request('beginEdit', {
            'selection': {'anchor': start, 'focus': start},
          });
          await document.request('executeCommand', {
            'command': {
              'command': 'setPageColumns',
              'section': 0,
              'columns': {'count': 2, 'kind': 0, 'sameWidth': true, 'gap': 720},
            },
          });
          final original = document.info!;
          final columns = (await pageSetup(document))['columns'];
          for (final (column, expectedPages) in [(true, 1), (false, 2)]) {
            final revision = document.info!.revision;
            await insertMobileLayoutBreak(document, column: column);
            final changed = document.info!;
            final focus = changed.selection!['focus']! as Map;
            expect(changed.revision, revision + 1);
            expect(focus['paragraph'], 1);
            expect(focus['scalarOffset'], 0);
            expect(changed.selection!['anchor'], focus);
            expect(changed.pageCount, expectedPages);
            await document.request('undo');
            expect(document.info!.pageCount, original.pageCount);
            expect(document.info!.selection, original.selection);
            expect((await pageSetup(document))['columns'], columns);
          }
        } finally {
          await document.dispose();
        }
      });
    },
    variant: platforms,
    skip: dispatcher.isEmpty || native.isEmpty,
  );
}
