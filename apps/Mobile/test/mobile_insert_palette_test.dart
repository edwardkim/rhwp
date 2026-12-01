import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:rhwp_mobile/mobile_equation_dialog.dart';
import 'package:rhwp_mobile/mobile_tools.dart';
import 'package:rhwp_native_reference/rhwp_native.dart';

const ownerLibrary = String.fromEnvironment('RHWP_OWNER_LIBRARY');
const nativeLibrary = String.fromEnvironment('RHWP_NATIVE_LIBRARY');

Widget _host(void Function(BuildContext) open) => MaterialApp(
  home: Scaffold(
    body: Builder(
      builder: (context) =>
          TextButton(onPressed: () => open(context), child: const Text('열기')),
    ),
  ),
);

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
    'equation templates replace the script selection and focus the first slot',
    (tester) async {
      MobileEquation? result;
      await tester.pumpWidget(
        _host((context) async {
          result = await requestMobileEquation(context, {
            'maxEquationScriptBytes': 128,
            'minEquationFontSize': 100,
            'maxEquationFontSize': 10000,
          });
        }),
      );
      await tester.tap(find.text('열기'));
      await tester.pumpAndSettle();
      final script = find.widgetWithText(TextField, '한글 수식 스크립트');
      await tester.enterText(script, 'a + b + c');
      final controller = tester.widget<TextField>(script).controller!;
      controller.selection = const TextSelection(
        baseOffset: 4,
        extentOffset: 5,
      );
      await tester.tap(find.text('수식 서식'));
      await tester.pumpAndSettle();
      await tester.enterText(find.byType(TextField), 'over');
      await tester.tap(find.text('분수'));
      await tester.pumpAndSettle();
      expect(controller.text, 'a + {} over {} + c');
      expect(controller.selection, const TextSelection.collapsed(offset: 5));
      await tester.tap(find.text('적용'));
      await tester.pumpAndSettle();
      expect(result, (script: 'a + {} over {} + c', fontSize: 1000));
    },
  );

  testWidgets(
    'the symbol picker inserts a Unicode scalar at the document caret and saves both formats',
    (tester) async {
      final document = (await tester.runAsync(() async {
        final transport = await NativeOwnerTransport.connect(
          dispatcherLibrary: ownerLibrary,
          nativeLibrary: nativeLibrary,
        );
        final document = await NativeDocument.connect(transport);
        await document.newDocument();
        final current = await document.refreshInfo();
        final reply = await document.request('pageSetup', {'page': 0}, current);
        final start = (reply['pageSetup'] as Map)['startPosition'];
        await document.request('beginEdit', {
          'selection': {'anchor': start, 'focus': start},
        }, current);
        return document;
      }))!;
      try {
        var finished = false;
        await tester.pumpWidget(
          _host((context) async {
            await insertMobileObject(context, document, 'symbol');
            finished = true;
          }),
        );
        await tester.tap(find.text('열기'));
        await _wait(tester, () => find.text('문자표').evaluate().isNotEmpty);
        await tester.pumpAndSettle();
        await tester.enterText(find.byType(TextField), 'U+D800');
        await tester.pump();
        expect(find.text('검색 결과가 없습니다.'), findsOneWidget);
        await tester.enterText(find.byType(TextField), 'U+1F642');
        await tester.pump();
        await tester.tap(find.text('🙂'));
        await _wait(tester, () => finished);
        await tester.runAsync(() async {
          for (final format in ['hwp', 'hwpx']) {
            final prepared = await document.prepareSave(format);
            await document.cancelSave(prepared);
            final info = await document.openBytes(prepared.bytes);
            final found = await document.request('searchText', {
              'request': {
                'query': '🙂',
                'caseSensitive': true,
                'maxMatches': 2,
              },
            }, info);
            expect(
              (found['result'] as Map)['matches'],
              hasLength(1),
              reason: format,
            );
          }
        });
      } finally {
        await tester.pumpWidget(const SizedBox.shrink());
        var closed = false;
        document.dispose().then((_) => closed = true);
        await _wait(tester, () => closed);
      }
    },
    skip: ownerLibrary.isEmpty || nativeLibrary.isEmpty,
  );
}
