import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:rhwp_mobile/mobile_header_footer.dart';
import 'package:rhwp_native_reference/rhwp_native.dart';

const _owner = String.fromEnvironment('RHWP_OWNER_LIBRARY');
const _native = String.fromEnvironment('RHWP_NATIVE_LIBRARY');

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
    'edits visible header and footer and reopens HWP and HWPX',
    (tester) async {
      final document = (await tester.runAsync(() async {
        final transport = await NativeOwnerTransport.connect(
          dispatcherLibrary: _owner,
          nativeLibrary: _native,
        );
        expect(transport.capabilities['headerFooterEdit'], isTrue);
        final native = await NativeDocument.connect(transport);
        await native.newDocument();
        return native;
      }))!;
      try {
        bool finished = false;
        Object? failure;
        await tester.pumpWidget(
          MaterialApp(
            home: Scaffold(
              body: Builder(
                builder: (context) => Column(
                  children: [
                    for (final (label, isHeader) in [
                      ('머리말', true),
                      ('꼬리말', false),
                    ])
                      TextButton(
                        onPressed: () async {
                          finished = false;
                          failure = null;
                          try {
                            await editMobileHeaderFooter(
                              context,
                              document,
                              page: 0,
                              isHeader: isHeader,
                            );
                          } catch (error) {
                            failure = error;
                          } finally {
                            finished = true;
                          }
                        },
                        child: Text(label),
                      ),
                  ],
                ),
              ),
            ),
          ),
        );

        for (final (label, text) in [
          ('머리말', '한글 머리말\n다음 줄'),
          ('꼬리말', '한글 꼬리말'),
        ]) {
          await tester.tap(find.widgetWithText(TextButton, label));
          final field = find.widgetWithText(TextFormField, label);
          await _waitFor(tester, () => field.evaluate().isNotEmpty || finished);
          expect(failure, isNull);
          await tester.pumpAndSettle();
          expect(find.text('1구역 · 양쪽'), findsOneWidget);
          await tester.enterText(field, text);
          await tester.tap(find.text('적용'));
          await _waitFor(tester, () => finished);
          expect(failure, isNull);
          await tester.pumpAndSettle();
        }

        await tester.runAsync(() async {
          Future<List<String>> paragraphs(bool isHeader) async {
            final reply = await document.request('headerFooter', {
              'page': 0,
              'isHeader': isHeader,
            });
            final headerFooter = reply['headerFooter'] as Map;
            return [
              for (final paragraph in headerFooter['paragraphs'] as List)
                paragraph['text'] as String,
            ];
          }

          await document.request('undo');
          expect(await paragraphs(false), ['']);
          expect(await paragraphs(true), ['한글 머리말', '다음 줄']);
          await document.request('redo');
          for (final format in ['hwp', 'hwpx']) {
            final prepared = await document.prepareSave(format);
            await document.cancelSave(prepared);
            await document.openBytes(prepared.bytes);
            expect(await paragraphs(true), ['한글 머리말', '다음 줄'], reason: format);
            expect(await paragraphs(false), ['한글 꼬리말'], reason: format);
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
